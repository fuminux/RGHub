//! Переключение ступеней DPI аппаратными кнопками мыши в host-режиме (0x8110).
//!
//! Когда режим профилей 0x8100 переведён в `host` (0x02), прошивка перестаёт
//! сама обрабатывать кнопки DPI+/DPI−/Cycle/Shift. Вместо этого RGHub слушает
//! сырые уведомления MouseButtonSpy (0x8110, событие 0, swid = 0) на отдельном
//! HID-дескрипторе и переводит запросы на основной поток окна, где выполняется
//! `0x2201 setSensorDpi` и обновляется интерфейс.

use crate::backend::Backend;
use crate::UserEvent;
use rghub::hidpp::{REPORT_LONG, REPORT_SHORT};
use rghub::onboard::DpiButtonAction;
use rghub::winhid::HidDevice;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tao::event_loop::EventLoopProxy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpyAction {
    Dpi(DpiButtonAction),
    Key { modifiers: u8, usage: u8 },
}

#[derive(Clone, Debug)]
pub struct DpiButtonEvent {
    pub key: String,
    pub action: SpyAction,
    pub pressed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DpiWatchTarget {
    pub key: String,
    pub path_wide: Vec<u16>,
    pub device_index: u8,
    pub spy_index: u8,
    pub input_len: usize,
    pub buttons: Vec<(u8, SpyAction)>,
}

// =========================================================================
// Win32 SendInput для эмуляции клавиш в host-режиме (только для спец-кнопок).
// =========================================================================

const INPUT_KEYBOARD: u32 = 1;
const KEYEVENTF_EXTENDEDKEY: u32 = 0x0001;
const KEYEVENTF_KEYUP: u32 = 0x0002;
const KEYEVENTF_SCANCODE: u32 = 0x0008;
const MAPVK_VK_TO_VSC: u32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
struct KeybdInput {
    w_vk: u16,
    w_scan: u16,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MouseInputPad {
    dx: i32,
    dy: i32,
    mouse_data: u32,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
union InputUnion {
    ki: KeybdInput,
    _mi: MouseInputPad,
}

#[repr(C)]
struct WinInput {
    ty: u32,
    u: InputUnion,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SendInput(c_inputs: u32, p_inputs: *const WinInput, cb_size: i32) -> u32;
    fn MapVirtualKeyW(u_code: u32, u_map_type: u32) -> u32;
}

/// Преобразует USB HID Usage (page 0x07) в `(Win32 VK, extended)`.
pub fn hid_usage_to_vk(usage: u8) -> Option<(u16, bool)> {
    let vk = match usage {
        // A..Z -> 0x41..0x5A
        0x04..=0x1D => (0x41 + (usage - 0x04) as u16, false),
        // 1..9 -> 0x31..0x39, 0 -> 0x30
        0x1E..=0x26 => (0x31 + (usage - 0x1E) as u16, false),
        0x27 => (0x30, false),
        // Управление
        0x28 => (0x0D, false), // Enter
        0x29 => (0x1B, false), // Esc
        0x2A => (0x08, false), // Backspace
        0x2B => (0x09, false), // Tab
        0x2C => (0x20, false), // Space
        0x2D => (0xBD, false), // -
        0x2E => (0xBB, false), // =
        0x2F => (0xDB, false), // [
        0x30 => (0xDD, false), // ]
        0x31 => (0xDC, false), // \
        0x33 => (0xBA, false), // ;
        0x34 => (0xDE, false), // '
        0x35 => (0xC0, false), // `
        0x36 => (0xBC, false), // ,
        0x37 => (0xBE, false), // .
        0x38 => (0xBF, false), // /
        0x39 => (0x14, false), // CapsLock
        // F1..F12
        0x3A..=0x45 => (0x70 + (usage - 0x3A) as u16, false),
        // PrintScreen, ScrollLock, Pause
        0x46 => (0x2C, true),
        0x47 => (0x91, false),
        0x48 => (0x13, false),
        // Навигация (extended)
        0x49 => (0x2D, true), // Insert
        0x4A => (0x24, true), // Home
        0x4B => (0x21, true), // PageUp
        0x4C => (0x2E, true), // Delete
        0x4D => (0x23, true), // End
        0x4E => (0x22, true), // PageDown
        0x4F => (0x27, true), // Right
        0x50 => (0x25, true), // Left
        0x51 => (0x28, true), // Down
        0x52 => (0x26, true), // Up
        // Numpad
        0x53 => (0x90, true),  // NumLock
        0x54 => (0x6F, true),  // Num /
        0x55 => (0x6A, false), // Num *
        0x56 => (0x6D, false), // Num -
        0x57 => (0x6B, false), // Num +
        0x58 => (0x0D, true),  // Num Enter
        0x59..=0x61 => (0x61 + (usage - 0x59) as u16, false),
        0x62 => (0x60, false), // Num 0
        0x63 => (0x6E, false), // Num .
        // F13..F24
        0x68..=0x73 => (0x7C + (usage - 0x68) as u16, false),
        // Модификаторы как самостоятельные клавиши
        0xE0 => (0xA2, false), // LCtrl
        0xE1 => (0xA0, false), // LShift
        0xE2 => (0xA4, false), // LAlt
        0xE3 => (0x5B, true),  // LWin
        0xE4 => (0xA3, true),  // RCtrl
        0xE5 => (0xA1, false), // RShift
        0xE6 => (0xA5, true),  // RAlt
        0xE7 => (0x5C, true),  // RWin
        _ => return None,
    };
    Some(vk)
}

fn mod_vks(modifiers: u8) -> Vec<(u16, bool)> {
    const TABLE: [(u8, u16, bool); 8] = [
        (0x01, 0xA2, false), // LCtrl
        (0x02, 0xA0, false), // LShift
        (0x04, 0xA4, false), // LAlt
        (0x08, 0x5B, true),  // LWin
        (0x10, 0xA3, true),  // RCtrl
        (0x20, 0xA1, false), // RShift
        (0x40, 0xA5, true),  // RAlt
        (0x80, 0x5C, true),  // RWin
    ];
    TABLE
        .iter()
        .filter(|&&(bit, _, _)| (modifiers & bit) != 0)
        .map(|&(_, vk, ext)| (vk, ext))
        .collect()
}

fn make_key_input(vk: u16, extended: bool, key_up: bool) -> WinInput {
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) as u16 };
    let mut flags = 0u32;
    if scan != 0 {
        flags |= KEYEVENTF_SCANCODE;
    }
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if key_up {
        flags |= KEYEVENTF_KEYUP;
    }
    WinInput {
        ty: INPUT_KEYBOARD,
        u: InputUnion {
            ki: KeybdInput {
                w_vk: if scan != 0 { 0 } else { vk },
                w_scan: scan,
                dw_flags: flags,
                time: 0,
                dw_extra_info: 0,
            },
        },
    }
}

fn send_key_chord(modifiers: u8, usage: u8, pressed: bool) {
    let Some((vk, ext)) = hid_usage_to_vk(usage) else {
        return;
    };
    let mut inputs: Vec<WinInput> = Vec::with_capacity(9);
    let mods = mod_vks(modifiers);
    if pressed {
        for (mvk, mext) in mods {
            inputs.push(make_key_input(mvk, mext, false));
        }
        inputs.push(make_key_input(vk, ext, false));
    } else {
        inputs.push(make_key_input(vk, ext, true));
        for (mvk, mext) in mods.into_iter().rev() {
            inputs.push(make_key_input(mvk, mext, true));
        }
    }
    if !inputs.is_empty() {
        unsafe {
            let _ = SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                std::mem::size_of::<WinInput>() as i32,
            );
        }
    }
}

#[derive(Clone, Debug)]
pub struct DpiStageState {
    pub stages: Vec<u16>,
    pub default_index: u8,
    pub shift_index: u8,
    pub current_dpi: u16,
    pub shift_return_dpi: Option<u16>,
}

impl DpiStageState {
    /// Возвращает целевой DPI для нажатия/отпускания кнопки, либо `None`.
    pub fn apply_button(&mut self, action: DpiButtonAction, pressed: bool) -> Option<u16> {
        if self.stages.is_empty() {
            return None;
        }
        match action {
            DpiButtonAction::Shift => {
                if pressed {
                    if self.shift_return_dpi.is_none() {
                        self.shift_return_dpi = Some(self.current_dpi);
                    }
                    let idx = (self.shift_index as usize).min(self.stages.len() - 1);
                    let target = self.stages[idx];
                    (target != self.current_dpi).then_some(target)
                } else {
                    let restore = self.shift_return_dpi.take()?;
                    (restore != self.current_dpi).then_some(restore)
                }
            }
            _ if !pressed => None,
            DpiButtonAction::Next => {
                self.shift_return_dpi = None;
                let target = if let Some(idx) = self.stages.iter().position(|&v| v == self.current_dpi)
                {
                    self.stages[(idx + 1).min(self.stages.len() - 1)]
                } else {
                    self.stages
                        .iter()
                        .copied()
                        .find(|&v| v > self.current_dpi)
                        .unwrap_or(*self.stages.last().unwrap())
                };
                (target != self.current_dpi).then_some(target)
            }
            DpiButtonAction::Prev => {
                self.shift_return_dpi = None;
                let target = if let Some(idx) = self.stages.iter().position(|&v| v == self.current_dpi)
                {
                    self.stages[idx.saturating_sub(1)]
                } else {
                    self.stages
                        .iter()
                        .copied()
                        .rev()
                        .find(|&v| v < self.current_dpi)
                        .unwrap_or(self.stages[0])
                };
                (target != self.current_dpi).then_some(target)
            }
            DpiButtonAction::Cycle => {
                self.shift_return_dpi = None;
                let target = if let Some(idx) = self.stages.iter().position(|&v| v == self.current_dpi)
                {
                    self.stages[(idx + 1) % self.stages.len()]
                } else {
                    self.stages
                        .iter()
                        .copied()
                        .find(|&v| v > self.current_dpi)
                        .unwrap_or(self.stages[0])
                };
                (target != self.current_dpi).then_some(target)
            }
            DpiButtonAction::Default => {
                self.shift_return_dpi = None;
                let idx = (self.default_index as usize).min(self.stages.len() - 1);
                let target = self.stages[idx];
                (target != self.current_dpi).then_some(target)
            }
        }
    }
}

/// Разбирает событие `0x8110` event 0 (`mouseButtonEvent`, swid = 0):
/// `[0x10|0x11, dev, spyIdx, 0x00, maskHi, maskLo, ...]`.
pub fn parse_spy_mask(frame: &[u8], device_index: u8, spy_index: u8) -> Option<u16> {
    if frame.len() < 6 {
        return None;
    }
    if frame[0] != REPORT_LONG && frame[0] != REPORT_SHORT {
        return None;
    }
    if frame[1] != device_index || frame[2] != spy_index || frame[3] != 0x00 {
        return None;
    }
    Some(u16::from_be_bytes([frame[4], frame[5]]))
}

struct ActiveWatcher {
    target: DpiWatchTarget,
    stage_state: DpiStageState,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl ActiveWatcher {
    fn is_alive(&self) -> bool {
        self.thread.as_ref().is_some_and(|h| !h.is_finished())
    }
}

pub struct DpiWatcher {
    active: Option<ActiveWatcher>,
    held_keys: HashSet<(u8, u8)>,
}

impl DpiWatcher {
    pub fn new() -> Self {
        DpiWatcher {
            active: None,
            held_keys: HashSet::new(),
        }
    }

    pub fn release_held_keys(&mut self) {
        if self.held_keys.is_empty() {
            return;
        }
        let keys: Vec<(u8, u8)> = self.held_keys.drain().collect();
        for (modifiers, usage) in keys {
            send_key_chord(modifiers, usage, false);
        }
    }

    pub fn sync(
        &mut self,
        next: Option<(DpiWatchTarget, DpiStageState)>,
        backend: &mut Backend,
        proxy: &EventLoopProxy<UserEvent>,
    ) {
        let Some((target, stage_state)) = next else {
            self.stop(backend);
            return;
        };

        if let Some(cur) = &mut self.active {
            if cur.target == target && cur.is_alive() {
                // Обновляем ступени и текущий DPI на лету без перезапуска потока.
                cur.stage_state.stages = stage_state.stages;
                cur.stage_state.default_index = stage_state.default_index;
                cur.stage_state.shift_index = stage_state.shift_index;
                cur.stage_state.current_dpi = stage_state.current_dpi;
                cur.stage_state.shift_return_dpi = None;
                return;
            }
        }

        self.stop(backend);

        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = Arc::clone(&stop);
        let t_thread = target.clone();
        let proxy_thread = proxy.clone();
        let (ready_tx, ready_rx) = mpsc::sync_channel::<bool>(1);

        let thread = thread::spawn(move || {
            let Ok(hid) = HidDevice::open(&t_thread.path_wide) else {
                let _ = ready_tx.send(false);
                return;
            };
            let _ = ready_tx.send(true);

            let mut buf = vec![0u8; t_thread.input_len.max(20)];
            let mut prev_mask = 0u16;
            while !stop_thread.load(Ordering::Relaxed) {
                match hid.read_report(&mut buf, 80) {
                    Ok(Some(n)) => {
                        if let Some(mask) =
                            parse_spy_mask(&buf[..n], t_thread.device_index, t_thread.spy_index)
                        {
                            let pressed = mask & !prev_mask;
                            let released = prev_mask & !mask;
                            prev_mask = mask;
                            if pressed != 0 || released != 0 {
                                for &(bit, action) in &t_thread.buttons {
                                    let bit_mask = 1u16 << bit;
                                    if (pressed & bit_mask) != 0 {
                                        let _ = proxy_thread.send_event(UserEvent::DpiButton(
                                            DpiButtonEvent {
                                                key: t_thread.key.clone(),
                                                action,
                                                pressed: true,
                                            },
                                        ));
                                    } else if (released & bit_mask) != 0 {
                                        let _ = proxy_thread.send_event(UserEvent::DpiButton(
                                            DpiButtonEvent {
                                                key: t_thread.key.clone(),
                                                action,
                                                pressed: false,
                                            },
                                        ));
                                    }
                                }
                            }
                        }
                    }
                    Ok(None) => continue,
                    Err(_) => break,
                }
            }
        });

        let opened = ready_rx
            .recv_timeout(Duration::from_millis(500))
            .unwrap_or(false);
        if !opened {
            stop.store(true, Ordering::Relaxed);
            let _ = thread.join();
            return;
        }

        if backend.spy_start(&target.key).is_err() {
            stop.store(true, Ordering::Relaxed);
            let _ = thread.join();
            return;
        }

        self.active = Some(ActiveWatcher {
            target,
            stage_state,
            stop,
            thread: Some(thread),
        });
    }

    pub fn stop(&mut self, backend: &mut Backend) {
        self.release_held_keys();
        let Some(mut cur) = self.active.take() else {
            return;
        };
        cur.stop.store(true, Ordering::Relaxed);
        backend.spy_stop(&cur.target.key);
        if let Some(handle) = cur.thread.take() {
            let _ = handle.join();
        }
    }

    pub fn handle_button(
        &mut self,
        ev: &DpiButtonEvent,
        backend: &mut Backend,
    ) -> Option<u16> {
        let cur = self.active.as_mut()?;
        if cur.target.key != ev.key || !cur.is_alive() {
            return None;
        }
        match ev.action {
            SpyAction::Dpi(action) => {
                backend.apply_dpi_step(&ev.key, &mut cur.stage_state, action, ev.pressed)
            }
            SpyAction::Key { modifiers, usage } => {
                if ev.pressed {
                    if self.held_keys.insert((modifiers, usage)) {
                        send_key_chord(modifiers, usage, true);
                    }
                } else if self.held_keys.remove(&(modifiers, usage)) {
                    send_key_chord(modifiers, usage, false);
                }
                None
            }
        }
    }

    pub fn notify_dpi_changed(&mut self, key: &str, dpi: u16) {
        if let Some(cur) = &mut self.active {
            if cur.target.key == key {
                cur.stage_state.current_dpi = dpi;
                cur.stage_state.shift_return_dpi = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spy_mask_filters_non_events() {
        // Обычный ответ команды (swid = 0x0E) — игнорируем.
        let reply = [REPORT_LONG, 0xFF, 0x0D, 0x0E, 0x00, 0x80];
        assert_eq!(parse_spy_mask(&reply, 0xFF, 0x0D), None);
        // Другая фича — игнорируем.
        let other = [REPORT_LONG, 0xFF, 0x0A, 0x00, 0x00, 0x80];
        assert_eq!(parse_spy_mask(&other, 0xFF, 0x0D), None);
        // Событие 0x8110 с нажатыми битами 7 и 5 (0x00A0).
        let ev = [REPORT_LONG, 0xFF, 0x0D, 0x00, 0x00, 0xA0];
        assert_eq!(parse_spy_mask(&ev, 0xFF, 0x0D), Some(0x00A0));
        // Короткий репорт тоже поддерживается.
        let short_ev = [REPORT_SHORT, 0x01, 0x0D, 0x00, 0x04, 0x00];
        assert_eq!(parse_spy_mask(&short_ev, 0x01, 0x0D), Some(0x0400));
    }

    #[test]
    fn stage_stepping_and_shift() {
        let mut s = DpiStageState {
            stages: vec![1200, 1600, 3200, 4400],
            default_index: 1,
            shift_index: 0,
            current_dpi: 1600,
            shift_return_dpi: None,
        };
        assert_eq!(s.apply_button(DpiButtonAction::Next, true), Some(3200));
        s.current_dpi = 3200;
        assert_eq!(s.apply_button(DpiButtonAction::Next, true), Some(4400));
        s.current_dpi = 4400;
        assert_eq!(s.apply_button(DpiButtonAction::Next, true), None);
        assert_eq!(s.apply_button(DpiButtonAction::Cycle, true), Some(1200));
        s.current_dpi = 1200;
        assert_eq!(s.apply_button(DpiButtonAction::Prev, true), None);
        assert_eq!(s.apply_button(DpiButtonAction::Default, true), Some(1600));
        s.current_dpi = 1600;

        // DPI Shift: нажатие -> 1200, отпускание -> 1600.
        assert_eq!(s.apply_button(DpiButtonAction::Shift, true), Some(1200));
        s.current_dpi = 1200;
        assert_eq!(s.apply_button(DpiButtonAction::Shift, false), Some(1600));
        s.current_dpi = 1600;

        // Нестандартный текущий DPI (задан вручную).
        s.current_dpi = 2000;
        assert_eq!(s.apply_button(DpiButtonAction::Next, true), Some(3200));
        assert_eq!(s.apply_button(DpiButtonAction::Prev, true), Some(1600));
    }

    #[test]
    fn hid_usage_and_input_layout() {
        assert_eq!(hid_usage_to_vk(0x0B), Some((0x48, false))); // H
        assert_eq!(hid_usage_to_vk(0x04), Some((0x41, false))); // A
        assert_eq!(hid_usage_to_vk(0x1D), Some((0x5A, false))); // Z
        assert_eq!(hid_usage_to_vk(0x1E), Some((0x31, false))); // 1
        assert_eq!(hid_usage_to_vk(0x27), Some((0x30, false))); // 0
        assert_eq!(hid_usage_to_vk(0x2C), Some((0x20, false))); // Space
        assert_eq!(hid_usage_to_vk(0x3A), Some((0x70, false))); // F1
        assert_eq!(hid_usage_to_vk(0x4F), Some((0x27, true)));  // Right Arrow
        assert_eq!(hid_usage_to_vk(0x00), None);
        #[cfg(target_arch = "x86_64")]
        assert_eq!(std::mem::size_of::<WinInput>(), 40);
    }
}
