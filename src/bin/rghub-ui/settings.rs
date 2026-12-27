//! Настройки приложения, автозагрузка (реестр) и пути хранения данных.
//!
//! Настройки лежат в `%APPDATA%\RGHub\settings.json`, данные WebView2 — в
//! `%LOCALAPPDATA%\RGHub\WebView2`, автозагрузка — в
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` под именем `RGHub`.

use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::null_mut;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GlassSettings {
    /// Стиль поверхности: `gloss` (глянец), `satin` (сатин), `matte` (мат).
    pub finish: String,
    /// Цвет тонировки стекла (`#rrggbb`).
    pub tint: String,
    /// Плотность / непрозрачность стекла (`0.12..=0.92`).
    pub opacity: f32,
    /// Тон стекла: `-1.0` (затемнить) .. `0.0` (исходный) .. `1.0` (осветлить).
    pub tone: f32,
    /// Размытие под стеклом в пикселях (`0.0..=40.0`).
    pub blur: f32,
}

impl Default for GlassSettings {
    fn default() -> Self {
        GlassSettings {
            finish: "satin".into(),
            tint: "#10131b".into(),
            opacity: 0.56,
            tone: 0.0,
            blur: 24.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BgPreset {
    /// Стабильный идентификатор пресета.
    pub id: String,
    /// Название пресета, заданное пользователем.
    pub name: String,
    /// Снимок настроек фона.
    pub background: BackgroundSettings,
}

impl Default for BgPreset {
    fn default() -> Self {
        BgPreset {
            id: String::new(),
            name: String::new(),
            background: BackgroundSettings::default(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GamePreset {
    /// Стабильный идентификатор пресета.
    pub id: String,
    /// Отображаемое имя игры или приложения.
    pub name: String,
    /// Имя исполняемого файла в нижнем регистре (например, `r5apex.exe`).
    pub exe: String,
    /// Включено ли автопереключение для этого пресета.
    pub enabled: bool,
    /// Целевой DPI при фокусе окна игры.
    pub dpi: u16,
    /// Необязательная частота опроса в Гц (`None` — не менять).
    pub rate_hz: Option<u32>,
    /// Необязательные ступени DPI для кнопок мыши в host-режиме (1..=5).
    pub stages: Vec<u16>,
    /// Индекс основной ступени.
    pub default_index: u8,
    /// Индекс снайперской ступени (DPI-shift).
    pub shift_index: u8,
    /// Отметка, что игра распознана из встроенного списка.
    pub verified: bool,
}

impl Default for GamePreset {
    fn default() -> Self {
        GamePreset {
            id: String::new(),
            name: String::new(),
            exe: String::new(),
            enabled: true,
            dpi: 800,
            rate_hz: None,
            stages: Vec::new(),
            default_index: 0,
            shift_index: 0,
            verified: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BackgroundSettings {
    /// Режим фона: `obsidian` (жидкий обсидиан) или `custom` (свой файл).
    pub mode: String,
    /// Первый цвет жидкого обсидиана (`#rrggbb`).
    pub color1: String,
    /// Второй цвет жидкого обсидиана (`#rrggbb`).
    pub color2: String,
    /// Скорость течения (`0.0..=3.0`).
    pub speed: f32,
    /// Сила градиента (`0.0..=1.0`).
    pub contrast: f32,
    /// Масштаб волн (`0.5..=2.5`).
    pub scale: f32,
    /// Плывёт ли фон сам.
    pub alive: bool,
    /// Реагирует ли фон на курсор.
    pub cursor: bool,
    /// Сила реакции на курсор (`0.0..=1.0`).
    pub cursor_power: f32,
    /// Затемнение поверх фона (`0.0..=0.85`).
    pub veil: f32,
    /// Размытие фона в пикселях (`0.0..=24.0`).
    pub blur: f32,
    /// Путь к пользовательскому файлу фона (видео / картинка / webp / html).
    pub custom_path: Option<String>,
    /// Вид логотипа в шапке: `auto` | `light` | `dark` | `lighten`.
    pub logo_tone: String,
}

impl Default for BackgroundSettings {
    fn default() -> Self {
        BackgroundSettings {
            mode: "obsidian".into(),
            color1: "#090b10".into(),
            color2: "#263144".into(),
            speed: 1.0,
            contrast: 0.45,
            scale: 1.1,
            alive: true,
            cursor: true,
            cursor_power: 0.65,
            veil: 0.28,
            blur: 0.0,
            custom_path: None,
            logo_tone: "auto".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Кнопка закрытия окна сворачивает приложение в трей, а не завершает его.
    pub close_to_tray: bool,
    /// Автозагрузка запускает приложение свёрнутым в трей (`--minimized`).
    pub start_minimized: bool,
    /// Ключ последнего выбранного устройства (`vid:pid:слот`).
    pub last_device: Option<String>,
    /// Настройки фона (обсидиан или пользовательский файл).
    pub background: BackgroundSettings,
    /// Настройки стеклянных блоков (глянец/сатин/мат, цвет, плотность, тон, размытие).
    pub glass: GlassSettings,
    /// Пользовательские пресеты фона.
    pub bg_presets: Vec<BgPreset>,
    /// Автопереключение пресетов чувствительности по активному окну.
    pub game_auto_switch: bool,
    /// Пресеты чувствительности для игр и процессов.
    pub game_presets: Vec<GamePreset>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            close_to_tray: true,
            start_minimized: false,
            last_device: None,
            background: BackgroundSettings::default(),
            glass: GlassSettings::default(),
            bg_presets: Vec::new(),
            game_auto_switch: true,
            game_presets: Vec::new(),
        }
    }
}

fn base_dir(env_name: &str, fallback_parts: &[&str]) -> PathBuf {
    let base = std::env::var_os(env_name)
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|p| {
                fallback_parts
                    .iter()
                    .fold(PathBuf::from(p), |acc, part| acc.join(part))
            })
        })
        .unwrap_or_else(std::env::temp_dir);
    base.join("RGHub")
}

pub fn settings_path() -> PathBuf {
    base_dir("APPDATA", &["AppData", "Roaming"]).join("settings.json")
}

/// Каталог пользовательских данных WebView2 (чтобы не мусорить рядом с exe).
pub fn webview_data_dir() -> PathBuf {
    base_dir("LOCALAPPDATA", &["AppData", "Local"]).join("WebView2")
}

impl Settings {
    pub fn load() -> Settings {
        match fs::read_to_string(settings_path()) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Settings::default(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = settings_path();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)
                .map_err(|e| format!("не удалось создать {}: {e}", dir.display()))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&path, text)
            .map_err(|e| format!("не удалось сохранить {}: {e}", path.display()))
    }
}

// ---------------------------------------------------------------------------
// Автозагрузка: HKCU\Software\Microsoft\Windows\CurrentVersion\Run
// ---------------------------------------------------------------------------

type Hkey = *mut c_void;
type Lstatus = i32;

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const AUTOSTART_NAME: &str = "RGHub";
const KEY_QUERY_VALUE: u32 = 0x0001;
const KEY_SET_VALUE: u32 = 0x0002;
const REG_SZ: u32 = 1;
const ERROR_FILE_NOT_FOUND: i32 = 2;

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegOpenKeyExW(
        hkey: Hkey,
        sub_key: *const u16,
        options: u32,
        sam_desired: u32,
        result: *mut Hkey,
    ) -> Lstatus;
    fn RegSetValueExW(
        hkey: Hkey,
        value_name: *const u16,
        reserved: u32,
        ty: u32,
        data: *const u8,
        cb_data: u32,
    ) -> Lstatus;
    fn RegDeleteValueW(hkey: Hkey, value_name: *const u16) -> Lstatus;
    fn RegQueryValueExW(
        hkey: Hkey,
        value_name: *const u16,
        reserved: *mut u32,
        ty: *mut u32,
        data: *mut u8,
        cb_data: *mut u32,
    ) -> Lstatus;
    fn RegCloseKey(hkey: Hkey) -> Lstatus;
}

fn hkcu() -> Hkey {
    0x8000_0001usize as Hkey
}

fn wide(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Команда автозагрузки: `"путь\rghub-ui.exe"` + ` --minimized` при необходимости.
fn autostart_command_wide(start_minimized: bool) -> Result<Vec<u16>, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("не удалось определить путь к программе: {e}"))?;
    let mut cmd: Vec<u16> = Vec::new();
    cmd.push(b'"' as u16);
    cmd.extend(exe.as_os_str().encode_wide());
    cmd.push(b'"' as u16);
    if start_minimized {
        cmd.extend(" --minimized".encode_utf16());
    }
    cmd.push(0);
    Ok(cmd)
}

/// Включена ли автозагрузка (есть ли наше значение в реестре).
pub fn autostart_enabled() -> bool {
    let sub = wide(RUN_SUBKEY);
    let name = wide(AUTOSTART_NAME);
    unsafe {
        let mut key: Hkey = null_mut();
        if RegOpenKeyExW(hkcu(), sub.as_ptr(), 0, KEY_QUERY_VALUE, &mut key) != 0 {
            return false;
        }
        let mut ty = 0u32;
        let mut size = 0u32;
        let rc = RegQueryValueExW(
            key,
            name.as_ptr(),
            null_mut(),
            &mut ty,
            null_mut(),
            &mut size,
        );
        RegCloseKey(key);
        rc == 0 && size > 0
    }
}

/// Записывает или удаляет значение автозагрузки.
///
/// При включении путь всегда берётся от текущего exe, поэтому автозагрузка
/// «чинится» при перемещении программы и обновляется при смене `start_minimized`.
pub fn autostart_apply(enabled: bool, start_minimized: bool) -> Result<(), String> {
    let sub = wide(RUN_SUBKEY);
    let name = wide(AUTOSTART_NAME);
    unsafe {
        let mut key: Hkey = null_mut();
        let rc = RegOpenKeyExW(hkcu(), sub.as_ptr(), 0, KEY_SET_VALUE, &mut key);
        if rc != 0 {
            return Err(format!(
                "не удалось открыть раздел автозагрузки в реестре (код {rc})"
            ));
        }
        let res = if enabled {
            match autostart_command_wide(start_minimized) {
                Ok(cmd) => {
                    let rc = RegSetValueExW(
                        key,
                        name.as_ptr(),
                        0,
                        REG_SZ,
                        cmd.as_ptr() as *const u8,
                        (cmd.len() * 2) as u32,
                    );
                    if rc == 0 {
                        Ok(())
                    } else {
                        Err(format!(
                            "не удалось записать автозагрузку в реестр (код {rc})"
                        ))
                    }
                }
                Err(e) => Err(e),
            }
        } else {
            let rc = RegDeleteValueW(key, name.as_ptr());
            if rc == 0 || rc == ERROR_FILE_NOT_FOUND as Lstatus {
                Ok(())
            } else {
                Err(format!(
                    "не удалось удалить автозагрузку из реестра (код {rc})"
                ))
            }
        };
        RegCloseKey(key);
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_game_presets_round_trip_and_defaults() {
        let old_json = r#"{"close_to_tray":false}"#;
        let parsed: Settings = serde_json::from_str(old_json).unwrap();
        assert!(!parsed.close_to_tray);
        assert!(parsed.game_auto_switch);
        assert!(parsed.game_presets.is_empty());

        let mut s = Settings::default();
        s.game_presets.push(GamePreset {
            id: "g_1".into(),
            name: "Apex Legends".into(),
            exe: "r5apex_dx12.exe".into(),
            enabled: true,
            dpi: 800,
            rate_hz: Some(1000),
            stages: vec![400, 800, 1600],
            default_index: 1,
            shift_index: 0,
            verified: true,
        });
        let raw = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&raw).unwrap();
        assert_eq!(back.game_presets.len(), 1);
        let p = &back.game_presets[0];
        assert_eq!(p.exe, "r5apex_dx12.exe");
        assert_eq!(p.dpi, 800);
        assert_eq!(p.rate_hz, Some(1000));
        assert_eq!(p.stages, vec![400, 800, 1600]);
        assert!(p.verified);
    }
}
