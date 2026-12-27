//! HID++ 2.0: транспорт, поиск устройств и разбор ответов.
//!
//! Формат длинного репорта (20 байт):
//!   [0]      report id = 0x11
//!   [1]      device index (0xFF — напрямую, 1..6 — слот приёмника)
//!   [2]      feature index
//!   [3]      (function << 4) | software id
//!   [4..20]  параметры (16 байт)
//!
//! Ответ успеха: [0x11, dev, feature, fn|swid, 16 байт параметров].
//! Ошибка HID++ 2.0: [0x11, dev, 0xFF, feature, fn|swid, код, ...].
//! Ошибка HID++ 1.0 (от приёмника): [.., dev, 0x8F, feature, fn|swid, код, ...].
//! События (notifications) приходят с software id = 0 и нами игнорируются.

use crate::winhid::{enumerate_logitech_vendor, HidDevice};
use std::collections::HashMap;
use std::fmt;
use std::io;
use std::thread::sleep;
use std::time::{Duration, Instant};

/// Software ID 1..15. 0x0E выбран, чтобы не пересекаться с ядром Linux (0x01),
/// OpenRGB (0x07), libratbag (0x08), Solaar (0x0B) и G HUB (0x0C/0x0D).
pub const SWID: u8 = 0x0E;

pub const REPORT_SHORT: u8 = 0x10;
pub const REPORT_LONG: u8 = 0x11;
const TIMEOUT_MS: u32 = 1500;
const PROBE_TIMEOUT_MS: u32 = 350;

pub const FEATURE_ROOT: u16 = 0x0000;
pub const FEATURE_FEATURE_SET: u16 = 0x0001;
pub const FEATURE_DEVICE_NAME: u16 = 0x0005;
pub const FEATURE_DPI: u16 = 0x2201;
pub const FEATURE_BRIGHTNESS: u16 = 0x8040;
pub const FEATURE_RATE_BASIC: u16 = 0x8060;
pub const FEATURE_RATE_EXT: u16 = 0x8061;
pub const FEATURE_COLOR_LED: u16 = 0x8070;
pub const FEATURE_RGB_EFFECTS: u16 = 0x8071;
pub const FEATURE_ONBOARD_PROFILES: u16 = 0x8100;
pub const FEATURE_PROFILE_MGMT: u16 = 0x8101;
pub const FEATURE_MOUSE_BUTTON_SPY: u16 = 0x8110;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeatureInfo {
    pub index: u8,
    pub version: u8,
}

#[derive(Debug)]
pub enum HidppError {
    Timeout,
    Io(io::Error),
    /// Ошибка HID++ 2.0 (код из ответа устройства).
    Device(u8),
    /// Ошибка в стиле HID++ 1.0, которую шлют приёмники.
    Device10(u8),
    /// Неизвестный/некорректный ответ.
    Protocol(String),
}

impl fmt::Display for HidppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HidppError::Timeout => write!(f, "устройство не ответило (таймаут)"),
            HidppError::Io(e) => write!(f, "ошибка HID: {e}"),
            HidppError::Device(code) => write!(f, "ошибка HID++: {}", error_name(*code)),
            HidppError::Device10(code) => write!(f, "ошибка HID++ 1.0: {}", error_name(*code)),
            HidppError::Protocol(s) => write!(f, "некорректный ответ: {s}"),
        }
    }
}

impl std::error::Error for HidppError {}

impl From<io::Error> for HidppError {
    fn from(e: io::Error) -> Self {
        HidppError::Io(e)
    }
}

pub fn error_name(code: u8) -> String {
    let name = match code {
        0x00 => "нет ошибки",
        0x01 => "неизвестная ошибка",
        0x02 => "неверный аргумент",
        0x03 => "вне диапазона",
        0x04 => "аппаратная ошибка",
        0x05 => "операция запрещена (Logitech internal / NOT_ALLOWED)",
        0x06 => "неверный индекс фичи",
        0x07 => "неверный номер функции",
        0x08 => "устройство занято",
        0x09 => "не поддерживается",
        _ => "неизвестный код",
    };
    format!("{name} (0x{code:02x})")
}

/// Одно HID++ 2.0 устройство: либо напрямую (индекс 0xFF), либо слот приёмника.
pub struct HidppDevice {
    hid: HidDevice,
    pub device_index: u8,
    pub name: String,
    /// 0 — клавиатура, 3 — мышь, 5 — трекбол, 7 — приёмник (см. x0005 fn2).
    pub kind: u8,
    pub vid: u16,
    pub pid: u16,
    feature_cache: HashMap<u16, Option<FeatureInfo>>,
    pub dpi: Option<FeatureInfo>,
    pub rgb: Option<FeatureInfo>,
    pub color_led: Option<FeatureInfo>,
    pub brightness: Option<FeatureInfo>,
    pub rate_basic: Option<FeatureInfo>,
    pub rate_ext: Option<FeatureInfo>,
    pub profile_mgmt: Option<FeatureInfo>,
    pub onboard_profiles: Option<FeatureInfo>,
    pub mouse_button_spy: Option<FeatureInfo>,
}

impl HidppDevice {
    fn empty(hid: HidDevice, device_index: u8) -> Self {
        HidppDevice {
            vid: hid.vid,
            pid: hid.pid,
            hid,
            device_index,
            name: String::new(),
            kind: 0,
            feature_cache: HashMap::new(),
            dpi: None,
            rgb: None,
            color_led: None,
            brightness: None,
            rate_basic: None,
            rate_ext: None,
            profile_mgmt: None,
            onboard_profiles: None,
            mouse_button_spy: None,
        }
    }

    /// Пробует открыть HID++ 2.0 устройство на данном индексе.
    pub fn try_new(hid: HidDevice, device_index: u8) -> Result<HidppDevice, HidppError> {
        let mut dev = HidppDevice::empty(hid, device_index);

        // Root ping (фича 0, fn 1): [0, 0, data] -> [protocol, target_sw, data].
        let ping = 0x5A ^ device_index;
        let r = dev.request_raw(0, 1, &[0x00, 0x00, ping], PROBE_TIMEOUT_MS)?;
        if r[2] != ping {
            return Err(HidppError::Protocol(format!(
                "ping не совпал: ожидали {ping:#04x}, получили {:#04x}",
                r[2]
            )));
        }

        dev.dpi = dev.lookup_feature(FEATURE_DPI);
        dev.rgb = dev.lookup_feature(FEATURE_RGB_EFFECTS);
        dev.color_led = dev.lookup_feature(FEATURE_COLOR_LED);
        dev.brightness = dev.lookup_feature(FEATURE_BRIGHTNESS);
        dev.rate_basic = dev.lookup_feature(FEATURE_RATE_BASIC);
        dev.rate_ext = dev.lookup_feature(FEATURE_RATE_EXT);
        dev.profile_mgmt = dev.lookup_feature(FEATURE_PROFILE_MGMT);
        dev.onboard_profiles = dev.lookup_feature(FEATURE_ONBOARD_PROFILES);
        dev.mouse_button_spy = dev.lookup_feature(FEATURE_MOUSE_BUTTON_SPY);

        if let Some(name_fi) = dev.lookup_feature(FEATURE_DEVICE_NAME) {
            dev.name = dev.read_name(name_fi.index).unwrap_or_default();
            dev.kind = dev
                .call(name_fi.index, 2, &[])
                .map(|r| r[0])
                .unwrap_or(0);
        }
        Ok(dev)
    }

    fn read_name(&mut self, fi: u8) -> Option<String> {
        let r = self.call(fi, 0, &[]).ok()?;
        let count = r[0] as usize;
        if count == 0 {
            return None;
        }
        let mut bytes = Vec::with_capacity(count);
        let mut offset = 0usize;
        let mut guard = 0;
        while bytes.len() < count && offset <= 255 && guard < 64 {
            guard += 1;
            let r = match self.call(fi, 1, &[offset as u8]) {
                Ok(r) => r,
                Err(_) => break,
            };
            let take = (count - bytes.len()).min(16);
            let chunk = &r[..take];
            let end = chunk.iter().position(|&c| c == 0).unwrap_or(take);
            if end == 0 {
                break;
            }
            bytes.extend_from_slice(&chunk[..end]);
            offset += end;
        }
        if bytes.is_empty() {
            None
        } else {
            Some(String::from_utf8_lossy(&bytes).trim_end_matches('\0').to_string())
        }
    }

    /// Ищет индекс фичи через root getFeature (фича 0, fn 0).
    pub fn lookup_feature(&mut self, id: u16) -> Option<FeatureInfo> {
        if let Some(cached) = self.feature_cache.get(&id) {
            return *cached;
        }
        let mut found = None;
        if let Ok(r) = self.call(0, 0, &[(id >> 8) as u8, id as u8, 0]) {
            if r[0] != 0 {
                found = Some(FeatureInfo {
                    index: r[0],
                    version: r[2],
                });
            }
        }
        self.feature_cache.insert(id, found);
        found
    }

    /// Есть ли у устройства хоть одна известная нам настроечная фича.
    pub fn has_config_features(&self) -> bool {
        self.dpi.is_some()
            || self.rgb.is_some()
            || self.color_led.is_some()
            || self.brightness.is_some()
            || self.rate_basic.is_some()
            || self.rate_ext.is_some()
    }

    pub fn is_mouse(&self) -> bool {
        self.kind == 3 || self.dpi.is_some()
    }

    pub fn path_wide(&self) -> &[u16] {
        &self.hid.path_wide
    }

    pub fn input_len(&self) -> usize {
        self.hid.input_len
    }

    /// Вызов функции фичи с автоматическим повтором при BUSY.
    pub fn call(
        &mut self,
        feature_index: u8,
        function: u8,
        params: &[u8],
    ) -> Result<[u8; 16], HidppError> {
        let mut last = None;
        for attempt in 0..4 {
            match self.request_raw(feature_index, function, params, TIMEOUT_MS) {
                Err(HidppError::Device(0x08)) if attempt < 3 => {
                    last = Some(HidppError::Device(0x08));
                    sleep(Duration::from_millis(40 * (attempt + 1) as u64));
                }
                other => return other,
            }
        }
        Err(last.unwrap_or(HidppError::Timeout))
    }

    /// Одна попытка запроса HID++ 2.0 (длинный репорт 0x11).
    pub fn request_raw(
        &mut self,
        feature_index: u8,
        function: u8,
        params: &[u8],
        timeout_ms: u32,
    ) -> Result<[u8; 16], HidppError> {
        if params.len() > 16 {
            return Err(HidppError::Protocol(format!(
                "слишком много параметров: {}",
                params.len()
            )));
        }
        let fnsw = (function << 4) | SWID;
        let mut frame = [0u8; 20];
        frame[0] = REPORT_LONG;
        frame[1] = self.device_index;
        frame[2] = feature_index;
        frame[3] = fnsw;
        frame[4..4 + params.len()].copy_from_slice(params);

        // Выбрасываем накопленные уведомления/старые ответы.
        self.hid.drain();
        self.hid.write_report(&frame, 1000)?;

        let deadline = Instant::now() + Duration::from_millis(timeout_ms as u64);
        let mut buf = vec![0u8; self.hid.input_len.max(20)];
        loop {
            let now = Instant::now();
            if now >= deadline {
                return Err(HidppError::Timeout);
            }
            let remaining = deadline.duration_since(now).as_millis() as u32;
            let wait = remaining.max(1);
            let n = match self.hid.read_report(&mut buf, wait)? {
                Some(n) => n,
                None => return Err(HidppError::Timeout),
            };
            if n < 4 || buf[1] != self.device_index {
                continue;
            }
            if buf[0] != REPORT_LONG && buf[0] != REPORT_SHORT {
                continue;
            }

            // Ошибка HID++ 2.0: [11, dev, FF, featIdx, fnSw, code].
            if buf[2] == 0xFF && buf[3] == feature_index && n > 5 && buf[4] == fnsw {
                return Err(HidppError::Device(buf[5]));
            }
            // Ошибка от приёмника в формате HID++ 1.0: [.., dev, 8F, featIdx, fnSw, code].
            if buf[2] == 0x8F && buf[3] == feature_index && n > 5 && buf[4] == fnsw {
                return Err(HidppError::Device10(buf[5]));
            }
            // Успешный ответ: [11, dev, featIdx, fnSw, params...].
            if buf[2] == feature_index && buf[3] == fnsw {
                let mut out = [0u8; 16];
                let avail = n.saturating_sub(4).min(16);
                out[..avail].copy_from_slice(&buf[4..4 + avail]);
                return Ok(out);
            }
            // Всё остальное — чужие ответы/события, читаем дальше.
        }
    }

    /// Перечисляет все ID фич через FeatureSet (0x0001).
    pub fn all_features(&mut self) -> Result<Vec<u16>, HidppError> {
        let fs = self
            .lookup_feature(FEATURE_FEATURE_SET)
            .ok_or(HidppError::Protocol("нет фичи FeatureSet".into()))?;
        let r = self.call(fs.index, 0, &[])?;
        let count = r[0];
        let mut ids = vec![FEATURE_ROOT];
        for i in 1..=count {
            let r = self.call(fs.index, 1, &[i])?;
            ids.push(u16::from_be_bytes([r[0], r[1]]));
        }
        Ok(ids)
    }
}

impl fmt::Display for HidppDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.device_index == 0xFF {
            write!(f, "{}", self.name)
        } else {
            write!(f, "{} (слот {})", self.name, self.device_index)
        }
    }
}

fn is_known_receiver_pid(pid: u16) -> bool {
    matches!(
        pid,
        0xC52B | 0xC532 | 0xC534 | 0xC537 | 0xC539 | 0xC53A | 0xC53F | 0xC541 | 0xC547 | 0xC548 | 0xC54D
    )
}

fn try_direct(hid: HidDevice) -> Option<HidppDevice> {
    let path = hid.path_wide.clone();
    let mut candidate = Some(hid);
    for attempt in 0..3 {
        let h = match candidate.take() {
            Some(h) => h,
            None => match HidDevice::open(&path) {
                Ok(h) => h,
                Err(_) => return None,
            },
        };
        match HidppDevice::try_new(h, 0xFF) {
            Ok(dev) => return Some(dev),
            Err(_) => {
                if attempt < 2 {
                    sleep(Duration::from_millis(30));
                }
            }
        }
    }
    None
}

fn try_slot(path: &[u16], slot: u8) -> Option<HidppDevice> {
    let hid = HidDevice::open(path).ok()?;
    HidppDevice::try_new(hid, slot).ok()
}

/// Находит все доступные HID++ 2.0 устройства Logitech:
/// напрямую (0xFF) и в слотах известных приёмников (1..6).
pub fn discover() -> Vec<HidppDevice> {
    let mut out = Vec::new();
    for hid in enumerate_logitech_vendor() {
        let path = hid.path_wide.clone();
        let pid = hid.pid;
        let ff = try_direct(hid);

        let probe_slots = match &ff {
            None => true,
            Some(d) => {
                let lname = d.name.to_lowercase();
                is_known_receiver_pid(pid)
                    || lname.contains("receiver")
                    || d.kind == 7
                    || !d.has_config_features()
            }
        };

        if let Some(d) = ff {
            out.push(d);
        }
        if probe_slots {
            for slot in 1..=6u8 {
                if let Some(d) = try_slot(&path, slot) {
                    out.push(d);
                }
            }
        }
    }
    out
}

pub fn kind_name(kind: u8) -> &'static str {
    match kind {
        0 => "клавиатура",
        1 => "пульт",
        2 => "цифровой блок",
        3 => "мышь",
        4 => "тачпад",
        5 => "трекбол",
        6 => "презентер",
        7 => "приёмник",
        _ => "неизвестно",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receiver_pids() {
        assert!(is_known_receiver_pid(0xC548)); // Bolt
        assert!(is_known_receiver_pid(0xC52B)); // Unifying
        assert!(!is_known_receiver_pid(0xC08B)); // G502 HERO
    }

    #[test]
    fn error_names() {
        assert!(error_name(0x05).contains("0x05"));
        assert!(error_name(0x08).contains("занято"));
    }
}
