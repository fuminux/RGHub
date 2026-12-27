//! RGHub Setup — лёгкий нативный установщик и деинсталлятор RGHub для Windows x64.
//!
//! Без внешних крейтов, без Inno Setup/NSIS и без прав администратора.
//! Устанавливает приложение для текущего пользователя в
//! `%LOCALAPPDATA%\Programs\RGHub`, создаёт ярлыки в меню «Пуск» и на рабочем
//! столе, добавляет запись в «Установку и удаление программ» (HKCU).
//!
//! Примеры:
//!   rghub-setup.exe                              # обычная установка
//!   rghub-setup.exe /S /AUTOSTART /NODESKTOP     # тихая установка
//!   rghub-setup.exe /S /D=D:\Apps\RGHub          # свой каталог
//!   rghub-setup.exe /S /UNINSTALL /PURGE         # тихое удаление с данными

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::{c_void, OsStr, OsString};
use std::fs;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::ptr::null_mut;
use std::thread;
use std::time::Duration;

// ---------------------------------------------------------------------------
// Payload (копируется installer/build.rs из корня проекта)
// ---------------------------------------------------------------------------

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const UI_EXE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/rghub-ui.exe"));
const CLI_EXE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/rghub.exe"));
const WEBVIEW2_LOADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/WebView2Loader.dll"));
const LICENSE_TEXT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/LICENSE"));
const README_TEXT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/README.md"));

const UI_NAME: &str = "rghub-ui.exe";
const CLI_NAME: &str = "rghub.exe";
const DLL_NAME: &str = "WebView2Loader.dll";
const LICENSE_NAME: &str = "LICENSE";
const README_NAME: &str = "README.md";
const UNINSTALL_NAME: &str = "uninstall.exe";
/// Файлы, которыми владеет установщик. Деинсталлятор удаляет только их и
/// никогда не стирает посторонние файлы, даже если установка была в общую папку.
const INSTALLED_FILES: [&str; 6] = [
    UI_NAME,
    CLI_NAME,
    DLL_NAME,
    LICENSE_NAME,
    README_NAME,
    UNINSTALL_NAME,
];

const APP_NAME: &str = "RGHub";
const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const AUTOSTART_NAME: &str = "RGHub";
const UNINSTALL_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RGHub";

// ---------------------------------------------------------------------------
// Win32 FFI
// ---------------------------------------------------------------------------

type Handle = *mut c_void;
type Hwnd = *mut c_void;
type Hkey = *mut c_void;
type Bool = i32;

const HKEY_CURRENT_USER: Hkey = 0x8000_0001usize as Hkey;
const KEY_READ: u32 = 0x0002_0019;
const KEY_WRITE: u32 = 0x0002_0006;
const REG_SZ: u32 = 1;
const REG_DWORD: u32 = 4;
const ERROR_FILE_NOT_FOUND: i32 = 2;

const MB_YESNO: u32 = 0x0000_0004;
const MB_OK: u32 = 0x0000_0000;
const MB_ICONERROR: u32 = 0x0000_0010;
const MB_ICONQUESTION: u32 = 0x0000_0020;
const MB_ICONINFORMATION: u32 = 0x0000_0040;
const MB_DEFBUTTON2: u32 = 0x0000_0100;
const MB_TOPMOST: u32 = 0x0004_0000;
const IDYES: i32 = 6;

const CSIDL_PROGRAMS: i32 = 0x0002;
const CSIDL_DESKTOPDIRECTORY: i32 = 0x0010;
const CSIDL_APPDATA: i32 = 0x001A;
const CSIDL_LOCAL_APPDATA: i32 = 0x001C;

const COINIT_APARTMENTTHREADED: u32 = 0x0000_0002;
const CLSCTX_INPROC_SERVER: u32 = 0x0000_0001;
const RPC_E_CHANGED_MODE: i32 = 0x8001_0106u32 as i32;

const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
const PROCESS_TERMINATE: u32 = 0x0000_0001;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x0000_1000;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const ERROR_ALREADY_EXISTS: u32 = 183;

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const CLSID_SHELL_LINK: Guid = Guid {
    data1: 0x0002_1401,
    data2: 0,
    data3: 0,
    data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};
const IID_ISHELL_LINK_W: Guid = Guid {
    data1: 0x0002_14F9,
    data2: 0,
    data3: 0,
    data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};
const IID_IPERSIST_FILE: Guid = Guid {
    data1: 0x0000_010B,
    data2: 0,
    data3: 0,
    data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};

#[repr(C)]
struct ProcessEntry32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLastError() -> u32;
    fn CloseHandle(h: Handle) -> Bool;
    fn CreateMutexW(attrs: *mut c_void, initial_owner: Bool, name: *const u16) -> Handle;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
    fn Process32FirstW(snapshot: Handle, entry: *mut ProcessEntry32W) -> Bool;
    fn Process32NextW(snapshot: Handle, entry: *mut ProcessEntry32W) -> Bool;
    fn OpenProcess(access: u32, inherit: Bool, pid: u32) -> Handle;
    fn QueryFullProcessImageNameW(
        process: Handle,
        flags: u32,
        name: *mut u16,
        size: *mut u32,
    ) -> Bool;
    fn TerminateProcess(process: Handle, code: u32) -> Bool;
    fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, ty: u32) -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetFolderPathW(
        hwnd: Hwnd,
        csidl: i32,
        token: Handle,
        flags: u32,
        path: *mut u16,
    ) -> i32;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
    fn CoUninitialize();
    fn CoCreateInstance(
        clsid: *const Guid,
        outer: *mut c_void,
        clsctx: u32,
        iid: *const Guid,
        out: *mut *mut c_void,
    ) -> i32;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegCreateKeyExW(
        hkey: Hkey,
        subkey: *const u16,
        reserved: u32,
        class: *mut u16,
        options: u32,
        sam: u32,
        attrs: *mut c_void,
        result: *mut Hkey,
        disposition: *mut u32,
    ) -> i32;
    fn RegOpenKeyExW(
        hkey: Hkey,
        subkey: *const u16,
        options: u32,
        sam: u32,
        result: *mut Hkey,
    ) -> i32;
    fn RegSetValueExW(
        hkey: Hkey,
        name: *const u16,
        reserved: u32,
        ty: u32,
        data: *const u8,
        cb: u32,
    ) -> i32;
    fn RegQueryValueExW(
        hkey: Hkey,
        name: *const u16,
        reserved: *mut u32,
        ty: *mut u32,
        data: *mut u8,
        cb: *mut u32,
    ) -> i32;
    fn RegDeleteValueW(hkey: Hkey, name: *const u16) -> i32;
    fn RegDeleteTreeW(hkey: Hkey, subkey: *const u16) -> i32;
    fn RegCloseKey(hkey: Hkey) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn message_box(text: &str, caption: &str, flags: u32) -> i32 {
    let text = wide(text);
    let caption = wide(caption);
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), caption.as_ptr(), flags | MB_TOPMOST) }
}

// ---------------------------------------------------------------------------
// Параметры командной строки
// ---------------------------------------------------------------------------

#[derive(Debug, Default, PartialEq)]
struct Options {
    silent: bool,
    uninstall: bool,
    purge: bool,
    autostart: bool,
    no_desktop: bool,
    no_run: bool,
    run: bool,
    help: bool,
    dir: Option<PathBuf>,
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let head = s.get(..prefix.len())?;
    if head.eq_ignore_ascii_case(prefix) {
        s.get(prefix.len()..)
    } else {
        None
    }
}

fn clean_dir_arg(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim().trim_matches('"');
    if trimmed.is_empty() {
        return Err("путь установки пуст".into());
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err(format!(
            "путь установки должен быть абсолютным: {trimmed} (пример: /D=C:\\Programs\\RGHub)"
        ));
    }
    // Не позволяем установить программу прямо в корень диска (C:\ и т.п.).
    if path.parent().is_none() {
        return Err(format!(
            "нельзя устанавливать RGHub в корень диска: {trimmed} — укажите папку, например C:\\Programs\\RGHub"
        ));
    }
    Ok(path)
}

fn parse_args<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = OsString>,
{
    let mut opts = Options::default();
    let mut it = args.into_iter().peekable();
    while let Some(raw) = it.next() {
        let s = raw.to_string_lossy().to_string();
        let low = s.to_ascii_lowercase();
        match low.as_str() {
            "/s" | "-s" | "/silent" | "--silent" | "/quiet" | "--quiet" => opts.silent = true,
            "/uninstall" | "--uninstall" | "-u" | "/u" => opts.uninstall = true,
            "/purge" | "--purge" => opts.purge = true,
            "/autostart" | "--autostart" => opts.autostart = true,
            "/nodesktop" | "--no-desktop" => opts.no_desktop = true,
            "/norun" | "--no-run" => opts.no_run = true,
            "/run" | "--run" => opts.run = true,
            "/?" | "-?" | "/help" | "--help" | "-h" => opts.help = true,
            _ => {
                if let Some(rest) = strip_prefix_ci(&s, "/d=")
                    .or_else(|| strip_prefix_ci(&s, "/dir="))
                    .or_else(|| strip_prefix_ci(&s, "--dir="))
                {
                    opts.dir = Some(clean_dir_arg(rest)?);
                } else if low == "/d" || low == "/dir" || low == "--dir" {
                    let value = it
                        .next()
                        .ok_or_else(|| format!("после {s} нужен путь установки"))?;
                    opts.dir = Some(clean_dir_arg(&value.to_string_lossy())?);
                } else {
                    return Err(format!("неизвестный параметр: {s}"));
                }
            }
        }
    }
    Ok(opts)
}

fn help_text() -> String {
    format!(
        "RGHub Setup {APP_VERSION} — лёгкий установщик RGHub для Windows x64\n\n\
Установка (права администратора не нужны):\n\
  rghub-setup.exe [параметры]\n\n\
Параметры:\n\
  /S, --silent        тихая установка без окон и вопросов\n\
  /D=ПУТЬ             папка установки (по умолчанию %LOCALAPPDATA%\\Programs\\RGHub)\n\
  /AUTOSTART          добавить RGHub в автозагрузку Windows (HKCU Run)\n\
  /NODESKTOP          не создавать ярлык на рабочем столе\n\
  /RUN                запустить RGHub после тихой установки\n\
  /NORUN              не предлагать запуск после установки\n\n\
Удаление:\n\
  uninstall.exe       удалить RGHub (ярлыки, реестр, файлы)\n\
  /UNINSTALL          режим удаления для rghub-setup.exe\n\
  /PURGE              при удалении стереть также настройки и данные RGHub\n\
  /D=ПУТЬ             удалить из указанной папки\n\n\
  /?, --help          эта справка\n\n\
Примеры:\n\
  rghub-setup.exe /S /AUTOSTART /NODESKTOP\n\
  rghub-setup.exe /S /D=D:\\Apps\\RGHub /RUN\n\
  uninstall.exe /S /PURGE"
    )
}

// ---------------------------------------------------------------------------
// Известные папки и пути
// ---------------------------------------------------------------------------

fn known_folder(csidl: i32) -> Option<PathBuf> {
    let mut buf = [0u16; 260];
    let hr = unsafe { SHGetFolderPathW(null_mut(), csidl, null_mut(), 0, buf.as_mut_ptr()) };
    if hr < 0 {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    if len == 0 {
        None
    } else {
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
    }
}

fn env_folder(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from).filter(|p| !p.as_os_str().is_empty())
}

fn local_appdata() -> Option<PathBuf> {
    known_folder(CSIDL_LOCAL_APPDATA).or_else(|| env_folder("LOCALAPPDATA"))
}

fn roaming_appdata() -> Option<PathBuf> {
    known_folder(CSIDL_APPDATA).or_else(|| env_folder("APPDATA"))
}

fn default_install_dir() -> Result<PathBuf, String> {
    let base = local_appdata().ok_or_else(|| "не удалось определить папку LocalAppData".to_string())?;
    Ok(base.join("Programs").join("RGHub"))
}

fn norm_path(p: &Path) -> String {
    let s = p.to_string_lossy().replace('/', "\\");
    let s = s.strip_prefix(r"\\?\").unwrap_or(&s);
    s.trim_end_matches('\\').to_lowercase()
}

fn same_path(a: &Path, b: &Path) -> bool {
    norm_path(a) == norm_path(b)
}

fn path_has_prefix(path: &Path, prefix: &Path) -> bool {
    let p = norm_path(path);
    let pre = norm_path(prefix);
    p == pre || p.starts_with(&(pre + "\\"))
}

fn trim_dir_display(p: &Path) -> String {
    let s = p.to_string_lossy().to_string();
    let trimmed = s.trim_end_matches(['\\', '/']);
    if trimmed.is_empty() {
        s
    } else {
        trimmed.to_string()
    }
}

// ---------------------------------------------------------------------------
// COM: ярлыки .lnk
// ---------------------------------------------------------------------------

struct ComGuard {
    uninit: bool,
}

impl ComGuard {
    fn new() -> Result<Self, String> {
        let hr = unsafe { CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED) };
        if hr == 0 || hr == 1 {
            Ok(ComGuard { uninit: true })
        } else if hr == RPC_E_CHANGED_MODE {
            Ok(ComGuard { uninit: false })
        } else {
            Err(format!("CoInitializeEx: 0x{:08X}", hr as u32))
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.uninit {
            unsafe { CoUninitialize() };
        }
    }
}

unsafe fn vtable(obj: *mut c_void) -> *mut *mut c_void {
    *(obj as *mut *mut *mut c_void)
}

unsafe fn com_release(obj: *mut c_void) {
    if !obj.is_null() {
        let vt = vtable(obj);
        let f: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vt.add(2));
        f(obj);
    }
}

fn create_shortcut(
    lnk_path: &Path,
    target: &Path,
    args: &str,
    description: &str,
    working_dir: &Path,
    icon: &Path,
) -> Result<(), String> {
    if let Some(parent) = lnk_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("не удалось создать {}: {e}", parent.display()))?;
    }
    let _com = ComGuard::new()?;

    unsafe {
        let mut link: *mut c_void = null_mut();
        let hr = CoCreateInstance(
            &CLSID_SHELL_LINK,
            null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_ISHELL_LINK_W,
            &mut link,
        );
        if hr < 0 || link.is_null() {
            return Err(format!("CoCreateInstance(ShellLink): 0x{:08X}", hr as u32));
        }

        // Индексы методов IShellLinkW (с учётом IUnknown: 0..2):
        // 3 GetPath, 7 SetDescription, 9 SetWorkingDirectory, 11 SetArguments,
        // 17 SetIconLocation, 20 SetPath.
        let vt = vtable(link);
        let set_description: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 =
            std::mem::transmute(*vt.add(7));
        let set_working_dir: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 =
            std::mem::transmute(*vt.add(9));
        let set_arguments: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 =
            std::mem::transmute(*vt.add(11));
        let set_icon: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32 =
            std::mem::transmute(*vt.add(17));
        let set_path: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 =
            std::mem::transmute(*vt.add(20));
        let query_interface: unsafe extern "system" fn(
            *mut c_void,
            *const Guid,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(*vt.add(0));

        let target_w = wide(&target.to_string_lossy());
        let args_w = wide(args);
        let desc_w = wide(description);
        let work_w = wide(&working_dir.to_string_lossy());
        let icon_w = wide(&icon.to_string_lossy());

        let mut result: Result<(), String> = Ok(());
        for (name, hr) in [
            ("SetPath", set_path(link, target_w.as_ptr())),
            ("SetArguments", set_arguments(link, args_w.as_ptr())),
            ("SetDescription", set_description(link, desc_w.as_ptr())),
            ("SetWorkingDirectory", set_working_dir(link, work_w.as_ptr())),
            ("SetIconLocation", set_icon(link, icon_w.as_ptr(), 0)),
        ] {
            if hr < 0 {
                result = Err(format!("{name}: 0x{:08X}", hr as u32));
                break;
            }
        }

        if result.is_ok() {
            let mut persist: *mut c_void = null_mut();
            let hr = query_interface(link, &IID_IPERSIST_FILE, &mut persist);
            if hr < 0 || persist.is_null() {
                result = Err(format!("QueryInterface(IPersistFile): 0x{:08X}", hr as u32));
            } else {
                let pvt = vtable(persist);
                let save: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32 =
                    std::mem::transmute(*pvt.add(6));
                let lnk_w = wide(&lnk_path.to_string_lossy());
                let hr = save(persist, lnk_w.as_ptr(), 1);
                if hr < 0 {
                    result = Err(format!("IPersistFile::Save: 0x{:08X}", hr as u32));
                }
                com_release(persist);
            }
        }

        com_release(link);
        result
    }
}

fn start_menu_links_dir() -> Option<PathBuf> {
    known_folder(CSIDL_PROGRAMS).map(|p| p.join(APP_NAME))
}

fn desktop_link_path() -> Option<PathBuf> {
    known_folder(CSIDL_DESKTOPDIRECTORY).map(|p| p.join(format!("{APP_NAME}.lnk")))
}

// ---------------------------------------------------------------------------
// Реестр
// ---------------------------------------------------------------------------

fn reg_open(subkey: &str, sam: u32) -> Result<Hkey, i32> {
    let sub = wide(subkey);
    let mut key: Hkey = null_mut();
    let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, sam, &mut key) };
    if rc == 0 {
        Ok(key)
    } else {
        Err(rc)
    }
}

fn reg_set_sz(key: Hkey, name: &str, value: &str) -> Result<(), String> {
    let name_w = wide(name);
    let value_w = wide(value);
    let rc = unsafe {
        RegSetValueExW(
            key,
            name_w.as_ptr(),
            0,
            REG_SZ,
            value_w.as_ptr() as *const u8,
            (value_w.len() * 2) as u32,
        )
    };
    if rc == 0 {
        Ok(())
    } else {
        Err(format!("не удалось записать «{name}» в реестр (код {rc})"))
    }
}

fn reg_set_dword(key: Hkey, name: &str, value: u32) -> Result<(), String> {
    let name_w = wide(name);
    let bytes = value.to_le_bytes();
    let rc = unsafe { RegSetValueExW(key, name_w.as_ptr(), 0, REG_DWORD, bytes.as_ptr(), 4) };
    if rc == 0 {
        Ok(())
    } else {
        Err(format!("не удалось записать «{name}» в реестр (код {rc})"))
    }
}

fn reg_query_sz(key: Hkey, name: &str) -> Result<Option<String>, i32> {
    let name_w = wide(name);
    let mut ty = 0u32;
    let mut size = 0u32;
    let rc = unsafe {
        RegQueryValueExW(
            key,
            name_w.as_ptr(),
            null_mut(),
            &mut ty,
            null_mut(),
            &mut size,
        )
    };
    if rc == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if rc != 0 {
        return Err(rc);
    }
    if ty != REG_SZ || size == 0 {
        return Ok(Some(String::new()));
    }
    let mut buf = vec![0u16; (size as usize / 2) + 1];
    let mut cb = (buf.len() * 2) as u32;
    let rc = unsafe {
        RegQueryValueExW(
            key,
            name_w.as_ptr(),
            null_mut(),
            &mut ty,
            buf.as_mut_ptr() as *mut u8,
            &mut cb,
        )
    };
    if rc != 0 {
        return Err(rc);
    }
    let units = (cb as usize / 2).min(buf.len());
    let end = buf[..units].iter().position(|&c| c == 0).unwrap_or(units);
    Ok(Some(String::from_utf16_lossy(&buf[..end])))
}

fn write_autostart(install_dir: &Path) -> Result<(), String> {
    let exe = install_dir.join(UI_NAME);
    let command = format!("\"{}\"", exe.display());
    let key = reg_open(RUN_SUBKEY, KEY_WRITE)
        .map_err(|rc| format!("не удалось открыть раздел автозагрузки (код {rc})"))?;
    let res = reg_set_sz(key, AUTOSTART_NAME, &command);
    unsafe { RegCloseKey(key) };
    res.map_err(|e| format!("не удалось включить автозагрузку: {e}"))
}

/// Удаляет значение автозагрузки, только если оно указывает в удаляемую папку.
fn remove_autostart_for(install_dir: &Path) -> Result<(), String> {
    let key = match reg_open(RUN_SUBKEY, KEY_READ | KEY_WRITE) {
        Ok(k) => k,
        Err(ERROR_FILE_NOT_FOUND) => return Ok(()),
        Err(rc) => return Err(format!("не удалось открыть раздел автозагрузки (код {rc})")),
    };
    let mut result = Ok(());
    match reg_query_sz(key, AUTOSTART_NAME) {
        Ok(Some(command)) => {
            let needle = norm_path(&install_dir.join(UI_NAME));
            let haystack = command.replace('/', "\\").to_lowercase();
            if haystack.contains(&needle) {
                let name_w = wide(AUTOSTART_NAME);
                let rc = unsafe { RegDeleteValueW(key, name_w.as_ptr()) };
                if rc != 0 && rc != ERROR_FILE_NOT_FOUND {
                    result = Err(format!("не удалось удалить автозагрузку (код {rc})"));
                }
            }
        }
        Ok(None) => {}
        Err(rc) => {
            result = Err(format!("не удалось прочитать автозагрузку (код {rc})"));
        }
    }
    unsafe { RegCloseKey(key) };
    result
}

fn write_uninstall_entry(install_dir: &Path, estimated_kb: u32) -> Result<(), String> {
    let sub = wide(UNINSTALL_SUBKEY);
    let mut key: Hkey = null_mut();
    let mut disp = 0u32;
    let rc = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            null_mut(),
            0,
            KEY_WRITE,
            null_mut(),
            &mut key,
            &mut disp,
        )
    };
    if rc != 0 {
        return Err(format!("не удалось открыть раздел удаления (код {rc})"));
    }

    let dir = trim_dir_display(install_dir);
    let icon = install_dir.join(UI_NAME);
    let uninstaller = install_dir.join(UNINSTALL_NAME);
    let res = (|| -> Result<(), String> {
        reg_set_sz(key, "DisplayName", APP_NAME)?;
        reg_set_sz(key, "DisplayVersion", APP_VERSION)?;
        reg_set_sz(key, "Publisher", APP_NAME)?;
        reg_set_sz(key, "InstallLocation", &dir)?;
        reg_set_sz(key, "DisplayIcon", &format!("{},0", icon.display()))?;
        reg_set_sz(
            key,
            "UninstallString",
            &format!("\"{}\" --uninstall", uninstaller.display()),
        )?;
        reg_set_sz(
            key,
            "QuietUninstallString",
            &format!("\"{}\" --uninstall /S", uninstaller.display()),
        )?;
        reg_set_dword(key, "EstimatedSize", estimated_kb.max(1))?;
        reg_set_dword(key, "NoModify", 1)?;
        reg_set_dword(key, "NoRepair", 1)?;
        Ok(())
    })();
    unsafe { RegCloseKey(key) };
    res
}

fn read_install_location() -> Option<PathBuf> {
    let key = reg_open(UNINSTALL_SUBKEY, KEY_READ).ok()?;
    let result = match reg_query_sz(key, "InstallLocation") {
        Ok(Some(s)) if !s.trim().is_empty() => Some(PathBuf::from(s)),
        _ => None,
    };
    unsafe { RegCloseKey(key) };
    result
}

fn delete_uninstall_entry() -> Result<(), String> {
    let sub = wide(UNINSTALL_SUBKEY);
    let rc = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, sub.as_ptr()) };
    if rc == 0 || rc == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(format!("не удалось удалить запись из списка программ (код {rc})"))
    }
}

// ---------------------------------------------------------------------------
// Процессы: закрыть запущенный RGHub из обновляемой папки
// ---------------------------------------------------------------------------

fn terminate_processes_in_dir(install_dir: &Path) -> Result<(), String> {
    let targets = [install_dir.join(UI_NAME), install_dir.join(CLI_NAME)];
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot.is_null() || snapshot as isize == -1 {
        return Err("не удалось получить список процессов".into());
    }

    let mut entry = ProcessEntry32W {
        dw_size: size_of::<ProcessEntry32W>() as u32,
        cnt_usage: 0,
        th32_process_id: 0,
        th32_default_heap_id: 0,
        th32_module_id: 0,
        cnt_threads: 0,
        th32_parent_process_id: 0,
        pc_pri_class_base: 0,
        dw_flags: 0,
        sz_exe_file: [0; 260],
    };

    let mut failed: Option<String> = None;
    let mut killed = 0usize;
    unsafe {
        let mut ok = Process32FirstW(snapshot, &mut entry);
        while ok != 0 {
            let pid = entry.th32_process_id;
            if pid != 0 {
                let h = OpenProcess(PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                if !h.is_null() {
                    let mut buf = vec![0u16; 32768];
                    let mut len = buf.len() as u32;
                    if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0 {
                        let image = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
                        if targets.iter().any(|t| same_path(&image, t)) {
                            if TerminateProcess(h, 1) != 0 {
                                WaitForSingleObject(h, 5000);
                                killed += 1;
                            } else if failed.is_none() {
                                failed = Some(format!(
                                    "не удалось закрыть запущенный RGHub (код {})",
                                    GetLastError()
                                ));
                            }
                        }
                    }
                    CloseHandle(h);
                }
            }
            entry.dw_size = size_of::<ProcessEntry32W>() as u32;
            ok = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
    }

    if let Some(e) = failed {
        return Err(format!("{e}. Закройте RGHub через меню значка в трее → «Выход» и повторите."));
    }
    if killed > 0 {
        thread::sleep(Duration::from_millis(300));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Файлы: установка, удаление, самоудаление
// ---------------------------------------------------------------------------

fn write_payload_file(dir: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let path = dir.join(name);
    fs::write(&path, bytes).map_err(|e| format!("не удалось записать {}: {e}", path.display()))?;
    Ok(path)
}

/// Копирует запущенный установщик в `<install_dir>\uninstall.exe`.
fn install_uninstaller(install_dir: &Path) -> Result<PathBuf, String> {
    let dst = install_dir.join(UNINSTALL_NAME);
    let current = std::env::current_exe()
        .map_err(|e| format!("не удалось определить путь установщика: {e}"))?;
    if same_path(&current, &dst) {
        return Ok(dst);
    }
    let src_bytes = fs::read(&current)
        .map_err(|e| format!("не удалось прочитать установщик {}: {e}", current.display()))?;
    fs::write(&dst, &src_bytes)
        .map_err(|e| format!("не удалось записать {}: {e}", dst.display()))?;
    Ok(dst)
}

fn dir_size_kb(dir: &Path) -> u32 {
    let mut total: u64 = 0;
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    total = total.saturating_add(meta.len());
                }
            }
        }
    }
    ((total + 1023) / 1024).min(u32::MAX as u64) as u32
}

/// Планирует удаление самой папки установки после выхода `uninstall.exe`.
/// Запущенный exe нельзя удалить напрямую, поэтому скрытый `cmd.exe`
/// ждёт завершения процесса, удаляет `uninstall.exe` и пустой каталог.
fn schedule_self_cleanup(exe: &Path, dir: &Path) -> bool {
    let exe_s = exe.to_string_lossy().replace('"', "");
    let dir_s = dir.to_string_lossy().replace('"', "");
    let script = format!(
        "\"ping 127.0.0.1 -n 3 >nul & del /F /Q \"{exe_s}\" >nul 2>&1 & rmdir \"{dir_s}\" >nul 2>&1\""
    );
    Command::new("cmd.exe")
        .args(["/D", "/C"])
        .raw_arg(script)
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .is_ok()
}

/// Удаляет только файлы, установленные RGHub. Если текущий exe (`uninstall.exe`)
/// лежит внутри папки, он удаляется отложенно через `cmd.exe` после выхода.
/// Возвращает `(запланировано_самоудаление, папка_не_пуста)`.
fn remove_installation(install_dir: &Path, current_exe: &Path) -> Result<(bool, bool), String> {
    if !install_dir.exists() {
        return Ok((false, false));
    }
    let current_inside = current_exe
        .parent()
        .map(|p| same_path(p, install_dir))
        .unwrap_or(false);

    let mut errors: Vec<String> = Vec::new();
    let mut skipped_self = false;
    for name in INSTALLED_FILES {
        let path = install_dir.join(name);
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                errors.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        if meta.is_dir() {
            // На месте файла программы оказался каталог — чужое не трогаем.
            errors.push(format!("{} — это папка, а не файл RGHub", path.display()));
            continue;
        }
        if current_inside && same_path(&path, current_exe) {
            skipped_self = true;
            continue;
        }
        let _ = clear_readonly(&path);
        if let Err(e) = fs::remove_file(&path) {
            if e.kind() != std::io::ErrorKind::NotFound {
                errors.push(format!("{}: {e}", path.display()));
            }
        }
    }
    if !errors.is_empty() {
        return Err(format!(
            "не удалось удалить некоторые файлы:\n{}",
            errors.join("\n")
        ));
    }

    if current_inside && skipped_self {
        if schedule_self_cleanup(current_exe, install_dir) {
            Ok((true, false))
        } else {
            Err("не удалось запустить отложенное удаление uninstall.exe".into())
        }
    } else {
        match fs::remove_dir(install_dir) {
            Ok(()) => Ok((false, false)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((false, false)),
            // 145 = ERROR_DIR_NOT_EMPTY: в папке остались посторонние файлы.
            Err(e) if e.raw_os_error() == Some(145) => Ok((false, true)),
            Err(e) => Err(format!(
                "не удалось удалить папку {}: {e}",
                install_dir.display()
            )),
        }
    }
}

fn clear_readonly(path: &Path) -> std::io::Result<()> {
    let meta = fs::metadata(path)?;
    let mut perms = meta.permissions();
    if perms.readonly() {
        perms.set_readonly(false);
        fs::set_permissions(path, perms)?;
    }
    Ok(())
}

fn purge_user_data(install_dir: &Path) -> Vec<String> {
    let mut warnings = Vec::new();
    let candidates = [
        roaming_appdata().map(|p| p.join(APP_NAME)),
        local_appdata().map(|p| p.join(APP_NAME)),
    ];
    for dir in candidates.into_iter().flatten() {
        if !dir.exists() {
            continue;
        }
        // Не удаляем каталог, внутри которого установлена сама программа.
        if path_has_prefix(install_dir, &dir) {
            warnings.push(format!(
                "папка данных {} совпадает с папкой установки и не удалена",
                dir.display()
            ));
            continue;
        }
        if let Err(e) = fs::remove_dir_all(&dir) {
            if e.kind() != std::io::ErrorKind::NotFound {
                warnings.push(format!("не удалось удалить {}: {e}", dir.display()));
            }
        }
    }
    warnings
}

fn cleanup_shortcuts() -> Vec<String> {
    let mut warnings = Vec::new();
    if let Some(desktop) = desktop_link_path() {
        if let Err(e) = fs::remove_file(&desktop) {
            if e.kind() != std::io::ErrorKind::NotFound {
                warnings.push(format!("не удалось удалить {}: {e}", desktop.display()));
            }
        }
    }
    if let Some(dir) = start_menu_links_dir() {
        let links = [
            dir.join(format!("{APP_NAME}.lnk")),
            dir.join("Удалить RGHub.lnk"),
        ];
        for link in &links {
            if let Err(e) = fs::remove_file(link) {
                if e.kind() != std::io::ErrorKind::NotFound {
                    warnings.push(format!("не удалось удалить {}: {e}", link.display()));
                }
            }
        }
        // Убираем папку, только если она пуста (не трогаем чужие файлы).
        let _ = fs::remove_dir(&dir);
    }
    // Установщик прошлых версий мог класть ярлык прямо в «Программы».
    if let Some(programs) = known_folder(CSIDL_PROGRAMS) {
        for name in [format!("{APP_NAME}.lnk"), "Удалить RGHub.lnk".to_string()] {
            let legacy = programs.join(name);
            let _ = fs::remove_file(&legacy);
        }
    }
    warnings
}

fn log_error(message: &str) {
    let line = format!("[{}] {message}\r\n", APP_VERSION);
    let candidates = [
        Some(std::env::temp_dir().join("rghub-setup-error.log")),
        local_appdata().map(|p| p.join(APP_NAME).join("setup-error.log")),
    ];
    for path in candidates.into_iter().flatten() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&path) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// Сценарии установки и удаления
// ---------------------------------------------------------------------------

struct InstallOutcome {
    install_dir: PathBuf,
    warnings: Vec<String>,
}

fn install(opts: &Options, install_dir: &Path) -> Result<InstallOutcome, String> {
    // Защита от запуска двух установщиков одновременно.
    let mutex_name = wide("Local\\rghub-setup-mutex");
    let mutex = unsafe { CreateMutexW(null_mut(), 0, mutex_name.as_ptr()) };
    if mutex.is_null() {
        return Err("не удалось создать мьютекс установщика".into());
    }
    let already = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if already {
        unsafe { CloseHandle(mutex) };
        return Err("другой экземпляр установщика RGHub уже запущен".into());
    }

    let result = (|| -> Result<InstallOutcome, String> {
        fs::create_dir_all(install_dir)
            .map_err(|e| format!("не удалось создать папку {}: {e}", install_dir.display()))?;

        // Обновление поверх запущенного приложения: аккуратно закрываем только
        // процессы RGHub, запущенные из этой же папки.
        terminate_processes_in_dir(install_dir)?;

        write_payload_file(install_dir, UI_NAME, UI_EXE)?;
        write_payload_file(install_dir, CLI_NAME, CLI_EXE)?;
        write_payload_file(install_dir, DLL_NAME, WEBVIEW2_LOADER)?;
        write_payload_file(install_dir, LICENSE_NAME, LICENSE_TEXT)?;
        write_payload_file(install_dir, README_NAME, README_TEXT)?;
        let uninstaller = install_uninstaller(install_dir)?;

        let mut warnings = Vec::new();
        let icon = install_dir.join(UI_NAME);
        let description = "RGHub — настройка мышей Logitech G по HID++ 2.0";

        if let Some(start_dir) = start_menu_links_dir() {
            let links = [
                (
                    start_dir.join(format!("{APP_NAME}.lnk")),
                    icon.clone(),
                    "",
                    description,
                    icon.clone(),
                ),
                (
                    start_dir.join("Удалить RGHub.lnk"),
                    uninstaller.clone(),
                    "--uninstall",
                    "Удалить RGHub",
                    uninstaller.clone(),
                ),
            ];
            for (lnk, target, args, desc, link_icon) in links {
                if let Err(e) = create_shortcut(
                    &lnk,
                    &target,
                    args,
                    desc,
                    install_dir,
                    &link_icon,
                ) {
                    warnings.push(format!("ярлык {}: {e}", lnk.display()));
                }
            }
        } else {
            warnings.push("не удалось определить папку меню «Пуск»".into());
        }

        if !opts.no_desktop {
            if let Some(lnk) = desktop_link_path() {
                if let Err(e) = create_shortcut(&lnk, &icon, "", description, install_dir, &icon) {
                    warnings.push(format!("ярлык {}: {e}", lnk.display()));
                }
            } else {
                warnings.push("не удалось определить папку рабочего стола".into());
            }
        }

        if opts.autostart {
            write_autostart(install_dir)?;
        }

        let estimated_kb = dir_size_kb(install_dir);
        write_uninstall_entry(install_dir, estimated_kb)?;

        Ok(InstallOutcome {
            install_dir: install_dir.to_path_buf(),
            warnings,
        })
    })();

    unsafe { CloseHandle(mutex) };
    result
}

struct UninstallOutcome {
    warnings: Vec<String>,
    self_cleanup: bool,
}

fn resolve_uninstall_dir(opts: &Options) -> Option<PathBuf> {
    if let Some(dir) = &opts.dir {
        return Some(dir.clone());
    }
    let current = std::env::current_exe().ok();
    if let Some(exe) = &current {
        let name = exe
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if name == UNINSTALL_NAME {
            if let Some(parent) = exe.parent() {
                if parent.join(UI_NAME).exists() || parent.join(CLI_NAME).exists() {
                    return Some(parent.to_path_buf());
                }
            }
        }
    }
    if let Some(dir) = read_install_location() {
        return Some(dir);
    }
    // Последний шанс: установщик лежит рядом с rghub-ui.exe.
    if let Some(exe) = current {
        if let Some(parent) = exe.parent() {
            if parent.join(UI_NAME).exists() {
                return Some(parent.to_path_buf());
            }
        }
    }
    None
}

fn uninstall(install_dir: &Path, purge: bool) -> Result<UninstallOutcome, String> {
    let current = std::env::current_exe()
        .map_err(|e| format!("не удалось определить путь деинсталлятора: {e}"))?;
    let mut warnings = Vec::new();

    // Сначала закрываем приложение, иначе файлы не удалить.
    terminate_processes_in_dir(install_dir)?;

    warnings.extend(cleanup_shortcuts());
    if let Err(e) = delete_uninstall_entry() {
        warnings.push(e);
    }
    if let Err(e) = remove_autostart_for(install_dir) {
        warnings.push(e);
    }
    if purge {
        warnings.extend(purge_user_data(install_dir));
    }
    let (self_cleanup, dir_not_empty) = remove_installation(install_dir, &current)?;
    if dir_not_empty {
        warnings.push(format!(
            "в папке {} остались посторонние файлы — они не удалялись",
            trim_dir_display(install_dir)
        ));
    }

    Ok(UninstallOutcome {
        warnings,
        self_cleanup,
    })
}

fn launch_gui(install_dir: &Path) -> Result<(), String> {
    let exe = install_dir.join(UI_NAME);
    Command::new(&exe)
        .current_dir(install_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("не удалось запустить {}: {e}", exe.display()))
}

fn report_error(opts: &Options, message: &str) -> i32 {
    log_error(message);
    if !opts.silent {
        message_box(
            &format!("Не удалось выполнить действие.\n\n{message}"),
            "RGHub Setup — ошибка",
            MB_OK | MB_ICONERROR,
        );
    }
    1
}

fn run_install(opts: &Options) -> i32 {
    let install_dir = match &opts.dir {
        Some(dir) => dir.clone(),
        None => match default_install_dir() {
            Ok(dir) => dir,
            Err(e) => return report_error(opts, &e),
        },
    };

    if !opts.silent {
        let existing = install_dir.join(UI_NAME).exists();
        let desktop_note = if opts.no_desktop {
            "Ярлык на рабочем столе создаваться не будет."
        } else {
            "Будут созданы ярлыки в меню «Пуск» и на рабочем столе."
        };
        let autostart_note = if opts.autostart {
            "\nRGHub будет добавлен в автозагрузку Windows."
        } else {
            ""
        };
        let text = if existing {
            format!(
                "Переустановить RGHub {APP_VERSION}?\n\nПапка установки:\n{}\n\nЗапущенный RGHub из этой папки будет закрыт.{autostart_note}",
                trim_dir_display(&install_dir)
            )
        } else {
            format!(
                "Установить RGHub {APP_VERSION} для текущего пользователя?\n\nПапка установки:\n{}\n\nПрава администратора не нужны. {desktop_note}{autostart_note}",
                trim_dir_display(&install_dir)
            )
        };
        let answer = message_box(
            &text,
            "RGHub Setup",
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        );
        if answer != IDYES {
            return 0;
        }
    }

    let outcome = match install(opts, &install_dir) {
        Ok(o) => o,
        Err(e) => return report_error(opts, &e),
    };

    for warning in &outcome.warnings {
        log_error(&format!("предупреждение: {warning}"));
    }

    let should_launch = if opts.silent {
        opts.run && !opts.no_run
    } else if opts.no_run {
        false
    } else {
        let mut text = format!(
            "RGHub {APP_VERSION} установлен.\n\nПапка: {}\n",
            trim_dir_display(&outcome.install_dir)
        );
        if !outcome.warnings.is_empty() {
            text.push_str("\nПредупреждения:\n");
            for w in &outcome.warnings {
                text.push_str("• ");
                text.push_str(w);
                text.push('\n');
            }
        }
        text.push_str("\nЗапустить RGHub сейчас?");
        message_box(&text, "RGHub Setup", MB_YESNO | MB_ICONINFORMATION) == IDYES
    };

    if should_launch {
        if let Err(e) = launch_gui(&outcome.install_dir) {
            if opts.silent {
                return report_error(opts, &e);
            }
            message_box(&e, "RGHub Setup", MB_OK | MB_ICONERROR);
        }
    }
    0
}

fn run_uninstall(opts: &Options) -> i32 {
    let install_dir = match resolve_uninstall_dir(opts) {
        Some(dir) => dir,
        None => {
            let message = "RGHub не найден: нет папки установки в реестре и рядом с деинсталлятором.";
            log_error(message);
            if !opts.silent {
                message_box(message, "RGHub Setup", MB_OK | MB_ICONINFORMATION);
            }
            return 0;
        }
    };

    if !opts.silent {
        let answer = message_box(
            &format!(
                "Удалить RGHub?\n\nПапка установки:\n{}\n\nБудут удалены файлы программы, ярлыки и запись в списке установленных программ.",
                trim_dir_display(&install_dir)
            ),
            "Удаление RGHub",
            MB_YESNO | MB_ICONQUESTION,
        );
        if answer != IDYES {
            return 0;
        }
    }

    let purge = if opts.purge {
        true
    } else if opts.silent {
        false
    } else {
        let answer = message_box(
            "Удалить также настройки и данные RGHub?\n\nДа — настройки, пресеты, фоны и кэш WebView2 будут стёрты.\nНет — настройки останутся для будущей установки.",
            "Удаление RGHub — данные",
            MB_YESNO | MB_ICONQUESTION,
        );
        answer == IDYES
    };

    let outcome = match uninstall(&install_dir, purge) {
        Ok(o) => o,
        Err(e) => return report_error(opts, &e),
    };
    for warning in &outcome.warnings {
        log_error(&format!("предупреждение: {warning}"));
    }

    if !opts.silent {
        let mut text = String::from("RGHub удалён.");
        if purge {
            text.push_str("\nНастройки и данные также удалены.");
        } else {
            text.push_str("\nНастройки и данные сохранены (их можно стереть ключом /PURGE).");
        }
        if outcome.self_cleanup {
            text.push_str("\nПапка установки будет очищена в течение пары секунд.");
        }
        if !outcome.warnings.is_empty() {
            text.push_str("\n\nПредупреждения:\n");
            for w in &outcome.warnings {
                text.push_str("• ");
                text.push_str(w);
                text.push('\n');
            }
        }
        message_box(&text, "RGHub Setup", MB_OK | MB_ICONINFORMATION);
    }
    0
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let mut opts = match parse_args(args.clone()) {
        Ok(o) => o,
        Err(e) => {
            let silent = args
                .iter()
                .any(|a| matches!(a.to_string_lossy().to_lowercase().as_str(), "/s" | "--silent"));
            log_error(&e);
            if silent {
                std::process::exit(2);
            }
            message_box(
                &format!("{e}\n\n{}", help_text()),
                "RGHub Setup",
                MB_OK | MB_ICONERROR,
            );
            std::process::exit(2);
        }
    };

    if opts.help {
        let text = help_text();
        if !opts.silent {
            message_box(&text, "RGHub Setup — справка", MB_OK | MB_ICONINFORMATION);
        } else {
            log_error(&text);
        }
        std::process::exit(0);
    }

    // Запущенный из папки установки uninstall.exe работает как деинсталлятор
    // даже без явного ключа /UNINSTALL.
    if !opts.uninstall {
        if let Ok(exe) = std::env::current_exe() {
            if exe
                .file_name()
                .map(|n| n.to_string_lossy().eq_ignore_ascii_case(UNINSTALL_NAME))
                .unwrap_or(false)
            {
                opts.uninstall = true;
            }
        }
    }

    let code = if opts.uninstall {
        run_uninstall(&opts)
    } else {
        run_install(&opts)
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    #[test]
    fn parse_silent_install() {
        let o = parse_args(os(&["/S", "/AUTOSTART", "/NODESKTOP"])).unwrap();
        assert!(o.silent && o.autostart && o.no_desktop && !o.uninstall);
        assert!(o.dir.is_none());
    }

    #[test]
    fn parse_dir_variants() {
        let o = parse_args(os(&["/S", r"/D=D:\Apps\RGHub"])).unwrap();
        assert_eq!(o.dir, Some(PathBuf::from(r"D:\Apps\RGHub")));
        let o = parse_args(os(&["--dir", r"C:\My Tools\RGHub", "--run"])).unwrap();
        assert_eq!(o.dir, Some(PathBuf::from(r"C:\My Tools\RGHub")));
        assert!(o.run);
        assert!(parse_args(os(&["/D=relative\\path"])).is_err());
    }

    #[test]
    fn parse_uninstall_and_errors() {
        let o = parse_args(os(&["/S", "/UNINSTALL", "/PURGE"])).unwrap();
        assert!(o.uninstall && o.purge);
        assert!(parse_args(os(&["/wat"])).is_err());
        assert!(parse_args(os(&["/D=   "])).is_err());
    }
}
