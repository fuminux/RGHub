//! rghub-ui — графическая оболочка RGHub на WebView2.
//!
//! Тонкая нативная рамка (tao + wry) + встроенный HTML/CSS/JS интерфейс.
//! Умеет жить в трее, запускаться свёрнутой и прописываться в автозагрузку.

#![windows_subsystem = "windows"]

mod backend;
mod dpi_watch;
mod games;
mod settings;
mod tray;
mod win;

use backend::Backend;
use serde_json::{json, Value};
use std::borrow::Cow;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon as TaoIcon, Theme, WindowBuilder};
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
use wry::WebViewBuilder;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HTML_TEMPLATE: &str = include_str!("../../../ui/index.html");
const FONTS: &str = include_str!("../../../ui/fonts.css");
const CSS: &str = include_str!("../../../ui/styles.css");
const JS: &str = include_str!("../../../ui/app.js");

/// Снимок параметров мыши до входа в игровой пресет (для возврата на рабочем столе).
#[derive(Clone, Debug)]
struct DesktopMouseState {
    key: String,
    dpi: Option<u16>,
    rate_hz: Option<u32>,
}

/// События, которые фоновые обработчики (IPC WebView2, трей, фокус окна) шлют в цикл окна.
enum UserEvent {
    Ipc(String),
    Menu(String),
    Tray(TrayIconEvent),
    DpiButton(dpi_watch::DpiButtonEvent),
    ForegroundApp(String),
}

struct App {
    /// Окно нужно держать живым: WebView2 — его дочернее окно.
    window: tao::window::Window,
    webview: wry::WebView,
    backend: Backend,
    dpi_watcher: dpi_watch::DpiWatcher,
    focus_watcher: games::FocusWatcher,
    proxy: EventLoopProxy<UserEvent>,
    settings: settings::Settings,
    tray: Option<tray::Tray>,
    hwnd: win::Hwnd,
    autostart: bool,
    startup_notices: Vec<String>,
    settings_error: Option<String>,
    /// Последнее известное состояние «окно развёрнуто» — чтобы слать JS только изменения.
    maximized: bool,
    /// Общий путь пользовательского фона для обработчика протокола `rghub://`.
    bg_path: Arc<Mutex<Option<PathBuf>>>,
    /// Счётчик версии файла фона, чтобы обходить кэш WebView2 при замене.
    bg_rev: u64,
    /// ID текущего активного игрового пресета (если фокус на подходящей игре).
    active_game_preset: Option<String>,
    /// Имя exe процесса последнего окна в фокусе (нижний регистр).
    foreground_exe: Option<String>,
    /// Сохранённый базовый DPI/Гц рабочего стола перед активацией игры.
    saved_desktop_state: Option<DesktopMouseState>,
}

fn bg_kind_and_mime(path: &Path) -> (&'static str, &'static str) {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "mp4" | "m4v" => ("video", "video/mp4"),
        "webm" => ("video", "video/webm"),
        "mov" => ("video", "video/quicktime"),
        "png" => ("image", "image/png"),
        "jpg" | "jpeg" => ("image", "image/jpeg"),
        "webp" => ("image", "image/webp"),
        "gif" => ("image", "image/gif"),
        "bmp" => ("image", "image/bmp"),
        "html" | "htm" => ("html", "text/html; charset=utf-8"),
        _ => ("unknown", "application/octet-stream"),
    }
}

fn bg_file_json(app: &App) -> Value {
    match app.settings.background.custom_path.as_deref() {
        Some(p) if !p.is_empty() => {
            let path = Path::new(p);
            let exists = path.is_file();
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(p)
                .to_string();
            let (kind, _) = bg_kind_and_mime(path);
            let url = if exists {
                format!("http://rghub.localhost/bg?v={}", app.bg_rev)
            } else {
                String::new()
            };
            json!({
                "path": p,
                "name": name,
                "kind": kind,
                "exists": exists,
                "url": url,
            })
        }
        _ => Value::Null,
    }
}

fn sync_bg_path(app: &mut App, bump: bool) {
    let next = app
        .settings
        .background
        .custom_path
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    if let Ok(mut guard) = app.bg_path.lock() {
        if *guard != next || bump {
            *guard = next;
            app.bg_rev = app.bg_rev.wrapping_add(1);
        }
    }
}

fn serve_bg_request(
    req: wry::http::Request<Vec<u8>>,
    shared_path: &Arc<Mutex<Option<PathBuf>>>,
) -> wry::http::Response<Cow<'static, [u8]>> {
    use wry::http::Response;

    let req_path = req.uri().path();
    if req_path == "/" || req_path == "/index.html" {
        let html = build_html().into_bytes();
        return Response::builder()
            .status(200)
            .header("Content-Type", "text/html; charset=utf-8")
            .header("Cache-Control", "no-store")
            .header("Content-Length", html.len().to_string())
            .body(Cow::Owned(html))
            .unwrap();
    }

    let make_err = |status: u16, msg: &'static str| {
        Response::builder()
            .status(status)
            .header("Content-Type", "text/plain; charset=utf-8")
            .body(Cow::Borrowed(msg.as_bytes()))
            .unwrap()
    };

    if req_path != "/bg" {
        return make_err(404, "Not found");
    }

    let path_opt = shared_path.lock().ok().and_then(|g| g.clone());
    let Some(path) = path_opt else {
        return make_err(404, "No background file configured");
    };
    let mut file = match File::open(&path) {
        Ok(f) => f,
        Err(_) => return make_err(404, "Background file not found"),
    };
    let total = match file.metadata() {
        Ok(m) => m.len(),
        Err(_) => return make_err(500, "Failed to stat background file"),
    };
    let (_, mime) = bg_kind_and_mime(&path);

    // Парсим Range: bytes=start-end (критично для MP4-стриминга и лупа в WebView2).
    const MAX_CHUNK: u64 = 8 * 1024 * 1024;
    let range_hdr = req
        .headers()
        .get("range")
        .or_else(|| req.headers().get("Range"))
        .and_then(|v| v.to_str().ok());

    if let Some(raw) = range_hdr {
        if let Some(spec) = raw.strip_prefix("bytes=") {
            let mut parts = spec.splitn(2, '-');
            let start_s = parts.next().unwrap_or("").trim();
            let end_s = parts.next().unwrap_or("").trim();
            let (start, end) = if start_s.is_empty() {
                // suffix-byte-range: bytes=-N
                let n: u64 = end_s.parse().unwrap_or(0);
                let s = total.saturating_sub(n);
                (s, total.saturating_sub(1))
            } else {
                let s: u64 = start_s.parse().unwrap_or(0);
                let e: u64 = if end_s.is_empty() {
                    s.saturating_add(MAX_CHUNK - 1).min(total.saturating_sub(1))
                } else {
                    end_s
                        .parse::<u64>()
                        .unwrap_or(total.saturating_sub(1))
                        .min(s.saturating_add(MAX_CHUNK - 1))
                        .min(total.saturating_sub(1))
                };
                (s, e)
            };
            if total == 0 || start >= total || end < start {
                return Response::builder()
                    .status(416)
                    .header("Content-Range", format!("bytes */{total}"))
                    .body(Cow::Borrowed(&[][..]))
                    .unwrap();
            }
            let len = (end - start + 1) as usize;
            let mut buf = vec![0u8; len];
            if file.seek(SeekFrom::Start(start)).is_err() || file.read_exact(&mut buf).is_err() {
                return make_err(500, "Failed to read background file");
            }
            return Response::builder()
                .status(206)
                .header("Content-Type", mime)
                .header("Accept-Ranges", "bytes")
                .header("Cache-Control", "no-store")
                .header("Content-Length", len.to_string())
                .header("Content-Range", format!("bytes {start}-{end}/{total}"))
                .body(Cow::Owned(buf))
                .unwrap();
        }
    }

    // Если файл большой и Range не пришёл, отдаём первый чанк с 206 для видео
    // либо целиком для картинок/HTML (до 32 МБ).
    let is_video = mime.starts_with("video/");
    if is_video && total > MAX_CHUNK {
        let end = MAX_CHUNK - 1;
        let mut buf = vec![0u8; MAX_CHUNK as usize];
        if file.read_exact(&mut buf).is_err() {
            return make_err(500, "Failed to read background file");
        }
        return Response::builder()
            .status(206)
            .header("Content-Type", mime)
            .header("Accept-Ranges", "bytes")
            .header("Cache-Control", "no-store")
            .header("Content-Length", MAX_CHUNK.to_string())
            .header("Content-Range", format!("bytes 0-{end}/{total}"))
            .body(Cow::Owned(buf))
            .unwrap();
    }

    let mut buf = Vec::with_capacity(total.min(32 * 1024 * 1024) as usize);
    if file.take(32 * 1024 * 1024).read_to_end(&mut buf).is_err() {
        return make_err(500, "Failed to read background file");
    }
    Response::builder()
        .status(200)
        .header("Content-Type", mime)
        .header("Accept-Ranges", "bytes")
        .header("Cache-Control", "no-store")
        .header("Content-Length", buf.len().to_string())
        .body(Cow::Owned(buf))
        .unwrap()
}

fn background_json(bg: &settings::BackgroundSettings) -> Value {
    json!({
        "mode": bg.mode,
        "color1": bg.color1,
        "color2": bg.color2,
        "speed": bg.speed,
        "contrast": bg.contrast,
        "scale": bg.scale,
        "alive": bg.alive,
        "cursor": bg.cursor,
        "cursorPower": bg.cursor_power,
        "veil": bg.veil,
        "blur": bg.blur,
        "customPath": bg.custom_path,
        "logoTone": bg.logo_tone,
    })
}

fn apply_background_patch(bg: &mut settings::BackgroundSettings, patch: &Value) {
    if let Some(m) = patch.get("mode").and_then(Value::as_str) {
        if m == "obsidian" || m == "custom" {
            bg.mode = m.to_string();
        }
    }
    if let Some(c) = patch.get("color1").and_then(Value::as_str) {
        if c.len() == 7 && c.starts_with('#') {
            bg.color1 = c.to_string();
        }
    }
    if let Some(c) = patch.get("color2").and_then(Value::as_str) {
        if c.len() == 7 && c.starts_with('#') {
            bg.color2 = c.to_string();
        }
    }
    if let Some(v) = patch.get("speed").and_then(Value::as_f64) {
        bg.speed = (v as f32).clamp(0.0, 3.0);
    }
    if let Some(v) = patch.get("contrast").and_then(Value::as_f64) {
        bg.contrast = (v as f32).clamp(0.0, 1.0);
    }
    if let Some(v) = patch.get("scale").and_then(Value::as_f64) {
        bg.scale = (v as f32).clamp(0.5, 2.5);
    }
    if let Some(v) = patch.get("alive").and_then(Value::as_bool) {
        bg.alive = v;
    }
    if let Some(v) = patch.get("cursor").and_then(Value::as_bool) {
        bg.cursor = v;
    }
    if let Some(v) = patch.get("cursorPower").and_then(Value::as_f64) {
        bg.cursor_power = (v as f32).clamp(0.0, 1.0);
    }
    if let Some(v) = patch.get("veil").and_then(Value::as_f64) {
        bg.veil = (v as f32).clamp(0.0, 0.85);
    }
    if let Some(v) = patch.get("blur").and_then(Value::as_f64) {
        bg.blur = (v as f32).clamp(0.0, 24.0);
    }
    if let Some(t) = patch.get("logoTone").and_then(Value::as_str) {
        if matches!(t, "auto" | "light" | "dark" | "lighten") {
            bg.logo_tone = t.to_string();
        }
    }
    if let Some(p) = patch.get("customPath") {
        if p.is_null() {
            bg.custom_path = None;
        } else if let Some(s) = p.as_str() {
            bg.custom_path = if s.is_empty() { None } else { Some(s.to_string()) };
        }
    }
}

fn glass_json(g: &settings::GlassSettings) -> Value {
    json!({
        "finish": g.finish,
        "tint": g.tint,
        "opacity": g.opacity,
        "tone": g.tone,
        "blur": g.blur,
    })
}

fn is_valid_hex(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

fn apply_glass_patch(g: &mut settings::GlassSettings, patch: &Value) {
    if let Some(f) = patch.get("finish").and_then(Value::as_str) {
        if matches!(f, "gloss" | "satin" | "matte") {
            g.finish = f.to_string();
        }
    }
    if let Some(c) = patch.get("tint").and_then(Value::as_str) {
        if is_valid_hex(c) {
            g.tint = c.to_ascii_lowercase();
        }
    }
    if let Some(v) = patch.get("opacity").and_then(Value::as_f64) {
        g.opacity = (v as f32).clamp(0.12, 0.92);
    }
    if let Some(v) = patch.get("tone").and_then(Value::as_f64) {
        g.tone = (v as f32).clamp(-1.0, 1.0);
    }
    if let Some(v) = patch.get("blur").and_then(Value::as_f64) {
        g.blur = (v as f32).clamp(0.0, 40.0);
    }
}

fn bg_presets_json(presets: &[settings::BgPreset]) -> Value {
    Value::Array(
        presets
            .iter()
            .map(|p| {
                json!({
                    "id": p.id,
                    "name": p.name,
                    "background": background_json(&p.background),
                })
            })
            .collect(),
    )
}

fn game_preset_json(p: &settings::GamePreset) -> Value {
    json!({
        "id": p.id,
        "name": p.name,
        "exe": p.exe,
        "enabled": p.enabled,
        "dpi": p.dpi,
        "rateHz": p.rate_hz,
        "stages": p.stages,
        "defaultIndex": p.default_index,
        "shiftIndex": p.shift_index,
        "verified": p.verified,
    })
}

fn game_presets_json(presets: &[settings::GamePreset]) -> Value {
    Value::Array(presets.iter().map(game_preset_json).collect())
}

fn settings_json(app: &App) -> Value {
    json!({
        "autostart": app.autostart,
        "closeToTray": app.settings.close_to_tray,
        "startMinimized": app.settings.start_minimized,
        "trayAvailable": app.tray.is_some(),
        "settingsError": app.settings_error,
        "background": background_json(&app.settings.background),
        "glass": glass_json(&app.settings.glass),
        "bgPresets": bg_presets_json(&app.settings.bg_presets),
        "bgFile": bg_file_json(app),
        "gameAutoSwitch": app.settings.game_auto_switch,
        "gamePresets": game_presets_json(&app.settings.game_presets),
        "activeGamePreset": app.active_game_preset,
        "foregroundExe": app.foreground_exe,
    })
}

fn persist_settings(app: &mut App) {
    match app.settings.save() {
        Ok(()) => app.settings_error = None,
        Err(e) => app.settings_error = Some(e),
    }
}

fn json_literal(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "null".into())
}

fn arg_key(args: &Value) -> Result<&str, String> {
    args.get("key")
        .and_then(Value::as_str)
        .ok_or_else(|| "Не указано устройство".to_string())
}

fn apply_autostart(app: &mut App, want: bool) -> Result<(), String> {
    if want != app.autostart {
        settings::autostart_apply(want, app.settings.start_minimized)
            .map_err(|e| format!("Автозагрузка: {e}"))?;
        app.autostart = want;
        if let Some(tray) = &app.tray {
            tray.autostart_item.set_checked(want);
        }
    }
    Ok(())
}

fn settings_set(app: &mut App, args: &Value) -> Result<Value, String> {
    let mut next = app.settings.clone();
    if let Some(v) = args.get("closeToTray").and_then(Value::as_bool) {
        next.close_to_tray = v;
    }
    if let Some(v) = args.get("startMinimized").and_then(Value::as_bool) {
        next.start_minimized = v;
    }
    let want_autostart = args
        .get("autostart")
        .and_then(Value::as_bool)
        .unwrap_or(app.autostart);
    // Команду в реестре надо переписать, если включили автозагрузку
    // или поменяли «запускать свёрнутой» при включённой автозагрузке.
    let autostart_dirty = want_autostart != app.autostart
        || (want_autostart && next.start_minimized != app.settings.start_minimized);
    if autostart_dirty {
        settings::autostart_apply(want_autostart, next.start_minimized)
            .map_err(|e| format!("Автозагрузка: {e}"))?;
        app.autostart = want_autostart;
        if let Some(tray) = &app.tray {
            tray.autostart_item.set_checked(want_autostart);
        }
    }
    if let Some(bg_patch) = args.get("background") {
        apply_background_patch(&mut next.background, bg_patch);
    }
    if let Some(glass_patch) = args.get("glass") {
        apply_glass_patch(&mut next.glass, glass_patch);
    }
    let mut disable_auto_switch = false;
    if let Some(v) = args.get("gameAutoSwitch").and_then(Value::as_bool) {
        if !v && app.settings.game_auto_switch {
            disable_auto_switch = true;
        }
        next.game_auto_switch = v;
    }
    app.settings = next;
    sync_bg_path(app, false);
    persist_settings(app);
    if disable_auto_switch && app.active_game_preset.is_some() {
        restore_desktop_state(app);
    }
    Ok(json!({"settings": settings_json(app)}))
}

fn sync_dpi_watcher(app: &mut App) {
    let active_stages = app.active_game_preset.as_deref().and_then(|id| {
        app.settings
            .game_presets
            .iter()
            .find(|p| p.id == id && !p.stages.is_empty())
            .map(|p| (p.stages.clone(), p.default_index, p.shift_index))
    });
    let target = app
        .backend
        .selected_key()
        .and_then(|key| app.backend.dpi_watch_target(&key))
        .map(|(t, mut st)| {
            if let Some((stages, def_i, shift_i)) = active_stages {
                let last = (stages.len() - 1) as u8;
                st.stages = stages;
                st.default_index = def_i.min(last);
                st.shift_index = shift_i.min(last);
                st.shift_return_dpi = None;
            }
            (t, st)
        });
    app.dpi_watcher.sync(target, &mut app.backend, &app.proxy);
}

fn restore_desktop_state(app: &mut App) {
    let prev_id = app.active_game_preset.take();
    let saved = app.saved_desktop_state.take();
    if prev_id.is_none() && saved.is_none() {
        return;
    }
    let mut restored_dpi = None;
    let mut rate_out = None;
    let mut mode_out = None;
    let mut key_out = None;
    if let Some(ds) = saved {
        if app.backend.selected_key().as_deref() == Some(ds.key.as_str()) {
            key_out = Some(ds.key.clone());
            if let Ok((dpi_now, _dpi_json, r_json, m_json)) =
                app.backend
                    .apply_dpi_and_rate_live(&ds.key, ds.dpi, ds.rate_hz)
            {
                restored_dpi = dpi_now;
                rate_out = r_json;
                mode_out = m_json;
            }
        }
    }
    sync_dpi_watcher(app);
    if let (Some(key), Some(dpi)) = (key_out.as_deref(), restored_dpi) {
        app.dpi_watcher.notify_dpi_changed(key, dpi);
        eval_event(app, "dpi", &json!({"key": key, "dpi": dpi}));
    }
    eval_event(
        app,
        "game_preset",
        &json!({
            "activeId": Value::Null,
            "name": Value::Null,
            "exe": app.foreground_exe,
            "dpi": restored_dpi,
            "rate": rate_out,
            "mode": mode_out,
            "restored": true,
        }),
    );
}

fn activate_game_preset(app: &mut App, preset_id: &str, emit_events: bool) -> Result<(Option<u16>, Option<Value>, Option<Value>), String> {
    let Some(preset) = app
        .settings
        .game_presets
        .iter()
        .find(|p| p.id == preset_id)
        .cloned()
    else {
        return Err("Пресет не найден".into());
    };
    let Some(key) = app.backend.selected_key() else {
        return Err("Сначала подключите мышь".into());
    };
    if app.active_game_preset.is_none() {
        let (cur_dpi, cur_rate) = app.backend.current_dpi_and_rate(&key);
        app.saved_desktop_state = Some(DesktopMouseState {
            key: key.clone(),
            dpi: cur_dpi,
            rate_hz: cur_rate,
        });
    }
    let (applied_dpi, dpi_out, rate_out, mode_out) =
        app.backend
            .apply_dpi_and_rate_live(&key, Some(preset.dpi), preset.rate_hz)?;
    app.active_game_preset = Some(preset.id.clone());
    sync_dpi_watcher(app);
    if let Some(d) = applied_dpi {
        app.dpi_watcher.notify_dpi_changed(&key, d);
    }
    if emit_events {
        if let Some(d) = applied_dpi {
            eval_event(app, "dpi", &json!({"key": key, "dpi": d}));
        }
        eval_event(
            app,
            "game_preset",
            &json!({
                "activeId": preset.id,
                "name": preset.name,
                "exe": preset.exe,
                "dpi": applied_dpi.unwrap_or(preset.dpi),
                "dpiInfo": dpi_out,
                "rate": rate_out,
                "mode": mode_out,
                "restored": false,
            }),
        );
    }
    Ok((applied_dpi, rate_out, mode_out))
}

fn handle_foreground_app(app: &mut App, exe: String) {
    // При смене активного окна отпускаем все зажатые программные клавиши, чтобы они не залипали.
    if app.foreground_exe.as_deref() != Some(exe.as_str()) {
        app.dpi_watcher.release_held_keys();
    }
    app.foreground_exe = Some(exe.clone());
    // Не сбрасываем игровой пресет, когда пользователь зашёл в само окно RGHub.
    if exe == "rghub-ui.exe" {
        return;
    }
    if !app.settings.game_auto_switch {
        return;
    }
    let matched_id = app
        .settings
        .game_presets
        .iter()
        .find(|p| p.enabled && games::preset_matches_exe(&p.exe, p.verified, &exe))
        .map(|p| p.id.clone());
    match matched_id {
        Some(id) => {
            if app.active_game_preset.as_deref() != Some(id.as_str()) {
                let _ = activate_game_preset(app, &id, true);
            }
        }
        None => {
            if app.active_game_preset.is_some() {
                restore_desktop_state(app);
            }
        }
    }
}

fn dispatch(app: &mut App, cmd: &str, args: &Value) -> Result<Value, String> {
    match cmd {
        "init" => {
            app.dpi_watcher.stop(&mut app.backend);
            let data = app.backend.refresh(app.settings.last_device.as_deref());
            if let Some(key) = data.get("selected").and_then(Value::as_str) {
                if app.settings.last_device.as_deref() != Some(key) {
                    app.settings.last_device = Some(key.to_string());
                    persist_settings(app);
                }
            }
            sync_dpi_watcher(app);
            let notices = std::mem::take(&mut app.startup_notices);
            Ok(json!({
                "version": VERSION,
                "device": data,
                "settings": settings_json(app),
                "window": {"maximized": app.window.is_maximized()},
                "notices": notices,
            }))
        }
        "refresh" => {
            let keep = args
                .get("keepKey")
                .and_then(Value::as_str)
                .or(app.settings.last_device.as_deref());
            app.dpi_watcher.stop(&mut app.backend);
            let data = app.backend.refresh(keep);
            if let Some(key) = data.get("selected").and_then(Value::as_str) {
                if app.settings.last_device.as_deref() != Some(key) {
                    app.settings.last_device = Some(key.to_string());
                    persist_settings(app);
                }
            }
            sync_dpi_watcher(app);
            Ok(json!({"device": data, "settings": settings_json(app)}))
        }
        "select" => {
            let key = arg_key(args)?;
            let info = app.backend.select(key)?;
            if app.settings.last_device.as_deref() != Some(key) {
                app.settings.last_device = Some(key.to_string());
                persist_settings(app);
            }
            sync_dpi_watcher(app);
            Ok(json!({"info": info}))
        }
        "light_set" => {
            let key = arg_key(args)?;
            let res = app.backend.light_set(key, args)?;
            if res.get("mode").is_some() {
                sync_dpi_watcher(app);
            }
            Ok(res)
        }
        "dpi_set" => {
            let key = arg_key(args)?;
            let dpi = args
                .get("dpi")
                .and_then(Value::as_u64)
                .ok_or_else(|| "Не указано значение DPI".to_string())?;
            let dpi = u16::try_from(dpi).map_err(|_| format!("DPI {dpi} вне допустимого диапазона"))?;
            let sensor = args
                .get("sensor")
                .and_then(Value::as_u64)
                .map(|v| v.min(u8::MAX as u64) as u8);
            let res = app.backend.dpi_set(key, dpi, sensor)?;
            if let Some(now) = res
                .get("dpi")
                .and_then(|d| d.get("current"))
                .and_then(Value::as_u64)
                .and_then(|n| u16::try_from(n).ok())
            {
                app.dpi_watcher.notify_dpi_changed(key, now);
            }
            Ok(res)
        }
        "dpi_stages_set" => {
            let key = arg_key(args)?;
            let raw_stages = args
                .get("stages")
                .and_then(Value::as_array)
                .ok_or_else(|| "Не указаны ступени DPI".to_string())?;
            let mut stages = Vec::with_capacity(raw_stages.len());
            for v in raw_stages {
                let n = v
                    .as_u64()
                    .ok_or_else(|| "Некорректное значение ступени DPI".to_string())?;
                stages.push(
                    u16::try_from(n)
                        .map_err(|_| format!("DPI {n} вне допустимого диапазона"))?,
                );
            }
            let def_idx = args
                .get("defaultIndex")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                .min(4) as u8;
            let shift_idx = args
                .get("shiftIndex")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                .min(4) as u8;
            let activate_dpi = args
                .get("activateDpi")
                .and_then(Value::as_u64)
                .and_then(|n| u16::try_from(n).ok());
            let res = app
                .backend
                .dpi_stages_set(key, &stages, def_idx, shift_idx, activate_dpi)?;
            sync_dpi_watcher(app);
            Ok(res)
        }
        "button_set" => {
            let key = arg_key(args)?;
            let res = app.backend.button_set(key, args)?;
            sync_dpi_watcher(app);
            Ok(res)
        }
        "button_reset" => {
            let key = arg_key(args)?;
            let res = app.backend.button_reset(key, args)?;
            sync_dpi_watcher(app);
            Ok(res)
        }
        "bg_pick_file" => {
            if let Some(path) = win::pick_background_file(app.hwnd) {
                let p = Path::new(&path);
                let (kind, _) = bg_kind_and_mime(p);
                if kind == "unknown" {
                    return Err("Неподдерживаемый формат файла. Выберите MP4, WebM, MOV, картинку (PNG/JPG/WebP/GIF) или HTML.".into());
                }
                app.settings.background.custom_path = Some(path);
                app.settings.background.mode = "custom".into();
                sync_bg_path(app, true);
                persist_settings(app);
                Ok(json!({
                    "picked": true,
                    "settings": settings_json(app),
                }))
            } else {
                Ok(json!({
                    "picked": false,
                    "settings": settings_json(app),
                }))
            }
        }
        "bg_clear_file" => {
            app.settings.background.custom_path = None;
            app.settings.background.mode = "obsidian".into();
            sync_bg_path(app, true);
            persist_settings(app);
            Ok(json!({"settings": settings_json(app)}))
        }
        "bg_preset_save" => {
            let raw_name = args
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let name: String = raw_name.chars().take(40).collect();
            if name.is_empty() {
                return Err("Введите название пресета".into());
            }
            if let Some(bg_patch) = args.get("background") {
                apply_background_patch(&mut app.settings.background, bg_patch);
                sync_bg_path(app, false);
            }
            let req_id = args.get("id").and_then(Value::as_str).filter(|s| !s.is_empty());
            let snap = app.settings.background.clone();
            if let Some(existing) = req_id.and_then(|id| {
                app.settings.bg_presets.iter_mut().find(|p| p.id == id)
            }) {
                existing.name = name;
                existing.background = snap;
            } else {
                if app.settings.bg_presets.len() >= 24 {
                    return Err("Достигнут лимит пресетов (24). Удалите лишний.".into());
                }
                let ms = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                let mut id = format!("p_{ms}");
                let mut seq = 1u32;
                while app.settings.bg_presets.iter().any(|p| p.id == id) {
                    id = format!("p_{ms}_{seq}");
                    seq += 1;
                }
                app.settings.bg_presets.push(settings::BgPreset {
                    id,
                    name,
                    background: snap,
                });
            }
            persist_settings(app);
            Ok(json!({"settings": settings_json(app)}))
        }
        "bg_preset_delete" => {
            let id = args
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| "Не указан пресет".to_string())?;
            app.settings.bg_presets.retain(|p| p.id != id);
            persist_settings(app);
            Ok(json!({"settings": settings_json(app)}))
        }
        "games_scan" => {
            let mut scan = games::scan_processes_json();
            if let Some(obj) = scan.as_object_mut() {
                obj.insert("activeId".into(), json!(app.active_game_preset));
                obj.insert("foregroundExe".into(), json!(app.foreground_exe));
            }
            Ok(scan)
        }
        "game_preset_save" => {
            let raw_exe = args
                .get("exe")
                .and_then(Value::as_str)
                .unwrap_or("");
            let exe = games::normalize_exe_name(raw_exe);
            if exe.is_empty() {
                return Err("Укажите процесс (например, r5apex.exe)".into());
            }
            let verified_entry = games::lookup_verified(&exe);
            let raw_name = args
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let fallback_name = verified_entry
                .map(|v| v.name.to_string())
                .unwrap_or_else(|| exe.strip_suffix(".exe").unwrap_or(&exe).to_string());
            let name: String = if raw_name.is_empty() {
                fallback_name
            } else {
                raw_name.chars().take(48).collect()
            };
            let dpi_u64 = args
                .get("dpi")
                .and_then(Value::as_u64)
                .ok_or_else(|| "Укажите DPI для пресета".to_string())?;
            let dpi = u16::try_from(dpi_u64)
                .ok()
                .filter(|&v| v >= 50)
                .ok_or_else(|| format!("Некорректный DPI: {dpi_u64}"))?;
            let rate_hz = args
                .get("rateHz")
                .and_then(Value::as_u64)
                .filter(|&v| v > 0)
                .and_then(|v| u32::try_from(v).ok());
            let mut stages: Vec<u16> = Vec::new();
            if let Some(arr) = args.get("stages").and_then(Value::as_array) {
                for v in arr.iter().take(5) {
                    if let Some(n) = v.as_u64().and_then(|x| u16::try_from(x).ok()) {
                        if n >= 50 {
                            stages.push(n);
                        }
                    }
                }
            }
            let last_idx = stages.len().saturating_sub(1).min(4) as u8;
            let default_index = args
                .get("defaultIndex")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                .min(last_idx as u64) as u8;
            let shift_index = args
                .get("shiftIndex")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                .min(last_idx as u64) as u8;
            let enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
            let verified = verified_entry.is_some()
                || args.get("verified").and_then(Value::as_bool).unwrap_or(false);

            let req_id = args.get("id").and_then(Value::as_str).filter(|s| !s.is_empty());
            let saved_preset = if let Some(existing) = req_id.and_then(|id| {
                app.settings.game_presets.iter_mut().find(|p| p.id == id)
            }) {
                existing.name = name;
                existing.exe = exe;
                existing.enabled = enabled;
                existing.dpi = dpi;
                existing.rate_hz = rate_hz;
                existing.stages = stages;
                existing.default_index = default_index;
                existing.shift_index = shift_index;
                existing.verified = verified;
                existing.clone()
            } else {
                if app.settings.game_presets.len() >= 40 {
                    return Err("Достигнут лимит игровых пресетов (40).".into());
                }
                let ms = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                let mut id = format!("g_{ms}");
                let mut seq = 1u32;
                while app.settings.game_presets.iter().any(|p| p.id == id) {
                    id = format!("g_{ms}_{seq}");
                    seq += 1;
                }
                let preset = settings::GamePreset {
                    id,
                    name,
                    exe,
                    enabled,
                    dpi,
                    rate_hz,
                    stages,
                    default_index,
                    shift_index,
                    verified,
                };
                app.settings.game_presets.push(preset.clone());
                preset
            };
            persist_settings(app);

            // Если редактируется активный пресет — сразу обновляем мышь и ступени.
            if app.active_game_preset.as_deref() == Some(saved_preset.id.as_str()) {
                if !saved_preset.enabled {
                    restore_desktop_state(app);
                } else {
                    let _ = activate_game_preset(app, &saved_preset.id, true);
                }
            }
            Ok(json!({
                "preset": game_preset_json(&saved_preset),
                "settings": settings_json(app),
            }))
        }
        "game_preset_toggle" => {
            let id = args
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| "Не указан пресет".to_string())?;
            let enabled = args
                .get("enabled")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let mut found = false;
            for p in &mut app.settings.game_presets {
                if p.id == id {
                    p.enabled = enabled;
                    found = true;
                    break;
                }
            }
            if !found {
                return Err("Пресет не найден".into());
            }
            persist_settings(app);
            if !enabled && app.active_game_preset.as_deref() == Some(id) {
                restore_desktop_state(app);
            }
            Ok(json!({"settings": settings_json(app)}))
        }
        "game_preset_delete" => {
            let id = args
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| "Не указан пресет".to_string())?;
            let was_active = app.active_game_preset.as_deref() == Some(id);
            app.settings.game_presets.retain(|p| p.id != id);
            persist_settings(app);
            if was_active {
                restore_desktop_state(app);
            }
            Ok(json!({"settings": settings_json(app)}))
        }
        "game_preset_apply" => {
            let id = args
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| "Не указан пресет".to_string())?
                .to_string();
            let (applied_dpi, rate_out, mode_out) = activate_game_preset(app, &id, true)?;
            let name = app
                .settings
                .game_presets
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.name.clone())
                .unwrap_or_default();
            Ok(json!({
                "message": match applied_dpi {
                    Some(d) => format!("{name}: {d} DPI"),
                    None => format!("{name} применён"),
                },
                "dpi": applied_dpi,
                "rate": rate_out,
                "mode": mode_out,
                "activeId": app.active_game_preset,
                "settings": settings_json(app),
            }))
        }
        "game_preset_restore" => {
            restore_desktop_state(app);
            Ok(json!({"settings": settings_json(app)}))
        }
        "rate_set" => {
            let key = arg_key(args)?;
            let hz = args
                .get("hz")
                .and_then(Value::as_u64)
                .ok_or_else(|| "Не указана частота опроса".to_string())?;
            let hz = u32::try_from(hz).map_err(|_| format!("Частота {hz} вне диапазона"))?;
            let res = app.backend.rate_set(key, hz)?;
            sync_dpi_watcher(app);
            Ok(res)
        }
        "mode_set" => {
            let key = arg_key(args)?;
            let mode = args
                .get("mode")
                .and_then(Value::as_str)
                .ok_or_else(|| "Не указан режим".to_string())?;
            let res = app.backend.mode_set(key, mode)?;
            sync_dpi_watcher(app);
            Ok(res)
        }
        "brightness_set" => {
            let key = arg_key(args)?;
            let value = args
                .get("value")
                .and_then(Value::as_u64)
                .ok_or_else(|| "Не указана яркость".to_string())?;
            let value =
                u16::try_from(value).map_err(|_| format!("Яркость {value} вне диапазона"))?;
            app.backend.brightness_set(key, value)
        }
        "settings_set" => settings_set(app, args),
        "hide_to_tray" => {
            if app.tray.is_none() {
                return Err("Значок в трее недоступен — свернуть окно нельзя".into());
            }
            Ok(json!({}))
        }
        // Своя рамка окна: кнопки в HTML, перетаскивание — через системный цикл перемещения.
        "win_drag" => {
            win::begin_drag(app.hwnd);
            Ok(json!({}))
        }
        "win_min" => {
            app.window.set_minimized(true);
            Ok(json!({}))
        }
        "win_max" => Ok(json!({"maximized": false})),
        "win_close" => Ok(json!({})),
        "quit" => Ok(json!({})),
        other => Err(format!("Неизвестная команда: {other}")),
    }
}

/// Обрабатывает команду из JS. Возвращает `true`, если приложение пора закрыть.
fn handle_ipc(app: &mut App, raw: &str) -> bool {
    let req: Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let cmd = req
        .get("cmd")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let args = req.get("args").cloned().unwrap_or(Value::Null);

    let ok = match dispatch(app, &cmd, &args) {
        Ok(data) => {
            let js = format!(
                "window.__rghubResponse && window.__rghubResponse({id}, true, {});",
                json_literal(&data)
            );
            let _ = app.webview.evaluate_script(&js);
            true
        }
        Err(e) => {
            let js = format!(
                "window.__rghubResponse && window.__rghubResponse({id}, false, {});",
                json_literal(&json!(e))
            );
            let _ = app.webview.evaluate_script(&js);
            false
        }
    };

    if ok {
        match cmd.as_str() {
            "hide_to_tray" => win::hide_window(app.hwnd),
            "win_close" => {
                if app.settings.close_to_tray && app.tray.is_some() {
                    win::hide_window(app.hwnd);
                    return false;
                }
                return true;
            }
            "quit" => return true,
            _ => {}
        }
    }
    false
}

fn eval_event(app: &App, name: &str, payload: &Value) {
    let js = format!(
        "window.__rghubEvent && window.__rghubEvent({}, {});",
        json_literal(&json!(name)),
        json_literal(payload)
    );
    let _ = app.webview.evaluate_script(&js);
}

fn show_main(app: &mut App) {
    win::show_window(app.hwnd);
    let _ = app.webview.focus();
}

/// Обрабатывает пункт меню трея. Возвращает `true` для «Выход».
fn handle_menu(app: &mut App, id: &str) -> bool {
    match id {
        tray::MENU_OPEN => {
            show_main(app);
            false
        }
        tray::MENU_AUTOSTART => {
            let want = !app.autostart;
            match apply_autostart(app, want) {
                Ok(()) => {
                    eval_event(app, "settings", &json!({"settings": settings_json(app)}));
                    eval_event(
                        app,
                        "toast",
                        &json!({
                            "kind": "success",
                            "text": if want { "Автозагрузка включена" } else { "Автозагрузка выключена" },
                        }),
                    );
                }
                Err(e) => {
                    if let Some(tray) = &app.tray {
                        tray.autostart_item.set_checked(app.autostart);
                    }
                    eval_event(
                        app,
                        "toast",
                        &json!({"kind": "error", "text": e}),
                    );
                }
            }
            false
        }
        tray::MENU_QUIT => true,
        _ => false,
    }
}

fn quit_now(app: &mut App, control_flow: &mut ControlFlow) {
    app.focus_watcher.stop();
    app.dpi_watcher.stop(&mut app.backend);
    if let Some(tray) = app.tray.take() {
        tray.remove();
        drop(tray);
    }
    *control_flow = ControlFlow::ExitWithCode(0);
}

fn build_html() -> String {
    HTML_TEMPLATE
        .replace("/*__FONTS__*/", FONTS)
        .replace("/*__STYLES__*/", CSS)
        .replace("/*__SCRIPT__*/", JS)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let start_minimized = args
        .iter()
        .any(|a| matches!(a.as_str(), "--minimized" | "--min" | "-m" | "/minimized"));

    // Один экземпляр: второй запуск просто показывает окно первого.
    let _guard = match win::InstanceGuard::acquire() {
        Some(g) => g,
        None => {
            win::allow_set_foreground();
            win::activate_existing(4000);
            return;
        }
    };

    let mut startup_notices: Vec<String> = Vec::new();

    // Данные WebView2 — в %LOCALAPPDATA%\RGHub\WebView2, а не рядом с exe.
    if std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_none() {
        let wv_dir = settings::webview_data_dir();
        let _ = std::fs::create_dir_all(&wv_dir);
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &wv_dir);
    }

    let settings = settings::Settings::load();
    let autostart = settings::autostart_enabled();
    // Если автозагрузка включена, обновляем путь к exe и флаг --minimized.
    if autostart {
        if let Err(e) = settings::autostart_apply(true, settings.start_minimized) {
            startup_notices.push(format!("Не удалось обновить автозагрузку: {e}"));
        }
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy: EventLoopProxy<UserEvent> = event_loop.create_proxy();

    let window_icon = TaoIcon::from_rgba(win::app_icon_rgba(64), 64, 64).ok();
    let window = match WindowBuilder::new()
        .with_title("RGHub")
        .with_inner_size(LogicalSize::new(1140.0, 760.0))
        .with_visible(false)
        .with_decorations(false)
        .with_resizable(false)
        .with_maximizable(false)
        .with_theme(Some(Theme::Dark))
        .with_background_color((11, 13, 18, 255))
        .with_window_icon(window_icon)
        .build(&event_loop)
    {
        Ok(w) => w,
        Err(e) => {
            win::message_box("RGHub", &format!("Не удалось создать окно: {e}"));
            return;
        }
    };

    let hwnd = window.hwnd() as win::Hwnd;
    win::mark_main_window(hwnd);
    // Своя рамка: тёмный контур, скруглённые углы и тень (Windows 11; на Win10 — просто тёмное окно).
    win::apply_custom_frame(hwnd);

    // Окно по центру основного монитора (а не каскадом в углу).
    if let Some(monitor) = event_loop.primary_monitor() {
        let wa = monitor.size();
        let wp = monitor.position();
        let ws = window.outer_size();
        let x = wp.x + (wa.width as i32 - ws.width as i32).max(0) / 2;
        let y = wp.y + (wa.height as i32 - ws.height as i32).max(0) / 2;
        window.set_outer_position(tao::dpi::PhysicalPosition::new(x, y));
    }

    let tray = match tray::build(autostart) {
        Ok(t) => Some(t),
        Err(e) => {
            startup_notices.push(format!(
                "Не удалось создать значок в трее ({e}). Закрытие окна будет завершать программу."
            ));
            None
        }
    };

    let bg_path: Arc<Mutex<Option<PathBuf>>> = Arc::new(Mutex::new(
        settings
            .background
            .custom_path
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from),
    ));
    let proto_bg = Arc::clone(&bg_path);

    // IPC из JS: колбэк лишь перекладывает сообщение в очередь цикла событий,
    // а обработка и evaluate_script идут уже в основном цикле.
    let ipc_proxy = proxy.clone();
    let webview = match WebViewBuilder::new()
        .with_background_color((8, 10, 14, 255))
        .with_devtools(cfg!(debug_assertions))
        .with_custom_protocol("rghub".into(), move |_id, req| {
            serve_bg_request(req, &proto_bg)
        })
        .with_url("http://rghub.localhost/")
        .with_ipc_handler(move |req: wry::http::Request<String>| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().clone()));
        })
        .build(&window)
    {
        Ok(w) => w,
        Err(e) => {
            win::message_box(
                "RGHub",
                &format!(
                    "Не удалось запустить WebView2: {e}\n\n\
                     Установите Microsoft Edge WebView2 Runtime (Evergreen) и проверьте, \
                     что рядом с rghub-ui.exe лежит WebView2Loader.dll."
                ),
            );
            return;
        }
    };

    let menu_proxy = proxy.clone();
    tray_icon::menu::MenuEvent::set_event_handler(Some(move |event: tray_icon::menu::MenuEvent| {
        let _ = menu_proxy.send_event(UserEvent::Menu(event.id().0.clone()));
    }));
    let tray_proxy = proxy.clone();
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        let _ = tray_proxy.send_event(UserEvent::Tray(event));
    }));

    if !start_minimized {
        window.set_visible(true);
    }

    let focus_watcher = games::FocusWatcher::start(proxy.clone());

    let mut app = App {
        window,
        webview,
        backend: Backend::new(),
        dpi_watcher: dpi_watch::DpiWatcher::new(),
        focus_watcher,
        proxy,
        settings,
        tray,
        hwnd,
        autostart,
        startup_notices,
        settings_error: None,
        maximized: false,
        bg_path,
        bg_rev: 1,
        active_game_preset: None,
        foreground_exe: None,
        saved_desktop_state: None,
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::Ipc(raw)) => {
                if handle_ipc(&mut app, &raw) {
                    quit_now(&mut app, control_flow);
                }
            }
            Event::UserEvent(UserEvent::Menu(id)) => {
                if handle_menu(&mut app, &id) {
                    quit_now(&mut app, control_flow);
                }
            }
            Event::UserEvent(UserEvent::Tray(ev)) => {
                let open = matches!(
                    ev,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } | TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    }
                );
                if open {
                    show_main(&mut app);
                }
            }
            Event::UserEvent(UserEvent::DpiButton(ev)) => {
                if let Some(dpi) = app.dpi_watcher.handle_button(&ev, &mut app.backend) {
                    eval_event(&app, "dpi", &json!({"key": ev.key, "dpi": dpi}));
                }
            }
            Event::UserEvent(UserEvent::ForegroundApp(exe)) => {
                handle_foreground_app(&mut app, exe);
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if app.settings.close_to_tray && app.tray.is_some() {
                    win::hide_window(app.hwnd);
                } else {
                    quit_now(&mut app, control_flow);
                }
            }
            // Развернули/восстановили окно (кнопкой, Win+↑, двойным кликом по шапке) —
            // сообщаем интерфейсу, чтобы он поменял иконку и отступы.
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                let m = app.window.is_maximized();
                if m != app.maximized {
                    app.maximized = m;
                    eval_event(&app, "window", &json!({"maximized": m}));
                }
            }
            Event::LoopDestroyed => {
                // На случай штатного выхода из цикла: останавливаем слежение и убираем иконку из трея.
                app.focus_watcher.stop();
                app.dpi_watcher.stop(&mut app.backend);
                if let Some(tray) = app.tray.take() {
                    tray.remove();
                }
            }
            _ => {}
        }
    });
}
