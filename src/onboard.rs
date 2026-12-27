//! Работа со встроенными профилями Logitech HID++ (фича 0x8100).
//!
//! Читает и безопасно обновляет набор ступеней DPI (до 5 значений,
//! индекс по умолчанию и индекс снайпер-кнопки) в активном профиле мыши.
//! Поддерживаются форматы профилей 1–5 с моделью памяти 1 и секторами 255/256 байт
//! (в том числе G502 HERO, G502 X, G903 HERO, G604, G305 и др.).
//! Все остальные поля сектора (раскладка кнопок, подсветка, макросы, таймауты,
//! имя профиля) сохраняются побайтово без изменений.

use crate::features::{dpi_list, onboard_mode_get};
use crate::hidpp::{HidppDevice, HidppError};

/// Аппаратные действия кнопок DPI из таблицы кнопок профиля 0x8100 (префикс 0x90).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DpiButtonAction {
    /// 0x90 0x03 — DPI+ (следующая ступень, с упором в максимум).
    Next,
    /// 0x90 0x04 — DPI− (предыдущая ступень, с упором в минимум).
    Prev,
    /// 0x90 0x05 — циклический переход по ступеням DPI.
    Cycle,
    /// 0x90 0x06 — сброс на ступень по умолчанию.
    Default,
    /// 0x90 0x07 — снайпер-кнопка (DPI-shift на время удержания).
    Shift,
}

impl DpiButtonAction {
    pub fn from_special_code(code: u8) -> Option<Self> {
        match code {
            0x03 => Some(Self::Next),
            0x04 => Some(Self::Prev),
            0x05 => Some(Self::Cycle),
            0x06 => Some(Self::Default),
            0x07 => Some(Self::Shift),
            _ => None,
        }
    }
}

/// Описание памяти встроенных профилей из 0x8100 fn0.
#[derive(Clone, Debug)]
pub struct OnboardDesc {
    pub feature_index: u8,
    pub memory_model: u8,
    pub profile_format: u8,
    pub macro_format: u8,
    pub profile_count: u8,
    pub oob_count: u8,
    pub button_count: u8,
    pub sector_count: u8,
    pub sector_size: usize,
}

impl OnboardDesc {
    pub fn supported_layout(&self) -> bool {
        self.memory_model == 1
            && (1..=5).contains(&self.profile_format)
            && (self.sector_size == 255 || self.sector_size == 256)
    }
}

/// Привязка одной кнопки встроенного профиля 0x8100 (4 байта).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonBinding {
    /// `80 00 FF FF` — отключено (без действия, не вызывает ошибку макросов libratbag #1898).
    Disabled,
    /// `80 01 maskHi maskLo` — кнопка мыши (BE16 битовая маска: bit0 = ЛКМ, bit1 = ПКМ, ...).
    Mouse(u16),
    /// `80 02 modifiers usage` — клавиша клавиатуры (USB HID Usage page 0x07).
    Key { modifiers: u8, usage: u8 },
    /// `80 03 usageHi usageLo` — медиа-клавиша (USB HID Consumer page 0x0C).
    Consumer(u16),
    /// `90 code rsv data` — спецфункция прошивки Logitech (DPI+, Shift, G-Shift, tilt, профиль).
    Special { code: u8, rsv: u8, data: u8 },
    /// Неизменный сырой слот (макрос или неизвестный тип).
    Raw([u8; 4]),
}

impl ButtonBinding {
    pub fn decode(b: [u8; 4]) -> Self {
        match b[0] {
            0x80 => match b[1] {
                0x00 => ButtonBinding::Disabled,
                0x01 => ButtonBinding::Mouse(u16::from_be_bytes([b[2], b[3]])),
                0x02 => ButtonBinding::Key {
                    modifiers: b[2],
                    usage: b[3],
                },
                0x03 => ButtonBinding::Consumer(u16::from_be_bytes([b[2], b[3]])),
                _ => ButtonBinding::Raw(b),
            },
            0x90 => {
                if b[1] == 0x00 {
                    ButtonBinding::Disabled
                } else {
                    ButtonBinding::Special {
                        code: b[1],
                        rsv: b[2],
                        data: b[3],
                    }
                }
            }
            0xFF if b == [0xFF, 0xFF, 0xFF, 0xFF] => ButtonBinding::Disabled,
            _ => ButtonBinding::Raw(b),
        }
    }

    pub fn encode(self) -> [u8; 4] {
        match self {
            ButtonBinding::Disabled => [0x80, 0x00, 0xFF, 0xFF],
            ButtonBinding::Mouse(mask) => {
                let be = mask.to_be_bytes();
                [0x80, 0x01, be[0], be[1]]
            }
            ButtonBinding::Key { modifiers, usage } => [0x80, 0x02, modifiers, usage],
            ButtonBinding::Consumer(usage) => {
                let be = usage.to_be_bytes();
                [0x80, 0x03, be[0], be[1]]
            }
            ButtonBinding::Special { code, rsv, data } => [0x90, code, rsv, data],
            ButtonBinding::Raw(raw) => raw,
        }
    }
}

/// Описание одной физической кнопки в активном встроенном профиле.
#[derive(Clone, Debug)]
pub struct ButtonSlot {
    pub slot: u8,
    pub label: String,
    pub binding: ButtonBinding,
    pub raw: [u8; 4],
    pub factory_raw: Option<[u8; 4]>,
}

/// Таблица кнопок активного встроенного профиля 0x8100.
#[derive(Clone, Debug)]
pub struct ButtonsConfig {
    pub supported: bool,
    pub writable: bool,
    pub profile_sector: u16,
    pub profile_index: u8,
    pub button_count: u8,
    pub uses_factory: bool,
    pub slots: Vec<ButtonSlot>,
    pub note: Option<String>,
}

/// Понятное имя физической кнопки для слота `0..button_count`.
pub fn button_slot_label(slot: u8, button_count: u8) -> String {
    if button_count == 11 {
        return match slot {
            0 => "ЛКМ",
            1 => "ПКМ",
            2 => "СКМ (колесо)",
            3 => "Назад (G4)",
            4 => "Вперёд (G5)",
            5 => "DPI Shift (G6)",
            6 => "DPI − (G7)",
            7 => "DPI + (G8)",
            8 => "Профиль (G9)",
            9 => "Наклон вправо",
            10 => "Наклон влево",
            _ => "Кнопка",
        }
        .to_string();
    }
    match slot {
        0 => "ЛКМ".into(),
        1 => "ПКМ".into(),
        2 => "СКМ (колесо)".into(),
        3 => "Назад (G4)".into(),
        4 => "Вперёд (G5)".into(),
        5 => "Кнопка G6 / DPI".into(),
        n => format!("Кнопка {}", n + 1),
    }
}

/// Набор ступеней DPI из активного встроенного профиля.
#[derive(Clone, Debug)]
pub struct DpiStages {
    pub supported: bool,
    pub writable: bool,
    pub profile_sector: u16,
    pub profile_index: u8,
    pub profile_count: u8,
    pub uses_factory: bool,
    pub stages: Vec<u16>,
    pub default_index: u8,
    pub shift_index: u8,
    /// Слоты кнопок (0-based индекс = бит в маске 0x8110), привязанные к действиям DPI.
    pub dpi_buttons: Vec<(u8, DpiButtonAction)>,
    pub note: Option<String>,
}

/// CRC-16/CCITT-FALSE (init 0xFFFF, poly 0x1021), используемый в секторах 0x8100.
pub fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

fn sector_crc_ok(sector: &[u8]) -> bool {
    if sector.len() < 2 {
        return false;
    }
    let body = &sector[..sector.len() - 2];
    let expected = u16::from_be_bytes([sector[sector.len() - 2], sector[sector.len() - 1]]);
    crc16_ccitt(body) == expected
}

fn stamp_sector_crc(sector: &mut [u8]) {
    if sector.len() < 2 {
        return;
    }
    let end = sector.len() - 2;
    let crc = crc16_ccitt(&sector[..end]);
    let be = crc.to_be_bytes();
    sector[end] = be[0];
    sector[end + 1] = be[1];
}

pub fn onboard_desc(dev: &mut HidppDevice) -> Result<Option<OnboardDesc>, String> {
    let Some(fi) = dev.onboard_profiles.map(|f| f.index) else {
        return Ok(None);
    };
    let r = dev
        .call(fi, 0, &[])
        .map_err(|e| format!("0x8100 getDescription: {e}"))?;
    let sector_size = u16::from_be_bytes([r[7], r[8]]) as usize;
    Ok(Some(OnboardDesc {
        feature_index: fi,
        memory_model: r[0],
        profile_format: r[1],
        macro_format: r[2],
        profile_count: r[3],
        oob_count: r[4],
        button_count: r[5],
        sector_count: r[6],
        sector_size,
    }))
}

pub fn read_sector(
    dev: &mut HidppDevice,
    feature_index: u8,
    sector: u16,
    sector_size: usize,
) -> Result<Vec<u8>, HidppError> {
    let mut buf = Vec::with_capacity(sector_size + 16);
    let mut off = 0usize;
    while off < sector_size {
        let params = [
            (sector >> 8) as u8,
            sector as u8,
            (off >> 8) as u8,
            off as u8,
        ];
        let r = dev.call(feature_index, 5, &params)?;
        buf.extend_from_slice(&r[..16]);
        off += 16;
    }
    buf.truncate(sector_size);
    Ok(buf)
}

/// Записывает сектор (с пересчётом CRC) и перечитывает его побайтово для проверки.
/// Для `memoryWrite` (fn7) НЕ используется повтор при BUSY, чтобы не сдвинуть поток байт.
pub fn write_sector(
    dev: &mut HidppDevice,
    feature_index: u8,
    sector: u16,
    data: &mut [u8],
) -> Result<(), String> {
    let len = data.len();
    stamp_sector_crc(data);

    let addr_params = [
        (sector >> 8) as u8,
        sector as u8,
        0,
        0,
        (len >> 8) as u8,
        len as u8,
    ];
    dev.call(feature_index, 6, &addr_params)
        .map_err(|e| format!("0x8100 memoryAddrWrite(0x{sector:04x}): {e}"))?;

    let mut off = 0usize;
    while off < len {
        let end = (off + 16).min(len);
        let mut block = [0u8; 16];
        block[..end - off].copy_from_slice(&data[off..end]);
        dev.request_raw(feature_index, 7, &block, 2000)
            .map_err(|e| format!("0x8100 memoryWrite(0x{sector:04x} +{off}): {e}"))?;
        off += 16;
    }

    dev.request_raw(feature_index, 8, &[], 2000)
        .map_err(|e| format!("0x8100 memoryWriteEnd(0x{sector:04x}): {e}"))?;

    let readback = read_sector(dev, feature_index, sector, len)
        .map_err(|e| format!("Не удалось перечитать сектор 0x{sector:04x}: {e}"))?;
    if readback != data {
        return Err(format!(
            "Проверка записи сектора 0x{sector:04x} не совпала"
        ));
    }
    Ok(())
}

#[derive(Clone, Debug)]
struct DirEntry {
    sector: u16,
    enabled: bool,
}

fn parse_directory(raw: &[u8], max_profiles: usize) -> Vec<DirEntry> {
    let mut out = Vec::new();
    let limit = max_profiles.min(raw.len() / 4);
    for i in 0..limit {
        let o = i * 4;
        let sec = u16::from_be_bytes([raw[o], raw[o + 1]]);
        if sec == 0xFFFF {
            break;
        }
        out.push(DirEntry {
            sector: sec,
            enabled: raw[o + 2] != 0,
        });
    }
    out
}

fn is_blank_dir(raw: &[u8]) -> bool {
    raw.len() >= 4
        && (raw[..4].iter().all(|&b| b == 0xFF) || raw[..4].iter().all(|&b| b == 0x00))
}

fn parse_stages(sector: &[u8]) -> (Vec<u16>, u8, u8) {
    let mut stages = Vec::new();
    if sector.len() >= 13 {
        for i in 0..5 {
            let v = u16::from_le_bytes([sector[3 + i * 2], sector[4 + i * 2]]);
            if v > 0 && v != 0xFFFF {
                stages.push(v);
            }
        }
    }
    let def_raw = sector.get(1).copied().unwrap_or(0);
    let shift_raw = sector.get(2).copied().unwrap_or(0);
    let max_idx = stages.len().saturating_sub(1) as u8;
    let default_index = def_raw.min(max_idx);
    let shift_index = shift_raw.min(max_idx);
    (stages, default_index, shift_index)
}

/// Разбирает привязки кнопок DPI (0x90 0x03..0x07) из основной таблицы кнопок профиля (смещение 32).
pub fn parse_dpi_buttons(sector: &[u8], button_count: u8) -> Vec<(u8, DpiButtonAction)> {
    let max_buttons = (button_count as usize).min(16);
    let mut out = Vec::new();
    for slot in 0..max_buttons {
        let off = 32 + slot * 4;
        if off + 4 > sector.len() {
            break;
        }
        if sector[off] == 0x90 {
            if let Some(action) = DpiButtonAction::from_special_code(sector[off + 1]) {
                out.push((slot as u8, action));
            }
        }
    }
    out
}

fn read_current_profile_sector(dev: &mut HidppDevice, fi: u8) -> Result<u16, String> {
    let r = dev
        .call(fi, 4, &[])
        .map_err(|e| format!("0x8100 getCurrentProfile: {e}"))?;
    Ok(u16::from_be_bytes([r[0], r[1]]))
}

/// Читает ступени DPI из активного встроенного профиля.
pub fn onboard_dpi_read(dev: &mut HidppDevice) -> Result<Option<DpiStages>, String> {
    let Some(desc) = onboard_desc(dev)? else {
        return Ok(None);
    };
    if !desc.supported_layout() {
        return Ok(Some(DpiStages {
            supported: false,
            writable: false,
            profile_sector: 0,
            profile_index: 1,
            profile_count: desc.profile_count,
            uses_factory: false,
            stages: Vec::new(),
            default_index: 0,
            shift_index: 0,
            dpi_buttons: Vec::new(),
            note: Some(format!(
                "Формат профилей {} ({} Б) пока не поддерживается для ступеней DPI",
                desc.profile_format, desc.sector_size
            )),
        }));
    }

    let cur_sec = read_current_profile_sector(dev, desc.feature_index)?;
    let (uses_factory, damaged, first_enabled) =
        match read_sector(dev, desc.feature_index, 0x0000, desc.sector_size) {
            Ok(dir) => {
                if sector_crc_ok(&dir) {
                    let entries = parse_directory(&dir, desc.profile_count as usize);
                    let first = entries
                        .iter()
                        .find(|e| e.enabled)
                        .map(|e| e.sector)
                        .or_else(|| entries.first().map(|e| e.sector));
                    (false, false, first)
                } else if is_blank_dir(&dir) {
                    (true, false, None)
                } else {
                    (false, true, None)
                }
            }
            Err(HidppError::Device(0x02)) => (true, false, None),
            Err(e) => return Err(format!("Не удалось прочитать список профилей: {e}")),
        };

    let target_sec = if uses_factory && (cur_sec >> 8) == 0x00 {
        0x0100 | (cur_sec & 0x00FF).max(1)
    } else if cur_sec == 0 {
        if uses_factory {
            0x0101
        } else {
            first_enabled.unwrap_or(0x0001)
        }
    } else {
        cur_sec
    };

    let prof = read_sector(dev, desc.feature_index, target_sec, desc.sector_size)
        .map_err(|e| format!("Не удалось прочитать профиль 0x{target_sec:04x}: {e}"))?;

    let prof_crc_bad = (target_sec >> 8) == 0x00 && !sector_crc_ok(&prof);
    let (stages, default_index, shift_index) = parse_stages(&prof);
    let dpi_buttons = parse_dpi_buttons(&prof, desc.button_count);
    let profile_index = (target_sec & 0x00FF).max(1) as u8;

    let mut note = None;
    let writable = if damaged {
        note = Some("Список профилей в памяти мыши повреждён — запись отключена.".into());
        false
    } else if prof_crc_bad {
        note = Some("Контрольная сумма активного профиля не сходится — запись отключена.".into());
        false
    } else {
        true
    };

    Ok(Some(DpiStages {
        supported: true,
        writable,
        profile_sector: target_sec,
        profile_index,
        profile_count: desc.profile_count,
        uses_factory,
        stages,
        default_index,
        shift_index,
        dpi_buttons,
        note,
    }))
}

/// Если в секторе 0 нет сохранённого списка, инициализируем пользовательские
/// профили из заводских (с сохранением флагов включённости) перед первой записью.
fn init_user_memory_from_factory(
    dev: &mut HidppDevice,
    desc: &OnboardDesc,
    active_index: u8,
) -> Result<(u16, Vec<DirEntry>), String> {
    let factory_dir = read_sector(dev, desc.feature_index, 0x0100, desc.sector_size)
        .map_err(|e| format!("Не удалось прочитать заводской список профилей: {e}"))?;
    let f_entries = parse_directory(&factory_dir, desc.profile_count as usize);
    let count = if f_entries.is_empty() {
        desc.profile_count as usize
    } else {
        f_entries.len().min(desc.profile_count as usize)
    };

    let mut new_dir = vec![0xFFu8; desc.sector_size];
    let mut entries = Vec::new();
    for i in 0..count {
        let idx = (i + 1) as u16;
        let f_sec = if i < desc.oob_count as usize {
            0x0100 | idx
        } else {
            0x0101
        };
        let mut copy = read_sector(dev, desc.feature_index, f_sec, desc.sector_size)
            .map_err(|e| format!("Не удалось прочитать заводской профиль 0x{f_sec:04x}: {e}"))?;
        write_sector(dev, desc.feature_index, idx, &mut copy)?;

        let enabled = f_entries.get(i).map(|e| e.enabled).unwrap_or(true);
        let o = i * 4;
        new_dir[o] = (idx >> 8) as u8;
        new_dir[o + 1] = idx as u8;
        new_dir[o + 2] = if enabled { 1 } else { 0 };
        new_dir[o + 3] = 0x00;
        entries.push(DirEntry {
            sector: idx,
            enabled,
        });
    }
    let end_o = count * 4;
    if end_o + 4 <= desc.sector_size - 2 {
        new_dir[end_o] = 0xFF;
        new_dir[end_o + 1] = 0xFF;
        new_dir[end_o + 2] = 0x00;
        new_dir[end_o + 3] = 0x00;
    }
    write_sector(dev, desc.feature_index, 0x0000, &mut new_dir)?;
    let target = (active_index as u16).max(1).min(count as u16);
    let _ = dev.call(desc.feature_index, 3, &[(target >> 8) as u8, target as u8]);
    Ok((target, entries))
}

/// Записывает набор ступеней DPI в активный встроенный профиль.
///
/// Сохраняются только байты `1` (default), `2` (shift), `3..13` (5 значений LE)
/// и контрольная сумма CRC-16 в конце сектора.
pub fn onboard_dpi_write(
    dev: &mut HidppDevice,
    stages: &[u16],
    default_index: u8,
    shift_index: u8,
) -> Result<DpiStages, String> {
    if stages.is_empty() || stages.len() > 5 {
        return Err("Можно задать от 1 до 5 ступеней DPI.".into());
    }
    if dev.dpi.is_some() {
        let supported = dpi_list(dev, 0).unwrap_or_default();
        if !supported.is_empty() {
            for &v in stages {
                if !supported.contains(&v) {
                    return Err(format!("DPI {v} не поддерживается сенсором."));
                }
            }
        }
    }
    let def_idx = default_index.min((stages.len() - 1) as u8);
    let shift_idx = shift_index.min((stages.len() - 1) as u8);

    let desc = onboard_desc(dev)?
        .ok_or_else(|| "Устройство не поддерживает встроенные профили (0x8100).".to_string())?;
    if !desc.supported_layout() {
        return Err(format!(
            "Формат профилей {} ({} Б) пока не поддерживается для записи.",
            desc.profile_format, desc.sector_size
        ));
    }

    let current = onboard_dpi_read(dev)?
        .ok_or_else(|| "Не удалось прочитать встроенные профили.".to_string())?;
    if !current.writable {
        return Err(current
            .note
            .unwrap_or_else(|| "Запись во встроенный профиль недоступна.".into()));
    }

    let (target_sec, entries) = if current.uses_factory {
        init_user_memory_from_factory(dev, &desc, current.profile_index)?
    } else {
        let dir = read_sector(dev, desc.feature_index, 0x0000, desc.sector_size)
            .map_err(|e| format!("Не удалось прочитать список профилей: {e}"))?;
        if !sector_crc_ok(&dir) {
            return Err("Список профилей повреждён — запись отменена.".into());
        }
        (
            current.profile_sector,
            parse_directory(&dir, desc.profile_count as usize),
        )
    };

    let mut sector = read_sector(dev, desc.feature_index, target_sec, desc.sector_size)
        .map_err(|e| format!("Не удалось прочитать профиль 0x{target_sec:04x}: {e}"))?;
    if !sector_crc_ok(&sector) {
        return Err(format!(
            "Контрольная сумма профиля 0x{target_sec:04x} не сходится — запись отменена."
        ));
    }

    // Обновляем исключительно default_index, shift_index и 5 значений DPI (LE).
    sector[1] = def_idx;
    sector[2] = shift_idx;
    for i in 0..5 {
        let val = stages.get(i).copied().unwrap_or(0);
        let le = val.to_le_bytes();
        sector[3 + i * 2] = le[0];
        sector[4 + i * 2] = le[1];
    }

    write_sector(dev, desc.feature_index, target_sec, &mut sector)?;

    // Чтобы прошивка сразу подхватила новые ступени/кнопки,
    // при наличии другого включённого профиля кратко переключаемся и возвращаемся.
    // В host-режиме (0x02) fn3 возвращает INVALID_ARGUMENT, там переключение не нужно.
    reload_active_profile(dev, desc.feature_index, target_sec, &entries);

    onboard_dpi_read(dev)?
        .ok_or_else(|| "Не удалось перечитать профиль после записи.".to_string())
}

fn reload_active_profile(dev: &mut HidppDevice, fi: u8, target_sec: u16, entries: &[DirEntry]) {
    if !matches!(onboard_mode_get(dev), Some(Ok(2))) {
        if let Some(other) = entries
            .iter()
            .find(|e| e.enabled && e.sector != target_sec)
            .map(|e| e.sector)
        {
            let _ = dev.call(fi, 3, &[(other >> 8) as u8, other as u8]);
            let _ = dev.call(fi, 3, &[(target_sec >> 8) as u8, target_sec as u8]);
        }
    }
}

/// Читает таблицу привязок кнопок активного встроенного профиля 0x8100.
pub fn onboard_buttons_read(dev: &mut HidppDevice) -> Result<Option<ButtonsConfig>, String> {
    let Some(desc) = onboard_desc(dev)? else {
        return Ok(None);
    };
    if !desc.supported_layout() || desc.button_count == 0 {
        return Ok(Some(ButtonsConfig {
            supported: false,
            writable: false,
            profile_sector: 0,
            profile_index: 1,
            button_count: desc.button_count,
            uses_factory: false,
            slots: Vec::new(),
            note: Some("Настройка кнопок не поддерживается этим форматом профиля.".into()),
        }));
    }

    let count = (desc.button_count as usize).min(16);
    let dir_raw = read_sector(dev, desc.feature_index, 0x0000, desc.sector_size)
        .map_err(|e| format!("0x8100 read dir: {e}"))?;

    let (uses_factory, active_sec, active_idx, note) = if is_blank_dir(&dir_raw) {
        (
            true,
            0x0101u16,
            1u8,
            Some("Используется заводской профиль — при изменении он будет скопирован в память мыши.".into()),
        )
    } else if !sector_crc_ok(&dir_raw) {
        (
            true,
            0x0101u16,
            1u8,
            Some("Контрольная сумма списка профилей не совпадает — чтение из заводского профиля.".into()),
        )
    } else {
        let entries = parse_directory(&dir_raw, desc.profile_count as usize);
        let cur_sec = read_current_profile_sector(dev, desc.feature_index).unwrap_or(0x0001);
        let pos = entries
            .iter()
            .position(|e| e.sector == cur_sec)
            .unwrap_or(0);
        let sec = entries.get(pos).map(|e| e.sector).unwrap_or(0x0001);
        (false, sec, (pos + 1) as u8, None)
    };

    let mut sector = read_sector(dev, desc.feature_index, active_sec, desc.sector_size)
        .map_err(|e| format!("Не удалось прочитать профиль 0x{active_sec:04x}: {e}"))?;
    let mut actual_factory = uses_factory;
    let mut final_note = note;
    if !actual_factory && !sector_crc_ok(&sector) {
        let f_sec = 0x0100 | (active_idx as u16).min(desc.oob_count.max(1) as u16);
        if let Ok(fs) = read_sector(dev, desc.feature_index, f_sec, desc.sector_size) {
            sector = fs;
            actual_factory = true;
            final_note = Some("Используется резервный заводской профиль.".into());
        }
    }

    let factory_sec = if desc.oob_count > 0 {
        let f_idx = if active_idx <= desc.oob_count { active_idx } else { 1 };
        read_sector(dev, desc.feature_index, 0x0100 | (f_idx as u16), desc.sector_size).ok()
    } else {
        None
    };

    let mut slots = Vec::with_capacity(count);
    for i in 0..count {
        let off = 32 + i * 4;
        if off + 4 > sector.len() {
            break;
        }
        let raw = [sector[off], sector[off + 1], sector[off + 2], sector[off + 3]];
        let factory_raw = factory_sec.as_ref().and_then(|fs| {
            (off + 4 <= fs.len()).then_some([fs[off], fs[off + 1], fs[off + 2], fs[off + 3]])
        });
        slots.push(ButtonSlot {
            slot: i as u8,
            label: button_slot_label(i as u8, desc.button_count),
            binding: ButtonBinding::decode(raw),
            raw,
            factory_raw,
        });
    }

    Ok(Some(ButtonsConfig {
        supported: true,
        writable: true,
        profile_sector: active_sec,
        profile_index: active_idx,
        button_count: desc.button_count,
        uses_factory: actual_factory,
        slots,
        note: final_note,
    }))
}

/// Записывает привязку одной кнопки в активный встроенный профиль (read-modify-write).
///
/// Гарантирует, что в профиле останется хотя бы одна кнопка с ЛКМ (`Mouse(0x0001)`).
pub fn onboard_button_write(
    dev: &mut HidppDevice,
    slot: u8,
    binding: ButtonBinding,
) -> Result<ButtonsConfig, String> {
    let desc = onboard_desc(dev)?
        .ok_or_else(|| "Устройство не поддерживает встроенные профили (0x8100).".to_string())?;
    if !desc.supported_layout() {
        return Err(format!(
            "Формат профилей {} ({} Б) не поддерживается.",
            desc.profile_format, desc.sector_size
        ));
    }
    let count = (desc.button_count as usize).min(16);
    if (slot as usize) >= count {
        return Err(format!("Некорректный слот кнопки: {slot} (доступно 0..{count})."));
    }

    let current = onboard_buttons_read(dev)?
        .ok_or_else(|| "Не удалось прочитать кнопки профиля.".to_string())?;
    if !current.supported || !current.writable {
        return Err(current
            .note
            .unwrap_or_else(|| "Запись кнопок недоступна.".into()));
    }

    let encoded = binding.encode();

    // Защита от потери левой кнопки мыши.
    if !matches!(binding, ButtonBinding::Mouse(m) if (m & 0x0001) != 0) {
        let other_has_left = current.slots.iter().any(|s| {
            s.slot != slot && matches!(s.binding, ButtonBinding::Mouse(m) if (m & 0x0001) != 0)
        });
        if !other_has_left {
            return Err("Нельзя убрать последнюю кнопку ЛКМ — сначала назначьте её на другой слот.".into());
        }
    }

    let (target_sec, entries) = if current.uses_factory {
        init_user_memory_from_factory(dev, &desc, current.profile_index)?
    } else {
        let dir = read_sector(dev, desc.feature_index, 0x0000, desc.sector_size)
            .map_err(|e| format!("Не удалось прочитать список профилей: {e}"))?;
        if !sector_crc_ok(&dir) {
            return Err("Список профилей повреждён — запись отменена.".into());
        }
        (
            current.profile_sector,
            parse_directory(&dir, desc.profile_count as usize),
        )
    };

    let mut sector = read_sector(dev, desc.feature_index, target_sec, desc.sector_size)
        .map_err(|e| format!("Не удалось прочитать профиль 0x{target_sec:04x}: {e}"))?;
    if !sector_crc_ok(&sector) {
        return Err(format!(
            "Контрольная сумма профиля 0x{target_sec:04x} не сходится — запись отменена."
        ));
    }

    let off = 32 + (slot as usize) * 4;
    if off + 4 > sector.len() - 2 {
        return Err("Слот кнопки выходит за границы сектора.".into());
    }
    sector[off..off + 4].copy_from_slice(&encoded);

    write_sector(dev, desc.feature_index, target_sec, &mut sector)?;
    reload_active_profile(dev, desc.feature_index, target_sec, &entries);

    onboard_buttons_read(dev)?
        .ok_or_else(|| "Не удалось перечитать кнопки после записи.".to_string())
}

/// Восстанавливает заводскую привязку слота кнопки из ROM-профиля.
pub fn onboard_button_reset_slot(dev: &mut HidppDevice, slot: u8) -> Result<ButtonsConfig, String> {
    let current = onboard_buttons_read(dev)?
        .ok_or_else(|| "Не удалось прочитать кнопки профиля.".to_string())?;
    let factory_raw = current
        .slots
        .iter()
        .find(|s| s.slot == slot)
        .and_then(|s| s.factory_raw)
        .ok_or_else(|| "Заводское значение для этой кнопки не найдено.".to_string())?;
    onboard_button_write(dev, slot, ButtonBinding::decode(factory_raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_binding_round_trips_and_disabled() {
        assert_eq!(ButtonBinding::Disabled.encode(), [0x80, 0x00, 0xFF, 0xFF]);
        assert_eq!(
            ButtonBinding::decode([0x80, 0x00, 0xFF, 0xFF]),
            ButtonBinding::Disabled
        );
        assert_eq!(
            ButtonBinding::decode([0xFF, 0xFF, 0xFF, 0xFF]),
            ButtonBinding::Disabled
        );
        // Key H (USB HID usage 0x0B)
        let h = ButtonBinding::Key {
            modifiers: 0,
            usage: 0x0B,
        };
        assert_eq!(h.encode(), [0x80, 0x02, 0x00, 0x0B]);
        assert_eq!(ButtonBinding::decode(h.encode()), h);
        // Ctrl+H
        let ch = ButtonBinding::Key {
            modifiers: 0x01,
            usage: 0x0B,
        };
        assert_eq!(ch.encode(), [0x80, 0x02, 0x01, 0x0B]);
        assert_eq!(ButtonBinding::decode(ch.encode()), ch);
        // Mouse Back
        let mb = ButtonBinding::Mouse(0x0008);
        assert_eq!(mb.encode(), [0x80, 0x01, 0x00, 0x08]);
        assert_eq!(ButtonBinding::decode(mb.encode()), mb);
        // Consumer Play/Pause
        let media = ButtonBinding::Consumer(0x00CD);
        assert_eq!(media.encode(), [0x80, 0x03, 0x00, 0xCD]);
        assert_eq!(ButtonBinding::decode(media.encode()), media);
        // Special DPI Shift
        let sp = ButtonBinding::Special {
            code: 0x07,
            rsv: 0x00,
            data: 0x00,
        };
        assert_eq!(sp.encode(), [0x90, 0x07, 0x00, 0x00]);
        assert_eq!(ButtonBinding::decode(sp.encode()), sp);
        assert_eq!(button_slot_label(5, 11), "DPI Shift (G6)");
    }

    #[test]
    fn parse_g502_hero_dpi_buttons() {
        let mut sec = [0xFFu8; 256];
        let btns: [[u8; 4]; 11] = [
            [0x80, 0x01, 0x00, 0x01],
            [0x80, 0x01, 0x00, 0x02],
            [0x80, 0x01, 0x00, 0x04],
            [0x80, 0x01, 0x00, 0x08],
            [0x80, 0x01, 0x00, 0x10],
            [0x90, 0x07, 0xFF, 0xFF],
            [0x90, 0x04, 0xFF, 0xFF],
            [0x90, 0x03, 0xFF, 0xFF],
            [0x90, 0x0A, 0xFF, 0xFF],
            [0x90, 0x02, 0xFF, 0xFF],
            [0x90, 0x01, 0xFF, 0xFF],
        ];
        for (i, b) in btns.iter().enumerate() {
            sec[32 + i * 4..32 + i * 4 + 4].copy_from_slice(b);
        }
        assert_eq!(
            parse_dpi_buttons(&sec, 11),
            vec![
                (5, DpiButtonAction::Shift),
                (6, DpiButtonAction::Prev),
                (7, DpiButtonAction::Next),
            ]
        );
    }
}
