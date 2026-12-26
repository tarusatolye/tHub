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
    // tPDF eskiden yıl numaralı sürüm kullanıyordu (2026.49.4); bugünkü 1.x sürümlerinden eskidir.
    if maj >= 2000 {
        return (0, 0, 0);
    }
    (maj, min, pat)
}

/// Dosya adındaki sürüm: `tIDM-Setup-0.1.7.exe` → `0.1.7`. Yayın etiketi yalnız öteki sistemin dosyası için
/// yükselmiş olabilir; bu bilgisayara kurulacak sürümü dosya adı söyler.
fn version_in_asset_name(name: &str) -> Option<String> {
    let bytes = name.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
            i += 1;
        }
        let run = name[start..i].trim_end_matches('.');
        let parts: Vec<&str> = run.split('.').collect();
        if parts.len() == 3 && parts.iter().all(|p| !p.is_empty()) {
            return Some(run.to_string());
        }
    }
    None
}

/// Bu sisteme kurulacak yayın dosyasının adı.
fn platform_asset_name<'a>(assets: &'a [GithubAssetDto], exe_name: &str) -> Option<&'a str> {
    #[cfg(target_os = "macos")]
    {
        let _ = exe_name;
        mac::pick_mac_asset(assets).map(|a| a.name.as_str())
    }
    #[cfg(not(target_os = "macos"))]
    {
        pick_github_asset(assets, exe_name, "installed").map(|(a, _)| a.name.as_str())
    }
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
    #[cfg(target_os = "macos")]
    {
        set.extend(mac::running_executables());
    }
    set
}

fn candidate_paths_for_module(settings: &HubSettings, m: &ModuleState) -> Vec<(PathBuf, bool)> {
    let mut out: Vec<(PathBuf, bool)> = Vec::new();
    let bin_name = module_binary_name(m);
    let managed = PathBuf::from(&settings.modules_dir).join(&m.id).join(&bin_name);
    out.push((managed, true));

    #[cfg(target_os = "macos")]
    for dir in mac::applications_dirs() {
        out.push((dir.join(&bin_name), false));
    }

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

    // Kurulum sihirbazında başka klasör seçilmiş olabilir: Windows'un kurulu uygulamalar listesindeki yer.
    #[cfg(target_os = "windows")]
    for dir in kurulum::registered_dirs(&[m.name.as_str(), programs_folder_name(m).as_str()]) {
        out.push((dir.join(&m.exe_name), false));
    }

    // Sibling / local development staged bundles if present
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            out.push((dir.join("modules").join(&m.id).join(&bin_name), true));
        }
    }

    out
}

/// Modülün diskteki adı: Windows'ta exe, macOS'ta `<Ad>.app` paketi.
fn module_binary_name(m: &ModuleState) -> String {
    #[cfg(target_os = "macos")]
    {
        mac::app_bundle_name(m)
    }
    #[cfg(not(target_os = "macos"))]
    {
        m.exe_name.clone()
    }
}

fn module_path_exists(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        path.is_dir()
    }
    #[cfg(not(target_os = "macos"))]
    {
        path.is_file()
    }
}

fn is_module_running_in(running: &HashSet<String>, m: &ModuleState) -> bool {
    #[cfg(target_os = "macos")]
    {
        mac::is_running_in(running, m)
    }
    #[cfg(not(target_os = "macos"))]
    {
        running.contains(&m.exe_name.to_lowercase())
    }
}

fn is_module_running(m: &ModuleState) -> bool {
    is_module_running_in(&running_process_names(), m)
}

pub fn detect_module_binary(settings: &HubSettings, m: &ModuleState) -> Option<(PathBuf, bool)> {
    if m.kind == "planned" {
        return None;
    }
    // Birden çok kopya varsa en yeni sürümlü olan seçilir (eşitlikte aday sırası); eski kopya kullanılmaz.
    let mut best: Option<(PathBuf, bool, (u32, u32, u32))> = None;
    for (path, managed) in candidate_paths_for_module(settings, m) {
        if !module_path_exists(&path) {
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

#[cfg(target_os = "macos")]
fn read_exe_file_version(path: &Path) -> Option<String> {
    mac::read_bundle_version(path)
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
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
            #[cfg(target_os = "macos")]
            let hub_installed = !managed && mac::is_in_applications(&path);
            #[cfg(not(target_os = "macos"))]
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
        m.running = is_module_running_in(&running, m);
    }
}

pub fn launch_module(settings: &HubSettings, m: &ModuleState) -> Result<String, String> {
    let (path, _) = detect_module_binary(settings, m)
        .ok_or_else(|| format!("{} kurulu bulunamadı. Önce modülü kurun.", m.name))?;

    #[cfg(target_os = "macos")]
    {
        mac::launch(&path).map_err(|e| format!("{} başlatılamadı: {}", m.name, e))?;
        return Ok(path.to_string_lossy().to_string());
    }

    #[allow(unreachable_code)]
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
    // Önce yan dosyaya iner: indirme yarıda kalırsa kurulu olan bozulmaz.
    let mut part = dest.as_os_str().to_owned();
    part.push(".indiriliyor");
    let part = PathBuf::from(part);
    let result = download_to_part(url, &part).and_then(|_| {
        fs::rename(&part, dest).map_err(|e| format!("İndirilen dosya yerine konamadı: {}", e))
    });
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result
}

fn download_to_part(url: &str, part: &Path) -> Result<(), String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(20))
        .timeout_read(std::time::Duration::from_secs(60))
        .build();
    let resp = agent
        .get(url)
        .set("User-Agent", "TarusHub/0.1.0")
        .call()
        .map_err(|e| format!("İndirme başarısız ({}): {}", url, e))?;
    let expected: Option<u64> = resp.header("Content-Length").and_then(|v| v.parse().ok());
    let mut reader = resp.into_reader();
    let mut file =
        fs::File::create(part).map_err(|e| format!("Hedef dosya oluşturulamadı: {}", e))?;
    let written = std::io::copy(&mut reader, &mut file)
        .map_err(|e| format!("İndirilen dosya diske yazılamadı: {}", e))?;
    file.flush().map_err(|e| e.to_string())?;
    if expected.is_some_and(|n| n != written) {
        return Err("İndirme yarıda kaldı. Bağlantını denetleyip yeniden dene.".to_string());
    }
    Ok(())
}

enum GithubInstallOutcome {
    CopiedExe(String),
    /// Kurulum dosyasının adındaki sürüm.
    RanSetupInstaller(Option<String>),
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

/// Setup dosyasını sessiz çalıştırır. NSIS `/D=` en sonda ve tırnaksız verilmelidir.
fn run_setup(setup: &Path, dir: Option<&str>) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let args = match dir {
            Some(d) => format!("/S /D={}", d),
            None => "/S".to_string(),
        };
        match kurulum::run_with_permission(setup, &args)? {
            0 => Ok(()),
            code => Err(format!("kurulum başarısız oldu (kod {})", code)),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (setup, dir);
        Err("Kurulum dosyası yalnız Windows'ta çalışır.".to_string())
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
        let dir_arg = existing_dir.map(|d| d.to_string_lossy().to_string());
        // Kur düğmesine basmak kullanım sözleşmesinin kabulüdür: kurulum her zaman sessiz (arka planda, sihirbazsız) çalışır.
        // Kurulu kopya varsa aynı klasöre, yoksa kurulum paketinin varsayılan klasörüne kurulur.
        let result = run_setup(&setup_path, dir_arg.as_deref());
        let _ = fs::remove_file(&setup_path);
        result.map_err(|e| format!("{} kurulamadı: {}.", m.name, e))?;
        return Ok(GithubInstallOutcome::RanSetupInstaller(version_in_asset_name(&asset.name)));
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

/// Zorla kapatılmaması gereken modüllerin kapanma komutu. tMasa kapanırken gizlediği Windows masaüstü
/// simgelerini geri getirir; zorla kapatılırsa simgeler gizli kalır.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn graceful_stop_arg(m: &ModuleState) -> Option<&'static str> {
    (m.id == "tmasa").then_some("--kapat")
}

/// Çalışan kopyanın kendi exe'sini kapanma komutuyla çağırır; komut, kopya kapanınca döner (en çok 8 sn bekler).
#[cfg(target_os = "windows")]
fn request_graceful_stop(pid: u32, arg: &str) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, WaitForSingleObject, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    };
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, false, pid) else {
            return;
        };
        let mut buf = vec![0u16; 32768];
        let mut len = buf.len() as u32;
        let named = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        if named.is_ok() {
            let exe = String::from_utf16_lossy(&buf[..len as usize]);
            if run_hidden(std::process::Command::new(&exe).arg(arg)) {
                let _ = WaitForSingleObject(handle, 3000);
            }
        }
        let _ = CloseHandle(handle);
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
                if let Some(arg) = graceful_stop_arg(m) {
                    request_graceful_stop(pid, arg);
                }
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

    #[cfg(target_os = "macos")]
    {
        let _ = &target_lower;
        stopped += mac::stop(m);
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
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
    #[cfg(target_os = "macos")]
    {
        return mac::uninstall(settings, m);
    }

    #[allow(unreachable_code)]
    let managed_dir = PathBuf::from(&settings.modules_dir).join(&m.id);
    let installed_dir = installed_dir_for(m);
    let has_installed = installed_dir
        .as_ref()
        .map(|d| d.exists() && uninstall_key_exists(&m.id))
        .unwrap_or(false);
    let has_portable = managed_dir.exists();
    #[cfg(target_os = "windows")]
    let detected_uninstaller = detect_module_binary(settings, m)
        .filter(|(_, managed)| !*managed)
        .and_then(|(exe, _)| {
            let dir = exe.parent()?.to_path_buf();
            kurulum::find_uninstaller(&dir).map(|u| (exe, dir, u))
        });
    #[cfg(not(target_os = "windows"))]
    let detected_uninstaller: Option<()> = None;

    if !has_portable && !has_installed && detected_uninstaller.is_none() {
        return Err(format!(
            "{} Hub tarafından kurulmamış (harici konumda kurulu olabilir); mevcut dosyalarınıza dokunulmadı.",
            m.name
        ));
    }

    let was_running = running_process_names().contains(&m.exe_name.to_lowercase());
    if was_running {
        let _ = stop_module(m);
        std::thread::sleep(std::time::Duration::from_millis(250));
    }

    let mut removed: Vec<String> = Vec::new();

    #[cfg(target_os = "windows")]
    if let Some((exe, dir, uninstaller)) = detected_uninstaller {
        if let Err(e) = kurulum::run_uninstaller(&uninstaller, &exe) {
            // Kaldırılamadıysa (örneğin izin verilmediyse) çalışan uygulama kapalı bırakılmaz.
            if was_running && exe.is_file() {
                relaunch(m, &exe);
            }
            return Err(format!("{} kaldırılamadı: {}.", m.name, e));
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

/// Kaldırılan klasörlerden birini gösteren başlangıç (Run) kayıtlarını, onay kayıtlarını ve
/// "Tarus ..." oturum açılış görevlerini siler.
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
                          Remove-ItemProperty -Path $ok -Name $p.Name -ErrorAction SilentlyContinue; break } } };\
                      foreach($t in @(Get-ScheduledTask -TaskPath '\\' -TaskName 'Tarus *' -ErrorAction SilentlyContinue)){\
                        $v=[string]$t.Actions[0].Execute;\
                        foreach($d in $dirs){ if($v.IndexOf($d,[StringComparison]::OrdinalIgnoreCase) -ge 0){\
                          Unregister-ScheduledTask -InputObject $t -Confirm:$false -ErrorAction SilentlyContinue; break } } }";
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

#[cfg_attr(target_os = "macos", allow(dead_code))]
fn is_hub_installed_kind(m: &ModuleState, path: &Path) -> bool {
    if let Some(dir) = installed_dir_for(m) {
        if path.starts_with(&dir) && uninstall_key_exists(&m.id) {
            return true;
        }
    }
    #[cfg(target_os = "windows")]
    if let Some(parent) = path.parent() {
        return kurulum::find_uninstaller(parent).is_some();
    }
    false
}

#[cfg_attr(target_os = "macos", allow(dead_code))]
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
    let version = read_exe_file_version(&icon).unwrap_or_else(|| m.version.clone());
    let strings: [(&str, String); 6] = [
        ("DisplayName", m.name.clone()),
        ("DisplayVersion", version),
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

/// Kapatılan uygulamayı pencere açmadan yeniden başlatır.
#[cfg(target_os = "windows")]
fn relaunch(m: &ModuleState, exe: &Path) {
    let mut cmd = std::process::Command::new(exe);
    match m.id.as_str() {
        "parla" | "sesle" => {
            cmd.arg("--minimized");
        }
        "tmasa" => {
            cmd.arg("--acilis"); // ayar penceresi açılmadan başlar
        }
        _ => {}
    }
    let _ = cmd.spawn();
}

/// Remove only the binaries of the other install kind (keeps user data folders).
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn remove_binaries_only(dir: &Path, m: &ModuleState) {
    let _ = fs::remove_file(dir.join(&m.exe_name));
    let _ = fs::remove_file(dir.join("WebView2Loader.dll"));
    let _ = fs::remove_file(dir.join("portable.flag"));
}

pub fn install_module(settings: &HubSettings, m: &ModuleState, mode: &str) -> Result<String, String> {
    if m.kind == "planned" {
        return Err(format!("{} henüz planlanan bir modüldür.", m.name));
    }

    let was_running = is_module_running(m);
    if was_running {
        let _ = stop_module(m);
        std::thread::sleep(std::time::Duration::from_millis(400));
    }

    #[cfg(target_os = "macos")]
    {
        return mac::install(settings, m, mode, was_running);
    }

    #[allow(unreachable_code)]
    if mode == "installed" {
        #[cfg(target_os = "windows")]
        {
            let dir = installed_dir_for(m).ok_or_else(|| "LOCALAPPDATA bulunamadı.".to_string())?;
            // Kurulu (taşınabilir olmayan) kopyanın klasörü: güncelleme oraya, üzerine yazar.
            let existing_dir = detect_module_binary(settings, m)
                .filter(|(_, managed)| !*managed)
                .and_then(|(p, _)| p.parent().map(|d| d.to_path_buf()));
            let outcome = match install_into(m, &dir, "installed", existing_dir.as_deref()) {
                Ok(o) => o,
                Err(e) => {
                    // Güncellenemediyse eski sürüm çalışmaya devam eder.
                    if was_running {
                        if let Some((exe, _)) = detect_module_binary(settings, m) {
                            relaunch(m, &exe);
                        }
                    }
                    return Err(e);
                }
            };
            let result_path = match outcome {
                GithubInstallOutcome::RanSetupInstaller(expected) => {
                    kurulum::forget_registry();
                    // Switching from portable: drop the old portable binaries so detection is unambiguous.
                    let portable_dir = PathBuf::from(&settings.modules_dir).join(&m.id);
                    if portable_dir.exists() {
                        remove_binaries_only(&portable_dir, m);
                    }
                    let (exe_path, _) = detect_module_binary(settings, m).ok_or_else(|| {
                        format!("{} kurulumu bitti ama uygulama bulunamadı. Yeniden dene.", m.name)
                    })?;
                    if m.id == "parla" || m.id == "sesle" {
                        if let Some(work_dir) = exe_path.parent() {
                            create_desktop_shortcut_if_missing(m, &exe_path, work_dir);
                        }
                    }
                    let found = read_exe_file_version(&exe_path);
                    if let (Some(want), Some(have)) = (&expected, &found) {
                        if parse_semver_tuple(have) < parse_semver_tuple(want) {
                            if was_running {
                                relaunch(m, &exe_path);
                            }
                            return Err(format!(
                                "{} güncellenemedi: kurulum bitti ama sürüm hâlâ {} (beklenen {}).",
                                m.name, have, want
                            ));
                        }
                    }
                    exe_path.to_string_lossy().to_string()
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
                relaunch(m, Path::new(&result_path));
            }
            return Ok(result_path);
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            return Err("Kurulu mod yalnızca Windows ve macOS'ta desteklenir; Portable kullanın.".to_string());
        }
    }

    // Portable
    let dest_dir = PathBuf::from(&settings.modules_dir).join(&m.id);
    let outcome = install_into(m, &dest_dir, "portable", None)?;
    let exe = match outcome {
        GithubInstallOutcome::CopiedExe(p) => p,
        GithubInstallOutcome::RanSetupInstaller(_) => dest_dir.join(&m.exe_name).to_string_lossy().to_string(),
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

fn check_single_repo(
    id: &str,
    name: &str,
    current_version: &str,
    repo: &str,
    exe_name: &str,
    installed: bool,
) -> ReleaseCheckResult {
    let mut result = ReleaseCheckResult {
        id: id.to_string(),
        name: name.to_string(),
        current_version: current_version.to_string(),
        latest_version: current_version.to_string(),
        has_update: false,
        release_url: format!("https://github.com/{}/releases", repo),
        error: None,
    };
    match fetch_github_latest_release(repo) {
        Ok(dto) => {
            if let Some(url) = dto.html_url {
                result.release_url = url;
            }
            let tag = dto.tag_name.unwrap_or_else(|| current_version.to_string());
            match platform_asset_name(&dto.assets, exe_name) {
                Some(asset) => {
                    result.latest_version = version_in_asset_name(asset)
                        .unwrap_or_else(|| tag.trim().trim_start_matches('v').to_string());
                    result.has_update = installed
                        && parse_semver_tuple(&result.latest_version)
                            > parse_semver_tuple(current_version);
                }
                None => {
                    result.error = Some("Son sürümde bu sistem için dosya yok.".to_string());
                }
            }
        }
        Err(e) => result.error = Some(e),
    }
    result
}

pub fn check_all_updates(settings: &HubSettings, modules: &[ModuleState]) -> Vec<ReleaseCheckResult> {
    // Karşılaştırma katalogdaki gömülü sayıyla değil, diskteki uygulamanın sürümüyle yapılır.
    let mut modules = modules.to_vec();
    refresh_module_runtime_status(settings, &mut modules);
    std::thread::scope(|s| {
        let hub = s.spawn(|| {
            check_single_repo(
                "tarus-hub",
                "tHub",
                env!("CARGO_PKG_VERSION"),
                "tarusatolye/tHub",
                "tHub.exe",
                true,
            )
        });
        let rest: Vec<_> = modules
            .iter()
            .filter(|m| m.kind != "planned")
            .filter_map(|m| m.repo_slug.as_deref().filter(|r| !r.is_empty()).map(|r| (m, r)))
            .map(|(m, repo)| {
                s.spawn(move || {
                    check_single_repo(&m.id, &m.name, &m.version, repo, &m.exe_name, m.installed)
                })
            })
            .collect();
        std::iter::once(hub)
            .chain(rest)
            .filter_map(|h| h.join().ok())
            .collect()
    })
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
    #[cfg(target_os = "macos")]
    {
        return mac::self_update();
    }

    #[allow(unreachable_code)]
    // API sınırına (saatte 60 istek) takılırsa web sayfası yedeği devreye girer.
    let release: GithubReleaseDto = fetch_github_latest_release("tarusatolye/tHub")
        .map_err(|e| format!("tHub sürümü GitHub'dan alınamadı ({}).", e))?;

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

// ---------------------------------------------------------------------------
// Windows kurulum ve kaldırma dosyaları. Tarus uygulamalarının çoğu bütün
// bilgisayar için kurulur; hem kurulumu hem kaldırması yönetici izni ister.
// ---------------------------------------------------------------------------
#[cfg(target_os = "windows")]
#[path = "kurulum.rs"]
mod kurulum;

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str) -> GithubAssetDto {
        GithubAssetDto { name: name.to_string(), browser_download_url: String::new() }
    }

    #[test]
    fn dosya_adindaki_surum() {
        for (name, want) in [
            ("tIDM-Setup-0.1.7.exe", Some("0.1.7")),
            ("tShot_0.1.13_x64-setup.exe", Some("0.1.13")),
            ("tIDM-0.1.8-mac.zip", Some("0.1.8")),
            ("tAra_0.1.4_aarch64.app.zip", Some("0.1.4")),
            ("tHub.exe", None),
            ("Parla.exe", None),
        ] {
            assert_eq!(version_in_asset_name(name).as_deref(), want, "{name}");
        }
    }

    #[test]
    fn yil_numarali_surum_eskidir() {
        assert!(parse_semver_tuple("v1.1.4") > parse_semver_tuple("2026.49.4"));
        assert!(parse_semver_tuple("0.1.10") > parse_semver_tuple("0.1.9"));
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn windows_dosyasi_secilir() {
        let a = [asset("latest.yml"), asset("tRar-0.0.8-portable.exe"), asset("tRar-0.0.9-mac.zip"), asset("tRar-Setup-0.0.8.exe")];
        assert_eq!(platform_asset_name(&a, "tRar.exe"), Some("tRar-Setup-0.0.8.exe"));
        assert_eq!(platform_asset_name(&[asset("tRar-0.0.9-mac.zip")], "tRar.exe"), None);
    }
}

// ---------------------------------------------------------------------------
// macOS: modüller `.app` paketidir. Kurulu mod /Applications (yazılamazsa
// ~/Applications), taşınabilir mod <modules_dir>/<id>/ altına kurar. Kaynak,
// GitHub sürümündeki macOS zip'i (yoksa dmg); paket Developer ID imzası ve
// ekip kimliği doğrulanmadan yerleştirilmez.
// ---------------------------------------------------------------------------
#[cfg(target_os = "macos")]
mod mac {
    use super::*;

    /// tarusatolye Developer ID ekip kimliği; başka imzalı paket kurulmaz.
    const TEAM_ID: &str = "UQYJQL787C";

    pub fn app_bundle_name(m: &ModuleState) -> String {
        format!("{}.app", m.name)
    }

    fn home() -> Option<PathBuf> {
        std::env::var("HOME").ok().map(PathBuf::from)
    }

    pub fn applications_dirs() -> Vec<PathBuf> {
        let mut v = vec![PathBuf::from("/Applications")];
        if let Some(h) = home() {
            v.push(h.join("Applications"));
        }
        v
    }

    /// Kurulu mod hedefi: /Applications yazılabiliyorsa orası, değilse ~/Applications.
    fn install_dir() -> Result<PathBuf, String> {
        let sys = PathBuf::from("/Applications");
        let probe = sys.join(format!(".thub-yazma-denemesi-{}", std::process::id()));
        if fs::write(&probe, b"").is_ok() {
            let _ = fs::remove_file(&probe);
            return Ok(sys);
        }
        let user = home()
            .ok_or_else(|| "HOME bulunamadı.".to_string())?
            .join("Applications");
        fs::create_dir_all(&user).map_err(|e| format!("~/Applications oluşturulamadı: {}", e))?;
        Ok(user)
    }

    pub fn is_in_applications(path: &Path) -> bool {
        applications_dirs().iter().any(|d| path.starts_with(d))
    }

    pub fn read_bundle_version(app: &Path) -> Option<String> {
        let out = std::process::Command::new("/usr/bin/plutil")
            .args(["-extract", "CFBundleShortVersionString", "raw", "-o", "-"])
            .arg(app.join("Contents").join("Info.plist"))
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if v.is_empty() {
            None
        } else {
            Some(v)
        }
    }

    /// Çalışan süreçlerin yürütülebilir yolları (küçük harf).
    pub fn running_executables() -> HashSet<String> {
        let mut set = HashSet::new();
        if let Ok(out) = std::process::Command::new("/bin/ps").args(["-axo", "comm="]).output() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let l = line.trim();
                if !l.is_empty() {
                    set.insert(l.to_lowercase());
                }
            }
        }
        set
    }

    fn process_marker(m: &ModuleState) -> String {
        format!("/{}/contents/macos/", app_bundle_name(m).to_lowercase())
    }

    pub fn is_running_in(running: &HashSet<String>, m: &ModuleState) -> bool {
        let marker = process_marker(m);
        running.iter().any(|p| p.contains(&marker))
    }

    pub fn stop(m: &ModuleState) -> usize {
        let pattern = format!("/{}/Contents/MacOS/", app_bundle_name(m));
        match std::process::Command::new("/usr/bin/pkill").args(["-f", &pattern]).status() {
            Ok(s) if s.success() => 1,
            _ => 0,
        }
    }

    pub fn launch(app: &Path) -> Result<(), String> {
        let st = std::process::Command::new("/usr/bin/open")
            .arg(app)
            .status()
            .map_err(|e| e.to_string())?;
        if st.success() {
            Ok(())
        } else {
            Err(format!("open çıkış kodu {:?}", st.code()))
        }
    }

    /// Sürümdeki macOS varlığını seçer: önce zip, sonra dmg; yalnız Apple Silicon (arm64) derlemeleri yayınlanıyor.
    pub fn pick_mac_asset(assets: &[GithubAssetDto]) -> Option<&GithubAssetDto> {
        let is_mac = |n: &str| {
            (n.contains("aarch64") || n.contains("arm64") || n.contains("mac") || n.contains("darwin"))
                && !n.contains("x64")
                && !n.contains("x86_64")
                && !n.contains("win")
        };
        let lower = |a: &GithubAssetDto| a.name.to_lowercase();
        assets
            .iter()
            .find(|a| {
                let n = lower(a);
                n.ends_with(".zip") && is_mac(&n) && !n.ends_with(".blockmap")
            })
            .or_else(|| {
                assets.iter().find(|a| {
                    let n = lower(a);
                    n.ends_with(".dmg") && is_mac(&n)
                })
            })
    }

    fn run(cmd: &mut std::process::Command, what: &str) -> Result<(), String> {
        let out = cmd.output().map_err(|e| format!("{} çalıştırılamadı: {}", what, e))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(format!(
                "{} başarısız: {}",
                what,
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    }

    fn find_app_in(dir: &Path) -> Option<PathBuf> {
        fs::read_dir(dir)
            .ok()?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .find(|p| p.extension().map(|x| x == "app").unwrap_or(false) && p.is_dir())
    }

    /// Paketin imzası geçerli mi ve tarusatolye ekibine mi ait?
    fn verify_signature(app: &Path) -> Result<(), String> {
        run(
            std::process::Command::new("/usr/bin/codesign")
                .args(["--verify", "--deep", "--strict"])
                .arg(app),
            "İmza doğrulaması",
        )?;
        let out = std::process::Command::new("/usr/bin/codesign")
            .args(["-dv"])
            .arg(app)
            .output()
            .map_err(|e| e.to_string())?;
        let info = String::from_utf8_lossy(&out.stderr);
        if info.lines().any(|l| l.trim() == format!("TeamIdentifier={}", TEAM_ID)) {
            Ok(())
        } else {
            Err("Paket tarusatolye imzası taşımıyor; kurulmadı.".to_string())
        }
    }

    /// Sürümdeki macOS paketini indirip açar; doğrulanmış `.app` yolunu ve geçici klasörü döndürür.
    fn download_app(repo: &str, label: &str) -> Result<(PathBuf, PathBuf, String), String> {
        if std::env::consts::ARCH != "aarch64" {
            return Err(format!(
                "{} için yalnız Apple Silicon (arm64) macOS derlemesi yayınlanıyor.",
                label
            ));
        }
        let release = fetch_github_latest_release(repo).map_err(|e| {
            if e.contains("etiketi çözümlenemedi") {
                return format!("{} için GitHub'da henüz yayınlanmış bir sürüm yok.", label);
            }
            format!("{} GitHub Releases üzerinden indirilemedi ({}).", label, e)
        })?;
        let tag = release.tag_name.clone().unwrap_or_default();
        let asset = pick_mac_asset(&release.assets).ok_or_else(|| {
            format!("{} için GitHub sürümünde macOS paketi (zip/dmg) yok.", label)
        })?;

        let work = std::env::temp_dir().join(format!(
            "thub-{}-{}",
            label.to_lowercase().replace(' ', "-"),
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&work);
        fs::create_dir_all(&work).map_err(|e| e.to_string())?;
        let file = work.join(&asset.name);
        download_url_to_file(&asset.browser_download_url, &file)?;

        let extracted = work.join("acilan");
        fs::create_dir_all(&extracted).map_err(|e| e.to_string())?;
        if asset.name.to_lowercase().ends_with(".zip") {
            run(
                std::process::Command::new("/usr/bin/ditto")
                    .args(["-x", "-k"])
                    .arg(&file)
                    .arg(&extracted),
                "Arşiv açma",
            )?;
        } else {
            let mnt = work.join("mnt");
            fs::create_dir_all(&mnt).map_err(|e| e.to_string())?;
            run(
                std::process::Command::new("/usr/bin/hdiutil")
                    .args(["attach", "-nobrowse", "-readonly", "-quiet", "-mountpoint"])
                    .arg(&mnt)
                    .arg(&file),
                "Disk görüntüsünü bağlama",
            )?;
            let copied = match find_app_in(&mnt) {
                Some(app) => run(
                    std::process::Command::new("/usr/bin/ditto")
                        .arg(&app)
                        .arg(extracted.join(app.file_name().unwrap())),
                    "Kopyalama",
                ),
                None => Err("Disk görüntüsünde uygulama bulunamadı.".to_string()),
            };
            let _ = std::process::Command::new("/usr/bin/hdiutil")
                .args(["detach", "-quiet"])
                .arg(&mnt)
                .status();
            copied?;
        }

        let app = find_app_in(&extracted)
            .ok_or_else(|| format!("{} paketinde uygulama bulunamadı.", label))?;
        verify_signature(&app).map_err(|e| format!("{}: {}", label, e))?;
        Ok((app, work, tag))
    }

    /// `src` paketini `dest` yerine koyar (varsa eskisini siler).
    fn place_bundle(src: &Path, dest: &Path) -> Result<(), String> {
        if dest.exists() {
            fs::remove_dir_all(dest).map_err(|e| {
                format!("Eski kopya silinemedi ({}). Uygulama açıksa kapatıp tekrar deneyin.", e)
            })?;
        }
        run(
            std::process::Command::new("/usr/bin/ditto").arg(src).arg(dest),
            "Uygulamayı yerleştirme",
        )
    }

    pub fn install(
        settings: &HubSettings,
        m: &ModuleState,
        mode: &str,
        was_running: bool,
    ) -> Result<String, String> {
        let repo = m
            .repo_slug
            .as_ref()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("{} için indirme kaynağı tanımlı değil.", m.name))?;
        let (app, work, _) = download_app(repo, &m.name)?;

        let portable_dir = PathBuf::from(&settings.modules_dir).join(&m.id);
        let dir = if mode == "portable" {
            fs::create_dir_all(&portable_dir)
                .map_err(|e| format!("Modül klasörü oluşturulamadı: {}", e))?;
            portable_dir.clone()
        } else {
            install_dir()?
        };
        let dest = dir.join(app_bundle_name(m));
        let placed = place_bundle(&app, &dest);
        let _ = fs::remove_dir_all(&work);
        placed?;

        // Taşınabilirden kuruluya geçişte Hub'ın kendi taşınabilir kopyası kaldırılır.
        // Uygulamalar klasöründeki kopyaya taşınabilir kurulumda dokunulmaz (elle kurulmuş olabilir);
        // iki kopya varsa algılama yeni sürümlü olanı seçer.
        if mode != "portable" && portable_dir.join(app_bundle_name(m)).exists() {
            let _ = fs::remove_dir_all(&portable_dir);
        }

        if was_running {
            let _ = launch(&dest);
        }
        Ok(dest.to_string_lossy().to_string())
    }

    /// Hub'ın kurduğu ya da Uygulamalar klasöründeki kopyayı kaldırır; başka yerdeki dosyalara dokunmaz.
    pub fn uninstall(settings: &HubSettings, m: &ModuleState) -> Result<String, String> {
        let mut targets: Vec<PathBuf> = Vec::new();
        let portable_dir = PathBuf::from(&settings.modules_dir).join(&m.id);
        if portable_dir.exists() {
            targets.push(portable_dir);
        }
        for d in applications_dirs() {
            let app = d.join(app_bundle_name(m));
            if app.is_dir() {
                targets.push(app);
            }
        }
        if targets.is_empty() {
            return Err(format!(
                "{} Uygulamalar klasöründe bulunamadı; başka konumdaki dosyalara dokunulmadı.",
                m.name
            ));
        }
        if is_running_in(&running_executables(), m) {
            stop(m);
            std::thread::sleep(std::time::Duration::from_millis(400));
        }
        let mut removed = Vec::new();
        for t in targets {
            fs::remove_dir_all(&t).map_err(|e| {
                format!("{} kaldırılamadı ({}). Uygulama açıksa kapatıp tekrar deneyin.", m.name, e)
            })?;
            removed.push(t.to_string_lossy().to_string());
        }
        Ok(removed.join("; "))
    }

    /// Çalışan tHub paketini sürümdeki macOS paketiyle değiştirir ve kapanınca yeniden açar.
    pub fn self_update() -> Result<String, String> {
        let exe = std::env::current_exe().map_err(|e| format!("Çalışan uygulama yolu alınamadı: {}", e))?;
        // .../tHub.app/Contents/MacOS/<exe>
        let bundle = exe
            .ancestors()
            .nth(3)
            .filter(|p| p.extension().map(|x| x == "app").unwrap_or(false))
            .ok_or_else(|| "tHub bir .app paketi içinden çalışmıyor; güncelleme yapılamaz.".to_string())?
            .to_path_buf();
        let (app, work, tag) = download_app("tarusatolye/tHub", "tHub")?;

        let staged = bundle.with_extension("app-yeni");
        let old = bundle.with_extension("app-eski");
        let _ = fs::remove_dir_all(&staged);
        let _ = fs::remove_dir_all(&old);
        let r = run(
            std::process::Command::new("/usr/bin/ditto").arg(&app).arg(&staged),
            "Yeni sürümü hazırlama",
        );
        let _ = fs::remove_dir_all(&work);
        r?;
        fs::rename(&bundle, &old).map_err(|e| {
            let _ = fs::remove_dir_all(&staged);
            format!("Mevcut tHub değiştirilemedi ({}).", e)
        })?;
        if let Err(e) = fs::rename(&staged, &bundle) {
            let _ = fs::rename(&old, &bundle);
            let _ = fs::remove_dir_all(&staged);
            return Err(format!("Yeni tHub yerleştirilemedi ({}).", e));
        }
        let _ = fs::remove_dir_all(&old);

        // Bu süreç kapandıktan sonra yeni paketi aç.
        let _ = std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg("sleep 1; /usr/bin/open \"$1\"")
            .arg("sh")
            .arg(&bundle)
            .spawn();
        Ok(tag.trim_start_matches('v').to_string())
    }
}
