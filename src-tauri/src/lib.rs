use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use airsend_engine::host::init_tracing;
use airsend_engine::preferences::{AudioOptions, ReceiverPreferences, ReceiverPreferencesPatch};
use airsend_engine::{AppHandle, ConnectionInfo, LastDevice, ReceiverVolume, StreamingInfo};
use cap_core::Device;
use tauri::image::Image;
use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, State, WindowEvent};

#[tauri::command]
async fn discover_devices(timeout_ms: Option<u64>) -> Result<Vec<Device>, String> {
    airsend_engine::discover_devices(timeout_ms).await
}

#[tauri::command]
async fn start_discovery_stream(engine: State<'_, AppHandle>) -> Result<(), String> {
    airsend_engine::start_discovery_stream(engine.inner().clone(), engine.inner().discovery()).await
}

#[tauri::command]
async fn stop_discovery_stream(engine: State<'_, AppHandle>) -> Result<(), String> {
    airsend_engine::stop_discovery_stream(engine.inner().discovery()).await
}

#[tauri::command]
async fn start_group_streaming(
    engine: State<'_, AppHandle>,
    device_ids: Vec<String>,
    stereo_pair: bool,
    latency_ms: u32,
) -> Result<Vec<StreamingInfo>, String> {
    airsend_engine::start_group_streaming(
        engine.inner().clone(),
        device_ids,
        stereo_pair,
        latency_ms,
        engine.inner().streaming(),
    )
    .await
}

#[tauri::command]
async fn start_streaming(
    engine: State<'_, AppHandle>,
    device_id: Option<String>,
    ip: String,
    port: Option<u16>,
    name: Option<String>,
    volume: Option<f32>,
    latency_ms: Option<u32>,
) -> Result<StreamingInfo, String> {
    airsend_engine::start_streaming(
        engine.inner().clone(),
        device_id,
        ip,
        port,
        name,
        volume,
        latency_ms,
        engine.inner().streaming(),
    )
    .await
}

#[tauri::command]
async fn add_streaming(
    engine: State<'_, AppHandle>,
    device_id: Option<String>,
    ip: String,
    port: Option<u16>,
    name: Option<String>,
    volume: Option<f32>,
    latency_ms: Option<u32>,
) -> Result<StreamingInfo, String> {
    airsend_engine::add_streaming(
        engine.inner().clone(),
        device_id,
        ip,
        port,
        name,
        volume,
        latency_ms,
        engine.inner().streaming(),
    )
    .await
}

#[tauri::command]
async fn stop_streaming(engine: State<'_, AppHandle>) -> Result<(), String> {
    airsend_engine::stop_streaming(engine.inner().clone(), engine.inner().streaming()).await
}

#[tauri::command]
async fn remove_streaming(
    engine: State<'_, AppHandle>,
    ip: String,
    port: u16,
) -> Result<(), String> {
    airsend_engine::remove_streaming(ip, port, engine.inner().streaming()).await
}

#[tauri::command]
async fn set_stream_volume(engine: State<'_, AppHandle>, volume: f32) -> Result<f32, String> {
    airsend_engine::set_stream_volume(engine.inner().clone(), volume, engine.inner().streaming())
        .await
}

#[tauri::command]
async fn is_streaming(engine: State<'_, AppHandle>) -> Result<Option<StreamingInfo>, String> {
    airsend_engine::is_streaming(engine.inner().streaming()).await
}

#[tauri::command]
async fn list_streaming(engine: State<'_, AppHandle>) -> Result<Vec<StreamingInfo>, String> {
    airsend_engine::list_streaming(engine.inner().streaming()).await
}

#[tauri::command]
async fn connect_device(
    engine: State<'_, AppHandle>,
    device_id: Option<String>,
    ip: String,
    port: Option<u16>,
    name: Option<String>,
) -> Result<ConnectionInfo, String> {
    airsend_engine::connect_device(
        engine.inner().clone(),
        device_id,
        ip,
        port,
        name,
        engine.inner().connection(),
    )
    .await
}

#[tauri::command]
async fn disconnect_device(engine: State<'_, AppHandle>) -> Result<(), String> {
    airsend_engine::disconnect_device(engine.inner().connection()).await
}

#[tauri::command]
async fn is_connected(engine: State<'_, AppHandle>) -> Result<bool, String> {
    airsend_engine::is_connected(engine.inner().connection()).await
}

#[tauri::command]
async fn add_manual_device(
    engine: State<'_, AppHandle>,
    ip: String,
    port: Option<u16>,
    name: Option<String>,
) -> Result<Device, String> {
    airsend_engine::add_manual_device(
        engine.inner().clone(),
        ip,
        port,
        name,
        engine.inner().discovery(),
    )
    .await
}

#[tauri::command]
async fn list_audio_outputs() -> Result<Vec<airsend_engine::AudioEndpoint>, String> {
    airsend_engine::list_audio_outputs().await
}

#[tauri::command]
fn get_audio_options(engine: State<'_, AppHandle>) -> Result<AudioOptions, String> {
    airsend_engine::get_audio_options(engine.inner().clone())
}

#[tauri::command]
async fn save_audio_options(
    engine: State<'_, AppHandle>,
    options: AudioOptions,
) -> Result<(), String> {
    airsend_engine::save_audio_options(engine.inner().clone(), options, engine.inner().streaming())
        .await
}

#[tauri::command]
async fn get_session_status(engine: State<'_, AppHandle>) -> Result<serde_json::Value, String> {
    airsend_engine::get_session_status(engine.inner().streaming()).await
}

#[tauri::command]
fn get_receiver_preferences(
    engine: State<'_, AppHandle>,
    receiver_id: String,
) -> Result<ReceiverPreferences, String> {
    airsend_engine::get_receiver_preferences(engine.inner().clone(), receiver_id)
}

#[tauri::command]
fn save_receiver_preferences(
    engine: State<'_, AppHandle>,
    receiver_id: String,
    preferences: ReceiverPreferences,
) -> Result<(), String> {
    airsend_engine::save_receiver_preferences(engine.inner().clone(), receiver_id, preferences)
}

#[tauri::command]
fn patch_receiver_preferences(
    engine: State<'_, AppHandle>,
    receiver_id: String,
    patch: ReceiverPreferencesPatch,
) -> Result<(), String> {
    airsend_engine::patch_receiver_preferences(engine.inner().clone(), receiver_id, patch)
}

#[tauri::command]
fn save_last_device(
    engine: State<'_, AppHandle>,
    ip: String,
    port: u16,
    name: String,
) -> Result<(), String> {
    airsend_engine::save_last_device(engine.inner().clone(), ip, port, name)
}

#[tauri::command]
fn get_last_device(engine: State<'_, AppHandle>) -> Result<Option<LastDevice>, String> {
    airsend_engine::get_last_device(engine.inner().clone())
}

#[tauri::command]
fn clear_last_device(engine: State<'_, AppHandle>) -> Result<(), String> {
    airsend_engine::clear_last_device(engine.inner().clone())
}

#[tauri::command]
fn save_volume(engine: State<'_, AppHandle>, volume: f32) -> Result<(), String> {
    airsend_engine::save_volume(engine.inner().clone(), volume)
}

#[tauri::command]
fn get_volume(engine: State<'_, AppHandle>) -> Result<Option<f32>, String> {
    airsend_engine::get_volume(engine.inner().clone())
}

#[tauri::command]
fn save_multi_device(engine: State<'_, AppHandle>, enabled: bool) -> Result<(), String> {
    airsend_engine::save_multi_device(engine.inner().clone(), enabled)
}

#[tauri::command]
fn get_multi_device(engine: State<'_, AppHandle>) -> Result<bool, String> {
    airsend_engine::get_multi_device(engine.inner().clone())
}

#[tauri::command]
fn get_experimental_local_buffer(engine: State<'_, AppHandle>) -> Result<bool, String> {
    airsend_engine::get_experimental_local_buffer(engine.inner().clone())
}

#[tauri::command]
async fn save_experimental_local_buffer(
    engine: State<'_, AppHandle>,
    enabled: bool,
) -> Result<(), String> {
    airsend_engine::save_experimental_local_buffer(
        engine.inner().clone(),
        enabled,
        engine.inner().streaming(),
    )
    .await
}

#[tauri::command]
fn export_audio_diagnostics(engine: State<'_, AppHandle>) -> Result<String, String> {
    airsend_engine::export_audio_diagnostics(engine.inner().diagnostics())
}

#[tauri::command]
fn get_latency(engine: State<'_, AppHandle>) -> Result<Option<u32>, String> {
    airsend_engine::get_latency(engine.inner().clone())
}

#[tauri::command]
async fn get_latency_cooldown_ms(engine: State<'_, AppHandle>) -> Result<u64, String> {
    airsend_engine::get_latency_cooldown_ms(engine.inner().streaming()).await
}

#[tauri::command]
async fn confirm_latency(engine: State<'_, AppHandle>, latency_ms: u32) -> Result<bool, String> {
    airsend_engine::confirm_latency(
        engine.inner().clone(),
        latency_ms,
        engine.inner().streaming(),
    )
    .await
}

#[tauri::command]
async fn get_receiver_volumes(engine: State<'_, AppHandle>) -> Result<Vec<ReceiverVolume>, String> {
    airsend_engine::get_receiver_volumes(engine.inner().streaming()).await
}

#[tauri::command]
async fn set_receiver_volume(
    engine: State<'_, AppHandle>,
    ip: String,
    port: u16,
    volume: f32,
) -> Result<f32, String> {
    airsend_engine::set_receiver_volume(
        engine.inner().clone(),
        ip,
        port,
        volume,
        engine.inner().streaming(),
    )
    .await
}

#[tauri::command]
fn open_latest_release(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_shell::ShellExt;
    app.shell()
        .open("https://github.com/Pabldi08/AirSend/releases/latest", None)
        .map_err(|e| e.to_string())
}

struct TrayItems {
    show: MenuItem<tauri::Wry>,
    playback: MenuItem<tauri::Wry>,
    restart: MenuItem<tauri::Wry>,
    playback_state: Mutex<TrayPlaybackState>,
    quit: MenuItem<tauri::Wry>,
}

struct TrayPlaybackState {
    language: String,
    can_start: bool,
    can_stop: bool,
}

fn tray_labels(
    lang: &str,
) -> Option<(
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
)> {
    match lang {
        "es" => Some((
            "Mostrar / ocultar ventana",
            "Iniciar reproducción",
            "Detener reproducción",
            "Reiniciar AirPlay",
            "Salir",
        )),
        "en" => Some((
            "Show / hide window",
            "Quick start playback",
            "Stop playback",
            "Restart AirPlay",
            "Quit",
        )),
        _ => None,
    }
}

/// Renders a crisp 32x32 anti-aliased RGBA tray icon:
/// - `active = true`: green play triangle (▶) with dark outline
/// - `active = false`: light square (■) with dark outline
fn build_tray_icon(active: bool) -> Image<'static> {
    const SIZE: u32 = 32;
    const SAMPLES: usize = 4;
    const BORDER: f32 = 1.6;
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];

    let fill: [f32; 3] = if active {
        [34.0, 197.0, 94.0] // emerald green triangle
    } else {
        [226.0, 232.0, 240.0] // light slate square
    };
    let stroke: [f32; 3] = if active {
        [15.0, 23.0, 42.0]
    } else {
        [30.0, 41.0, 59.0]
    };

    for y in 0..SIZE {
        for x in 0..SIZE {
            let mut r_sum = 0.0f32;
            let mut g_sum = 0.0f32;
            let mut b_sum = 0.0f32;
            let mut a_sum = 0.0f32;

            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let px = x as f32 + (sx as f32 + 0.5) / SAMPLES as f32;
                    let py = y as f32 + (sy as f32 + 0.5) / SAMPLES as f32;
                    let d = if active {
                        sd_triangle(px, py, (8.0, 5.0), (26.5, 16.0), (8.0, 27.0))
                    } else {
                        sd_rounded_box(px - 16.0, py - 16.0, 9.0, 9.0, 2.0)
                    };
                    if d <= 0.0 {
                        let color = if d <= -BORDER { fill } else { stroke };
                        r_sum += color[0];
                        g_sum += color[1];
                        b_sum += color[2];
                        a_sum += 1.0;
                    }
                }
            }

            let idx = ((y * SIZE + x) * 4) as usize;
            if a_sum > 0.0 {
                rgba[idx] = (r_sum / a_sum).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 1] = (g_sum / a_sum).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 2] = (b_sum / a_sum).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 3] = ((a_sum / (SAMPLES * SAMPLES) as f32) * 255.0)
                    .round()
                    .clamp(0.0, 255.0) as u8;
            }
        }
    }

    Image::new_owned(rgba, SIZE, SIZE)
}

fn sd_rounded_box(px: f32, py: f32, bx: f32, by: f32, radius: f32) -> f32 {
    let qx = px.abs() - (bx - radius);
    let qy = py.abs() - (by - radius);
    let out = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let inside = qx.max(qy).min(0.0);
    out + inside - radius
}

fn sd_triangle(px: f32, py: f32, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32)) -> f32 {
    let e0 = (p1.0 - p0.0, p1.1 - p0.1);
    let e1 = (p2.0 - p1.0, p2.1 - p1.1);
    let e2 = (p0.0 - p2.0, p0.1 - p2.1);
    let v0 = (px - p0.0, py - p0.1);
    let v1 = (px - p1.0, py - p1.1);
    let v2 = (px - p2.0, py - p2.1);

    let dot = |a: (f32, f32), b: (f32, f32)| a.0 * b.0 + a.1 * b.1;
    let clamp01 = |t: f32| t.clamp(0.0, 1.0);

    let pq0 = (
        v0.0 - e0.0 * clamp01(dot(v0, e0) / dot(e0, e0)),
        v0.1 - e0.1 * clamp01(dot(v0, e0) / dot(e0, e0)),
    );
    let pq1 = (
        v1.0 - e1.0 * clamp01(dot(v1, e1) / dot(e1, e1)),
        v1.1 - e1.1 * clamp01(dot(v1, e1) / dot(e1, e1)),
    );
    let pq2 = (
        v2.0 - e2.0 * clamp01(dot(v2, e2) / dot(e2, e2)),
        v2.1 - e2.1 * clamp01(dot(v2, e2) / dot(e2, e2)),
    );

    let s = (e0.0 * e2.1 - e0.1 * e2.0).signum();
    let d0 = (dot(pq0, pq0), s * (v0.0 * e0.1 - v0.1 * e0.0));
    let d1 = (dot(pq1, pq1), s * (v1.0 * e1.1 - v1.1 * e1.0));
    let d2 = (dot(pq2, pq2), s * (v2.0 * e2.1 - v2.1 * e2.0));
    let d_dist = d0.0.min(d1.0).min(d2.0);
    let d_sign = d0.1.min(d1.1).min(d2.1);
    -d_dist.sqrt() * d_sign.signum()
}

fn emit_tray_playback_action(app: &tauri::AppHandle, action: &'static str) {
    if let Err(error) = app.emit_to("main", "airplay://tray-playback", action) {
        tracing::warn!(%error, action, "Could not send tray playback action");
        show_main_window(app);
    }
}

fn toggle_tray_airplay(app: &tauri::AppHandle) {
    let state = app.state::<TrayItems>();
    let action = match state.playback_state.lock() {
        Ok(playback) => {
            if playback.can_stop {
                Some("stop")
            } else if playback.can_start {
                Some("start")
            } else {
                None
            }
        }
        Err(error) => {
            tracing::warn!(%error, "Could not read tray playback state");
            return;
        }
    };
    match action {
        Some(action) => emit_tray_playback_action(app, action),
        None => show_main_window(app),
    }
}

#[tauri::command]
fn set_tray_language(lang: String, state: State<'_, TrayItems>) -> Result<(), String> {
    let (show, start, stop, restart, quit) =
        tray_labels(&lang).ok_or_else(|| "unsupported language".to_string())?;
    let playback_label = {
        let mut playback = state.playback_state.lock().map_err(|e| e.to_string())?;
        playback.language = lang;
        if playback.can_stop {
            stop
        } else {
            start
        }
    };
    state.show.set_text(show).map_err(|e| e.to_string())?;
    state
        .playback
        .set_text(playback_label)
        .map_err(|e| e.to_string())?;
    state.restart.set_text(restart).map_err(|e| e.to_string())?;
    state.quit.set_text(quit).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn set_tray_playback_state(
    can_start: bool,
    can_stop: bool,
    app: tauri::AppHandle,
    state: State<'_, TrayItems>,
) -> Result<(), String> {
    let playback_label = {
        let mut playback = state.playback_state.lock().map_err(|e| e.to_string())?;
        let (_, start, stop, _, _) =
            tray_labels(&playback.language).ok_or_else(|| "unsupported language".to_string())?;
        playback.can_start = can_start;
        playback.can_stop = can_stop;
        if can_stop {
            stop
        } else {
            start
        }
    };
    let enabled = can_start || can_stop;
    state
        .playback
        .set_text(playback_label)
        .map_err(|e| e.to_string())?;
    state
        .playback
        .set_enabled(enabled)
        .map_err(|e| e.to_string())?;
    state
        .restart
        .set_enabled(enabled)
        .map_err(|e| e.to_string())?;
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_icon(Some(build_tray_icon(can_stop)));
        let _ = tray.set_tooltip(Some(if can_stop {
            "AirSend — AirPlay"
        } else {
            "AirSend"
        }));
    }
    Ok(())
}

fn setup_tray(app: &tauri::AppHandle) -> tauri::Result<TrayItems> {
    let show_item = MenuItemBuilder::with_id("show", "Mostrar / ocultar ventana").build(app)?;
    let playback_item = MenuItemBuilder::with_id("playback", "Iniciar reproducción")
        .enabled(false)
        .build(app)?;
    let restart_item = MenuItemBuilder::with_id("restart", "Reiniciar AirPlay")
        .enabled(false)
        .build(app)?;
    let quit_item = MenuItemBuilder::with_id("quit", "Salir").build(app)?;
    let menu = MenuBuilder::new(app)
        .item(&show_item)
        .separator()
        .item(&playback_item)
        .item(&restart_item)
        .separator()
        .item(&quit_item)
        .build()?;

    let click_seq = Arc::new(AtomicU64::new(0));
    let last_double_click: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
    let click_seq_handler = click_seq.clone();
    let last_double_click_handler = last_double_click.clone();

    TrayIconBuilder::with_id("main")
        .icon(build_tray_icon(false))
        .tooltip("AirSend")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => toggle_main_window(app),
            "playback" => toggle_tray_airplay(app),
            "restart" => emit_tray_playback_action(app, "restart"),
            "quit" => {
                let app = app.clone();
                let engine = app.state::<AppHandle>().inner().clone();
                tauri::async_runtime::spawn(async move {
                    let _ =
                        airsend_engine::stop_streaming(engine.clone(), engine.streaming()).await;
                    let _ = airsend_engine::disconnect_device(engine.connection()).await;
                    app.exit(0);
                });
            }
            _ => {}
        })
        .on_tray_icon_event(move |tray, event| match event {
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => {
                // Cancel any pending single-click AirPlay toggle and open the window.
                click_seq_handler.fetch_add(1, Ordering::SeqCst);
                if let Ok(mut guard) = last_double_click_handler.lock() {
                    *guard = Some(Instant::now());
                }
                show_main_window(tray.app_handle());
            }
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => {
                // Ignore the trailing mouse-up of a double-click.
                if let Ok(guard) = last_double_click_handler.lock() {
                    if guard.is_some_and(|at| at.elapsed() < Duration::from_millis(350)) {
                        return;
                    }
                }
                let seq = click_seq_handler.fetch_add(1, Ordering::SeqCst) + 1;
                let seq_ref = click_seq_handler.clone();
                let app = tray.app_handle().clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(260)).await;
                    if seq_ref.load(Ordering::SeqCst) == seq {
                        toggle_tray_airplay(&app);
                    }
                });
            }
            _ => {}
        })
        .build(app)?;

    Ok(TrayItems {
        show: show_item,
        playback: playback_item,
        restart: restart_item,
        playback_state: Mutex::new(TrayPlaybackState {
            language: "es".into(),
            can_start: false,
            can_stop: false,
        }),
        quit: quit_item,
    })
}

fn toggle_main_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_visible().unwrap_or(false) && !win.is_minimized().unwrap_or(false) {
            let _ = win.hide();
        } else {
            show_main_window(app);
        }
    }
}

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

// ─────────────────────────────────────────────────────────────────────────────

/// Localización de los logs por plataforma. Windows usa %APPDATA% (igual que
/// hace Tauri por defecto para `app_log_dir` con el bundle id de la app).
/// Si no se puede resolver, devolvemos None y los logs quedan solo en stdout.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // `_log_guard` debe vivir todo el programa para que el writer non-blocking
    // siga drenando logs al archivo. Lo "olvidamos" con un binding mut a static.
    let _log_guard = init_tracing();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            discover_devices,
            start_discovery_stream,
            stop_discovery_stream,
            add_manual_device,
            connect_device,
            disconnect_device,
            is_connected,
            start_streaming,
            start_group_streaming,
            get_receiver_volumes,
            set_receiver_volume,
            add_streaming,
            remove_streaming,
            stop_streaming,
            set_stream_volume,
            is_streaming,
            list_streaming,
            save_last_device,
            get_last_device,
            clear_last_device,
            save_volume,
            get_volume,
            save_multi_device,
            get_multi_device,
            get_latency,
            get_latency_cooldown_ms,
            confirm_latency,
            set_tray_language,
            set_tray_playback_state,
            get_experimental_local_buffer,
            save_experimental_local_buffer,
            export_audio_diagnostics,
            list_audio_outputs,
            get_audio_options,
            save_audio_options,
            get_session_status,
            get_receiver_preferences,
            save_receiver_preferences,
            patch_receiver_preferences,
            open_latest_release,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let engine = AppHandle::new(app.path().app_data_dir()?, move |name, value| {
                let _ = handle.emit(name, value);
            })?;
            app.manage(engine);
            let tray_items = setup_tray(app.handle())?;
            app.manage(tray_items);

            // Cerrar la ventana (X) la oculta en vez de matar el proceso —
            // la app sigue viva en el tray. "Salir" del menú del tray sí
            // termina el proceso.
            if let Some(win) = app.get_webview_window("main") {
                let app_handle = app.handle().clone();
                win.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        if let Some(w) = app_handle.get_webview_window("main") {
                            let _ = w.hide();
                        }
                    }
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");

    // `_log_guard` se dropea aquí al salir, drenando los últimos logs.
    drop(_log_guard);
}

#[cfg(test)]
mod tray_tests {
    use super::*;

    fn pixel(img: &Image<'_>, x: u32, y: u32) -> [u8; 4] {
        let idx = ((y * img.width() + x) * 4) as usize;
        let d = img.rgba();
        [d[idx], d[idx + 1], d[idx + 2], d[idx + 3]]
    }

    #[test]
    fn tray_icons_render_distinct_triangle_and_square_shapes() {
        let active = build_tray_icon(true);
        let idle = build_tray_icon(false);
        assert_eq!((active.width(), active.height()), (32, 32));
        assert_eq!((idle.width(), idle.height()), (32, 32));
        assert_ne!(active.rgba(), idle.rgba());

        // Corners are transparent in both icons.
        assert_eq!(pixel(&active, 0, 0)[3], 0);
        assert_eq!(pixel(&idle, 0, 0)[3], 0);

        // Center (15, 16) is opaque fill in both icons.
        let tri_center = pixel(&active, 15, 16);
        assert_eq!(tri_center[3], 255);
        assert!(tri_center[1] > tri_center[0], "triangle should be green: {tri_center:?}");

        let sq_center = pixel(&idle, 16, 16);
        assert_eq!(sq_center[3], 255);
        assert!(sq_center[0] > 200 && sq_center[1] > 200 && sq_center[2] > 200);

        // Top-right corner of the square (23, 9) is filled in square, empty in triangle.
        assert_eq!(pixel(&idle, 23, 9)[3], 255);
        assert_eq!(pixel(&active, 23, 9)[3], 0);
    }
}
