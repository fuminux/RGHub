//! Win32-хелперы GUI: единственный экземпляр, показ/скрытие окна,
//! своя рамка (DWM: скруглённые углы и контур), перетаскивание за шапку,
//! сообщение об ошибке и генерация иконки приложения.

use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::ptr::null_mut;
use std::time::{Duration, Instant};

pub type Hwnd = *mut c_void;
type Handle = *mut c_void;
type Bool = i32;

const ERROR_ALREADY_EXISTS: u32 = 183;
const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SW_RESTORE: i32 = 9;
const ASFW_ANY: u32 = u32::MAX;
const MB_OK: u32 = 0x0000_0000;
const MB_ICONERROR: u32 = 0x0000_0010;
const WM_NCLBUTTONDOWN: u32 = 0x00A1;
const HTCAPTION: usize = 2;

/// Свойство окна, по которому второй экземпляр находит окно первого.
const MAIN_PROP: &str = "rghub_main_window_v1";

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateMutexW(attrs: *mut c_void, initial_owner: Bool, name: *const u16) -> Handle;
    fn GetLastError() -> u32;
    fn CloseHandle(h: Handle) -> Bool;
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> Bool;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumWindows(cb: unsafe extern "system" fn(Hwnd, *mut c_void) -> Bool, lparam: *mut c_void) -> Bool;
    fn GetPropW(hwnd: Hwnd, name: *const u16) -> Handle;
    fn SetPropW(hwnd: Hwnd, name: *const u16, data: Handle) -> Bool;
    fn IsIconic(hwnd: Hwnd) -> Bool;
    fn ShowWindow(hwnd: Hwnd, cmd: i32) -> Bool;
    fn SetForegroundWindow(hwnd: Hwnd) -> Bool;
    fn AllowSetForegroundWindow(pid: u32) -> Bool;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, ty: u32) -> i32;
    fn ReleaseCapture() -> Bool;
    fn SendMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
}

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: Hwnd,
    h_instance: Handle,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: *mut c_void,
    lp_template_name: *const u16,
    pv_reserved: *mut c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> Bool;
}

/// Открывает системный диалог выбора файла фона (видео, картинка, webp, html).
pub fn pick_background_file(hwnd: Hwnd) -> Option<String> {
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

    let filter: Vec<u16> = "Поддерживаемые фоны\0*.mp4;*.webm;*.m4v;*.mov;*.png;*.jpg;*.jpeg;*.webp;*.gif;*.bmp;*.html;*.htm\0Видео (MP4, WebM, MOV)\0*.mp4;*.webm;*.m4v;*.mov\0Изображения (PNG, JPG, WebP, GIF)\0*.png;*.jpg;*.jpeg;*.webp;*.gif;*.bmp\0HTML-страницы\0*.html;*.htm\0Все файлы\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title = wide("Выберите файл фона — RGHub");
    let mut file_buf = vec![0u16; 4096];

    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: hwnd,
        h_instance: null_mut(),
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: null_mut(),
        lpstr_title: title.as_ptr(),
        flags: OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: null_mut(),
        l_cust_data: 0,
        lpfn_hook: null_mut(),
        lp_template_name: null_mut(),
        pv_reserved: null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };

    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok == 0 {
        return None;
    }
    let end = file_buf
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(file_buf.len());
    let path = String::from_utf16_lossy(&file_buf[..end]);
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

// ---------------------------------------------------------------------------
// Один экземпляр приложения
// ---------------------------------------------------------------------------

/// Именованный мьютекс «Local\...». `None` означает, что RGHub уже запущен.
pub struct InstanceGuard(Handle);

impl InstanceGuard {
    pub fn acquire() -> Option<InstanceGuard> {
        let name = wide("Local\\rghub-ui-single-instance");
        unsafe {
            let h = CreateMutexW(null_mut(), 0, name.as_ptr());
            if h.is_null() {
                // Не смогли создать мьютекс — не мешаем запуску.
                return Some(InstanceGuard(h));
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(h);
                None
            } else {
                Some(InstanceGuard(h))
            }
        }
    }
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

/// Позволяет первому экземпляру вывести окно на передний план.
pub fn allow_set_foreground() {
    unsafe {
        AllowSetForegroundWindow(ASFW_ANY);
    }
}

/// Помечает главное окно, чтобы второй экземпляр мог его найти.
pub fn mark_main_window(hwnd: Hwnd) {
    if hwnd.is_null() {
        return;
    }
    let prop = wide(MAIN_PROP);
    unsafe {
        SetPropW(hwnd, prop.as_ptr(), 1 as Handle);
    }
}

unsafe extern "system" fn find_main_cb(hwnd: Hwnd, lparam: *mut c_void) -> Bool {
    let prop = wide(MAIN_PROP);
    if !GetPropW(hwnd, prop.as_ptr()).is_null() {
        *(lparam as *mut Hwnd) = hwnd;
        return 0;
    }
    1
}

pub fn find_main_window() -> Option<Hwnd> {
    let mut found: Hwnd = null_mut();
    unsafe {
        EnumWindows(find_main_cb, &mut found as *mut Hwnd as *mut c_void);
    }
    if found.is_null() {
        None
    } else {
        Some(found)
    }
}

/// Показывает главное окно первого экземпляра и ждёт его появления.
pub fn activate_existing(timeout_ms: u64) -> bool {
    let start = Instant::now();
    loop {
        if let Some(hwnd) = find_main_window() {
            show_window(hwnd);
            return true;
        }
        if start.elapsed() >= Duration::from_millis(timeout_ms) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
}

// ---------------------------------------------------------------------------
// Окно
// ---------------------------------------------------------------------------

pub fn show_window(hwnd: Hwnd) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        } else {
            ShowWindow(hwnd, SW_SHOW);
        }
        SetForegroundWindow(hwnd);
    }
}

pub fn hide_window(hwnd: Hwnd) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
    }
}

pub fn message_box(title: &str, text: &str) {
    let t = wide(title);
    let x = wide(text);
    unsafe {
        MessageBoxW(null_mut(), x.as_ptr(), t.as_ptr(), MB_OK | MB_ICONERROR);
    }
}

/// Начинает перетаскивание окна за шапку: отдаёт мышь системе,
/// дальше окно двигает сам Windows (как за обычный заголовок).
pub fn begin_drag(hwnd: Hwnd) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        ReleaseCapture();
        SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION, 0);
    }
}

/// Оформление своей рамки (Windows 11; на Windows 10 вызовы просто игнорируются):
/// тёмный режим, скруглённые углы и тонкий контур в цвет интерфейса.
/// Тень у окна остаётся от DWM — она включается для окон без системной рамки.
pub fn apply_custom_frame(hwnd: Hwnd) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let lib = LoadLibraryW(wide("dwmapi.dll").as_ptr());
        if lib.is_null() {
            return;
        }
        let proc = GetProcAddress(lib, b"DwmSetWindowAttribute\0".as_ptr());
        if !proc.is_null() {
            let f: unsafe extern "system" fn(Hwnd, u32, *const c_void, u32) -> i32 =
                std::mem::transmute(proc);
            // 20 — DWMWA_USE_IMMERSIVE_DARK_MODE (в старых сборках Win10 — 19).
            let on: i32 = 1;
            if f(hwnd, 20, &on as *const i32 as *const c_void, 4) != 0 {
                let _ = f(hwnd, 19, &on as *const i32 as *const c_void, 4);
            }
            // 33 — DWMWA_WINDOW_CORNER_PREFERENCE, 2 = DWMWCP_ROUND.
            let round: i32 = 2;
            let _ = f(hwnd, 33, &round as *const i32 as *const c_void, 4);
            // 34 — DWMWA_BORDER_COLOR. COLORREF = 0x00BBGGRR: контур #262c38.
            let border: u32 = 0x0038_2c26;
            let _ = f(hwnd, 34, &border as *const u32 as *const c_void, 4);
        }
        FreeLibrary(lib);
    }
}

// ---------------------------------------------------------------------------
// Иконка приложения RGHub (03-widock-twin-slash.svg, предрастеризована)
// ---------------------------------------------------------------------------

const ICON_32_RGBA: &[u8] = include_bytes!("../../../vendor/rghub_icon_32.rgba");
const ICON_64_RGBA: &[u8] = include_bytes!("../../../vendor/rghub_icon_64.rgba");

/// Возвращает RGBA-пиксели иконки RGHub (`32×32` для трея, `64×64` для окна и панели задач).
pub fn app_icon_rgba(size: u32) -> Vec<u8> {
    if size <= 32 {
        ICON_32_RGBA.to_vec()
    } else {
        ICON_64_RGBA.to_vec()
    }
}
