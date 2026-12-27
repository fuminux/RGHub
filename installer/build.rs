//! Подготовка payload установщика RGHub и встраивание Windows-ресурсов
//! (иконка + версия) без внешних утилит `windres`/`rc.exe` и без зависимостей.
//!
//! Payload берётся из уже собранного релиза приложения:
//!   target/release/rghub-ui.exe
//!   target/release/rghub.exe
//!   vendor/WebView2Loader.dll
//!   LICENSE
//! Поэтому сначала собирается приложение (`cargo build --release`), затем установщик.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.parent().expect("installer должен лежать в корне проекта").to_path_buf();
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    let payloads = [
        (root.join("target").join("release").join("rghub-ui.exe"), "rghub-ui.exe"),
        (root.join("target").join("release").join("rghub.exe"), "rghub.exe"),
        (root.join("vendor").join("WebView2Loader.dll"), "WebView2Loader.dll"),
        (root.join("LICENSE"), "LICENSE"),
        (root.join("README.md"), "README.md"),
    ];

    for (src, dst_name) in &payloads {
        println!("cargo:rerun-if-changed={}", src.display());
        if !src.exists() {
            panic!(
                "Не найден payload {}.\nСначала соберите приложение из корня проекта: cargo build --release",
                src.display()
            );
        }
        let dst = out_dir.join(dst_name);
        fs::copy(src, &dst).unwrap_or_else(|e| panic!("Не удалось скопировать {}: {e}", src.display()));
    }

    let ico_path = root.join("vendor").join("rghub.ico");
    println!("cargo:rerun-if-changed={}", ico_path.display());
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64") && ico_path.exists() {
        let ico = fs::read(&ico_path).unwrap_or_default();
        if let Some(obj) = build_rsrc_coff_x64(&ico) {
            let obj_path = out_dir.join("rghub_setup_res.o");
            fs::write(&obj_path, obj).expect("не удалось записать объект ресурсов");
            println!("cargo:rustc-link-arg-bin=rghub-setup={}", obj_path.display());
        }
    }
}

fn push_u16(buf: &mut Vec<u8>, v: u16) {
    buf.extend_from_slice(&v.to_le_bytes());
}
fn push_u32(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}
fn align4(buf: &mut Vec<u8>) {
    while buf.len() % 4 != 0 {
        buf.push(0);
    }
}
fn align8(buf: &mut Vec<u8>) {
    while buf.len() % 8 != 0 {
        buf.push(0);
    }
}
fn push_utf16z(buf: &mut Vec<u8>, s: &str) {
    for u in s.encode_utf16() {
        push_u16(buf, u);
    }
    push_u16(buf, 0);
}

fn version_string(key: &str, val: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let val_units: Vec<u16> = val.encode_utf16().chain(std::iter::once(0)).collect();
    push_u16(&mut out, 0);
    push_u16(&mut out, val_units.len() as u16);
    push_u16(&mut out, 1);
    push_utf16z(&mut out, key);
    align4(&mut out);
    for u in val_units {
        push_u16(&mut out, u);
    }
    let len = out.len() as u16;
    out[0..2].copy_from_slice(&len.to_le_bytes());
    out
}

fn version_block(key: &str, w_type: u16, value: &[u8], children: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    push_u16(&mut out, 0);
    push_u16(&mut out, value.len() as u16);
    push_u16(&mut out, w_type);
    push_utf16z(&mut out, key);
    align4(&mut out);
    out.extend_from_slice(value);
    for child in children {
        align4(&mut out);
        out.extend_from_slice(child);
    }
    let len = out.len() as u16;
    out[0..2].copy_from_slice(&len.to_le_bytes());
    out
}

fn parse_version(v: &str) -> (u16, u16, u16, u16) {
    let mut it = v.split('.').map(|p| p.parse::<u16>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
}

fn build_vs_version_info() -> Vec<u8> {
    let ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".into());
    let (maj, min, pat, build) = parse_version(&ver);
    let mut fixed = Vec::with_capacity(52);
    push_u32(&mut fixed, 0xFEEF_04BD);
    push_u32(&mut fixed, 0x0001_0000);
    push_u32(&mut fixed, ((maj as u32) << 16) | min as u32);
    push_u32(&mut fixed, ((pat as u32) << 16) | build as u32);
    push_u32(&mut fixed, ((maj as u32) << 16) | min as u32);
    push_u32(&mut fixed, ((pat as u32) << 16) | build as u32);
    push_u32(&mut fixed, 0x0000_003F);
    push_u32(&mut fixed, 0x0000_0000);
    push_u32(&mut fixed, 0x0004_0004);
    push_u32(&mut fixed, 0x0000_0001);
    push_u32(&mut fixed, 0);
    push_u32(&mut fixed, 0);
    push_u32(&mut fixed, 0);

    let ver_dotted = format!("{maj}.{min}.{pat}.{build}");
    let ver_short = format!("{maj}.{min}.{pat}");
    let strings = vec![
        version_string("CompanyName", "RGHub"),
        version_string("FileDescription", "Установщик RGHub"),
        version_string("FileVersion", &ver_dotted),
        version_string("InternalName", "rghub-setup"),
        version_string("OriginalFilename", "rghub-setup.exe"),
        version_string("ProductName", "RGHub Setup"),
        version_string("ProductVersion", &ver_short),
    ];
    let str_table = version_block("040904B0", 1, &[], &strings);
    let str_file_info = version_block("StringFileInfo", 1, &[], &[str_table]);
    let trans_val = 0x04B0_0409u32.to_le_bytes();
    let trans = version_block("Translation", 0, &trans_val, &[]);
    let var_file_info = version_block("VarFileInfo", 1, &[], &[trans]);
    version_block("VS_VERSION_INFO", 0, &fixed, &[str_file_info, var_file_info])
}

fn build_rsrc_coff_x64(ico: &[u8]) -> Option<Vec<u8>> {
    if ico.len() < 6 {
        return None;
    }
    let reserved = u16::from_le_bytes([ico[0], ico[1]]);
    let ico_type = u16::from_le_bytes([ico[2], ico[3]]);
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    if reserved != 0 || ico_type != 1 || count == 0 || ico.len() < 6 + count * 16 {
        return None;
    }

    let mut icon_blobs: Vec<(u16, Vec<u8>)> = Vec::with_capacity(count);
    let mut grp = Vec::with_capacity(6 + count * 14);
    push_u16(&mut grp, 0);
    push_u16(&mut grp, 1);
    push_u16(&mut grp, count as u16);
    for i in 0..count {
        let e = &ico[6 + i * 16..6 + (i + 1) * 16];
        let size = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as usize;
        let off = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as usize;
        if off + size > ico.len() {
            return None;
        }
        let id = (i + 1) as u16;
        grp.extend_from_slice(&e[0..12]);
        push_u16(&mut grp, id);
        icon_blobs.push((id, ico[off..off + size].to_vec()));
    }

    let ver_blob = build_vs_version_info();
    let types: Vec<(u16, Vec<(u16, Vec<u8>)>)> = vec![
        (3, icon_blobs),
        (14, vec![(1, grp)]),
        (16, vec![(1, ver_blob)]),
    ];
    const LANG_EN_US: u16 = 0x0409;
    let total_types = types.len();
    let total_ids: usize = types.iter().map(|(_, ids)| ids.len()).sum();
    let dir_size = |n: usize| 16 + n * 8;
    let mut cursor = dir_size(total_types);
    let mut type_dir_offsets = Vec::with_capacity(total_types);
    for (_, ids) in &types {
        type_dir_offsets.push(cursor);
        cursor += dir_size(ids.len());
    }
    let mut lang_dir_offsets: Vec<Vec<usize>> = Vec::with_capacity(total_types);
    for (_, ids) in &types {
        let mut v = Vec::with_capacity(ids.len());
        for _ in ids {
            v.push(cursor);
            cursor += dir_size(1);
        }
        lang_dir_offsets.push(v);
    }
    let data_entries_offset = cursor;
    cursor += total_ids * 16;
    while cursor % 8 != 0 {
        cursor += 1;
    }

    let mut rsrc = vec![0u8; cursor];
    let mut relocs: Vec<u32> = Vec::with_capacity(total_ids);
    let write_dir = |buf: &mut [u8], off: usize, entries: &[(u16, u32)]| {
        buf[off + 14..off + 16].copy_from_slice(&(entries.len() as u16).to_le_bytes());
        for (i, &(id, target)) in entries.iter().enumerate() {
            let eo = off + 16 + i * 8;
            buf[eo..eo + 4].copy_from_slice(&(id as u32).to_le_bytes());
            buf[eo + 4..eo + 8].copy_from_slice(&target.to_le_bytes());
        }
    };
    let root_entries: Vec<(u16, u32)> = types
        .iter()
        .enumerate()
        .map(|(ti, (tid, _))| (*tid, 0x8000_0000 | type_dir_offsets[ti] as u32))
        .collect();
    write_dir(&mut rsrc, 0, &root_entries);

    let mut data_idx = 0usize;
    for (ti, (_, ids)) in types.iter().enumerate() {
        let id_entries: Vec<(u16, u32)> = ids
            .iter()
            .enumerate()
            .map(|(ii, (id, _))| (*id, 0x8000_0000 | lang_dir_offsets[ti][ii] as u32))
            .collect();
        write_dir(&mut rsrc, type_dir_offsets[ti], &id_entries);
        for (ii, (_, blob)) in ids.iter().enumerate() {
            let entry_off = data_entries_offset + data_idx * 16;
            write_dir(&mut rsrc, lang_dir_offsets[ti][ii], &[(LANG_EN_US, entry_off as u32)]);
            align8(&mut rsrc);
            let blob_off = rsrc.len() as u32;
            rsrc.extend_from_slice(blob);
            rsrc[entry_off..entry_off + 4].copy_from_slice(&blob_off.to_le_bytes());
            rsrc[entry_off + 4..entry_off + 8].copy_from_slice(&(blob.len() as u32).to_le_bytes());
            relocs.push(entry_off as u32);
            data_idx += 1;
        }
    }
    align4(&mut rsrc);

    let raw_off = 20 + 40;
    let reloc_off = raw_off + rsrc.len();
    let sym_off = reloc_off + relocs.len() * 10;
    let mut obj = Vec::with_capacity(sym_off + 18 + 4);
    push_u16(&mut obj, 0x8664);
    push_u16(&mut obj, 1);
    push_u32(&mut obj, 0);
    push_u32(&mut obj, sym_off as u32);
    push_u32(&mut obj, 1);
    push_u16(&mut obj, 0);
    push_u16(&mut obj, 0);
    obj.extend_from_slice(b".rsrc\0\0\0");
    push_u32(&mut obj, 0);
    push_u32(&mut obj, 0);
    push_u32(&mut obj, rsrc.len() as u32);
    push_u32(&mut obj, raw_off as u32);
    push_u32(&mut obj, reloc_off as u32);
    push_u32(&mut obj, 0);
    push_u16(&mut obj, relocs.len() as u16);
    push_u16(&mut obj, 0);
    push_u32(&mut obj, 0x4000_0040);
    obj.extend_from_slice(&rsrc);
    for rva_field_off in relocs {
        push_u32(&mut obj, rva_field_off);
        push_u32(&mut obj, 0);
        push_u16(&mut obj, 0x0003);
    }
    obj.extend_from_slice(b".rsrc\0\0\0");
    push_u32(&mut obj, 0);
    push_u16(&mut obj, 1);
    push_u16(&mut obj, 0);
    obj.push(3);
    obj.push(0);
    push_u32(&mut obj, 4);
    Some(obj)
}

#[allow(dead_code)]
fn _unused(_: &Path) {}
