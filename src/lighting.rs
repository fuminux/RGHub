//! Подсветка Logitech: HID++ 2.0 features 0x8070 (ColorLEDEffects) и
//! 0x8071 (RGBEffects).
//!
//! 0x8070 — старый движок (G502 HERO, G403, G703 старые, G810/G910):
//!   fn0 getInfo() -> [zoneCount, nvCaps(2), extCaps(2), ...]
//!   fn1 getZoneInfo(zone) -> [zone, loc(2), effectCount, persistCaps]
//!   fn2 getZoneEffectInfo(zone, effect) -> [zone, effect, effectId(2), caps(2), period(2)]
//!   fn3 setZoneEffect(zone, effectIndex, params[10], persistence)
//!   fn7 getSwControl(), fn8 setSwControl([sw, syncEvents])
//!
//! 0x8071 — новый (G502 X PLUS, G703 HERO, G Pro Wireless, G515 и т.п.):
//!   fn0 getInfo(0xFF,0xFF,0x00) -> [.., .., clusterCount, nvCaps(2), extCaps(2), ...]
//!   fn0 getInfo(cluster,0xFF,0x00) -> [cluster, 0xFF, loc(2), effectCount, ...]
//!   fn0 getInfo(cluster,effect,0x00) -> [cluster, effect, effectId(2), caps(2), period(2)]
//!   fn1 setRgbClusterEffect(cluster, effectIndex, params[10], persistence|powerMode<<2)
//!   fn5 manageSwControl([set, flags, eventFlags]), flags=0x03 — забрать и кластеры, и power modes
//!   fn8 manageRgbPowerMode([set, mode])
//!
//! Перед записью в 0x8071 нужно забрать управление (fn5) и перевести профили
//! в host-режим (0x8101 fn6 [0x05] либо 0x8100 fn1 [0x02]), иначе будет
//! ошибка 0x05 NOT_ALLOWED.

use crate::hidpp::{HidppDevice, HidppError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RgbKind {
    ColorLed,  // 0x8070
    RgbEffects, // 0x8071
}

impl RgbKind {
    pub fn feature_name(self) -> &'static str {
        match self {
            RgbKind::ColorLed => "0x8070 ColorLEDEffects",
            RgbKind::RgbEffects => "0x8071 RGBEffects",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Off,
    Static,
    Breathe,
    Cycle,
    Wave,
}

impl Mode {
    pub fn parse(s: &str) -> Option<Mode> {
        match s.to_lowercase().as_str() {
            "off" | "disable" | "disabled" | "выкл" => Some(Mode::Off),
            "static" | "fixed" | "solid" | "статика" => Some(Mode::Static),
            "breathe" | "breathing" | "pulse" | "дыхание" => Some(Mode::Breathe),
            "cycle" | "cycling" | "spectrum" | "цикл" => Some(Mode::Cycle),
            "wave" | "волна" => Some(Mode::Wave),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Mode::Off => "off",
            Mode::Static => "static",
            Mode::Breathe => "breathe",
            Mode::Cycle => "cycle",
            Mode::Wave => "wave",
        }
    }
    /// Поддерживаемые ID эффектов в порядке предпочтения.
    pub fn effect_ids(self) -> &'static [u16] {
        match self {
            Mode::Off => &[0x00],
            Mode::Static => &[0x01],
            Mode::Breathe => &[0x0A, 0x02],
            Mode::Cycle => &[0x03, 0x15],
            Mode::Wave => &[0x04, 0x16],
        }
    }
    pub fn default_period_ms(self) -> u16 {
        match self {
            Mode::Breathe => 2000,
            Mode::Cycle => 5000,
            Mode::Wave => 5000,
            _ => 0,
        }
    }
}

pub fn effect_id_name(id: u16) -> &'static str {
    match id {
        0x00 => "off",
        0x01 => "static",
        0x02 => "pulse (legacy)",
        0x03 => "cycle",
        0x04 => "wave",
        0x05 => "starlight",
        0x06 => "light-on-press",
        0x0A => "breathe",
        0x0B => "ripple",
        0x0C => "custom onboard",
        0x0D => "kitt",
        0x0E => "color decomposition",
        0x15 => "cycle (saturation)",
        0x16 => "wave (saturation)",
        0x17 => "ripple (saturation)",
        _ => "другой",
    }
}

#[derive(Clone, Debug)]
pub struct EffectInfo {
    /// Индекс эффекта в зоне (то, что уходит в провод).
    pub index: u8,
    /// ID эффекта (0x01 static, 0x0A breathe, 0x03 cycle, ...).
    pub id: u16,
    pub caps: u16,
    /// Для 0x8071 — период/шаг в мс, для 0x8070 — период по умолчанию.
    pub period: u16,
}

#[derive(Clone, Debug)]
pub struct CurrentEffect {
    /// ID эффекта из списка зоны, либо 0xFFFF если индекс незнаком.
    pub effect_id: u16,
    pub params: [u8; 10],
}

impl CurrentEffect {
    /// Человекочитаемое описание текущего эффекта зоны.
    pub fn describe(&self) -> String {
        describe_effect(self.effect_id, &self.params)
    }
}

/// Расшифровка 10 байт параметров эффекта (для `light --list`/`info`).
pub fn describe_effect(id: u16, b: &[u8; 10]) -> String {
    let c = |off: usize| format_color(u32::from_be_bytes([0, b[off], b[off + 1], b[off + 2]]));
    match id {
        0x00 => "off".into(),
        0x01 => format!("static {}", c(0)),
        0x02 => format!("pulse {}, скорость {}", c(0), b[3]),
        0x03 => format!(
            "cycle, период {} мс, интенсивность {}%",
            u16::from_be_bytes([b[5], b[6]]),
            b[7]
        ),
        0x04 => format!(
            "wave {} -> {}, период {} мс, направление {}, интенсивность {}%",
            c(0),
            c(3),
            u16::from_be_bytes([b[9], b[6]]),
            b[7],
            b[8]
        ),
        0x05 => format!("starlight {} / {}", c(0), c(3)),
        0x0A => format!(
            "breathe {}, период {} мс, форма волны {}, интенсивность {}%",
            c(0),
            u16::from_be_bytes([b[3], b[4]]),
            b[5],
            b[6]
        ),
        0x0B => format!(
            "ripple {}, период {} мс",
            c(0),
            u16::from_be_bytes([b[4], b[5]])
        ),
        0x15 => format!(
            "cycle (насыщенность {}), период {} мс, интенсивность {}%",
            b[1],
            u16::from_be_bytes([b[6], b[7]]),
            b[8]
        ),
        0x16 => format!(
            "wave (насыщенность {}), период {} мс, интенсивность {}%, направление {}",
            b[1],
            u16::from_be_bytes([b[6], b[7]]),
            b[8],
            b[9]
        ),
        0x17 => format!(
            "ripple {}, насыщенность {}, период {} мс",
            c(0),
            b[3],
            u16::from_be_bytes([b[6], b[7]])
        ),
        _ => format!(
            "неизвестный эффект 0x{id:04X}, параметры {:02x?}",
            b
        ),
    }
}

#[derive(Clone, Debug)]
pub struct Zone {
    pub index: u8,
    pub location_name: String,
    pub persist_caps: u8,
    pub effects: Vec<EffectInfo>,
    /// Текущий эффект (читается только для 0x8070 через fn 14).
    pub current: Option<CurrentEffect>,
}

impl Zone {
    /// Ищет эффект, подходящий под режим, по списку допустимых ID.
    pub fn find_for_mode(&self, mode: Mode) -> Option<&EffectInfo> {
        for &id in mode.effect_ids() {
            if let Some(e) = self.effects.iter().find(|e| e.id == id) {
                return Some(e);
            }
        }
        None
    }

    pub fn effects_summary(&self) -> String {
        self.effects
            .iter()
            .map(|e| format!("{} (индекс {}, ID 0x{:02X})", effect_id_name(e.id), e.index, e.id))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Clone, Debug)]
pub struct Lighting {
    pub kind: RgbKind,
    pub feature_index: u8,
    pub version: u8,
    pub zones: Vec<Zone>,
}

#[derive(Clone, Copy, Debug)]
pub struct EffectOptions {
    pub color: u32,
    pub color2: u32,
    pub period: u16,
    pub intensity: u8,
    pub direction: u8,
    pub waveform: u8,
}

impl Default for EffectOptions {
    fn default() -> Self {
        EffectOptions {
            color: 0xFFFFFF,
            color2: 0xFFFFFF,
            period: 0,
            intensity: 100,
            direction: 0,
            waveform: 0,
        }
    }
}

pub fn location_name(loc: u16) -> String {
    match loc {
        0x01 => "primary".into(),
        0x02 => "logo".into(),
        0x03 => "left".into(),
        0x04 => "right".into(),
        0x05 => "combined".into(),
        0x06..=0x0B => format!("primary-{}", loc - 5),
        _ => format!("zone-0x{loc:02x}"),
    }
}

/// Разбор селектора зоны: "all", имя локации ("primary", "logo", "left", ...)
/// или числовой индекс. Возвращает список индексов зон.
pub fn resolve_zones(lighting: &Lighting, spec: &str) -> Result<Vec<usize>, String> {
    let s = spec.trim().to_lowercase();
    if s == "all" || s == "*" || s == "все" {
        return Ok((0..lighting.zones.len()).collect());
    }
    if let Ok(idx) = s.parse::<usize>() {
        if idx < lighting.zones.len() {
            return Ok(vec![idx]);
        }
        return Err(format!(
            "нет зоны с индексом {idx} (всего зон: {})",
            lighting.zones.len()
        ));
    }
    let normalized = match s.as_str() {
        "left-side" | "left side" => "left",
        "right-side" | "right side" => "right",
        "main" | "основная" => "primary",
        "логотип" => "logo",
        other => other,
    };
    let idxs: Vec<usize> = lighting
        .zones
        .iter()
        .enumerate()
        .filter(|(_, z)| z.location_name == normalized)
        .map(|(i, _)| i)
        .collect();
    if idxs.is_empty() {
        let avail: Vec<String> = lighting
            .zones
            .iter()
            .map(|z| format!("{}={} ", z.index, z.location_name))
            .collect();
        return Err(format!(
            "зона '{spec}' не найдена. Доступно: {}",
            avail.join(", ")
        ));
    }
    Ok(idxs)
}

impl Lighting {
    /// Определяет движок подсветки и перечисляет зоны/эффекты.
    pub fn probe(dev: &mut HidppDevice) -> Result<Option<Lighting>, HidppError> {
        let (kind, fi, ver) = if let Some(f) = dev.rgb {
            (RgbKind::RgbEffects, f.index, f.version)
        } else if let Some(f) = dev.color_led {
            (RgbKind::ColorLed, f.index, f.version)
        } else {
            return Ok(None);
        };

        let mut lighting = Lighting {
            kind,
            feature_index: fi,
            version: ver,
            zones: Vec::new(),
        };

        match kind {
            RgbKind::RgbEffects => {
                // getInfo(0xFF, 0xFF, 0x00) -> clusterCount в байте 2.
                let r = dev.call(fi, 0, &[0xFF, 0xFF, 0x00])?;
                let count = r[2];
                for z in 0..count {
                    let info = dev.call(fi, 0, &[z, 0xFF, 0x00])?;
                    let loc = u16::from_be_bytes([info[2], info[3]]);
                    let effects_count = info[4];
                    let mut zone = Zone {
                        index: z,
                        location_name: location_name(loc),
                        persist_caps: 0,
                        effects: Vec::new(),
                        current: None,
                    };
                    for e in 0..effects_count {
                        let r = dev.call(fi, 0, &[z, e, 0x00])?;
                        let id = u16::from_be_bytes([r[2], r[3]]);
                        let caps = u16::from_be_bytes([r[4], r[5]]);
                        let period = u16::from_be_bytes([r[6], r[7]]);
                        zone.effects.push(EffectInfo {
                            index: e,
                            id,
                            caps,
                            period,
                        });
                    }
                    lighting.zones.push(zone);
                }
            }
            RgbKind::ColorLed => {
                let r = dev.call(fi, 0, &[])?;
                let count = r[0];
                for z in 0..count {
                    let info = dev.call(fi, 1, &[z, 0xFF, 0x00])?;
                    let loc = u16::from_be_bytes([info[1], info[2]]);
                    let effects_count = info[3];
                    let persist_caps = info[4];
                    let mut zone = Zone {
                        index: z,
                        location_name: location_name(loc),
                        persist_caps,
                        effects: Vec::new(),
                        current: None,
                    };
                    for e in 0..effects_count {
                        let r = dev.call(fi, 2, &[z, e, 0x00])?;
                        let id = u16::from_be_bytes([r[2], r[3]]);
                        let caps = u16::from_be_bytes([r[4], r[5]]);
                        let period = u16::from_be_bytes([r[6], r[7]]);
                        zone.effects.push(EffectInfo {
                            index: e,
                            id,
                            caps,
                            period,
                        });
                    }
                    // fn 14 (0x0E) getZoneEffect(zone) -> [zone, effectIdx, params10]
                    if let Ok(r) = dev.call(fi, 14, &[z]) {
                        let effect_index = r[1];
                        let effect_id = zone
                            .effects
                            .iter()
                            .find(|e| e.index == effect_index)
                            .map(|e| e.id)
                            .unwrap_or(0xFFFF);
                        let mut params = [0u8; 10];
                        params.copy_from_slice(&r[2..12]);
                        zone.current = Some(CurrentEffect {
                            effect_id,
                            params,
                        });
                    }
                    lighting.zones.push(zone);
                }
            }
        }
        Ok(Some(lighting))
    }

    /// Забирает управление подсветкой у прошивки (нужно только для 0x8071).
    pub fn claim(&self, dev: &mut HidppDevice) -> Result<(), HidppError> {
        if self.kind != RgbKind::RgbEffects {
            return Ok(());
        }
        // Переводим профили в host-режим, чтобы прошивка не перетирала эффект.
        if let Some(pm) = dev.profile_mgmt {
            let _ = dev.call(pm.index, 6, &[0x05]);
        } else if let Some(op) = dev.onboard_profiles {
            let _ = dev.call(op.index, 1, &[0x02]);
        }
        // [set=1, swControlFlags=0x03 (кластеры + power modes), eventFlags=0x04 (idle)]
        dev.call(self.feature_index, 5, &[0x01, 0x03, 0x04])?;
        Ok(())
    }

    /// Возвращает управление подсветкой прошивке/профилю.
    pub fn release(&self, dev: &mut HidppDevice) -> Result<(), HidppError> {
        if self.kind != RgbKind::RgbEffects {
            return Ok(());
        }
        dev.call(self.feature_index, 5, &[0x01, 0x00, 0x00])?;
        if let Some(pm) = dev.profile_mgmt {
            let _ = dev.call(pm.index, 6, &[0x03]);
        } else if let Some(op) = dev.onboard_profiles {
            let _ = dev.call(op.index, 1, &[0x01]);
        }
        Ok(())
    }

    /// Применяет эффект к одной зоне. `claim()` должен быть вызван заранее для 0x8071.
    pub fn set_zone(
        &self,
        dev: &mut HidppDevice,
        zone_idx: usize,
        mode: Mode,
        opt: &EffectOptions,
        persist: bool,
    ) -> Result<(), String> {
        let zone = self
            .zones
            .get(zone_idx)
            .ok_or_else(|| format!("нет зоны {zone_idx}"))?;
        let effect = zone.find_for_mode(mode).ok_or_else(|| {
            format!(
                "зона '{}' не поддерживает режим '{}'. Доступно: {}",
                zone.location_name,
                mode.name(),
                zone.effects_summary()
            )
        })?;

        let params = build_params(effect.id, opt, effect.period);
        let mut payload = Vec::with_capacity(13);
        payload.push(zone.index);
        payload.push(effect.index);
        payload.extend_from_slice(&params);

        match self.kind {
            RgbKind::RgbEffects => {
                // byte 12: bits 0-1 persistence (1=RAM, 2=EEPROM), bits 2-3 power mode (0=full).
                let flags: u8 = if persist { 0x03 } else { 0x01 };
                payload.push(flags);
                dev.call(self.feature_index, 1, &payload)
                    .map_err(|e| format!("setRgbClusterEffect: {e}"))?;
            }
            RgbKind::ColorLed => {
                // byte 12: 0 = RAM, 1 = RAM+EEPROM.
                let p: u8 = if persist { 0x01 } else { 0x00 };
                payload.push(p);
                dev.call(self.feature_index, 3, &payload)
                    .map_err(|e| format!("setZoneEffect: {e}"))?;
            }
        }
        Ok(())
    }
}

/// Собирает 10 байт параметров эффекта под конкретный ID эффекта.
/// Раскладки — из спецификаций x8070/x8071 и исследований Solaar/OpenRGB/logirgb.
pub fn build_params(effect_id: u16, opt: &EffectOptions, effect_period: u16) -> [u8; 10] {
    let mut b = [0u8; 10];
    let rgb = [(opt.color >> 16) as u8, (opt.color >> 8) as u8, opt.color as u8];
    let rgb2 = [
        (opt.color2 >> 16) as u8,
        (opt.color2 >> 8) as u8,
        opt.color2 as u8,
    ];
    let intensity = opt.intensity.clamp(1, 100);

    match effect_id {
        0x00 => {}
        0x01 => {
            // Fixed: RGB, byte 3 = 0 default / 1 ramp / 2 instant ("no effect").
            b[0..3].copy_from_slice(&rgb);
            b[3] = 0x02;
        }
        0x02 => {
            // Pulsing legacy: RGB + 8-bit speed (ms).
            b[0..3].copy_from_slice(&rgb);
            b[3] = opt.period.clamp(1, 255) as u8;
        }
        0x03 => {
            // Cycling: period at 5..7 (BE), intensity at 7.
            let p = align_period(opt.period, effect_period);
            b[5..7].copy_from_slice(&p.to_be_bytes());
            b[7] = intensity;
        }
        0x15 => {
            // Cycling configurable saturation: saturation@1, period@6..8, intensity@8.
            let p = align_period(opt.period, effect_period);
            b[1] = 0xFF;
            b[6..8].copy_from_slice(&p.to_be_bytes());
            b[8] = intensity;
        }
        0x04 => {
            // Wave: start RGB, stop RGB, period LSB@6, direction@7, intensity@8, period MSB@9.
            let p = align_period(opt.period, effect_period);
            b[0..3].copy_from_slice(&rgb);
            b[3..6].copy_from_slice(&rgb2);
            b[6] = (p & 0xFF) as u8;
            b[7] = opt.direction;
            b[8] = intensity;
            b[9] = (p >> 8) as u8;
        }
        0x16 => {
            // Wave configurable saturation: saturation@1, period@6..8, intensity@8, direction@9.
            let p = align_period(opt.period, effect_period);
            b[1] = 0xFF;
            b[6..8].copy_from_slice(&p.to_be_bytes());
            b[8] = intensity;
            b[9] = opt.direction;
        }
        0x0A => {
            // Breathe: RGB, period@3..5 (BE), waveform@5, intensity@6.
            let p = opt.period.max(1);
            b[0..3].copy_from_slice(&rgb);
            b[3..5].copy_from_slice(&p.to_be_bytes());
            b[5] = opt.waveform;
            b[6] = intensity;
        }
        0x05 => {
            // Starlight: sky RGB + star RGB.
            b[0..3].copy_from_slice(&rgb);
            b[3..6].copy_from_slice(&rgb2);
        }
        0x0B => {
            // Ripple: RGB + period@4..6 (BE).
            let p = opt.period.max(1);
            b[0..3].copy_from_slice(&rgb);
            b[4..6].copy_from_slice(&p.to_be_bytes());
        }
        0x17 => {
            // Ripple configurable saturation: RGB, saturation@3, skip@4, period@6..8.
            let p = opt.period.max(1);
            b[0..3].copy_from_slice(&rgb);
            b[3] = 0xFF;
            b[6..8].copy_from_slice(&p.to_be_bytes());
        }
        _ => {
            // Неизвестный эффект: просто цвета в первые байты, остальное нули.
            b[0..3].copy_from_slice(&rgb);
        }
    }
    b
}

/// Итоговый период эффекта с учётом требования кратности шагу устройства
/// (для cycle/wave в 0x8070/0x8071).
pub fn effective_period(mode: Mode, requested: u16, unit: u16) -> u16 {
    match mode {
        Mode::Cycle | Mode::Wave => align_period(requested.max(1), unit),
        _ => requested.max(1),
    }
}

/// Для cycle/wave спецификация требует, чтобы период был кратен
/// «effect period unit» из getInfo; для остальных эффектов период не трогаем.
fn align_period(period: u16, unit: u16) -> u16 {
    let period = period.max(1);
    if unit == 0 || unit > 1000 {
        return period;
    }
    let k = ((period as u32 + (unit as u32) / 2) / unit as u32).max(1);
    (k * unit as u32).min(u16::MAX as u32) as u16
}

/// Разбор цвета: "#rrggbb", "rrggbb", "rgb-имя", "r,g,b".
pub fn parse_color(s: &str) -> Result<u32, String> {
    let t = s.trim().to_lowercase();
    let named = match t.as_str() {
        "white" | "белый" => Some(0xFFFFFF),
        "black" | "чёрный" | "черный" => Some(0x000000),
        "red" | "красный" => Some(0xFF0000),
        "green" | "зелёный" | "зеленый" => Some(0x00FF00),
        "blue" | "синий" => Some(0x0000FF),
        "yellow" | "жёлтый" | "желтый" => Some(0xFFFF00),
        "cyan" | "голубой" => Some(0x00FFFF),
        "magenta" | "пурпурный" => Some(0xFF00FF),
        "orange" | "оранжевый" => Some(0xFF8000),
        "purple" | "фиолетовый" => Some(0x8000FF),
        "pink" | "розовый" => Some(0xFF4080),
        _ => None,
    };
    if let Some(v) = named {
        return Ok(v);
    }
    if t.contains(',') {
        let parts: Vec<&str> = t.split(',').collect();
        if parts.len() != 3 {
            return Err(format!("неверный цвет '{s}': нужно r,g,b"));
        }
        let mut vals = [0u32; 3];
        for (i, p) in parts.iter().enumerate() {
            vals[i] = p
                .trim()
                .parse::<u32>()
                .map_err(|_| format!("неверный цвет '{s}'"))?;
            if vals[i] > 255 {
                return Err(format!("неверный цвет '{s}': компоненты 0..255"));
            }
        }
        return Ok((vals[0] << 16) | (vals[1] << 8) | vals[2]);
    }
    let hex = t.trim_start_matches('#').trim_start_matches("0x");
    let expanded = if hex.len() == 3 {
        hex.chars().flat_map(|c| [c, c]).collect::<String>()
    } else {
        hex.to_string()
    };
    if expanded.len() != 6 || !expanded.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("неверный цвет '{s}': ожидается #rrggbb"));
    }
    u32::from_str_radix(&expanded, 16).map_err(|_| format!("неверный цвет '{s}'"))
}

pub fn format_color(v: u32) -> String {
    format!("#{:06x}", v & 0xFFFFFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors() {
        assert_eq!(parse_color("#ff0000").unwrap(), 0xFF0000);
        assert_eq!(parse_color("00ff00").unwrap(), 0x00FF00);
        assert_eq!(parse_color("f0a").unwrap(), 0xFF00AA);
        assert_eq!(parse_color("red").unwrap(), 0xFF0000);
        assert_eq!(parse_color("10,20,30").unwrap(), 0x0A141E);
        assert!(parse_color("#12345").is_err());
        assert!(parse_color("256,0,0").is_err());
    }

    #[test]
    fn static_params() {
        let opt = EffectOptions {
            color: 0x112233,
            ..Default::default()
        };
        let p = build_params(0x01, &opt, 0);
        assert_eq!(&p[..4], &[0x11, 0x22, 0x33, 0x02]);
    }

    #[test]
    fn breathe_params() {
        let opt = EffectOptions {
            color: 0xAABBCC,
            period: 3000,
            intensity: 80,
            ..Default::default()
        };
        let p = build_params(0x0A, &opt, 0);
        assert_eq!(&p[..7], &[0xAA, 0xBB, 0xCC, 0x0B, 0xB8, 0x00, 80]);
    }

    #[test]
    fn cycle_params_align() {
        let opt = EffectOptions {
            period: 5000,
            intensity: 90,
            ..Default::default()
        };
        // Шаг 30 мс: 5000 -> 5010 (167*30).
        let p = build_params(0x03, &opt, 30);
        assert_eq!(u16::from_be_bytes([p[5], p[6]]), 5010);
        assert_eq!(p[7], 90);
    }

    #[test]
    fn wave_split_period() {
        let opt = EffectOptions {
            color: 0xFF0000,
            color2: 0x0000FF,
            period: 1000,
            intensity: 100,
            direction: 2,
            waveform: 0,
        };
        let p = build_params(0x04, &opt, 0);
        assert_eq!(&p[..6], &[0xFF, 0, 0, 0, 0, 0xFF]);
        assert_eq!(p[6], 0xE8); // LSB
        assert_eq!(p[7], 2);
        assert_eq!(p[8], 100);
        assert_eq!(p[9], 0x03); // MSB
        assert_eq!(u16::from_be_bytes([p[9], p[6]]), 1000);
    }

    #[test]
    fn zones_resolve() {
        let l = Lighting {
            kind: RgbKind::ColorLed,
            feature_index: 5,
            version: 4,
            zones: vec![
                Zone {
                    index: 0,
                    location_name: "primary".into(),
                    persist_caps: 0,
                    effects: vec![],
                    current: None,
                },
                Zone {
                    index: 1,
                    location_name: "logo".into(),
                    persist_caps: 0,
                    effects: vec![],
                    current: None,
                },
            ],
        };
        assert_eq!(resolve_zones(&l, "all").unwrap(), vec![0, 1]);
        assert_eq!(resolve_zones(&l, "logo").unwrap(), vec![1]);
        assert_eq!(resolve_zones(&l, "1").unwrap(), vec![1]);
        assert!(resolve_zones(&l, "right").is_err());
    }
}
