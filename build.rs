//! Копирует WebView2Loader.dll рядом с исполняемым файлом и встраивает
//! Windows-ресурсы (иконка RGHub для Проводника/панели задач + метаданные
//! версии `ProductName = RGHub` / `FileDescription = RGHub`) в `rghub-ui.exe`
//! без внешних утилит (`windres`/`rc.exe`) и без новых крейтов.

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let src = manifest.join("vendor").join("WebView2Loader.dll");
    println!("cargo:rerun-if-changed={}", src.display());
    let Ok(out_dir_str) = env::var("OUT_DIR") else {
        return;
    };
    let out_dir = PathBuf::from(&out_dir_str);

    if !src.exists() {
        println!(
            "cargo:warning=не найден vendor/WebView2Loader.dll — rghub-ui.exe не запустится без WebView2Loader.dll рядом"
        );
    } else {
        let profile = env::var("PROFILE").unwrap_or_else(|_| "release".into());
        if let Some(profile_dir) = out_dir
            .ancestors()
            .find(|p| p.file_name().and_then(|n| n.to_str()) == Some(profile.as_str()))
            .map(PathBuf::from)
        {
            let dst = profile_dir.join("WebView2Loader.dll");
            if let Err(e) = fs::copy(&src, &dst) {
                println!(
                    "cargo:warning=не удалось скопировать WebView2Loader.dll в {}: {e}",
                    dst.display()
                );
            }
        } else {
            println!("cargo:warning=не удалось найти каталог профиля в {out_dir_str}");
        }
    }

    // Встраиваем иконку и VS_VERSION_INFO прямо в COFF .rsrc для x86_64.
    let ico_path = manifest.join("vendor").join("rghub.ico");
    println!("cargo:rerun-if-changed={}", ico_path.display());
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64") && ico_path.exists() {
        if let Ok(ico) = fs::read(&ico_path) {
            if let Some(obj) = build_rsrc_coff_x64(&ico) {
                let obj_path = out_dir.join("rghub_res.o");
                if fs::write(&obj_path, obj).is_ok() {
                    println!("cargo:rustc-link-arg-bin=rghub-ui={}", obj_path.display());
                }
            }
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

fn build_version_string_pair(key: &str, val: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let val_units: Vec<u16> = val.encode_utf16().chain(std::iter::once(0)).collect();
    push_u16(&mut out, 0); // wLength (заполним ниже)
    push_u16(&mut out, val_units.len() as u16); // wValueLength (в WCHAR)
    push_u16(&mut out, 1); // wType = текст
    push_utf16z(&mut out, key);
    align4(&mut out);
    for u in val_units {
        push_u16(&mut out, u);
    }
    let len = out.len() as u16;
    out[0..2].copy_from_slice(&len.to_le_bytes());
    out
}

fn build_version_block(key: &str, w_type: u16, value: &[u8], children: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    push_u16(&mut out, 0); // wLength
    push_u16(&mut out, value.len() as u16); // wValueLength (в байтах)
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

fn build_vs_version_info() -> Vec<u8> {
    let mut fixed = Vec::with_capacity(52);
    push_u32(&mut fixed, 0xFEEF_04BD); // dwSignature
    push_u32(&mut fixed, 0x0001_0000); // dwStrucVersion
    push_u32(&mut fixed, 0x0000_0001); // dwFileVersionMS (0.1)
    push_u32(&mut fixed, 0x0000_0000); // dwFileVersionLS (0.0)
    push_u32(&mut fixed, 0x0000_0001); // dwProductVersionMS
    push_u32(&mut fixed, 0x0000_0000); // dwProductVersionLS
    push_u32(&mut fixed, 0x0000_003F); // dwFileFlagsMask
    push_u32(&mut fixed, 0x0000_0000); // dwFileFlags
    push_u32(&mut fixed, 0x0004_0004); // VOS_NT_WINDOWS32
    push_u32(&mut fixed, 0x0000_0001); // VFT_APP
    push_u32(&mut fixed, 0); // dwFileSubtype
    push_u32(&mut fixed, 0); // dwFileDateMS
    push_u32(&mut fixed, 0); // dwFileDateLS

    let strings = vec![
        build_version_string_pair("CompanyName", "RGHub"),
        build_version_string_pair("FileDescription", "RGHub"),
        build_version_string_pair("FileVersion", "0.1.0.0"),
        build_version_string_pair("InternalName", "rghub-ui"),
        build_version_string_pair("OriginalFilename", "rghub-ui.exe"),
        build_version_string_pair("ProductName", "RGHub"),
        build_version_string_pair("ProductVersion", "0.1.0"),
    ];
    let str_table = build_version_block("040904B0", 1, &[], &strings);
    let str_file_info = build_version_block("StringFileInfo", 1, &[], &[str_table]);
    let trans_val = 0x04B0_0409u32.to_le_bytes(); // lang 0x0409, cp 0x04B0 (1200 UTF-16)
    let trans = build_version_block("Translation", 0, &trans_val, &[]);
    let var_file_info = build_version_block("VarFileInfo", 1, &[], &[trans]);

    build_version_block(
        "VS_VERSION_INFO",
        0,
        &fixed,
        &[str_file_info, var_file_info],
    )
}

/// Разбирает `.ico` и собирает валидный x86_64 COFF `.o` со структурой `.rsrc`:
/// `RT_ICON` (3), `RT_GROUP_ICON` (14, ID 1), `RT_VERSION` (16, ID 1).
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

    // Дерево ресурсов: типы должны идти по возрастанию ID (3, 14, 16).
    let types: Vec<(u16, Vec<(u16, Vec<u8>)>)> = vec![
        (3, icon_blobs),
        (14, vec![(1, grp)]),
        (16, vec![(1, ver_blob)]),
    ];
    const LANG_EN_US: u16 = 0x0409;

    // Считаем размеры заголовков директорий и таблиц записей.
    let total_types = types.len();
    let total_ids: usize = types.iter().map(|(_, ids)| ids.len()).sum();

    let dir_size = |n: usize| 16 + n * 8;
    let mut cursor = dir_size(total_types); // root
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
            write_dir(
                &mut rsrc,
                lang_dir_offsets[ti][ii],
                &[(LANG_EN_US, entry_off as u32)],
            );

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

    // Сборка COFF object (.rsrc section + relocations + 1 symbol + empty string table).
    let raw_off = 20 + 40;
    let reloc_off = raw_off + rsrc.len();
    let sym_off = reloc_off + relocs.len() * 10;

    let mut obj = Vec::with_capacity(sym_off + 18 + 4);
    // IMAGE_FILE_HEADER (20 bytes)
    push_u16(&mut obj, 0x8664); // AMD64
    push_u16(&mut obj, 1); // NumberOfSections
    push_u32(&mut obj, 0); // TimeDateStamp
    push_u32(&mut obj, sym_off as u32);
    push_u32(&mut obj, 1); // NumberOfSymbols
    push_u16(&mut obj, 0); // SizeOfOptionalHeader
    push_u16(&mut obj, 0); // Characteristics

    // IMAGE_SECTION_HEADER (40 bytes)
    obj.extend_from_slice(b".rsrc\0\0\0");
    push_u32(&mut obj, 0); // VirtualSize (в объектных файлах 0)
    push_u32(&mut obj, 0); // VirtualAddress
    push_u32(&mut obj, rsrc.len() as u32);
    push_u32(&mut obj, raw_off as u32);
    push_u32(&mut obj, reloc_off as u32);
    push_u32(&mut obj, 0); // PointerToLinenumbers
    push_u16(&mut obj, relocs.len() as u16);
    push_u16(&mut obj, 0); // NumberOfLinenumbers
    push_u32(&mut obj, 0x4000_0040); // INITIALIZED_DATA | MEM_READ

    // Section raw data
    obj.extend_from_slice(&rsrc);

    // Relocations (IMAGE_REL_AMD64_ADDR32NB = 0x0003)
    for rva_field_off in relocs {
        push_u32(&mut obj, rva_field_off);
        push_u32(&mut obj, 0); // symbol index 0 (.rsrc)
        push_u16(&mut obj, 0x0003);
    }

    // Symbol table (18 bytes)
    obj.extend_from_slice(b".rsrc\0\0\0");
    push_u32(&mut obj, 0); // Value
    push_u16(&mut obj, 1); // SectionNumber (1-based)
    push_u16(&mut obj, 0); // Type
    obj.push(3); // StorageClass = STATIC
    obj.push(0); // NumberOfAuxSymbols

    // String table (4 bytes)
    push_u32(&mut obj, 4);

    Some(obj)
}
