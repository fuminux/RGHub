//! Мост между GUI и HID++-ядром RGHub.
//!
//! Держит открытые HID++-устройства, отдаёт фронтенду JSON-описание
//! устройства (подсветка, DPI, частота опроса, режим, яркость) и выполняет
//! операции записи с проверкой прочитанного значения.

use rghub::features::{
    brightness_get, brightness_info, brightness_set, dpi_get, dpi_list, dpi_sensor_count, dpi_set,
    format_dpi_list, onboard_mode_get, onboard_mode_name, onboard_mode_set, rate_read, rate_set,
    RateInfo,
};
use rghub::hidpp::{discover, kind_name, HidppDevice};
use rghub::lighting::{
    build_params, effective_period, effect_id_name, format_color, parse_color, CurrentEffect,
    EffectOptions, Lighting, Mode, RgbKind,
};
use rghub::onboard::{
    onboard_button_reset_slot, onboard_button_write, onboard_buttons_read, onboard_dpi_read,
    onboard_dpi_write, ButtonBinding, ButtonsConfig, DpiButtonAction, DpiStages,
};
use crate::dpi_watch::{DpiStageState, DpiWatchTarget, SpyAction};
use serde_json::{json, Map, Value};

/// Стабильный ключ устройства: VID:PID:слот HID++ (0xFF — напрямую).
pub fn device_key(d: &HidppDevice) -> String {
    format!("{:04x}:{:04x}:{:02x}", d.vid, d.pid, d.device_index)
}

fn display_name(d: &HidppDevice) -> String {
    if d.name.is_empty() {
        "<без имени>".into()
    } else {
        d.name.clone()
    }
}

fn caps_text(d: &HidppDevice) -> Vec<&'static str> {
    let mut c = Vec::new();
    if d.dpi.is_some() {
        c.push("DPI");
    }
    if d.rgb.is_some() {
        c.push("Свет 0x8071");
    }
    if d.color_led.is_some() {
        c.push("Свет 0x8070");
    }
    if d.brightness.is_some() {
        c.push("Яркость");
    }
    if d.rate_ext.is_some() {
        c.push("Частота 0x8061");
    } else if d.rate_basic.is_some() {
        c.push("Частота 0x8060");
    }
    if d.onboard_profiles.is_some() {
        c.push("Режим 0x8100");
    }
    c
}

fn summary(i: usize, d: &HidppDevice) -> Value {
    json!({
        "index": i,
        "key": device_key(d),
        "name": display_name(d),
        "kind": kind_name(d.kind),
        "isMouse": d.is_mouse(),
        "connection": if d.device_index == 0xFF { "USB".to_string() } else { format!("ресивер · слот {}", d.device_index) },
        "vidpid": format!("{:04x}:{:04x}", d.vid, d.pid),
        "caps": caps_text(d),
    })
}

fn mode_from_effect(id: u16) -> Option<Mode> {
    match id {
        0x00 => Some(Mode::Off),
        0x01 => Some(Mode::Static),
        0x02 | 0x0A => Some(Mode::Breathe),
        0x03 | 0x15 => Some(Mode::Cycle),
        0x04 | 0x16 => Some(Mode::Wave),
        _ => None,
    }
}

fn mode_label(mode: Mode) -> &'static str {
    match mode {
        Mode::Off => "Выкл",
        Mode::Static => "Статика",
        Mode::Breathe => "Дыхание",
        Mode::Cycle => "Цикл",
        Mode::Wave => "Волна",
    }
}

fn zone_title(loc: &str) -> (String, String) {
    match loc {
        "primary" => ("Основная зона".into(), "Основной световой блок".into()),
        "logo" => ("Логотип".into(), "Подсветка логотипа".into()),
        "left" => ("Левый край".into(), "Левая зона подсветки".into()),
        "right" => ("Правый край".into(), "Правая зона подсветки".into()),
        "combined" => ("Общая подсветка".into(), "Совмещённая зона".into()),
        other => (format!("Зона {other}"), "Дополнительная зона".into()),
    }
}

fn color_of(b: &[u8; 10], off: usize) -> String {
    format_color(u32::from_be_bytes([0, b[off], b[off + 1], b[off + 2]]))
}

fn current_json(c: &CurrentEffect, zone: &rghub::lighting::Zone) -> Value {
    let mut m = Map::new();
    m.insert("effectId".into(), json!(format!("0x{:02X}", c.effect_id)));
    m.insert("text".into(), json!(c.describe()));
    m.insert("mode".into(), match mode_from_effect(c.effect_id) {
        Some(mode) => json!(mode.name()),
        None => Value::Null,
    });
    let b = &c.params;
    match c.effect_id {
        0x01 => {
            m.insert("color".into(), json!(color_of(b, 0)));
        }
        0x02 => {
            m.insert("color".into(), json!(color_of(b, 0)));
            m.insert("period".into(), json!(b[3] as u16));
        }
        0x0A => {
            m.insert("color".into(), json!(color_of(b, 0)));
            m.insert("period".into(), json!(u16::from_be_bytes([b[3], b[4]])));
            m.insert("waveform".into(), json!(b[5]));
            m.insert("intensity".into(), json!(b[6]));
        }
        0x03 => {
            m.insert("period".into(), json!(u16::from_be_bytes([b[5], b[6]])));
            m.insert("intensity".into(), json!(b[7]));
        }
        0x15 => {
            m.insert("period".into(), json!(u16::from_be_bytes([b[6], b[7]])));
            m.insert("intensity".into(), json!(b[8]));
        }
        0x04 => {
            m.insert("color".into(), json!(color_of(b, 0)));
            m.insert("color2".into(), json!(color_of(b, 3)));
            m.insert("period".into(), json!(u16::from_be_bytes([b[9], b[6]])));
            m.insert("direction".into(), json!(b[7]));
            m.insert("intensity".into(), json!(b[8]));
        }
        0x16 => {
            m.insert("period".into(), json!(u16::from_be_bytes([b[6], b[7]])));
            m.insert("intensity".into(), json!(b[8]));
            m.insert("direction".into(), json!(b[9]));
        }
        _ => {}
    }
    let _ = zone;
    Value::Object(m)
}

/// JSON-описание движка подсветки и всех его зон.
pub fn lighting_json(l: &Lighting) -> Value {
    let zones: Vec<Value> = l
        .zones
        .iter()
        .map(|z| {
            let (title, subtitle) = zone_title(&z.location_name);
            let modes: Vec<Value> = [Mode::Off, Mode::Static, Mode::Breathe, Mode::Cycle, Mode::Wave]
                .iter()
                .map(|m| {
                    json!({
                        "id": m.name(),
                        "label": mode_label(*m),
                        "supported": z.find_for_mode(*m).is_some(),
                        "unit": z.find_for_mode(*m).map(|e| e.period).unwrap_or(0),
                    })
                })
                .collect();
            let effects: Vec<Value> = z
                .effects
                .iter()
                .map(|e| {
                    json!({
                        "name": effect_id_name(e.id),
                        "index": e.index,
                        "id": format!("0x{:02X}", e.id),
                        "unit": e.period,
                    })
                })
                .collect();
            let current = z.current.as_ref().map(|c| current_json(c, z));
            let persist = l.kind == RgbKind::RgbEffects || z.persist_caps != 0;
            json!({
                "index": z.index,
                "location": z.location_name,
                "title": title,
                "subtitle": subtitle,
                "persist": persist,
                "modes": modes,
                "effects": effects,
                "current": current,
            })
        })
        .collect();
    json!({
        "kind": if l.kind == RgbKind::ColorLed { "0x8070" } else { "0x8071" },
        "kindName": l.kind.feature_name(),
        "version": l.version,
        "zones": zones,
    })
}

fn dpi_json(sensor: u8, sensors: u8, current: u16, default: u16, supported: &[u16]) -> Value {
    json!({
        "sensor": sensor,
        "sensors": sensors,
        "current": current,
        "default": default,
        "supported": supported,
        "supportedText": format_dpi_list(supported),
    })
}

fn dpi_stages_json(s: &DpiStages) -> Value {
    json!({
        "supported": s.supported,
        "writable": s.writable,
        "profileSector": s.profile_sector,
        "profileIndex": s.profile_index,
        "profileCount": s.profile_count,
        "usesFactory": s.uses_factory,
        "stages": s.stages,
        "defaultIndex": s.default_index,
        "shiftIndex": s.shift_index,
        "note": s.note,
    })
}

fn button_binding_json(b: ButtonBinding) -> Value {
    match b {
        ButtonBinding::Disabled => json!({"kind": "disabled"}),
        ButtonBinding::Mouse(mask) => json!({"kind": "mouse", "mask": mask}),
        ButtonBinding::Key { modifiers, usage } => {
            json!({"kind": "key", "modifiers": modifiers, "usage": usage})
        }
        ButtonBinding::Consumer(usage) => json!({"kind": "consumer", "usage": usage}),
        ButtonBinding::Special { code, rsv, data } => {
            json!({"kind": "special", "code": code, "rsv": rsv, "data": data})
        }
        ButtonBinding::Raw(raw) => json!({"kind": "raw", "bytes": raw}),
    }
}

fn parse_button_binding(v: &Value) -> Result<ButtonBinding, String> {
    let kind = v
        .get("kind")
        .and_then(Value::as_str)
        .ok_or_else(|| "Не указан тип привязки кнопки".to_string())?;
    match kind {
        "disabled" => Ok(ButtonBinding::Disabled),
        "mouse" => {
            let mask = v
                .get("mask")
                .and_then(Value::as_u64)
                .and_then(|n| u16::try_from(n).ok())
                .filter(|&m| m != 0)
                .ok_or_else(|| "Некорректная маска кнопки мыши".to_string())?;
            Ok(ButtonBinding::Mouse(mask))
        }
        "key" => {
            let modifiers = v
                .get("modifiers")
                .and_then(Value::as_u64)
                .unwrap_or(0) as u8;
            let usage = v
                .get("usage")
                .and_then(Value::as_u64)
                .and_then(|n| u8::try_from(n).ok())
                .filter(|&u| u != 0)
                .ok_or_else(|| "Не указан код клавиши".to_string())?;
            Ok(ButtonBinding::Key { modifiers, usage })
        }
        "consumer" => {
            let usage = v
                .get("usage")
                .and_then(Value::as_u64)
                .and_then(|n| u16::try_from(n).ok())
                .filter(|&u| u != 0)
                .ok_or_else(|| "Некорректный код медиа-клавиши".to_string())?;
            Ok(ButtonBinding::Consumer(usage))
        }
        "special" => {
            let code = v
                .get("code")
                .and_then(Value::as_u64)
                .and_then(|n| u8::try_from(n).ok())
                .filter(|&c| c != 0)
                .ok_or_else(|| "Некорректный код спецфункции".to_string())?;
            let rsv = v.get("rsv").and_then(Value::as_u64).unwrap_or(0) as u8;
            let data = v.get("data").and_then(Value::as_u64).unwrap_or(0) as u8;
            Ok(ButtonBinding::Special { code, rsv, data })
        }
        other => Err(format!("Неизвестный тип привязки: {other}")),
    }
}

fn buttons_json(cfg: &ButtonsConfig) -> Value {
    let slots: Vec<Value> = cfg
        .slots
        .iter()
        .map(|s| {
            let factory = s
                .factory_raw
                .map(|r| button_binding_json(ButtonBinding::decode(r)));
            let is_default = s.factory_raw.is_some_and(|fr| {
                if fr == s.raw {
                    return true;
                }
                ButtonBinding::decode(fr) == s.binding
                    || matches!(
                        (ButtonBinding::decode(fr), s.binding),
                        (
                            ButtonBinding::Special { code: a, .. },
                            ButtonBinding::Special { code: b, .. }
                        ) if a == b
                    )
            });
            json!({
                "slot": s.slot,
                "label": s.label,
                "binding": button_binding_json(s.binding),
                "factory": factory,
                "isDefault": is_default,
            })
        })
        .collect();
    json!({
        "supported": cfg.supported,
        "writable": cfg.writable,
        "profileSector": cfg.profile_sector,
        "profileIndex": cfg.profile_index,
        "buttonCount": cfg.button_count,
        "usesFactory": cfg.uses_factory,
        "slots": slots,
        "note": cfg.note,
    })
}

fn rate_json(info: &RateInfo) -> Value {
    json!({
        "currentHz": info.current_hz,
        "extended": info.extended,
        "feature": if info.extended { "0x8061" } else { "0x8060" },
        "supported": info.supported.iter().map(|(raw, hz)| json!({"raw": raw, "hz": hz})).collect::<Vec<_>>(),
        "supportedText": info.supported_text(),
    })
}

fn mode_json(mode: u8) -> Value {
    let id = match mode {
        1 => "onboard",
        2 => "host",
        _ => "unknown",
    };
    json!({"code": mode, "id": id, "text": onboard_mode_name(mode)})
}

fn mode_title(mode: u8) -> &'static str {
    match mode {
        1 => "onboard (из профиля мыши)",
        2 => "host (настройки программы)",
        _ => "неизвестный",
    }
}

pub struct Backend {
    devices: Vec<HidppDevice>,
    selected: Option<usize>,
}

impl Backend {
    pub fn new() -> Self {
        Backend {
            devices: Vec::new(),
            selected: None,
        }
    }

    pub fn selected_key(&self) -> Option<String> {
        self.selected.and_then(|i| self.devices.get(i).map(device_key))
    }

    /// Читает текущие живые значения DPI и частоты опроса (для сохранения базового состояния
    /// рабочего стола перед входом в игровой пресет).
    pub fn current_dpi_and_rate(&mut self, key: &str) -> (Option<u16>, Option<u32>) {
        let Some(idx) = self.devices.iter().position(|d| device_key(d) == key) else {
            return (None, None);
        };
        let dev = &mut self.devices[idx];
        let dpi = if dev.dpi.is_some() {
            dpi_get(dev, 0).ok().map(|(cur, _)| cur)
        } else {
            None
        };
        let rate = rate_read(dev).ok().flatten().map(|info| info.current_hz);
        (dpi, rate)
    }

    /// Быстро (без записи во флеш 0x8100) применяет DPI и, при необходимости, частоту опроса.
    /// Возвращает `(фактический_dpi, dpi_json_update, rate_json_update, mode_json_update)`.
    pub fn apply_dpi_and_rate_live(
        &mut self,
        key: &str,
        want_dpi: Option<u16>,
        want_rate_hz: Option<u32>,
    ) -> Result<(Option<u16>, Option<Value>, Option<Value>, Option<Value>), String> {
        let idx = self.locate(key)?;
        let dev = &mut self.devices[idx];
        let mut applied_dpi = None;
        let mut dpi_out = None;
        let mut rate_out = None;
        let mut mode_out = None;

        if let Some(target_raw) = want_dpi {
            if dev.dpi.is_some() {
                let sensors = dpi_sensor_count(dev).unwrap_or(1);
                let supported = dpi_list(dev, 0).unwrap_or_default();
                let target = if supported.is_empty() || supported.contains(&target_raw) {
                    target_raw
                } else {
                    supported
                        .iter()
                        .copied()
                        .min_by_key(|&v| v.abs_diff(target_raw))
                        .unwrap_or(target_raw)
                };
                let (cur, def) = dpi_get(dev, 0)
                    .map_err(|e| format!("Не удалось прочитать DPI: {e}"))?;
                let now = if cur != target {
                    dpi_set(dev, 0, target)
                        .map_err(|e| format!("Не удалось установить DPI: {e}"))?;
                    dpi_get(dev, 0).map(|(v, _)| v).unwrap_or(target)
                } else {
                    cur
                };
                applied_dpi = Some(now);
                dpi_out = Some(dpi_json(0, sensors, now, def, &supported));
            }
        }

        if let Some(target_hz) = want_rate_hz {
            if let Ok(Some(cur_info)) = rate_read(dev) {
                if cur_info.current_hz != target_hz
                    && cur_info.supported.iter().any(|&(_, hz)| hz == target_hz)
                {
                    if rate_set(dev, target_hz).is_ok() {
                        if let Ok(Some(new_info)) = rate_read(dev) {
                            rate_out = Some(rate_json(&new_info));
                        }
                        if dev.onboard_profiles.is_some() {
                            if let Some(Ok(m)) = onboard_mode_get(dev) {
                                mode_out = Some(mode_json(m));
                            }
                        }
                    }
                }
            }
        }

        Ok((applied_dpi, dpi_out, rate_out, mode_out))
    }

    /// Возвращает конфигурацию слежения за аппаратными кнопками DPI (0x8110)
    /// для активного устройства, если оно находится в host-режиме (0x8100 == 2).
    pub fn dpi_watch_target(&mut self, key: &str) -> Option<(DpiWatchTarget, DpiStageState)> {
        let idx = self.devices.iter().position(|d| device_key(d) == key)?;
        let dev = self.devices.get_mut(idx)?;
        if dev.dpi.is_none() || dev.onboard_profiles.is_none() {
            return None;
        }
        let spy = dev.mouse_button_spy?;
        if !matches!(onboard_mode_get(dev), Some(Ok(2))) {
            return None;
        }
        let ds = onboard_dpi_read(dev).ok()??;
        let mut buttons: Vec<(u8, SpyAction)> = ds
            .dpi_buttons
            .iter()
            .map(|&(bit, act)| (bit, SpyAction::Dpi(act)))
            .collect();

        // В host-режиме спец-кнопки (например, DPI Shift G6, DPI− G7, DPI+ G8, G9)
        // не шлют стандартных кликов мыши, поэтому переназначенные на них клавиши
        // безопасно эмулируем через 0x8110 + SendInput.
        if let Ok(Some(btns)) = onboard_buttons_read(dev) {
            for s in btns.slots {
                if let ButtonBinding::Key { modifiers, usage } = s.binding {
                    if usage == 0 {
                        continue;
                    }
                    let is_special_non_tilt = s.factory_raw.is_some_and(|fr| {
                        fr[0] == 0x90 && fr[1] != 0x00 && fr[1] != 0x01 && fr[1] != 0x02
                    });
                    if is_special_non_tilt && !buttons.iter().any(|&(bit, _)| bit == s.slot) {
                        buttons.push((s.slot, SpyAction::Key { modifiers, usage }));
                    }
                }
            }
        }

        if buttons.is_empty() {
            return None;
        }
        let stages = if ds.stages.is_empty() {
            vec![dpi_get(dev, 0).map(|(cur, _)| cur).unwrap_or(800)]
        } else {
            ds.stages
        };
        let def_idx = (ds.default_index as usize).min(stages.len() - 1);
        let current_dpi = dpi_get(dev, 0)
            .map(|(cur, _)| cur)
            .unwrap_or(stages[def_idx]);
        let target = DpiWatchTarget {
            key: key.to_string(),
            path_wide: dev.path_wide().to_vec(),
            device_index: dev.device_index,
            spy_index: spy.index,
            input_len: dev.input_len(),
            buttons,
        };
        let state = DpiStageState {
            stages,
            default_index: ds.default_index,
            shift_index: ds.shift_index,
            current_dpi,
            shift_return_dpi: None,
        };
        Some((target, state))
    }

    pub fn spy_start(&mut self, key: &str) -> Result<(), String> {
        let idx = self.locate(key)?;
        let dev = &mut self.devices[idx];
        let spy = dev
            .mouse_button_spy
            .ok_or_else(|| "Устройство не поддерживает 0x8110".to_string())?;
        dev.call(spy.index, 1, &[])
            .map(|_| ())
            .map_err(|e| format!("0x8110 startMouseButtonSpy: {e}"))
    }

    pub fn spy_stop(&mut self, key: &str) {
        let Some(idx) = self.devices.iter().position(|d| device_key(d) == key) else {
            return;
        };
        let dev = &mut self.devices[idx];
        if let Some(spy) = dev.mouse_button_spy {
            let _ = dev.call(spy.index, 2, &[]);
        }
    }

    pub fn apply_dpi_step(
        &mut self,
        key: &str,
        state: &mut DpiStageState,
        action: DpiButtonAction,
        pressed: bool,
    ) -> Option<u16> {
        let idx = self.devices.iter().position(|d| device_key(d) == key)?;
        let dev = &mut self.devices[idx];
        if let Ok((cur, _)) = dpi_get(dev, 0) {
            state.current_dpi = cur;
        }
        let target = state.apply_button(action, pressed)?;
        if dpi_set(dev, 0, target).is_ok() {
            state.current_dpi = target;
            Some(target)
        } else {
            None
        }
    }

    /// Пересканирует USB и выбирает устройство: прежнее (по ключу), иначе
    /// мышь с настройками, иначе первое устройство.
    pub fn refresh(&mut self, prefer_key: Option<&str>) -> Value {
        self.devices = discover();
        let preferred = prefer_key
            .map(|s| s.to_string())
            .or_else(|| self.selected.and_then(|i| self.devices.get(i).map(device_key)));
        self.selected = choose_index(&self.devices, preferred.as_deref());
        self.inventory()
    }

    /// Собирает список устройств и подробности по выбранному.
    fn inventory(&mut self) -> Value {
        let list: Vec<Value> = self
            .devices
            .iter()
            .enumerate()
            .map(|(i, d)| summary(i, d))
            .collect();
        let selected_key = self.selected.map(|i| device_key(&self.devices[i]));
        let (info, info_error) = match self.selected {
            Some(i) => match self.info_for(i) {
                Ok(v) => (Some(v), None),
                Err(e) => (None, Some(e)),
            },
            None => (None, None),
        };
        json!({
            "devices": list,
            "selected": selected_key,
            "info": info,
            "infoError": info_error,
        })
    }

    /// Подробности по выбранному устройству.
    pub fn select(&mut self, key: &str) -> Result<Value, String> {
        let idx = self.locate(key)?;
        self.info_for(idx)
    }

    fn locate(&mut self, key: &str) -> Result<usize, String> {
        let idx = self
            .devices
            .iter()
            .position(|d| device_key(d) == key)
            .ok_or_else(|| {
                "Устройство не найдено — возможно, оно отключено. Нажмите «Обновить».".to_string()
            })?;
        self.selected = Some(idx);
        Ok(idx)
    }

    fn info_for(&mut self, idx: usize) -> Result<Value, String> {
        let dev = self
            .devices
            .get_mut(idx)
            .ok_or_else(|| "Нет устройства с таким индексом".to_string())?;
        let key = device_key(dev);
        let name = display_name(dev);
        let kind = kind_name(dev.kind);
        let kind_code = dev.kind;
        let connection = if dev.device_index == 0xFF {
            "USB (напрямую)".to_string()
        } else {
            format!("приёмник, слот {}", dev.device_index)
        };
        let vid = format!("{:04x}", dev.vid);
        let pid = format!("{:04x}", dev.pid);
        let has_lighting = dev.rgb.is_some() || dev.color_led.is_some();
        let has_rate = dev.rate_basic.is_some() || dev.rate_ext.is_some();
        let has_mode = dev.onboard_profiles.is_some();
        let has_brightness = dev.brightness.is_some();
        let has_dpi = dev.dpi.is_some();
        let mut notices: Vec<String> = Vec::new();

        // DPI
        let mut dpi = None;
        if has_dpi {
            match dpi_sensor_count(dev) {
                Ok(n) if n > 0 => match dpi_get(dev, 0) {
                    Ok((cur, def)) => match dpi_list(dev, 0) {
                        Ok(list) => dpi = Some(dpi_json(0, n, cur, def, &list)),
                        Err(e) => {
                            notices.push(format!("Список DPI: {e}"));
                            dpi = Some(dpi_json(0, n, cur, def, &[]));
                        }
                    },
                    Err(e) => notices.push(format!("DPI: {e}")),
                },
                Ok(_) => notices.push("Устройство сообщает 0 сенсоров DPI".into()),
                Err(e) => notices.push(format!("DPI: {e}")),
            }
        }

        // Встроенные ступени DPI (0x8100)
        let dpi_stages = if has_mode {
            match onboard_dpi_read(dev) {
                Ok(Some(s)) => Some(dpi_stages_json(&s)),
                Ok(None) => None,
                Err(e) => {
                    notices.push(format!("Ступени DPI: {e}"));
                    None
                }
            }
        } else {
            None
        };

        // Кнопки (0x8100)
        let buttons = if has_mode {
            match onboard_buttons_read(dev) {
                Ok(Some(cfg)) => Some(buttons_json(&cfg)),
                Ok(None) => None,
                Err(e) => {
                    notices.push(format!("Кнопки: {e}"));
                    None
                }
            }
        } else {
            None
        };

        // Частота опроса
        let rate = match rate_read(dev) {
            Ok(Some(info)) => Some(rate_json(&info)),
            Ok(None) => None,
            Err(e) => {
                notices.push(format!("Частота опроса: {e}"));
                None
            }
        };

        // Режим onboard/host
        let mode = if has_mode {
            match onboard_mode_get(dev) {
                Some(Ok(m)) => Some(mode_json(m)),
                Some(Err(e)) => {
                    notices.push(format!("Режим профилей: {e}"));
                    None
                }
                None => None,
            }
        } else {
            None
        };

        // Яркость
        let mut brightness = None;
        if has_brightness {
            match brightness_info(dev) {
                Ok(Some(range)) => match brightness_get(dev) {
                    Ok(cur) => {
                        brightness = Some(json!({
                            "current": cur,
                            "min": range.min,
                            "max": range.max,
                            "steps": range.steps,
                        }));
                    }
                    Err(e) => notices.push(format!("Яркость: {e}")),
                },
                Ok(None) => {}
                Err(e) => notices.push(format!("Яркость: {e}")),
            }
        }

        // Подсветка
        let lighting = match Lighting::probe(dev) {
            Ok(Some(l)) => Some(lighting_json(&l)),
            Ok(None) => None,
            Err(e) => {
                notices.push(format!("Подсветка: {e}"));
                None
            }
        };

        Ok(json!({
            "key": key,
            "name": name,
            "kind": kind,
            "kindCode": kind_code,
            "isMouse": dev.is_mouse(),
            "connection": connection,
            "vid": vid,
            "pid": pid,
            "caps": {
                "dpi": has_dpi,
                "rate": has_rate,
                "lighting": has_lighting,
                "mode": has_mode,
                "brightness": has_brightness,
                "buttons": buttons.is_some(),
            },
            "dpi": dpi,
            "dpiStages": dpi_stages,
            "buttons": buttons,
            "rate": rate,
            "mode": mode,
            "brightness": brightness,
            "lighting": lighting,
            "notices": notices,
        }))
    }

    // -----------------------------------------------------------------------
    // Операции записи
    // -----------------------------------------------------------------------

    /// Применяет эффект подсветки к одной зоне и возвращает обновлённую
    /// модель подсветки (без повторного полного опроса устройства).
    pub fn light_set(&mut self, key: &str, args: &Value) -> Result<Value, String> {
        let zone_idx = args
            .get("zone")
            .and_then(Value::as_u64)
            .ok_or_else(|| "Не указана зона подсветки".to_string())? as usize;
        let mode_str = args
            .get("mode")
            .and_then(Value::as_str)
            .ok_or_else(|| "Не указан режим подсветки".to_string())?;
        let mode = Mode::parse(mode_str).ok_or_else(|| {
            format!("Неизвестный режим подсветки «{mode_str}» (off, static, breathe, cycle, wave)")
        })?;

        let needs_color = matches!(mode, Mode::Static | Mode::Breathe | Mode::Wave);
        let color = match args.get("color").and_then(Value::as_str) {
            Some(s) if !s.trim().is_empty() => parse_color(s).map_err(|e| format!("Основной цвет: {e}"))?,
            _ if needs_color => return Err("Для выбранного режима нужен цвет".into()),
            _ => 0xFFFFFF,
        };
        let color2 = match args.get("color2").and_then(Value::as_str) {
            Some(s) if !s.trim().is_empty() => parse_color(s).map_err(|e| format!("Второй цвет: {e}"))?,
            _ => color,
        };
        let intensity = args.get("intensity").and_then(Value::as_u64).unwrap_or(100);
        if !(1..=100).contains(&intensity) {
            return Err(format!("Интенсивность {intensity} вне диапазона 1..100"));
        }
        let direction = args.get("direction").and_then(Value::as_u64).unwrap_or(0);
        if direction > 8 {
            return Err(format!("Направление {direction} вне диапазона 0..8"));
        }
        let waveform = args.get("waveform").and_then(Value::as_u64).unwrap_or(0);
        if waveform > 6 {
            return Err(format!("Форма волны {waveform} вне диапазона 0..6"));
        }
        let mut period_val = args
            .get("period")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .min(u16::MAX as u64) as u16;
        let persist = args.get("persist").and_then(Value::as_bool).unwrap_or(false);

        let idx = self.locate(key)?;
        let dev = &mut self.devices[idx];
        let mut lighting = Lighting::probe(dev)
            .map_err(|e| format!("Не удалось прочитать подсветку: {e}"))?
            .ok_or_else(|| "Устройство не поддерживает управляемую подсветку".to_string())?;
        let zone = lighting
            .zones
            .get(zone_idx)
            .ok_or_else(|| format!("Нет зоны подсветки с индексом {zone_idx}"))?
            .clone();

        if matches!(mode, Mode::Breathe | Mode::Cycle | Mode::Wave) && period_val == 0 {
            period_val = mode.default_period_ms();
        }

        if lighting.kind == RgbKind::RgbEffects {
            lighting
                .claim(dev)
                .map_err(|e| format!("Не удалось забрать управление подсветкой: {e}"))?;
        }

        let opt = EffectOptions {
            color,
            color2,
            period: period_val,
            intensity: intensity as u8,
            direction: direction as u8,
            waveform: waveform as u8,
        };
        lighting.set_zone(dev, zone_idx, mode, &opt, persist)?;

        // Обновляем «сейчас» для зоны: у 0x8070 читаем из устройства,
        // у 0x8071 обратного чтения нет — показываем записанное.
        let unit = zone.find_for_mode(mode).map(|e| e.period).unwrap_or(0);
        let eff_period = effective_period(mode, period_val, unit);
        match lighting.kind {
            RgbKind::ColorLed => {
                refresh_colorled_current(dev, &mut lighting, zone_idx);
                if lighting.zones[zone_idx].current.is_none() {
                    if let Some(eff) = lighting.zones[zone_idx].find_for_mode(mode) {
                        lighting.zones[zone_idx].current = Some(CurrentEffect {
                            effect_id: eff.id,
                            params: build_params(eff.id, &opt, eff.period),
                        });
                    }
                }
            }
            RgbKind::RgbEffects => {
                if let Some(eff) = lighting.zones[zone_idx].find_for_mode(mode) {
                    lighting.zones[zone_idx].current = Some(CurrentEffect {
                        effect_id: eff.id,
                        params: build_params(eff.id, &opt, eff.period),
                    });
                }
            }
        }

        // Текст итога в стиле CLI.
        let zone_name = zone.location_name.clone();
        let (title, _) = zone_title(&zone_name);
        let mut parts: Vec<String> = Vec::new();
        match mode {
            Mode::Off => parts.push("подсветка выключена".into()),
            Mode::Static => parts.push(format!("статика {}", format_color(color))),
            Mode::Breathe => {
                parts.push(format!("дыхание {}", format_color(color)));
                parts.push(format!("период {eff_period} мс"));
                parts.push(format!("интенсивность {}%", intensity));
            }
            Mode::Cycle => {
                parts.push("цикл цветов".into());
                parts.push(format!("период {eff_period} мс"));
                parts.push(format!("интенсивность {}%", intensity));
            }
            Mode::Wave => {
                parts.push(format!("волна {} → {}", format_color(color), format_color(color2)));
                parts.push(format!("период {eff_period} мс"));
                parts.push(format!("интенсивность {}%", intensity));
            }
        }
        let message = format!(
            "{} (зона {zone_idx}, {zone_name}): {} — применено{}.",
            title,
            parts.join(", "),
            if persist {
                ", сохранено в память устройства"
            } else {
                ""
            }
        );

        // Для 0x8071 claim() мог переключить профиль в host-режим — обновим его.
        let mut mode_update = None;
        if lighting.kind == RgbKind::RgbEffects && dev.onboard_profiles.is_some() {
            if let Some(Ok(m)) = onboard_mode_get(dev) {
                mode_update = Some(mode_json(m));
            }
        }

        let mut out = Map::new();
        out.insert("message".into(), json!(message));
        out.insert("lighting".into(), lighting_json(&lighting));
        out.insert("zone".into(), json!(zone_idx));
        if let Some(m) = mode_update {
            out.insert("mode".into(), m);
        }
        Ok(Value::Object(out))
    }

    /// Устанавливает DPI с проверкой по списку поддерживаемых значений.
    pub fn dpi_set(&mut self, key: &str, dpi: u16, sensor: Option<u8>) -> Result<Value, String> {
        let idx = self.locate(key)?;
        let dev = &mut self.devices[idx];
        if dev.dpi.is_none() {
            return Err("Устройство не поддерживает настройку DPI (нет фичи 0x2201)".into());
        }
        let sensors = dpi_sensor_count(dev).map_err(|e| format!("Не удалось прочитать число сенсоров: {e}"))?;
        let sensor = sensor.unwrap_or(0);
        if sensor >= sensors {
            return Err(format!(
                "Нет сенсора {sensor} (у устройства сенсоров: {sensors})"
            ));
        }
        let supported = dpi_list(dev, sensor).map_err(|e| format!("Не удалось получить список DPI: {e}"))?;
        if !supported.is_empty() && !supported.contains(&dpi) {
            return Err(format!(
                "DPI {dpi} не поддерживается мышью. Доступно: {}",
                format_dpi_list(&supported)
            ));
        }
        let (old, default) = dpi_get(dev, sensor).map_err(|e| format!("Не удалось прочитать DPI: {e}"))?;
        dpi_set(dev, sensor, dpi).map_err(|e| format!("Не удалось установить DPI: {e}"))?;
        let (now, _) = dpi_get(dev, sensor).map_err(|e| format!("Не удалось перечитать DPI: {e}"))?;
        if now != dpi {
            return Err(format!(
                "Команда принята, но мышь сообщает DPI {now} вместо {dpi}"
            ));
        }
        let message = if old == now {
            format!("DPI уже {now}")
        } else {
            format!("DPI: {old} → {now}")
        };
        Ok(json!({
            "message": message,
            "dpi": dpi_json(sensor, sensors, now, default, &supported),
        }))
    }

    /// Сохраняет ступени DPI (1..5 значений) во встроенный профиль 0x8100
    /// и при желании сразу переключает живой DPI сенсора.
    pub fn dpi_stages_set(
        &mut self,
        key: &str,
        stages: &[u16],
        default_index: u8,
        shift_index: u8,
        activate_dpi: Option<u16>,
    ) -> Result<Value, String> {
        let idx = self.locate(key)?;
        let dev = &mut self.devices[idx];
        let saved = onboard_dpi_write(dev, stages, default_index, shift_index)?;

        let mut dpi_out = None;
        if let Some(target_dpi) = activate_dpi {
            if dev.dpi.is_some() {
                let sensors = dpi_sensor_count(dev).unwrap_or(1);
                let supported = dpi_list(dev, 0).unwrap_or_default();
                if supported.is_empty() || supported.contains(&target_dpi) {
                    if dpi_set(dev, 0, target_dpi).is_ok() {
                        if let Ok((now, def)) = dpi_get(dev, 0) {
                            dpi_out = Some(dpi_json(0, sensors, now, def, &supported));
                        }
                    }
                }
            }
        }
        if dpi_out.is_none() && dev.dpi.is_some() {
            if let (Ok(sensors), Ok((now, def)), Ok(supported)) = (
                dpi_sensor_count(dev),
                dpi_get(dev, 0),
                dpi_list(dev, 0),
            ) {
                dpi_out = Some(dpi_json(0, sensors, now, def, &supported));
            }
        }

        let list_txt = saved
            .stages
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(" / ");
        Ok(json!({
            "message": format!("Ступени сохранены: {list_txt}"),
            "dpiStages": dpi_stages_json(&saved),
            "dpi": dpi_out,
        }))
    }

    /// Сохраняет привязку одной кнопки в активный встроенный профиль 0x8100.
    pub fn button_set(&mut self, key: &str, args: &Value) -> Result<Value, String> {
        let idx = self.locate(key)?;
        let slot = args
            .get("slot")
            .and_then(Value::as_u64)
            .and_then(|n| u8::try_from(n).ok())
            .ok_or_else(|| "Не указана кнопка".to_string())?;
        let binding_val = args
            .get("binding")
            .ok_or_else(|| "Не указано действие кнопки".to_string())?;
        let binding = parse_button_binding(binding_val)?;
        let dev = &mut self.devices[idx];
        let saved = onboard_button_write(dev, slot, binding)?;
        let dpi_stages = onboard_dpi_read(dev)
            .ok()
            .flatten()
            .map(|s| dpi_stages_json(&s));
        let mode = if dev.onboard_profiles.is_some() {
            onboard_mode_get(dev).and_then(Result::ok).map(mode_json)
        } else {
            None
        };
        Ok(json!({
            "message": "Кнопка сохранена",
            "buttons": buttons_json(&saved),
            "dpiStages": dpi_stages,
            "mode": mode,
        }))
    }

    /// Возвращает заводскую привязку слота кнопки из ROM-профиля.
    pub fn button_reset(&mut self, key: &str, args: &Value) -> Result<Value, String> {
        let idx = self.locate(key)?;
        let slot = args
            .get("slot")
            .and_then(Value::as_u64)
            .and_then(|n| u8::try_from(n).ok())
            .ok_or_else(|| "Не указана кнопка".to_string())?;
        let dev = &mut self.devices[idx];
        let saved = onboard_button_reset_slot(dev, slot)?;
        let dpi_stages = onboard_dpi_read(dev)
            .ok()
            .flatten()
            .map(|s| dpi_stages_json(&s));
        Ok(json!({
            "message": "Кнопка сброшена к заводской",
            "buttons": buttons_json(&saved),
            "dpiStages": dpi_stages,
        }))
    }

    /// Устанавливает частоту опроса. В onboard-режиме ядро само переключает
    /// мышь в host-режим (0x8100), если прямая запись отклонена.
    pub fn rate_set(&mut self, key: &str, hz: u32) -> Result<Value, String> {
        let idx = self.locate(key)?;
        let dev = &mut self.devices[idx];
        let outcome = rate_set(dev, hz)?;
        let rate = match rate_read(dev) {
            Ok(Some(info)) => Some(rate_json(&info)),
            Ok(None) => None,
            Err(e) => return Err(format!("Частота установлена, но не читается обратно: {e}")),
        };
        let mode = if dev.onboard_profiles.is_some() {
            match onboard_mode_get(dev) {
                Some(Ok(m)) => Some(mode_json(m)),
                Some(Err(e)) => return Err(format!("Частота установлена, но режим не читается: {e}")),
                None => None,
            }
        } else {
            None
        };
        let mut message = if outcome.old_hz == outcome.new_hz {
            format!("Частота опроса уже {} Гц", outcome.new_hz)
        } else {
            format!(
                "Частота опроса: {} → {} Гц",
                if outcome.old_hz > 0 {
                    outcome.old_hz.to_string()
                } else {
                    "?".into()
                },
                outcome.new_hz
            )
        };
        if outcome.host_mode_forced {
            message.push_str(
                ". Мышь переключена в host-режим (0x8100): в onboard-режиме частота берётся из встроенного профиля.",
            );
        }
        Ok(json!({
            "message": message,
            "rate": rate,
            "mode": mode,
            "hostModeForced": outcome.host_mode_forced,
        }))
    }

    /// Переключает режим профилей 0x8100 (onboard/host) и возвращает полное
    /// обновлённое описание устройства: DPI, частота и подсветка могли измениться.
    pub fn mode_set(&mut self, key: &str, mode_id: &str) -> Result<Value, String> {
        let target: u8 = match mode_id {
            "onboard" => 0x01,
            "host" => 0x02,
            other => {
                return Err(format!(
                    "Неизвестный режим «{other}» (доступно: onboard, host)"
                ))
            }
        };
        let idx = self.locate(key)?;
        let dev = &mut self.devices[idx];
        if dev.onboard_profiles.is_none() {
            return Err("Устройство не поддерживает режим onboard/host (нет фичи 0x8100)".into());
        }
        let before = match onboard_mode_get(dev) {
            Some(Ok(m)) => Some(m),
            Some(Err(e)) => return Err(format!("Не удалось прочитать режим: {e}")),
            None => None,
        };
        let now = onboard_mode_set(dev, target)?;
        if now != target {
            return Err(format!(
                "Команда принята, но устройство сообщает режим {now} вместо {target}"
            ));
        }
        let message = match before {
            Some(b) if b == now => format!("Режим профилей уже: {}", mode_title(now)),
            Some(b) => format!("Режим профилей: {} → {}", mode_title(b), mode_title(now)),
            None => format!("Режим профилей: {}", mode_title(now)),
        };
        let info = self.info_for(idx)?;
        Ok(json!({"message": message, "info": info}))
    }

    /// Устанавливает яркость (0x8040), если фича поддерживается.
    pub fn brightness_set(&mut self, key: &str, value: u16) -> Result<Value, String> {
        let idx = self.locate(key)?;
        let dev = &mut self.devices[idx];
        let range = brightness_info(dev)
            .map_err(|e| format!("Не удалось прочитать диапазон яркости: {e}"))?
            .ok_or_else(|| "Устройство не поддерживает управление яркостью (нет фичи 0x8040)".to_string())?;
        if value < range.min || value > range.max {
            return Err(format!(
                "Яркость {value} вне диапазона {}..{}",
                range.min, range.max
            ));
        }
        let old = brightness_get(dev).map_err(|e| format!("Не удалось прочитать яркость: {e}"))?;
        brightness_set(dev, value).map_err(|e| format!("Не удалось установить яркость: {e}"))?;
        let now = brightness_get(dev).map_err(|e| format!("Не удалось перечитать яркость: {e}"))?;
        if now != value {
            return Err(format!(
                "Команда принята, но устройство сообщает яркость {now} вместо {value}"
            ));
        }
        let message = if old == now {
            format!("Яркость уже {now}")
        } else {
            format!("Яркость: {old} → {now}")
        };
        Ok(json!({
            "message": message,
            "brightness": {"current": now, "min": range.min, "max": range.max, "steps": range.steps},
        }))
    }
}

/// Выбирает индекс устройства: по сохранённому ключу, затем мышь с
/// настройками, затем устройство с настройками, затем мышь, затем первое.
fn choose_index(devs: &[HidppDevice], prefer_key: Option<&str>) -> Option<usize> {
    if devs.is_empty() {
        return None;
    }
    if let Some(key) = prefer_key {
        if let Some(i) = devs.iter().position(|d| device_key(d) == key) {
            return Some(i);
        }
    }
    if let Some(i) = devs.iter().position(|d| d.is_mouse() && d.has_config_features()) {
        return Some(i);
    }
    if let Some(i) = devs.iter().position(|d| d.has_config_features()) {
        return Some(i);
    }
    if let Some(i) = devs.iter().position(|d| d.is_mouse()) {
        return Some(i);
    }
    Some(0)
}

/// Для 0x8070: перечитывает текущий эффект зоны через fn 14 (getZoneEffect).
fn refresh_colorled_current(dev: &mut HidppDevice, lighting: &mut Lighting, zone_idx: usize) {
    let feat = lighting.feature_index;
    let zone_index = lighting.zones[zone_idx].index;
    let Ok(r) = dev.call(feat, 14, &[zone_index]) else {
        return;
    };
    let effect_index = r[1];
    let mut params = [0u8; 10];
    params.copy_from_slice(&r[2..12]);
    let zone = lit_zone_mut(&mut lighting.zones, zone_idx);
    let effect_id = zone
        .effects
        .iter()
        .find(|e| e.index == effect_index)
        .map(|e| e.id)
        .unwrap_or(0xFFFF);
    zone.current = Some(CurrentEffect { effect_id, params });
}

fn lit_zone_mut(zones: &mut [rghub::lighting::Zone], idx: usize) -> &mut rghub::lighting::Zone {
    &mut zones[idx]
}
