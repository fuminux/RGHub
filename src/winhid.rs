//! Минимальная обёртка над Win32 HID API (hid.dll / setupapi.dll / kernel32.dll).
//! Без внешних крейтов: только FFI и `std`.
//!
//! Устройства открываются в overlapped-режиме, чтобы можно было читать
//! входные репорты с таймаутом через `WaitForSingleObject` + `CancelIoEx`.

#![allow(non_snake_case, clippy::missing_safety_doc)]

use std::ffi::c_void;
use std::io;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

pub type HANDLE = *mut c_void;
type BOOL = i32;
type NTSTATUS = i32;
type BOOLEAN = u8;

const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const FILE_SHARE_READ: u32 = 0x0000_0001;
const FILE_SHARE_WRITE: u32 = 0x0000_0002;
const OPEN_EXISTING: u32 = 3;
const FILE_FLAG_OVERLAPPED: u32 = 0x4000_0000;
const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;
const ERROR_IO_PENDING: u32 = 997;
const WAIT_OBJECT_0: u32 = 0x0000_0000;
const WAIT_TIMEOUT: u32 = 0x0000_0102;
const DIGCF_PRESENT: u32 = 0x0000_0002;
const DIGCF_DEVICEINTERFACE: u32 = 0x0000_0010;

/// HIDP_STATUS_SUCCESS == 0x00110000 (это NTSTATUS, а не 0).
const HIDP_STATUS_SUCCESS: NTSTATUS = 0x0011_0000;
const HID_USAGE_PAGE_VENDOR: u16 = 0xFF00;

#[repr(C)]
#[derive(Copy, Clone)]
struct GUID {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C)]
struct SP_DEVICE_INTERFACE_DATA {
    cb_size: u32,
    interface_class_guid: GUID,
    flags: u32,
    reserved: usize,
}

#[repr(C)]
struct HIDD_ATTRIBUTES {
    size: u32,
    vendor_id: u16,
    product_id: u16,
    version_number: u16,
}

/// Раскладка HIDP_CAPS: все поля — USHORT (u16), включая счётчики.
#[repr(C)]
struct HIDP_CAPS {
    usage: u16,
    usage_page: u16,
    input_report_byte_length: u16,
    output_report_byte_length: u16,
    feature_report_byte_length: u16,
    reserved: [u16; 17],
    number_link_collection_nodes: u16,
    number_input_button_caps: u16,
    number_input_value_caps: u16,
    number_input_data_indices: u16,
    number_output_button_caps: u16,
    number_output_value_caps: u16,
    number_output_data_indices: u16,
    number_feature_button_caps: u16,
    number_feature_value_caps: u16,
    number_feature_data_indices: u16,
}

#[repr(C)]
struct OVERLAPPED {
    internal: usize,
    internal_high: usize,
    offset: u32,
    offset_high: u32,
    h_event: HANDLE,
}

#[link(name = "setupapi")]
extern "system" {
    fn SetupDiGetClassDevsW(
        class_guid: *const GUID,
        enumerator: *const u16,
        hwnd_parent: HANDLE,
        flags: u32,
    ) -> HANDLE;
    fn SetupDiEnumDeviceInterfaces(
        device_info_set: HANDLE,
        device_info_data: *mut c_void,
        interface_class_guid: *const GUID,
        member_index: u32,
        device_interface_data: *mut SP_DEVICE_INTERFACE_DATA,
    ) -> BOOL;
    fn SetupDiGetDeviceInterfaceDetailW(
        device_info_set: HANDLE,
        device_interface_data: *mut SP_DEVICE_INTERFACE_DATA,
        device_interface_detail_data: *mut c_void,
        detail_data_size: u32,
        required_size: *mut u32,
        device_info_data: *mut c_void,
    ) -> BOOL;
    fn SetupDiDestroyDeviceInfoList(device_info_set: HANDLE) -> BOOL;
}

// hid.dll подгружаем динамически через LoadLibraryW/GetProcAddress: в
// MinGW-тулчейне может не быть libhid.a (и dlltool для raw-dylib).
// Сигнатуры функций hid.dll:
type FnHidGetHidGuid = unsafe extern "system" fn(*mut GUID);
type FnHidGetAttributes =
    unsafe extern "system" fn(HANDLE, *mut HIDD_ATTRIBUTES) -> BOOLEAN;
type FnHidGetPreparsedData =
    unsafe extern "system" fn(HANDLE, *mut *mut c_void) -> BOOLEAN;
type FnHidFreePreparsedData = unsafe extern "system" fn(*mut c_void) -> BOOLEAN;
type FnHidPGetCaps = unsafe extern "system" fn(*mut c_void, *mut HIDP_CAPS) -> NTSTATUS;

struct HidApi {
    get_hid_guid: FnHidGetHidGuid,
    get_attributes: FnHidGetAttributes,
    get_preparsed_data: FnHidGetPreparsedData,
    free_preparsed_data: FnHidFreePreparsedData,
    get_caps: FnHidPGetCaps,
}

// Указатели на функции Send+Sync; DLL остаётся загруженной до конца процесса.
unsafe impl Send for HidApi {}
unsafe impl Sync for HidApi {}

fn hid_api() -> io::Result<&'static HidApi> {
    use std::sync::OnceLock;
    static API: OnceLock<HidApi> = OnceLock::new();
    if let Some(api) = API.get() {
        return Ok(api);
    }
    unsafe {
        let lib_name: Vec<u16> = "hid.dll\0".encode_utf16().collect();
        let module = LoadLibraryW(lib_name.as_ptr());
        if module.is_null() {
            return Err(io::Error::last_os_error());
        }
        let get = |name: &[u8]| -> io::Result<*const c_void> {
            let p = GetProcAddress(module, name.as_ptr() as *const i8);
            if p.is_null() {
                Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("hid.dll: нет функции {}", String::from_utf8_lossy(&name[..name.len() - 1])),
                ))
            } else {
                Ok(p)
            }
        };
        let api = HidApi {
            get_hid_guid: std::mem::transmute::<*const c_void, FnHidGetHidGuid>(get(b"HidD_GetHidGuid\0")?),
            get_attributes: std::mem::transmute::<*const c_void, FnHidGetAttributes>(get(b"HidD_GetAttributes\0")?),
            get_preparsed_data: std::mem::transmute::<*const c_void, FnHidGetPreparsedData>(get(b"HidD_GetPreparsedData\0")?),
            free_preparsed_data: std::mem::transmute::<*const c_void, FnHidFreePreparsedData>(get(b"HidD_FreePreparsedData\0")?),
            get_caps: std::mem::transmute::<*const c_void, FnHidPGetCaps>(get(b"HidP_GetCaps\0")?),
        };
        let _ = API.set(api);
        Ok(API.get().expect("HidApi только что инициализирован"))
    }
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(
        lp_file_name: *const u16,
        desired_access: u32,
        share_mode: u32,
        security_attributes: *mut c_void,
        creation_disposition: u32,
        flags_and_attributes: u32,
        template_file: HANDLE,
    ) -> HANDLE;
    fn ReadFile(
        h_file: HANDLE,
        buffer: *mut c_void,
        n_bytes_to_read: u32,
        n_bytes_read: *mut u32,
        overlapped: *mut OVERLAPPED,
    ) -> BOOL;
    fn WriteFile(
        h_file: HANDLE,
        buffer: *const c_void,
        n_bytes_to_write: u32,
        n_bytes_written: *mut u32,
        overlapped: *mut OVERLAPPED,
    ) -> BOOL;
    fn GetOverlappedResult(
        h_file: HANDLE,
        overlapped: *mut OVERLAPPED,
        n_bytes_transferred: *mut u32,
        wait: BOOL,
    ) -> BOOL;
    fn CancelIoEx(h_file: HANDLE, overlapped: *mut OVERLAPPED) -> BOOL;
    fn CreateEventW(
        event_attributes: *mut c_void,
        manual_reset: BOOL,
        initial_state: BOOL,
        name: *const u16,
    ) -> HANDLE;
    fn WaitForSingleObject(handle: HANDLE, milliseconds: u32) -> u32;
    fn ResetEvent(handle: HANDLE) -> BOOL;
    fn CloseHandle(handle: HANDLE) -> BOOL;
    fn SetConsoleOutputCP(code_page: u32) -> BOOL;
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> HANDLE;
    fn GetProcAddress(h_module: HANDLE, lp_proc_name: *const i8) -> *const c_void;
}

/// Включает UTF-8 вывод в консоли Windows, чтобы русские сообщения не превращались в кракозябры.
pub fn init_console_utf8() {
    unsafe {
        SetConsoleOutputCP(65001);
    }
}

/// Открытый HID-интерфейс.
pub struct HidDevice {
    handle: HANDLE,
    event: HANDLE,
    /// Максимальный размер входного репорта (включая Report ID).
    pub input_len: usize,
    /// Максимальный размер выходного репорта (включая Report ID).
    pub output_len: usize,
    /// Путь устройства в UTF-16 без нуля (для повторного открытия).
    pub path_wide: Vec<u16>,
    pub vid: u16,
    pub pid: u16,
    pub usage_page: u16,
}

impl HidDevice {
    /// Открывает HID-интерфейс по пути и читает его атрибуты/CAPS.
    pub fn open(path: &[u16]) -> io::Result<HidDevice> {
        let mut wide: Vec<u16> = Vec::with_capacity(path.len() + 1);
        wide.extend_from_slice(path);
        wide.push(0);

        unsafe {
            let handle = CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null_mut(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                null_mut(),
            );
            if handle == INVALID_HANDLE_VALUE {
                return Err(io::Error::last_os_error());
            }

            let api = hid_api()?;
            let mut attrs: HIDD_ATTRIBUTES = zeroed();
            attrs.size = size_of::<HIDD_ATTRIBUTES>() as u32;
            if (api.get_attributes)(handle, &mut attrs) == 0 {
                let err = io::Error::last_os_error();
                CloseHandle(handle);
                return Err(err);
            }

            let mut preparsed: *mut c_void = null_mut();
            if (api.get_preparsed_data)(handle, &mut preparsed) == 0 {
                let err = io::Error::last_os_error();
                CloseHandle(handle);
                return Err(err);
            }
            let mut caps: HIDP_CAPS = zeroed();
            let status = (api.get_caps)(preparsed, &mut caps);
            (api.free_preparsed_data)(preparsed);
            if status != HIDP_STATUS_SUCCESS {
                CloseHandle(handle);
                return Err(io::Error::new(
                    io::ErrorKind::Other,
                    format!("HidP_GetCaps failed: {status:#x}"),
                ));
            }

            let event = CreateEventW(null_mut(), 1, 0, null());
            if event.is_null() {
                let err = io::Error::last_os_error();
                CloseHandle(handle);
                return Err(err);
            }

            Ok(HidDevice {
                handle,
                event,
                input_len: caps.input_report_byte_length as usize,
                output_len: caps.output_report_byte_length as usize,
                path_wide: path.to_vec(),
                vid: attrs.vendor_id,
                pid: attrs.product_id,
                usage_page: caps.usage_page,
            })
        }
    }

    /// Ждёт завершения overlapped-операции. `Ok(None)` — таймаут (операция отменена).
    unsafe fn wait_io(&self, ov: *mut OVERLAPPED, timeout_ms: u32) -> io::Result<Option<usize>> {
        let w = WaitForSingleObject(self.event, timeout_ms);
        if w == WAIT_OBJECT_0 {
            let mut n = 0u32;
            if GetOverlappedResult(self.handle, ov, &mut n, 1) != 0 {
                Ok(Some(n as usize))
            } else {
                Err(io::Error::last_os_error())
            }
        } else {
            // Таймаут (или ошибка ожидания) — отменяем операцию и обязательно
            // дожидаемся её завершения, чтобы не оставить висящий указатель на OVERLAPPED.
            CancelIoEx(self.handle, ov);
            let mut n = 0u32;
            GetOverlappedResult(self.handle, ov, &mut n, 1);
            if w == WAIT_TIMEOUT {
                Ok(None)
            } else {
                Err(io::Error::last_os_error())
            }
        }
    }

    /// Отправляет выходной репорт. Windows HID любит, чтобы длина записи
    /// совпадала с OutputReportByteLength, поэтому при необходимости
    /// дополняем нулями (как hidapi).
    pub fn write_report(&self, data: &[u8], timeout_ms: u32) -> io::Result<usize> {
        let total = data.len().max(self.output_len.max(1));
        let mut padded;
        let bytes: &[u8] = if total > data.len() {
            padded = vec![0u8; total];
            padded[..data.len()].copy_from_slice(data);
            &padded
        } else {
            data
        };
        unsafe {
            let mut ov: OVERLAPPED = zeroed();
            ov.h_event = self.event;
            ResetEvent(self.event);
            let mut n = 0u32;
            let ok = WriteFile(
                self.handle,
                bytes.as_ptr() as *const c_void,
                bytes.len() as u32,
                &mut n,
                &mut ov,
            );
            if ok != 0 {
                return Ok(n as usize);
            }
            let err = io::Error::last_os_error();
            if err.raw_os_error() != Some(ERROR_IO_PENDING as i32) {
                return Err(err);
            }
            match self.wait_io(&mut ov, timeout_ms)? {
                Some(n) => Ok(n),
                None => Err(io::Error::new(io::ErrorKind::TimedOut, "HID write timeout")),
            }
        }
    }

    /// Читает входной репорт. `Ok(None)` — за timeout_ms ничего не пришло.
    pub fn read_report(&self, buf: &mut [u8], timeout_ms: u32) -> io::Result<Option<usize>> {
        unsafe {
            let mut ov: OVERLAPPED = zeroed();
            ov.h_event = self.event;
            ResetEvent(self.event);
            let mut n = 0u32;
            let ok = ReadFile(
                self.handle,
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as u32,
                &mut n,
                &mut ov,
            );
            if ok != 0 {
                return Ok(Some(n as usize));
            }
            let err = io::Error::last_os_error();
            if err.raw_os_error() != Some(ERROR_IO_PENDING as i32) {
                return Err(err);
            }
            self.wait_io(&mut ov, timeout_ms)
        }
    }

    /// Вычитывает и выбрасывает всё, что уже накопилось в очереди входных репортов.
    pub fn drain(&self) {
        let mut buf = vec![0u8; self.input_len.max(20)];
        for _ in 0..64 {
            match self.read_report(&mut buf, 0) {
                Ok(Some(_)) => continue,
                _ => break,
            }
        }
    }
}

impl Drop for HidDevice {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.event);
            CloseHandle(self.handle);
        }
    }
}

/// Перечисляет все HID-интерфейсы Logitech (VID 0x046D) с vendor-defined
/// usage page 0xFF00, достаточно длинными репортами для HID++ 2.0.
pub fn enumerate_logitech_vendor() -> Vec<HidDevice> {
    let mut out = Vec::new();
    unsafe {
        let Ok(api) = hid_api() else {
            return out;
        };
        let mut guid: GUID = zeroed();
        (api.get_hid_guid)(&mut guid);

        let set = SetupDiGetClassDevsW(
            &guid,
            null(),
            null_mut(),
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        );
        if set == INVALID_HANDLE_VALUE {
            return out;
        }

        let mut index = 0u32;
        loop {
            let mut did: SP_DEVICE_INTERFACE_DATA = zeroed();
            did.cb_size = size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            if SetupDiEnumDeviceInterfaces(set, null_mut(), &guid, index, &mut did) == 0 {
                break;
            }
            index += 1;

            let mut required = 0u32;
            SetupDiGetDeviceInterfaceDetailW(
                set,
                &mut did,
                null_mut(),
                0,
                &mut required,
                null_mut(),
            );
            if required == 0 {
                continue;
            }
            // Буфер выравниваем по 8 байт (Vec<u64>), размер — с запасом.
            let words = (required as usize + 7) / 8;
            let mut buf: Vec<u64> = vec![0; words.max(1)];
            let ptr = buf.as_mut_ptr() as *mut c_void;
            // cbSize = 8 на x64, 6 на x86 (так исторически требует SetupAPI).
            let cb_size: u32 = if size_of::<usize>() == 8 { 8 } else { 6 };
            *(ptr as *mut u32) = cb_size;
            let ok = SetupDiGetDeviceInterfaceDetailW(
                set,
                &mut did,
                ptr,
                required,
                null_mut(),
                null_mut(),
            );
            if ok == 0 {
                let _ = io::Error::last_os_error();
                continue;
            }

            // SP_DEVICE_INTERFACE_DETAIL_DATA_W: DWORD cbSize, затем WCHAR[].
            let path_ptr = (ptr as *const u8).add(4) as *const u16;
            let mut len = 0usize;
            while len < 4096 && *path_ptr.add(len) != 0 {
                len += 1;
            }
            let path_wide = std::slice::from_raw_parts(path_ptr, len).to_vec();
            let path_lower = String::from_utf16_lossy(&path_wide).to_lowercase();

            // Быстрый фильтр до открытия: в путях USB HID есть vid_046d.
            if !path_lower.contains("vid_046d") {
                continue;
            }

            if let Ok(dev) = HidDevice::open(&path_wide) {
                if dev.vid == 0x046D
                    && dev.usage_page == HID_USAGE_PAGE_VENDOR
                    && dev.input_len >= 20
                    && dev.output_len >= 20
                {
                    out.push(dev);
                }
            }
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    out
}
