use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    // 构建期辅助：将 WebView2Loader.dll 同步到可执行文件同级目录，支持直接双击 exe 启动
    let Ok(out_dir) = env::var("OUT_DIR") else {
        return;
    };
    let out_path = PathBuf::from(out_dir);

    // 向上定位 build 目录及其父级 profile 目录（兼容 Cargo 旧版平铺与新版分层目录结构）
    let Some(build_dir) = out_path
        .ancestors()
        .find(|p| p.file_name().and_then(|n| n.to_str()) == Some("build"))
    else {
        return;
    };
    let Some(profile_dir) = build_dir.parent() else {
        return;
    };

    // 1. 新版分层结构: build/webview2-com-sys/<hash>/out/x64/WebView2Loader.dll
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

    // 2. 传统平铺结构: build/webview2-com-sys-<hash>/out/x64/WebView2Loader.dll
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
