use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn find_webview2_loader(out_dir: &Path, target_arch: &str) -> Option<PathBuf> {
    // OUT_DIR = <target>/<profile>/build/<pkg>/<hash>/out
    let profile_dir = out_dir.parent()?.parent()?.parent()?.parent()?;
    let direct = profile_dir.join("WebView2Loader.dll");
    if direct.exists() {
        return Some(direct);
    }
    let arch_dir = match target_arch {
        "x86_64" => "x64",
        "x86" => "x86",
        "aarch64" => "arm64",
        _ => "x64",
    };
    let build_root = profile_dir.join("build");
    for base in [build_root.join("webview2-com-sys"), build_root] {
        if let Ok(entries) = fs::read_dir(&base) {
            for entry in entries.flatten() {
                let p = entry.path().join("out").join(arch_dir).join("WebView2Loader.dll");
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=icons/icon.png");
    tauri_build::build();

    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
        let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_else(|_| "x86_64".into());
        if let Some(loader) = find_webview2_loader(&out_dir, &arch) {
            let dest = out_dir.join("WebView2Loader.dll");
            let _ = fs::copy(&loader, &dest);
            println!("cargo:rerun-if-changed={}", loader.display());
        }
    }
}
