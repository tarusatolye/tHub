use crate::state::{HubSettings, ModuleState};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseCheckResult {
    pub id: String,
    pub name: String,
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_url: String,
    pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GithubAssetDto {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GithubReleaseDto {
    tag_name: Option<String>,
    html_url: Option<String>,
    #[serde(default)]
    assets: Vec<GithubAssetDto>,
}

fn parse_semver_tuple(v: &str) -> (u32, u32, u32) {
    let clean = v.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = clean.split('.').map(|s| s.parse::<u32>().unwrap_or(0));
    let maj = parts.next().unwrap_or(0);
    let min = parts.next().unwrap_or(0);
    let pat = parts.next().unwrap_or(0);
    (maj, min, pat)
}

fn running_process_names() -> HashSet<String> {
    let mut set = HashSet::new();
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        };
        unsafe {
            if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
                let mut entry = PROCESSENTRY32W {
                    dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                    ..Default::default()
                };
                if Process32FirstW(snap, &mut entry).is_ok() {
                    loop {
                        let len = entry
                            .szExeFile
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(entry.szExeFile.len());
                        let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                        if !name.is_empty() {
                            set.insert(name.to_lowercase());
                        }
                        if Process32NextW(snap, &mut entry).is_err() {
                            break;
                        }
                    }
                }
                let _ = CloseHandle(snap);
            }
        }
    }
    set
}

fn candidate_paths_for_module(settings: &HubSettings, m: &ModuleState) -> Vec<(PathBuf, bool)> {
    let mut out: Vec<(PathBuf, bool)> = Vec::new();
    let managed = PathBuf::from(&settings.modules_dir).join(&m.id).join(&m.exe_name);
    out.push((managed, true));

    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let folder_name = match m.id.as_str() {
                "indirme-yoneticisi" => "Indirme Yoneticisi",
                "sikistirma-yoneticisi" => "Sikistirma Yoneticisi",
                _ => m.name.as_str(),
            };
            out.push((
                PathBuf::from(&local).join("Programs").join(folder_name).join(&m.exe_name),
                false,
            ));
            out.push((
                PathBuf::from(&local).join("Programs").join(&m.name).join(&m.exe_name),
                false,
            ));
        }

        if let Ok(pf) = std::env::var("ProgramFiles") {
            let folder_name = match m.id.as_str() {
                "indirme-yoneticisi" => "Indirme Yoneticisi",
                "sikistirma-yoneticisi" => "Sikistirma Yoneticisi",
                _ => m.name.as_str(),
            };
            out.push((PathBuf::from(&pf).join(folder_name).join(&m.exe_name), false));
            out.push((PathBuf::from(&pf).join(&m.name).join(&m.exe_name), false));
        }

        if let Ok(profile) = std::env::var("USERPROFILE") {
            out.push((PathBuf::from(&profile).join("Desktop").join(&m.exe_name), false));
            out.push((PathBuf::from(&profile).join("OneDrive").join("Desktop").join(&m.exe_name), false));
            out.push((PathBuf::from(&profile).join("OneDrive").join("Masaüstü").join(&m.exe_name), false));
        }
    }

    // Sibling / local development staged bundles if present
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            out.push((dir.join("modules").join(&m.id).join(&m.exe_name), true));
        }
    }

    out
}

pub fn detect_module_binary(settings: &HubSettings, m: &ModuleState) -> Option<(PathBuf, bool)> {
    if m.kind == "planned" {
        return None;
    }
    for (path, managed) in candidate_paths_for_module(settings, m) {
        if path.is_file() {
            return Some((path, managed));
        }
    }
    None
}

pub fn refresh_module_runtime_status(settings: &HubSettings, modules: &mut [ModuleState]) {
    let running = running_process_names();
    for m in modules {
        if m.kind == "planned" {
            m.installed = false;
            m.install_path = None;
            m.managed_by_hub = false;
            m.running = false;
            continue;
        }
        if let Some((path, managed)) = detect_module_binary(settings, m) {
            m.installed = true;
            m.install_path = Some(path.to_string_lossy().to_string());
            m.managed_by_hub = managed;
        } else {
            m.installed = false;
            m.install_path = None;
            m.managed_by_hub = false;
        }
        m.running = running.contains(&m.exe_name.to_lowercase());
    }
}

pub fn launch_module(settings: &HubSettings, m: &ModuleState) -> Result<String, String> {
    let (path, _) = detect_module_binary(settings, m)
        .ok_or_else(|| format!("{} kurulu bulunamadı. Önce modülü kurun.", m.name))?;

    std::process::Command::new(&path)
        .spawn()
        .map_err(|e| format!("{} başlatılamadı: {}", m.name, e))?;

    Ok(path.to_string_lossy().to_string())
}

pub fn open_module_folder(settings: &HubSettings, m: &ModuleState) -> Result<String, String> {
    let (path, _) = detect_module_binary(settings, m)
        .ok_or_else(|| format!("{} henüz kurulu değil.", m.name))?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer.exe")
            .raw_arg(format!("/select,\"{}\"", path.to_string_lossy()))
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R", &path.to_string_lossy()])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(parent) = path.parent() {
            std::process::Command::new("xdg-open")
                .arg(parent)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
    }

    Ok(path.to_string_lossy().to_string())
}

fn find_local_staged_source(m: &ModuleState) -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        // 1. Next to Tarus Hub exe in bundled `modules/<id>/<exe_name>`
        if let Some(dir) = exe.parent() {
            let bundled = dir.join("modules").join(&m.id).join(&m.exe_name);
            if bundled.is_file() {
                return Some(bundled);
            }
        }
    }

    // 2. Local Tarus workspace sibling builds (e.g. Parla in Monitarus/build/Parla.exe)
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let base = PathBuf::from(&profile).join(".gemini").join("antigravity").join("scratch");
        if m.id == "parla" {
            for candidate in [
                base.join("Monitarus").join("dist").join("Parla.exe"),
                base.join("Monitarus").join("build").join("Parla.exe"),
                base.join("parla").join("dist").join("Parla.exe"),
            ] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        if m.id == "sesle" {
            for candidate in [
                base.join("sesle").join("dist").join("Sesle.exe"),
                base.join("sesle").join("native").join("dist").join("Sesle.exe"),
                base.join("sesle").join("src-tauri").join("target").join("release").join("sesle.exe"),
            ] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        let sibling = base.join(&m.id).join(&m.exe_name);
        if sibling.is_file() {
            return Some(sibling);
        }
    }

    None
}

fn download_url_to_file(url: &str, dest: &Path) -> Result<(), String> {
    let resp = ureq::get(url)
        .set("User-Agent", "TarusHub/0.1.0")
        .call()
        .map_err(|e| format!("İndirme başarısız ({}): {}", url, e))?;
    let mut reader = resp.into_reader();
    let mut file =
        fs::File::create(dest).map_err(|e| format!("Hedef dosya oluşturulamadı: {}", e))?;
    std::io::copy(&mut reader, &mut file)
        .map_err(|e| format!("İndirilen dosya diske yazılamadı: {}", e))?;
    file.flush().map_err(|e| e.to_string())?;
    Ok(())
}

fn try_install_from_github(m: &ModuleState, dest_dir: &Path, dest_exe: &Path) -> Result<String, String> {
    let repo = m
        .repo_slug
        .as_ref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("{} için indirme kaynağı tanımlı değil.", m.name))?;

    let api_url = format!("https://api.github.com/repos/{}/releases/latest", repo);
    let resp = ureq::get(&api_url)
        .set("User-Agent", "TarusHub/0.1.0")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| {
            format!(
                "{} GitHub Releases üzerinden indirilemedi ({}).",
                m.name, e
            )
        })?;

    let release: GithubReleaseDto = resp
        .into_json()
        .map_err(|e| format!("Sürüm bilgisi okunamadı: {}", e))?;

    let target_lower = m.exe_name.to_lowercase();
    let asset = release
        .assets
        .iter()
        .find(|a| a.name.to_lowercase() == target_lower)
        .or_else(|| {
            release
                .assets
                .iter()
                .find(|a| a.name.to_lowercase().ends_with(".exe"))
        })
        .ok_or_else(|| {
            format!(
                "{} için GitHub Release içinde uygun .exe varlığı bulunamadı.",
                m.name
            )
        })?;

    download_url_to_file(&asset.browser_download_url, dest_exe)?;

    if let Some(loader_asset) = release
        .assets
        .iter()
        .find(|a| a.name.to_lowercase() == "webview2loader.dll")
    {
        download_url_to_file(
            &loader_asset.browser_download_url,
            &dest_dir.join("WebView2Loader.dll"),
        )?;
    }

    Ok(dest_exe.to_string_lossy().to_string())
}

pub fn install_module(settings: &HubSettings, m: &ModuleState) -> Result<String, String> {
    if m.kind == "planned" {
        return Err(format!("{} henüz planlanan bir modüldür.", m.name));
    }

    let dest_dir = PathBuf::from(&settings.modules_dir).join(&m.id);
    fs::create_dir_all(&dest_dir).map_err(|e| format!("Modül klasörü oluşturulamadı: {}", e))?;
    let dest_exe = dest_dir.join(&m.exe_name);

    // 1. Prefer GitHub Releases so installs and updates always pull latest published assets
    match try_install_from_github(m, &dest_dir, &dest_exe) {
        Ok(installed_path) => return Ok(installed_path),
        Err(remote_err) => {
            // 2. Fallback to staged/local build if GitHub release is unavailable or offline
            if let Some(src) = find_local_staged_source(m) {
                fs::copy(&src, &dest_exe)
                    .map_err(|e| format!("Modül dosyası kopyalanamadı: {}", e))?;
                if let Some(src_dir) = src.parent() {
                    let loader = src_dir.join("WebView2Loader.dll");
                    if loader.is_file() {
                        let _ = fs::copy(&loader, dest_dir.join("WebView2Loader.dll"));
                    }
                }
                return Ok(dest_exe.to_string_lossy().to_string());
            }
            return Err(remote_err);
        }
    }
}

pub fn stop_module(m: &ModuleState) -> Result<usize, String> {
    let target_lower = m.exe_name.to_lowercase();
    let mut stopped = 0usize;

    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        };
        use windows::Win32::System::Threading::{
            OpenProcess, TerminateProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
            PROCESS_TERMINATE,
        };

        let mut pids = Vec::new();
        unsafe {
            if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
                let mut entry = PROCESSENTRY32W {
                    dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                    ..Default::default()
                };
                if Process32FirstW(snap, &mut entry).is_ok() {
                    loop {
                        let len = entry
                            .szExeFile
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(entry.szExeFile.len());
                        let name = String::from_utf16_lossy(&entry.szExeFile[..len]).to_lowercase();
                        if name == target_lower {
                            pids.push(entry.th32ProcessID);
                        }
                        if Process32NextW(snap, &mut entry).is_err() {
                            break;
                        }
                    }
                }
                let _ = CloseHandle(snap);
            }

            for pid in pids {
                if let Ok(handle) = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, pid) {
                    if TerminateProcess(handle, 0).is_ok() {
                        let _ = WaitForSingleObject(handle, 2000);
                        stopped += 1;
                    }
                    let _ = CloseHandle(handle);
                }
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(status) = std::process::Command::new("pkill")
            .args(["-f", &target_lower])
            .status()
        {
            if status.success() {
                stopped = 1;
            }
        }
    }

    Ok(stopped)
}

pub fn uninstall_module(settings: &HubSettings, m: &ModuleState) -> Result<String, String> {
    let managed_dir = PathBuf::from(&settings.modules_dir).join(&m.id);
    if !managed_dir.exists() {
        return Err(format!(
            "{} Hub modül klasöründe değil (harici konumda kurulu olabilir); mevcut dosyalarınıza dokunulmadı.",
            m.name
        ));
    }

    if running_process_names().contains(&m.exe_name.to_lowercase()) {
        let _ = stop_module(m);
        std::thread::sleep(std::time::Duration::from_millis(250));
    }

    fs::remove_dir_all(&managed_dir)
        .map_err(|e| format!("Modül klasörü kaldırılamadı ({}). Çalışan pencere varsa kapatıp tekrar deneyin.", e))?;
    Ok(managed_dir.to_string_lossy().to_string())
}

pub fn apply_windows_startup(enabled: bool) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::Registry::{
            RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
            KEY_SET_VALUE, REG_SZ,
        };
        let sub: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run\0"
            .encode_utf16()
            .collect();
        let val_name: Vec<u16> = "TarusHub\0".encode_utf16().collect();
        let mut hkey = HKEY::default();
        unsafe {
            if RegOpenKeyExW(
                HKEY_CURRENT_USER,
                windows::core::PCWSTR(sub.as_ptr()),
                0,
                KEY_SET_VALUE,
                &mut hkey,
            )
            .is_ok()
            {
                if enabled {
                    if let Ok(exe) = std::env::current_exe() {
                        let cmd = format!("\"{}\"", exe.to_string_lossy());
                        let mut wide: Vec<u16> = cmd.encode_utf16().collect();
                        wide.push(0);
                        let bytes = std::slice::from_raw_parts(
                            wide.as_ptr() as *const u8,
                            wide.len() * std::mem::size_of::<u16>(),
                        );
                        let _ = RegSetValueExW(
                            hkey,
                            windows::core::PCWSTR(val_name.as_ptr()),
                            0,
                            REG_SZ,
                            Some(bytes),
                        );
                    }
                } else {
                    let _ = RegDeleteValueW(hkey, windows::core::PCWSTR(val_name.as_ptr()));
                }
                let _ = RegCloseKey(hkey);
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = enabled;
}

fn check_single_repo(id: &str, name: &str, current_version: &str, repo: &str) -> ReleaseCheckResult {
    let api_url = format!("https://api.github.com/repos/{}/releases/latest", repo);
    let fallback_url = format!("https://github.com/{}/releases", repo);

    match ureq::get(&api_url)
        .set("User-Agent", "TarusHub/0.1.0")
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(resp) => match resp.into_json::<GithubReleaseDto>() {
            Ok(dto) => {
                let tag = dto.tag_name.unwrap_or_else(|| current_version.to_string());
                let latest = tag.trim().trim_start_matches('v').to_string();
                let has_update = parse_semver_tuple(&latest) > parse_semver_tuple(current_version);
                ReleaseCheckResult {
                    id: id.to_string(),
                    name: name.to_string(),
                    current_version: current_version.to_string(),
                    latest_version: latest,
                    has_update,
                    release_url: dto.html_url.unwrap_or(fallback_url),
                    error: None,
                }
            }
            Err(e) => ReleaseCheckResult {
                id: id.to_string(),
                name: name.to_string(),
                current_version: current_version.to_string(),
                latest_version: current_version.to_string(),
                has_update: false,
                release_url: fallback_url,
                error: Some(format!("Parse error: {}", e)),
            },
        },
        Err(e) => ReleaseCheckResult {
            id: id.to_string(),
            name: name.to_string(),
            current_version: current_version.to_string(),
            latest_version: current_version.to_string(),
            has_update: false,
            release_url: fallback_url,
            error: Some(format!("{}", e)),
        },
    }
}

pub fn check_all_updates(modules: &[ModuleState]) -> Vec<ReleaseCheckResult> {
    let mut out = Vec::new();
    out.push(check_single_repo(
        "tarus-hub",
        "Tarus Hub",
        env!("CARGO_PKG_VERSION"),
        "tarusatolye/tarus-hub",
    ));
    for m in modules {
        if m.kind == "planned" {
            continue;
        }
        let repo = match &m.repo_slug {
            Some(r) if !r.is_empty() => r.clone(),
            _ => continue,
        };
        out.push(check_single_repo(&m.id, &m.name, &m.version, &repo));
    }
    out
}
