//! DPI (0x2201), частота опроса (0x8060 / 0x8061) и яркость (0x8040).

use crate::hidpp::{HidppDevice, HidppError};

// ---------------------------------------------------------------------------
// DPI — feature 0x2201 adjustableDpi
//   fn0 getSensorCount() -> [count]
//   fn1 getSensorDpiList(sensor) -> [sensor, dpi(u16 BE) x7 ...]
//   fn2 getSensorDpi(sensor) -> [sensor, current(u16 BE), default(u16 BE)]
//   fn3 setSensorDpi(sensor, dpi(u16 BE))
// ---------------------------------------------------------------------------

/// Разбирает ответ getSensorDpiList (полезная нагрузка 16 байт).
/// Слова DPI: 7 штук BE начиная с байта 1. 0x0000 — терминатор.
/// Слово с тремя старшими битами 0b111 — маркер шага: [min, 0xE000|step, max].
pub fn parse_dpi_words(r: &[u8; 16]) -> Vec<u16> {
    let mut words = Vec::new();
    for i in 0..7 {
        let o = 1 + i * 2;
        if o + 1 >= 16 {
            break;
        }
        let w = u16::from_be_bytes([r[o], r[o + 1]]);
        if w == 0 {
            break;
        }
        words.push(w);
    }

    let mut vals: Vec<u16> = Vec::new();
    let mut i = 0usize;
    while i < words.len() {
        let w = words[i];
        let is_marker = (w & 0xE000) == 0xE000;
        if is_marker && !vals.is_empty() && i + 1 < words.len() {
            let step = w & 0x1FFF;
            let start = *vals.last().unwrap();
            let end = words[i + 1];
            vals.pop();
            if step == 0 || end < start {
                vals.push(start);
                vals.push(end);
            } else {
                let mut v = start;
                loop {
                    vals.push(v);
                    if v >= end || end - v < step {
                        break;
                    }
                    v += step;
                }
                // Конец диапазона сохраняем, даже если он не кратен шагу.
                if *vals.last().unwrap() != end {
                    vals.push(end);
                }
            }
            i += 2;
        } else {
            // Одиночный маркер без пары — просто игнорируем как значение.
            if !is_marker {
                vals.push(w);
            }
            i += 1;
        }
    }
    vals.sort_unstable();
    vals.dedup();
    vals
}

pub fn dpi_sensor_count(dev: &mut HidppDevice) -> Result<u8, HidppError> {
    let fi = dev
        .dpi
        .ok_or_else(|| HidppError::Protocol("нет фичи 0x2201".into()))?
        .index;
    Ok(dev.call(fi, 0, &[])?[0])
}

pub fn dpi_list(dev: &mut HidppDevice, sensor: u8) -> Result<Vec<u16>, HidppError> {
    let fi = dev
        .dpi
        .ok_or_else(|| HidppError::Protocol("нет фичи 0x2201".into()))?
        .index;
    let r = dev.call(fi, 1, &[sensor, 0, 0])?;
    Ok(parse_dpi_words(&r))
}

/// Возвращает (текущее DPI, DPI по умолчанию (0 если прошивка не сообщает)).
pub fn dpi_get(dev: &mut HidppDevice, sensor: u8) -> Result<(u16, u16), HidppError> {
    let fi = dev
        .dpi
        .ok_or_else(|| HidppError::Protocol("нет фичи 0x2201".into()))?
        .index;
    let r = dev.call(fi, 2, &[sensor, 0, 0])?;
    let current = u16::from_be_bytes([r[1], r[2]]);
    let default = u16::from_be_bytes([r[3], r[4]]);
    Ok((current, default))
}

pub fn dpi_set(dev: &mut HidppDevice, sensor: u8, dpi: u16) -> Result<(), HidppError> {
    let fi = dev
        .dpi
        .ok_or_else(|| HidppError::Protocol("нет фичи 0x2201".into()))?
        .index;
    dev.call(fi, 3, &[sensor, (dpi >> 8) as u8, dpi as u8])?;
    Ok(())
}

/// Компактное представление списка DPI: диапазон, шаг, либо перечисление.
pub fn format_dpi_list(vals: &[u16]) -> String {
    if vals.is_empty() {
        return "не сообщается".into();
    }
    if vals.len() == 1 {
        return format!("{}", vals[0]);
    }
    let mut step = None;
    let mut arithmetic = true;
    for w in vals.windows(2) {
        let d = w[1].wrapping_sub(w[0]);
        match step {
            None => step = Some(d),
            Some(s) if s != d => {
                arithmetic = false;
                break;
            }
            _ => {}
        }
    }
    if arithmetic {
        let s = step.unwrap_or(0);
        if vals.len() <= 12 {
            return format!(
                "{} ({} значений, шаг {})",
                vals.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", "),
                vals.len(),
                s
            );
        }
        return format!(
            "{}..{} ({} значений, шаг {})",
            vals[0],
            vals[vals.len() - 1],
            vals.len(),
            s
        );
    }
    if vals.len() <= 24 {
        vals.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")
    } else {
        format!(
            "{}..{} ({} значений, произвольный набор)",
            vals[0],
            vals[vals.len() - 1],
            vals.len()
        )
    }
}

// ---------------------------------------------------------------------------
// Частота опроса
//   0x8060 adjustableReportRate (старый):
//     fn0 getReportRateList -> [mask] (бит n = интервал n+1 мс)
//     fn1 getReportRate -> [interval_ms]
//     fn2 setReportRate(interval_ms)
//   0x8061 extendedAdjustableReportRate (новый):
//     fn0 getDeviceCapabilities(conn) -> [?, mask]  conn: 0 wired, 1 gaming wireless
//     fn1 getActualReportRateList() -> [?, mask]    бит 0=125Гц ... бит 6=8000Гц
//     fn2 getReportRate(conn) -> [enum 0..6]
//     fn3 setReportRate(enum)
// ---------------------------------------------------------------------------

pub const EXT_RATES_HZ: [u32; 7] = [125, 250, 500, 1000, 2000, 4000, 8000];

#[derive(Clone, Debug)]
pub struct RateInfo {
    pub extended: bool,
    pub current_hz: u32,
    pub supported: Vec<(u8, u32)>,
}

impl RateInfo {
    pub fn supported_text(&self) -> String {
        if self.supported.is_empty() {
            "не сообщается".into()
        } else {
            self.supported
                .iter()
                .map(|(_, hz)| format!("{hz} Гц"))
                .collect::<Vec<_>>()
                .join(", ")
        }
    }
}

pub fn rate_read(dev: &mut HidppDevice) -> Result<Option<RateInfo>, HidppError> {
    let conn: u8 = if dev.device_index == 0xFF { 0 } else { 1 };
    if let Some(f) = dev.rate_ext {
        let r = dev.call(f.index, 1, &[])?;
        let mask = r[1];
        let r2 = dev.call(f.index, 2, &[conn, 0, 0])?;
        let cur = r2[0];
        let supported: Vec<(u8, u32)> = (0..7u8)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| (i, EXT_RATES_HZ[i as usize]))
            .collect();
        let current_hz = EXT_RATES_HZ.get(cur as usize).copied().unwrap_or(0);
        return Ok(Some(RateInfo {
            extended: true,
            current_hz,
            supported,
        }));
    }
    if let Some(f) = dev.rate_basic {
        let r = dev.call(f.index, 0, &[])?;
        let mask = r[0];
        let r2 = dev.call(f.index, 1, &[])?;
        let interval = r2[0];
        let mut supported = Vec::new();
        for ms in 1..=8u8 {
            if mask & (1 << (ms - 1)) != 0 {
                supported.push((ms, 1000 / ms as u32));
            }
        }
        let current_hz = if (1..=8).contains(&interval) {
            1000 / interval as u32
        } else {
            0
        };
        return Ok(Some(RateInfo {
            extended: false,
            current_hz,
            supported,
        }));
    }
    Ok(None)
}

// ---------------------------------------------------------------------------
// Режим onboard/host — feature 0x8100 onboardProfiles
//   fn1 setOnboardMode([mode])   mode 1 = onboard, 2 = host
//   fn2 isOnboardMode() -> [mode]
//
// В onboard-режиме частота опроса (0x8060/0x8061) хранится в профиле
// устройства, поэтому запись частоты без перехода в host-режим либо
// отклоняется (INVALID_ARGUMENT), либо сбрасывается при возврате в onboard.
// ---------------------------------------------------------------------------

pub fn onboard_mode_get(dev: &mut HidppDevice) -> Option<Result<u8, HidppError>> {
    let fi = dev.onboard_profiles?.index;
    Some(dev.call(fi, 2, &[]).map(|r| r[0]))
}

pub fn onboard_mode_set(dev: &mut HidppDevice, mode: u8) -> Result<u8, String> {
    let fi = dev
        .onboard_profiles
        .ok_or_else(|| {
            "устройство не поддерживает режим onboard/host (нет фичи 0x8100)".to_string()
        })?
        .index;
    dev.call(fi, 1, &[mode, 0, 0])
        .map_err(|e| format!("0x8100 setOnboardMode({mode}): {e}"))?;
    let now = dev
        .call(fi, 2, &[])
        .map(|r| r[0])
        .map_err(|e| format!("0x8100 isOnboardMode: {e}"))?;
    Ok(now)
}

pub fn onboard_mode_name(mode: u8) -> &'static str {
    match mode {
        1 => "onboard (настройки из встроенного профиля мыши)",
        2 => "host (настройки задаёт компьютер/программа)",
        _ => "неизвестный режим",
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RateSetOutcome {
    pub old_hz: u32,
    pub new_hz: u32,
    /// Пришлось включить host-режим (0x8100); устройство осталось в нём.
    pub host_mode_forced: bool,
}

/// Устанавливает частоту опроса в Гц.
///
/// Сначала пробует записать напрямую (так работает, если мышь уже в
/// host-режиме или не имеет 0x8100). Если мышь в onboard-режиме и запись
/// отклонена/не применилась, переключает её в host-режим (0x8100 fn1 [0x02])
/// и оставляет в нём: при возврате в onboard частота снова берётся из профиля.
pub fn rate_set(dev: &mut HidppDevice, hz: u32) -> Result<RateSetOutcome, String> {
    let info = rate_read(dev)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "устройство не поддерживает управление частотой опроса".to_string())?;
    let raw = info
        .supported
        .iter()
        .find(|(_, h)| *h == hz)
        .map(|(r, _)| *r)
        .ok_or_else(|| {
            format!(
                "частота {hz} Гц не поддерживается. Доступно: {}",
                info.supported_text()
            )
        })?;
    let old = info.current_hz;
    if old == hz {
        return Ok(RateSetOutcome {
            old_hz: old,
            new_hz: old,
            host_mode_forced: false,
        });
    }

    let set_idx = if info.extended {
        dev.rate_ext.unwrap().index
    } else {
        dev.rate_basic.unwrap().index
    };
    let set_fn = if info.extended { 3u8 } else { 2u8 };
    let write = |dev: &mut HidppDevice| dev.call(set_idx, set_fn, &[raw, 0, 0]);
    let read_hz = |dev: &mut HidppDevice| -> Result<u32, String> {
        rate_read(dev)
            .map_err(|e| format!("не удалось перечитать частоту: {e}"))
            .map(|i| i.map(|i| i.current_hz).unwrap_or(0))
    };

    // 1. Прямая попытка.
    let direct_err = match write(dev) {
        Ok(_) => {
            let after = read_hz(dev)?;
            if after == hz {
                return Ok(RateSetOutcome {
                    old_hz: old,
                    new_hz: after,
                    host_mode_forced: false,
                });
            }
            format!("устройство приняло команду, но частота осталась {after} Гц (ожидали {hz})")
        }
        Err(e) => match e {
            HidppError::Device(_) | HidppError::Device10(_) => e.to_string(),
            other => return Err(other.to_string()),
        },
    };

    // 2. Если есть 0x8100 и мышь не в host-режиме — переключаем и повторяем.
    let Some(op) = dev.onboard_profiles else {
        return Err(direct_err);
    };
    let mode = dev
        .call(op.index, 2, &[])
        .map_err(|e| format!("0x8100 isOnboardMode: {e}"))?[0];
    if mode == 2 {
        // Уже host-режим — значит, причина не в нём.
        return Err(direct_err);
    }
    dev.call(op.index, 1, &[0x02, 0, 0])
        .map_err(|e| format!("не удалось переключить мышь в host-режим (0x8100): {e}"))?;

    let result = (|| -> Result<u32, String> {
        write(dev).map_err(|e| e.to_string())?;
        let after = read_hz(dev)?;
        if after != hz {
            return Err(format!(
                "в host-режиме устройство приняло команду, но частота осталась {after} Гц (ожидали {hz})"
            ));
        }
        Ok(after)
    })();
    match result {
        Ok(after) => Ok(RateSetOutcome {
            old_hz: old,
            new_hz: after,
            host_mode_forced: true,
        }),
        Err(e) => {
            // Частота не установилась — возвращаем исходный режим.
            match dev.call(op.index, 1, &[mode, 0, 0]) {
                Ok(_) => Err(format!("{e} (режим 0x8100 возвращён в {mode})")),
                Err(re) => Err(format!("{e}; не удалось вернуть режим 0x8100={mode}: {re}")),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Яркость — feature 0x8040 brightnessControl
//   fn0 getInfo() -> [max(2), stepsLo, caps, min(2), stepsHi]
//   fn1 getBrightness() -> [brightness(2)]
//   fn2 setBrightness(brightness(2))
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct BrightnessRange {
    pub min: u16,
    pub max: u16,
    pub steps: u16,
}

pub fn brightness_info(dev: &mut HidppDevice) -> Result<Option<BrightnessRange>, HidppError> {
    let Some(f) = dev.brightness else {
        return Ok(None);
    };
    let r = dev.call(f.index, 0, &[])?;
    let max = u16::from_be_bytes([r[0], r[1]]);
    let min = u16::from_be_bytes([r[4], r[5]]);
    let steps = u16::from_be_bytes([r[6], r[2]]);
    Ok(Some(BrightnessRange { min, max, steps }))
}

pub fn brightness_get(dev: &mut HidppDevice) -> Result<u16, HidppError> {
    let fi = dev
        .brightness
        .ok_or_else(|| HidppError::Protocol("нет фичи 0x8040".into()))?
        .index;
    let r = dev.call(fi, 1, &[])?;
    Ok(u16::from_be_bytes([r[0], r[1]]))
}

pub fn brightness_set(dev: &mut HidppDevice, value: u16) -> Result<(), HidppError> {
    let fi = dev
        .brightness
        .ok_or_else(|| HidppError::Protocol("нет фичи 0x8040".into()))?
        .index;
    dev.call(fi, 2, &[(value >> 8) as u8, value as u8, 0])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(words: &[u16]) -> [u8; 16] {
        let mut r = [0u8; 16];
        for (i, w) in words.iter().enumerate() {
            r[1 + i * 2] = (w >> 8) as u8;
            r[1 + i * 2 + 1] = *w as u8;
        }
        r
    }

    #[test]
    fn discrete_dpi_list() {
        let r = payload(&[400, 800, 1600, 3200, 6400, 0]);
        assert_eq!(parse_dpi_words(&r), vec![400, 800, 1600, 3200, 6400]);
    }

    #[test]
    fn range_dpi_list() {
        // 200..1000 шаг 100, диапазон кодируется [200, 0xE064, 1000].
        let r = payload(&[200, 0xE064, 1000, 0]);
        assert_eq!(
            parse_dpi_words(&r),
            vec![200, 300, 400, 500, 600, 700, 800, 900, 1000]
        );
    }

    #[test]
    fn range_with_offstep_end() {
        let r = payload(&[800, 0xE032, 2300, 0]); // шаг 50, конец 2300 (не кратен)
        let v = parse_dpi_words(&r);
        assert_eq!(v.first(), Some(&800));
        assert_eq!(v.last(), Some(&2300));
        assert!(v.contains(&2250));
        assert!(!v.contains(&2350));
    }

    #[test]
    fn full_seven_words_no_terminator() {
        let r = payload(&[100, 200, 300, 400, 500, 600, 700]);
        assert_eq!(parse_dpi_words(&r).len(), 7);
    }
}
