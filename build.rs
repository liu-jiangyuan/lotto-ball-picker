use std::{
    convert::TryInto,
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let Ok(out_dir) = env::var("OUT_DIR") else {
        return;
    };
    let out_path = PathBuf::from(&out_dir);

    // 1. 将 assets/icon.ico 转换为标准 Win32 .res 资源并嵌入 Windows PE (.exe) 图标段
    if let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") {
        let ico_path = Path::new(&manifest_dir).join("assets").join("icon.ico");
        if let Ok(ico_bytes) = fs::read(&ico_path) {
            if let Some(res_bytes) = ico_to_win32_res(&ico_bytes) {
                let res_path = out_path.join("app_icon.res");
                if fs::write(&res_path, res_bytes).is_ok() {
                    println!("cargo:rustc-link-arg-bins={}", res_path.display());
                }
            }
        }
    }

    // 2. 构建期辅助：若使用动态 WebView2Loader.dll（如本地 gnu/gnullvm 目标），将其同步到 exe 同级目录
    let Some(build_dir) = out_path
        .ancestors()
        .find(|p| p.file_name().and_then(|n| n.to_str()) == Some("build"))
    else {
        return;
    };
    let Some(profile_dir) = build_dir.parent() else {
        return;
    };

    let nested_dir = build_dir.join("webview2-com-sys");
    if let Ok(hashes) = fs::read_dir(&nested_dir) {
        for h in hashes.flatten() {
            let candidate = h.path().join("out").join("x64").join("WebView2Loader.dll");
            if candidate.is_file() {
                let _ = fs::copy(&candidate, profile_dir.join("WebView2Loader.dll"));
                return;
            }
        }
    }

    if let Ok(entries) = fs::read_dir(build_dir) {
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with("webview2-com-sys-") {
                let candidate = entry.path().join("out").join("x64").join("WebView2Loader.dll");
                if candidate.is_file() {
                    let _ = fs::copy(&candidate, profile_dir.join("WebView2Loader.dll"));
                    return;
                }
            }
        }
    }
}

/// 无外部工具依赖（无需 rc.exe / windres.exe）将标准 .ico 封装为 Win32 .res 二进制资源，
/// 同时兼容 MSVC link.exe 与 LLVM ld.lld / lld-link
fn ico_to_win32_res(ico: &[u8]) -> Option<Vec<u8>> {
    if ico.len() < 6 || ico[2..4] != [1, 0] {
        return None;
    }
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    if ico.len() < 6 + count * 16 {
        return None;
    }

    let mut res = Vec::new();
    // 起始 32 字节空资源头
    write_res_record(&mut res, 0, 0, 0x0000, &[]);

    let mut grp_data = Vec::with_capacity(6 + count * 14);
    grp_data.extend_from_slice(&ico[0..6]);

    for i in 0..count {
        let entry_off = 6 + i * 16;
        let entry = &ico[entry_off..entry_off + 16];
        let size = u32::from_le_bytes(entry[8..12].try_into().ok()?) as usize;
        let offset = u32::from_le_bytes(entry[12..16].try_into().ok()?) as usize;
        if offset.checked_add(size)? > ico.len() {
            return None;
        }
        let icon_id = (i + 1) as u16;
        write_res_record(&mut res, 3, icon_id, 0x0409, &ico[offset..offset + size]);

        grp_data.extend_from_slice(&entry[0..12]);
        grp_data.extend_from_slice(&icon_id.to_le_bytes());
    }

    // RT_GROUP_ICON (type = 14), ID = 1 作为主程序图标
    write_res_record(&mut res, 14, 1, 0x0409, &grp_data);
    Some(res)
}

fn write_res_record(out: &mut Vec<u8>, res_type: u16, res_id: u16, lang_id: u16, data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&32u32.to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&res_type.to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&res_id.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    let mem_flags: u16 = if res_type == 0 { 0 } else { 0x1030 };
    out.extend_from_slice(&mem_flags.to_le_bytes());
    out.extend_from_slice(&lang_id.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    out.extend_from_slice(data);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}
