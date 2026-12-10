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
        let folder_name = programs_folder_name(m);
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let local_pb = PathBuf::from(&local);
            // NSIS per-user default: %LOCALAPPDATA%\<ProductName>\<exe>
            out.push((local_pb.join(&folder_name).join(&m.exe_name), false));
            out.push((local_pb.join(&m.name).join(&m.exe_name), false));
            out.push((local_pb.join(&m.id).join(&m.exe_name), false));
            // %LOCALAPPDATA%\Programs\<ProductName>\<exe>
            out.push((
                local_pb.join("Programs").join(&folder_name).join(&m.exe_name),
                false,
            ));
            out.push((
                local_pb.join("Programs").join(&m.name).join(&m.exe_name),
                false,
            ));
        }

        if let Ok(pf) = std::env::var("ProgramFiles") {
            let pf_pb = PathBuf::from(&pf);
            out.push((pf_pb.join(&folder_name).join(&m.exe_name), false));
            out.push((pf_pb.join(&m.name).join(&m.exe_name), false));
        }

        if let Ok(pf86) = std::env::var("ProgramFiles(x86)") {
            let pf86_pb = PathBuf::from(&pf86);
            out.push((pf86_pb.join(&folder_name).join(&m.exe_name), false));
            out.push((pf86_pb.join(&m.name).join(&m.exe_name), false));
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
    // Birden çok kopya varsa en yeni sürümlü olan seçilir (eşitlikte aday sırası); eski kopya kullanılmaz.
    let mut best: Option<(PathBuf, bool, (u32, u32, u32))> = None;
    for (path, managed) in candidate_paths_for_module(settings, m) {
        if !path.is_file() {
            continue;
        }
        let ver = read_exe_file_version(&path)
            .map(|v| parse_semver_tuple(&v))
            .unwrap_or((0, 0, 0));
        match &best {
            Some((_, _, bv)) if *bv >= ver => {}
            _ => best = Some((path, managed, ver)),
        }
    }
    best.map(|(p, managed, _)| (p, managed))
}

#[cfg(target_os = "windows")]
fn read_exe_file_version(path: &Path) -> Option<String> {
    use windows::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO,
    };
    let wide: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut handle = 0u32;
    let size = unsafe { GetFileVersionInfoSizeW(windows::core::PCWSTR(wide.as_ptr()), Some(&mut handle)) };
    if size == 0 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    let ok = unsafe {
        GetFileVersionInfoW(
            windows::core::PCWSTR(wide.as_ptr()),
            handle,
            size,
            buf.as_mut_ptr() as *mut _,
        )
    };
    if ok.is_err() {
        return None;
    }
    let sub: Vec<u16> = "\\\0".encode_utf16().collect();
    let mut ptr: *mut std::ffi::c_void = std::ptr::null_mut();
    let mut len = 0u32;
    let q = unsafe {
        VerQueryValueW(
            buf.as_ptr() as *const _,
            windows::core::PCWSTR(sub.as_ptr()),
            &mut ptr,
            &mut len,
        )
    };
    if !q.as_bool() || ptr.is_null() || (len as usize) < std::mem::size_of::<VS_FIXEDFILEINFO>() {
        return None;
    }
    let info = unsafe { &*(ptr as *const VS_FIXEDFILEINFO) };
    let major = (info.dwFileVersionMS >> 16) & 0xFFFF;
    let minor = info.dwFileVersionMS & 0xFFFF;
    let build = (info.dwFileVersionLS >> 16) & 0xFFFF;
    if major == 0 && minor == 0 && build == 0 {
        return None;
    }
    Some(format!("{}.{}.{}", major, minor, build))
}

#[cfg(not(target_os = "windows"))]
fn read_exe_file_version(_path: &Path) -> Option<String> {
    None
}

pub fn refresh_module_runtime_status(settings: &HubSettings, modules: &mut [ModuleState]) {
    let running = running_process_names();
    for m in modules {
        if m.kind == "planned" {
            m.installed = false;
            m.install_path = None;
            m.managed_by_hub = false;
            m.install_kind = None;
            m.running = false;
            continue;
        }
        if let Some((path, managed)) = detect_module_binary(settings, m) {
            m.installed = true;
            m.install_path = Some(path.to_string_lossy().to_string());
            if let Some(ver) = read_exe_file_version(&path) {
                m.version = ver;
            }
            let hub_installed = !managed && is_hub_installed_kind(m, &path);
            m.managed_by_hub = managed || hub_installed;
            m.install_kind = if hub_installed {
                Some("installed".to_string())
            } else if managed {
                Some("portable".to_string())
            } else {
                None
            };
        } else {
            m.installed = false;
            m.install_path = None;
            m.managed_by_hub = false;
            m.install_kind = None;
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

enum GithubInstallOutcome {
    CopiedExe(String),
    RanSetupInstaller(String),
}

fn pick_github_asset<'a>(
    assets: &'a [GithubAssetDto],
    exe_name: &str,
    mode: &str,
) -> Option<(&'a GithubAssetDto, bool)> {
    let target_lower = exe_name.to_lowercase();
    if mode == "installed" {
        if let Some(setup) = assets.iter().find(|a| {
            let n = a.name.to_lowercase();
            n.ends_with(".exe") && (n.contains("setup") || n.contains("installer"))
        }) {
            return Some((setup, true));
        }
    }

    if let Some(exact) = assets.iter().find(|a| a.name.to_lowercase() == target_lower) {
        return Some((exact, false));
    }

    if mode == "portable" {
        if let Some(port) = assets.iter().find(|a| {
            let n = a.name.to_lowercase();
            n.ends_with(".exe") && n.contains("portable") && !n.contains("setup") && !n.contains("installer")
        }) {
            return Some((port, false));
        }
    }

    if let Some(non_setup) = assets.iter().find(|a| {
        let n = a.name.to_lowercase();
        n.ends_with(".exe") && !n.contains("setup") && !n.contains("installer")
    }) {
        return Some((non_setup, false));
    }

    assets
        .iter()
        .find(|a| a.name.to_lowercase().ends_with(".exe"))
        .map(|a| {
            let n = a.name.to_lowercase();
            (a, n.contains("setup") || n.contains("installer"))
        })
}

fn fetch_github_latest_release_web(repo: &str) -> Result<GithubReleaseDto, String> {
    let latest_url = format!("https://github.com/{}/releases/latest", repo);
    let resp = ureq::get(&latest_url)
        .set("User-Agent", "TarusHub/0.3.4")
        .call()
        .map_err(|e| format!("{}", e))?;

    let final_url = resp.get_url().to_string();
    let tag = final_url
        .rsplit('/')
        .next()
        .map(|s| s.split('?').next().unwrap_or(s).to_string())
        .filter(|s| !s.is_empty() && s != "releases" && s != "latest")
        .ok_or_else(|| "GitHub release etiketi çözümlenemedi.".to_string())?;

    let assets_url = format!("https://github.com/{}/releases/expanded_assets/{}", repo, tag);
    let html = ureq::get(&assets_url)
        .set("User-Agent", "TarusHub/0.3.4")
        .call()
        .map_err(|e| format!("{}", e))?
        .into_string()
        .map_err(|e| format!("{}", e))?;

    let mut assets: Vec<GithubAssetDto> = Vec::new();
    let mut rest = html.as_str();
    while let Some(pos) = rest.find("href=\"") {
        rest = &rest[pos + 6..];
        let Some(end) = rest.find('"') else { break };
        let href = &rest[..end];
        rest = &rest[end + 1..];
        if href.contains("/releases/download/") {
            let full_url = if href.starts_with("http") {
                href.to_string()
            } else {
                format!("https://github.com{}", href)
            };
            let raw_name = full_url.rsplit('/').next().unwrap_or("");
            let name = raw_name.split('?').next().unwrap_or(raw_name).to_string();
            if !name.is_empty() && !assets.iter().any(|a| a.name == name) {
                assets.push(GithubAssetDto {
                    name,
                    browser_download_url: full_url,
                });
            }
        }
    }

    Ok(GithubReleaseDto {
        tag_name: Some(tag),
        html_url: Some(final_url),
        assets,
    })
}

fn fetch_github_latest_release(repo: &str) -> Result<GithubReleaseDto, String> {
    let api_url = format!("https://api.github.com/repos/{}/releases/latest", repo);
    match ureq::get(&api_url)
        .set("User-Agent", "TarusHub/0.3.4")
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(resp) => match resp.into_json::<GithubReleaseDto>() {
            Ok(dto) => Ok(dto),
            Err(api_err) => fetch_github_latest_release_web(repo)
                .map_err(|web_err| format!("{} / {}", api_err, web_err)),
        },
        Err(api_err) => fetch_github_latest_release_web(repo)
            .map_err(|web_err| format!("{} / {}", api_err, web_err)),
    }
}

/// Setup dosyasını çalıştırır (silent=false ise kurulum sihirbazı görünür). Makine geneli kurulumlar yönetici izni ister (hata 740);
/// bu durumda izin penceresiyle yükseltilmiş olarak yeniden çalıştırılır ve bitmesi beklenir.
fn run_setup(setup: &Path, dir: Option<&str>, silent: bool) -> Result<bool, String> {
    let mut cmd = std::process::Command::new(setup);
    if silent {
        cmd.arg("/S");
    }
    #[cfg(target_os = "windows")]
    if let (true, Some(d)) = (silent, dir) {
        use std::os::windows::process::CommandExt;
        cmd.raw_arg(format!("/D={}", d));
    }
    match cmd.status() {
        Ok(st) => Ok(st.success()),
        #[cfg(target_os = "windows")]
        Err(e) if e.raw_os_error() == Some(740) => {
            use std::os::windows::process::CommandExt;
            let mut args = String::new();
            if silent {
                args.push_str(" -ArgumentList '/S'");
                if let Some(d) = dir {
                    args.push_str(&format!(",'/D={}'", d.replace('\'', "''")));
                }
            }
            let script = format!(
                "$p = Start-Process -FilePath '{}'{} -Verb RunAs -Wait -PassThru; exit $p.ExitCode",
                setup.to_string_lossy().replace('\'', "''"),
                args
            );
            let st = std::process::Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command", &script])
                .creation_flags(0x0800_0000)
                .status()
                .map_err(|e| e.to_string())?;
            Ok(st.success())
        }
        Err(e) => Err(e.to_string()),
    }
}

fn try_install_from_github(
    m: &ModuleState,
    dest_dir: &Path,
    dest_exe: &Path,
    mode: &str,
    existing_dir: Option<&Path>,
) -> Result<GithubInstallOutcome, String> {
    let repo = m
        .repo_slug
        .as_ref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("{} için indirme kaynağı tanımlı değil.", m.name))?;

    let release = fetch_github_latest_release(repo).map_err(|e| {
        if e.contains("etiketi çözümlenemedi") {
            return format!("{} için GitHub'da henüz yayınlanmış bir sürüm yok.", m.name);
        }
        format!(
            "{} GitHub Releases üzerinden indirilemedi ({}).",
            m.name, e
        )
    })?;

    let (asset, is_setup) = pick_github_asset(&release.assets, &m.exe_name, mode).ok_or_else(|| {
        format!(
            "{} için GitHub Release içinde uygun .exe varlığı bulunamadı.",
            m.name
        )
    })?;

    if is_setup {
        let setup_path = std::env::temp_dir().join(&asset.name);
        download_url_to_file(&asset.browser_download_url, &setup_path)?;
        // Zaten kurulu bir kopya varsa aynı klasöre, üzerine yazarak kurulur (ikinci kopya oluşmaz).
        // NSIS `/D=` en sonda ve tırnaksız verilmelidir.
        let dir_arg = existing_dir.map(|d| d.to_string_lossy().to_string());
        // Yeni kurulumda sihirbaz (dil, lisans sözleşmesi, klasör) gösterilir; güncellemede sessiz üzerine yazılır.
        let ok = run_setup(&setup_path, dir_arg.as_deref(), dir_arg.is_some())
            .map_err(|e| format!("{} kurulumu çalıştırılamadı: {}", m.name, e))?;
        if !ok {
            return Err(format!(
                "{} kurulumu tamamlanamadı (yönetici izni verilmemiş ya da kurulum başarısız oldu).",
                m.name
            ));
        }
        return Ok(GithubInstallOutcome::RanSetupInstaller(
            setup_path.to_string_lossy().to_string(),
        ));
    }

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

    Ok(GithubInstallOutcome::CopiedExe(
        dest_exe.to_string_lossy().to_string(),
    ))
}

fn install_into(
    m: &ModuleState,
    dest_dir: &Path,
    mode: &str,
    existing_dir: Option<&Path>,
) -> Result<GithubInstallOutcome, String> {
    fs::create_dir_all(dest_dir).map_err(|e| format!("Modül klasörü oluşturulamadı: {}", e))?;
    let dest_exe = dest_dir.join(&m.exe_name);
    let dest_dir = dest_dir.to_path_buf();

    // Yalnız GitHub'daki son yayın kurulur. Ulaşılamazsa yerel/eski bir derleme sessizce kurulmaz; hata döner.
    try_install_from_github(m, &dest_dir, &dest_exe, mode, existing_dir)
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
    let installed_dir = installed_dir_for(m);
    let has_installed = installed_dir
        .as_ref()
        .map(|d| d.exists() && uninstall_key_exists(&m.id))
        .unwrap_or(false);
    let has_portable = managed_dir.exists();
    let detected_uninstaller = detect_module_binary(settings, m).and_then(|(exe, managed)| {
        if managed {
            return None;
        }
        let dir = exe.parent()?.to_path_buf();
        let nsis = dir.join("uninstall.exe");
        if nsis.is_file() {
            return Some((dir, nsis, true));
        }
        let inno = dir.join("unins000.exe");
        if inno.is_file() {
            return Some((dir, inno, false));
        }
        None
    });

    if !has_portable && !has_installed && detected_uninstaller.is_none() {
        return Err(format!(
            "{} Hub tarafından kurulmamış (harici konumda kurulu olabilir); mevcut dosyalarınıza dokunulmadı.",
            m.name
        ));
    }

    if running_process_names().contains(&m.exe_name.to_lowercase()) {
        let _ = stop_module(m);
        std::thread::sleep(std::time::Duration::from_millis(250));
    }

    let mut removed: Vec<String> = Vec::new();

    if let Some((dir, uninst_exe, is_nsis)) = detected_uninstaller {
        let args: &[&str] = if is_nsis {
            &["/S"]
        } else {
            &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]
        };
        let status = std::process::Command::new(&uninst_exe)
            .args(args)
            .status()
            .map_err(|e| format!("Kaldırma sihirbazı çalıştırılamadı ({}).", e))?;
        if !status.success() {
            return Err(format!("{} kaldırılamadı (çıkış kodu: {:?}).", m.name, status.code()));
        }
        remove_start_menu_shortcut(m);
        remove_desktop_shortcut(m);
        removed.push(dir.to_string_lossy().to_string());
    }

    if has_installed {
        if let Some(dir) = installed_dir.as_ref() {
            if dir.exists() {
                fs::remove_dir_all(dir).map_err(|e| {
                    format!(
                        "Modül klasörü kaldırılamadı ({}). Çalışan pencere varsa kapatıp tekrar deneyin.",
                        e
                    )
                })?;
                removed.push(dir.to_string_lossy().to_string());
            }
        }
        remove_start_menu_shortcut(m);
        remove_desktop_shortcut(m);
        remove_uninstall_entry(&m.id);
    }

    if has_portable {
        fs::remove_dir_all(&managed_dir).map_err(|e| {
            format!(
                "Modül klasörü kaldırılamadı ({}). Çalışan pencere varsa kapatıp tekrar deneyin.",
                e
            )
        })?;
        removed.push(managed_dir.to_string_lossy().to_string());
    }

    // Modül "Windows ile başlat" açıkken kendi Run kaydını yazar; dosyalar silinince kayıt boşta kalırdı.
    remove_startup_entries(&removed);

    Ok(removed.join("; "))
}

/// Kaldırılan klasörlerden birini gösteren başlangıç (Run) kayıtlarını ve onay kayıtlarını siler.
fn remove_startup_entries(dirs: &[String]) {
    #[cfg(target_os = "windows")]
    {
        let joined = dirs
            .iter()
            .filter(|d| !d.trim().is_empty())
            .map(|d| format!("{}\\", d.trim_end_matches('\\')))
            .collect::<Vec<_>>()
            .join("|");
        if joined.is_empty() {
            return;
        }
        let script = "$dirs=$env:TH_DIRS -split '\\|' | Where-Object { $_ };\
                      $run='HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run';\
                      $ok='HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run';\
                      $props=(Get-ItemProperty $run -ErrorAction SilentlyContinue).PSObject.Properties | Where-Object { $_.Name -notmatch '^PS' };\
                      foreach($p in $props){ $v=[string]$p.Value;\
                        foreach($d in $dirs){ if($v.IndexOf($d,[StringComparison]::OrdinalIgnoreCase) -ge 0){\
                          Remove-ItemProperty -Path $run -Name $p.Name -ErrorAction SilentlyContinue;\
                          Remove-ItemProperty -Path $ok -Name $p.Name -ErrorAction SilentlyContinue; break } } }";
        let _ = run_hidden(
            std::process::Command::new("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
                .env("TH_DIRS", joined),
        );
    }
    #[cfg(not(target_os = "windows"))]
    let _ = dirs;
}

// ---------------------------------------------------------------------------
// "Kurulu" (installed) mode helpers: %LOCALAPPDATA%\Programs\<Name>, Start Menu
// shortcut and HKCU uninstall entry. Portable mode touches none of these.
// ---------------------------------------------------------------------------

fn programs_folder_name(m: &ModuleState) -> String {
    match m.id.as_str() {
        "ses-yoneticisi" => "Ses Yöneticisi".to_string(),
        "batarya-yoneticisi" => "Batarya Yöneticisi".to_string(),
        "monitor-yoneticisi" => "Monitör Yöneticisi".to_string(),
        "indirme-yoneticisi" => "tIDM".to_string(),
        "sikistirma-yoneticisi" => "tRar".to_string(),
        "ekran-alintisi-araci" => "Ekran Alıntısı Yöneticisi".to_string(),
        "pdf-editor" => "PDF Editor".to_string(),
        "atolye" => "Atölye".to_string(),
        _ => m.name.clone(),
    }
}

fn installed_dir_for(m: &ModuleState) -> Option<PathBuf> {
    let local = std::env::var("LOCALAPPDATA").ok()?;
    Some(PathBuf::from(local).join("Programs").join(programs_folder_name(m)))
}

fn is_hub_installed_kind(m: &ModuleState, path: &Path) -> bool {
    if let Some(dir) = installed_dir_for(m) {
        if path.starts_with(&dir) && uninstall_key_exists(&m.id) {
            return true;
        }
    }
    if let Some(parent) = path.parent() {
        if parent.join("uninstall.exe").is_file() || parent.join("unins000.exe").is_file() {
            return true;
        }
    }
    false
}

fn uninstall_subkey(id: &str) -> String {
    format!(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tarus-{}",
        id
    )
}

fn uninstall_key_exists(id: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::Registry::{RegCloseKey, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_READ};
        let sub: Vec<u16> = format!("{}\0", uninstall_subkey(id)).encode_utf16().collect();
        let mut hkey = HKEY::default();
        unsafe {
            if RegOpenKeyExW(
                HKEY_CURRENT_USER,
                windows::core::PCWSTR(sub.as_ptr()),
                0,
                KEY_READ,
                &mut hkey,
            )
            .is_ok()
            {
                let _ = RegCloseKey(hkey);
                return true;
            }
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = id;
        false
    }
}

#[cfg(target_os = "windows")]
fn run_hidden(cmd: &mut std::process::Command) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn start_menu_shortcut_path(m: &ModuleState) -> Option<PathBuf> {
    let appdata = std::env::var("APPDATA").ok()?;
    Some(
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join(format!("{}.lnk", m.name)),
    )
}

fn remove_start_menu_shortcut(m: &ModuleState) {
    if let Some(lnk) = start_menu_shortcut_path(m) {
        let _ = fs::remove_file(lnk);
    }
}

fn remove_uninstall_entry(id: &str) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::Registry::{RegDeleteTreeW, HKEY_CURRENT_USER};
        let sub: Vec<u16> = format!("{}\0", uninstall_subkey(id)).encode_utf16().collect();
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, windows::core::PCWSTR(sub.as_ptr()));
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = id;
}

#[cfg(target_os = "windows")]
fn create_desktop_shortcut_if_missing(m: &ModuleState, exe: &Path, work_dir: &Path) {
    let script = "$desk=[Environment]::GetFolderPath('Desktop');\
                  if(-not $desk){exit 0};\
                  $lnk=Join-Path $desk ($env:TH_DESC+'.lnk');\
                  if(Test-Path $lnk){exit 0};\
                  $s=(New-Object -ComObject WScript.Shell).CreateShortcut($lnk);\
                  $s.TargetPath=$env:TH_TARGET;$s.WorkingDirectory=$env:TH_DIR;\
                  $s.Description=$env:TH_DESC;$s.IconLocation=$env:TH_TARGET+',0';$s.Save()";
    let _ = run_hidden(
        std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
            .env("TH_TARGET", exe)
            .env("TH_DIR", work_dir)
            .env("TH_DESC", &m.name),
    );
}

fn remove_desktop_shortcut(m: &ModuleState) {
    #[cfg(target_os = "windows")]
    {
        let script = "$desk=[Environment]::GetFolderPath('Desktop');\
                      if($desk){$lnk=Join-Path $desk ($env:TH_DESC+'.lnk');if(Test-Path $lnk){Remove-Item -Force $lnk -ErrorAction SilentlyContinue}}";
        let _ = run_hidden(
            std::process::Command::new("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
                .env("TH_DESC", &m.name),
        );
    }
    #[cfg(not(target_os = "windows"))]
    let _ = m;
}

#[cfg(target_os = "windows")]
fn create_start_menu_shortcut(m: &ModuleState, exe: &Path, work_dir: &Path) -> Result<(), String> {
    let lnk = start_menu_shortcut_path(m).ok_or_else(|| "APPDATA bulunamadı.".to_string())?;
    if let Some(parent) = lnk.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let script = "$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:TH_LNK);\
                  $s.TargetPath=$env:TH_TARGET;$s.WorkingDirectory=$env:TH_DIR;\
                  $s.Description=$env:TH_DESC;$s.IconLocation=$env:TH_TARGET+',0';$s.Save()";
    let ok = run_hidden(
        std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
            .env("TH_LNK", &lnk)
            .env("TH_TARGET", exe)
            .env("TH_DIR", work_dir)
            .env("TH_DESC", &m.name),
    );
    if ok && lnk.is_file() {
        Ok(())
    } else {
        Err("Başlat menüsü kısayolu oluşturulamadı.".to_string())
    }
}

#[cfg(target_os = "windows")]
fn register_uninstall_entry(m: &ModuleState, install_dir: &Path) -> Result<(), String> {
    let hub = std::env::current_exe().map_err(|e| e.to_string())?;
    let key = format!("HKCU\\{}", uninstall_subkey(&m.id));
    let uninstall_cmd = format!("\"{}\" --uninstall {}", hub.to_string_lossy(), m.id);
    let icon = install_dir.join(&m.exe_name);
    let strings: [(&str, String); 6] = [
        ("DisplayName", m.name.clone()),
        ("DisplayVersion", m.version.clone()),
        ("Publisher", "tarusatolye".to_string()),
        ("InstallLocation", install_dir.to_string_lossy().to_string()),
        ("UninstallString", uninstall_cmd),
        ("DisplayIcon", icon.to_string_lossy().to_string()),
    ];
    for (name, val) in strings.iter() {
        let ok = run_hidden(std::process::Command::new("reg.exe").args([
            "add", &key, "/v", name, "/t", "REG_SZ", "/d", val, "/f",
        ]));
        if !ok {
            return Err(format!("Kayıt defteri girdisi yazılamadı ({}).", name));
        }
    }
    for name in ["NoModify", "NoRepair"] {
        let _ = run_hidden(std::process::Command::new("reg.exe").args([
            "add", &key, "/v", name, "/t", "REG_DWORD", "/d", "1", "/f",
        ]));
    }
    Ok(())
}

/// Remove only the binaries of the other install kind (keeps user data folders).
fn remove_binaries_only(dir: &Path, m: &ModuleState) {
    let _ = fs::remove_file(dir.join(&m.exe_name));
    let _ = fs::remove_file(dir.join("WebView2Loader.dll"));
    let _ = fs::remove_file(dir.join("portable.flag"));
}

pub fn install_module(settings: &HubSettings, m: &ModuleState, mode: &str) -> Result<String, String> {
    if m.kind == "planned" {
        return Err(format!("{} henüz planlanan bir modüldür.", m.name));
    }

    let was_running = running_process_names().contains(&m.exe_name.to_lowercase());
    if was_running {
        let _ = stop_module(m);
        std::thread::sleep(std::time::Duration::from_millis(400));
    }

    if mode == "installed" {
        #[cfg(target_os = "windows")]
        {
            let dir = installed_dir_for(m).ok_or_else(|| "LOCALAPPDATA bulunamadı.".to_string())?;
            // Kurulu (taşınabilir olmayan) kopyanın klasörü: güncelleme oraya, üzerine yazar.
            let existing_dir = detect_module_binary(settings, m)
                .filter(|(_, managed)| !*managed)
                .and_then(|(p, _)| p.parent().map(|d| d.to_path_buf()));
            let outcome = install_into(m, &dir, "installed", existing_dir.as_deref())?;
            let result_path = match outcome {
                GithubInstallOutcome::RanSetupInstaller(setup_file) => {
                    // Switching from portable: drop the old portable binaries so detection is unambiguous.
                    let portable_dir = PathBuf::from(&settings.modules_dir).join(&m.id);
                    if portable_dir.exists() {
                        remove_binaries_only(&portable_dir, m);
                    }
                    if let Some((exe_path, _)) = detect_module_binary(settings, m) {
                        if m.id == "parla" || m.id == "sesle" {
                            if let Some(work_dir) = exe_path.parent() {
                                create_desktop_shortcut_if_missing(m, &exe_path, work_dir);
                            }
                        }
                        exe_path.to_string_lossy().to_string()
                    } else {
                        setup_file
                    }
                }
                GithubInstallOutcome::CopiedExe(exe) => {
                    // Installed mode must not look portable.
                    let _ = fs::remove_file(dir.join("portable.flag"));
                    let exe_path = PathBuf::from(&exe);
                    if let Err(e) = create_start_menu_shortcut(m, &exe_path, &dir) {
                        return Err(format!("{} kuruldu ancak {}", m.name, e));
                    }
                    if m.id == "parla" || m.id == "sesle" {
                        create_desktop_shortcut_if_missing(m, &exe_path, &dir);
                    }
                    register_uninstall_entry(m, &dir)?;
                    let portable_dir = PathBuf::from(&settings.modules_dir).join(&m.id);
                    if portable_dir.exists() {
                        remove_binaries_only(&portable_dir, m);
                    }
                    exe
                }
            };
            if was_running {
                let mut cmd = std::process::Command::new(&result_path);
                if m.id == "parla" || m.id == "sesle" {
                    cmd.arg("--minimized");
                }
                let _ = cmd.spawn();
            }
            return Ok(result_path);
        }
        #[cfg(not(target_os = "windows"))]
        {
            return Err("Kurulu mod yalnızca Windows'ta desteklenir; Portable kullanın.".to_string());
        }
    }

    // Portable
    let dest_dir = PathBuf::from(&settings.modules_dir).join(&m.id);
    let outcome = install_into(m, &dest_dir, "portable", None)?;
    let exe = match outcome {
        GithubInstallOutcome::CopiedExe(p) => p,
        GithubInstallOutcome::RanSetupInstaller(p) => p,
    };
    let _ = fs::write(dest_dir.join("portable.flag"), b"");
    // Switching from installed: remove the registered install.
    if let Some(dir) = installed_dir_for(m) {
        if dir.exists() && uninstall_key_exists(&m.id) {
            if running_process_names().contains(&m.exe_name.to_lowercase()) {
                let _ = stop_module(m);
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
            let _ = fs::remove_dir_all(&dir);
            remove_start_menu_shortcut(m);
            remove_uninstall_entry(&m.id);
        }
    }
    Ok(exe)
}

/// CLI entry (`tarus-hub.exe --uninstall <id>`), used by the Windows Apps list entry.
pub fn uninstall_cli(id: &str) -> Result<String, String> {
    let cfg = crate::state::load_config();
    let m = cfg
        .modules
        .iter()
        .find(|m| m.id == id)
        .ok_or_else(|| "Modül bulunamadı.".to_string())?;
    uninstall_module(&cfg.settings, m)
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
                        let cmd = format!("\"{}\" --minimized", exe.to_string_lossy());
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
    let fallback_url = format!("https://github.com/{}/releases", repo);

    match fetch_github_latest_release(repo) {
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
            error: Some(format!("{}", e)),
        },
    }
}

pub fn check_all_updates(modules: &[ModuleState]) -> Vec<ReleaseCheckResult> {
    let mut out = Vec::new();
    out.push(check_single_repo(
        "tarus-hub",
        "tHub",
        env!("CARGO_PKG_VERSION"),
        "tarusatolye/tHub",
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

pub fn cleanup_old_hub_binary() {
    if let Ok(exe) = std::env::current_exe() {
        let old = exe.with_extension("old.exe");
        if old.is_file() {
            let _ = fs::remove_file(old);
        }
    }
}

pub fn self_update_hub() -> Result<String, String> {
    let api_url = "https://api.github.com/repos/tarusatolye/tHub/releases/latest";
    let resp = ureq::get(api_url)
        .set("User-Agent", "TarusHub/0.2.0")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("tHub sürümü GitHub'dan alınamadı ({}).", e))?;

    let release: GithubReleaseDto = resp
        .into_json()
        .map_err(|e| format!("Sürüm bilgisi okunamadı: {}", e))?;

    let asset = release
        .assets
        .iter()
        .find(|a| a.name.to_lowercase() == "tarus-hub.exe")
        .or_else(|| {
            release
                .assets
                .iter()
                .find(|a| a.name.to_lowercase().ends_with(".exe") && !a.name.to_lowercase().contains("setup"))
        })
        .ok_or_else(|| "GitHub Release içinde uygun tarus-hub.exe bulunamadı.".to_string())?;

    let current_exe =
        std::env::current_exe().map_err(|e| format!("Çalışan exe yolu alınamadı: {}", e))?;
    let staged = current_exe.with_extension("update.exe");
    let old = current_exe.with_extension("old.exe");

    download_url_to_file(&asset.browser_download_url, &staged)?;

    if old.is_file() {
        let _ = fs::remove_file(&old);
    }

    fs::rename(&current_exe, &old).map_err(|e| {
        let _ = fs::remove_file(&staged);
        format!("Mevcut tHub dosyası değiştirilemedi ({}).", e)
    })?;

    if let Err(e) = fs::rename(&staged, &current_exe) {
        let _ = fs::rename(&old, &current_exe);
        let _ = fs::remove_file(&staged);
        return Err(format!("Yeni tHub dosyası yerleştirilemedi ({}).", e));
    }

    let _ = std::process::Command::new(&current_exe).spawn();
    Ok(release.tag_name.unwrap_or_else(|| "0.2.0".to_string()))
}
