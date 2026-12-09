//! Skip missing capture time instead of permanently sending late RTP packets.
use tokio::time::Instant;
#[derive(Default)]
pub(crate) struct LiveTimeline {
    anchor: Option<(Instant, u64)>,
    offset: u64,
}
impl LiveTimeline {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn timestamp(&mut self, frame: u64, now: Instant, rate: u32) -> (u32, u64) {
        let base = frame.saturating_add(self.offset);
        let (at, ts) = *self.anchor.get_or_insert((now, base));
        let elapsed_samples =
            (now.saturating_duration_since(at).as_nanos() * u128::from(rate) / 1_000_000_000)
                as u64;
        let expected = ts.saturating_add(elapsed_samples);
        if base > expected {
            // Track sustained positive hardware clock drift (e.g. +60 ppm
            // WASAPI) slowly with a 16.7 ms deadband and 500 ppm slew limit
            // once at least 1 s has elapsed, so transient burst-encoding ahead
            // into downstream queues can never ratchet RTP timestamps into the
            // future.
            let deadband = u64::from(rate) / 60;
            if elapsed_samples >= u64::from(rate) && base > expected.saturating_add(deadband) {
                let excess = base.saturating_sub(expected.saturating_add(deadband));
                let max_slew = (elapsed_samples / 2_000).max(1);
                let slew = excess.min(max_slew);
                self.anchor = Some((now, expected.saturating_add(slew)));
            }
            return (base as u32, 0);
        }
        let lag = expected.saturating_sub(base);
        let skipped = if lag > u64::from(rate) / 50 { lag } else { 0 };
        self.offset = self.offset.saturating_add(skipped);
        if skipped > 0 {
            self.anchor = Some((now, frame.saturating_add(self.offset)));
        }
        (frame.saturating_add(self.offset) as u32, skipped)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn continuous_audio_does_not_skip() {
        let mut t = LiveTimeline::default();
        let start = Instant::now();
        for n in 0..1000u64 {
            let frame = n * 352;
            let now = start + Duration::from_secs_f64(frame as f64 / 44100.0);
            assert_eq!(t.timestamp(frame, now, 44100), (frame as u32, 0));
        }
    }
    #[test]
    fn capture_gap_is_skipped_once_and_next_packet_stays_contiguous() {
        let mut t = LiveTimeline::default();
        let start = Instant::now();
        t.timestamp(0, start, 44100);
        let (ts, skip) = t.timestamp(352, start + Duration::from_secs(1), 44100);
        assert_eq!((ts, skip), (44100, 43748));
        assert_eq!(
            t.timestamp(
                704,
                start + Duration::from_secs_f64(1.0 + 352.0 / 44100.0),
                44100
            ),
            (44452, 0)
        );
    }
    #[test]
    fn jitter_inside_twenty_ms_does_not_jump() {
        let mut t = LiveTimeline::default();
        let start = Instant::now();
        t.timestamp(0, start, 44100);
        assert_eq!(
            t.timestamp(352, start + Duration::from_millis(25), 44100),
            (352, 0)
        );
    }
    #[test]
    fn reset_discards_previous_skip_and_wrap_is_preserved() {
        let mut t = LiveTimeline::default();
        let start = Instant::now();
        t.timestamp(0, start, 44100);
        t.timestamp(352, start + Duration::from_secs(1), 44100);
        t.reset();
        let frame = u64::from(u32::MAX) - 100;
        assert_eq!(t.timestamp(frame, start, 44100), (frame as u32, 0));
        assert_eq!(
            t.timestamp(
                frame + 352,
                start + Duration::from_secs_f64(352.0 / 44100.0),
                44100
            ),
            ((frame + 352) as u32, 0)
        );
    }
    #[test]
    fn positive_clock_drift_does_not_mask_subsequent_capture_stall() {
        let mut t = LiveTimeline::default();
        let start = Instant::now();
        // Simulate 20 minutes of +61 ppm capture clock (base ~73 ms ahead of
        // the initial start anchor).
        let mut last_now = start;
        let mut frame = 0u64;
        for n in 0..150_000u64 {
            frame = n * 352;
            last_now = start + Duration::from_secs_f64(frame as f64 / 44_102.7);
            let (_, skip) = t.timestamp(frame, last_now, 44_100);
            assert_eq!(skip, 0);
        }
        // Now inject a sudden 65 ms stall; LiveTimeline must catch it up
        // instead of letting the accumulated +73 ms drift hide the gap.
        let (_, skipped) = t.timestamp(
            frame + 352,
            last_now + Duration::from_millis(65),
            44_100,
        );
        assert!(
            skipped > 1_500,
            "expected catchup after 65 ms stall, got {skipped} frames"
        );
    }
    #[test]
    fn burst_refills_and_repeated_stalls_never_ratchet_timestamps_into_future() {
        let mut t = LiveTimeline::default();
        let start = Instant::now();
        let mut now = start;
        let mut frame = 0u64;
        // Repeatedly simulate: 5-frame burst in 0.2 ms (refilling sender_tx)
        // followed by a 40 ms stall (matching real wall time for those 5 frames).
        // Total elapsed wall time equals total audio duration, so timestamps
        // must never ratchet ahead of wall time.
        for _ in 0..100 {
            for b in 0..5u64 {
                let (ts, _) = t.timestamp(frame, now + Duration::from_micros(b * 40), 44_100);
                frame += 352;
                let elapsed_samples =
                    ((now - start).as_nanos() * 44_100 / 1_000_000_000) as i64;
                let ahead_ms = (ts as i64 - elapsed_samples) as f64 * 1000.0 / 44_100.0;
                assert!(
                    ahead_ms < 50.0,
                    "RTP timestamp ratcheted {ahead_ms:.1} ms ahead of wall clock"
                );
            }
            now += Duration::from_secs_f64(5.0 * 352.0 / 44_100.0);
        }
    }
}
