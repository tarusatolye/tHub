//! Windows'ta kurulum/kaldırma dosyası çalıştırma ve kurulu uygulamalar listesini okuma.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, HANDLE};
use windows::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER,
    HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY, RRF_RT_REG_SZ,
};
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
use windows::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SW_HIDE};

const ERROR_ELEVATION_REQUIRED: i32 = 740;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Programı çalıştırıp bitmesini bekler, çıkış kodunu döner. Yönetici izni istiyorsa (hata 740) Windows'un izin
/// penceresiyle yeniden çalıştırır.
pub fn run_with_permission(exe: &Path, args: &str) -> Result<u32, String> {
    use std::os::windows::process::CommandExt;
    match std::process::Command::new(exe).raw_arg(args).status() {
        Ok(st) => Ok(st.code().unwrap_or(1) as u32),
        Err(e) if e.raw_os_error() == Some(ERROR_ELEVATION_REQUIRED) => run_shell("runas", exe, args),
        Err(e) => Err(e.to_string()),
    }
}

/// `runas` fiili Windows'un yönetici izni penceresini açar.
fn run_shell(verb: &str, exe: &Path, args: &str) -> Result<u32, String> {
    let verb = wide(verb);
    let file = wide(&exe.to_string_lossy());
    let params = wide(args);
    unsafe {
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
            // Sahip pencere verilmezse izin penceresi öne gelmeyip görev çubuğunda yanıp sönebilir.
            hwnd: GetForegroundWindow(),
            lpVerb: PCWSTR(verb.as_ptr()),
            lpFile: PCWSTR(file.as_ptr()),
            lpParameters: PCWSTR(params.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        if let Err(e) = ShellExecuteExW(&mut info) {
            if e.code() == ERROR_CANCELLED.to_hresult() {
                return Err("yönetici izni verilmedi".to_string());
            }
            return Err(e.message());
        }
        let process: HANDLE = info.hProcess;
        if process.is_invalid() {
            return Err("program başlatılamadı".to_string());
        }
        WaitForSingleObject(process, INFINITE);
        let mut code = 1u32;
        let _ = GetExitCodeProcess(process, &mut code);
        let _ = CloseHandle(process);
        Ok(code)
    }
}

// ---------------------------------------------------------------------------
// Kurulu uygulamalar listesi
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Entry {
    name: String,
    dir: PathBuf,
    uninstaller: PathBuf,
    args: String,
}

static CACHE: Mutex<Option<(Instant, Arc<Vec<Entry>>)>> = Mutex::new(None);

/// Kurulum ya da kaldırmadan sonra liste yeniden okunur.
pub fn forget_registry() {
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn entries() -> Arc<Vec<Entry>> {
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, list)) = cache.as_ref() {
        if at.elapsed() < Duration::from_secs(2) {
            return Arc::clone(list);
        }
    }
    let mut list = Vec::new();
    for (root, view) in [
        (HKEY_CURRENT_USER, KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY),
    ] {
        read_entries(root, view.0, &mut list);
    }
    let list = Arc::new(list);
    *cache = Some((Instant::now(), Arc::clone(&list)));
    list
}

fn read_entries(root: HKEY, view: u32, out: &mut Vec<Entry>) {
    let path = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall");
    unsafe {
        let mut key = HKEY::default();
        let access = windows::Win32::System::Registry::REG_SAM_FLAGS(KEY_READ.0 | view);
        if RegOpenKeyExW(root, PCWSTR(path.as_ptr()), 0, access, &mut key).is_err() {
            return;
        }
        for index in 0.. {
            let mut name = [0u16; 256];
            let mut len = name.len() as u32;
            if RegEnumKeyExW(key, index, PWSTR(name.as_mut_ptr()), &mut len, None, PWSTR::null(), None, None).is_err() {
                break;
            }
            let Some(display) = read_text(key, &name, "DisplayName") else { continue };
            let Some((uninstaller, args)) =
                read_text(key, &name, "UninstallString").and_then(|s| split_command(&s))
            else {
                continue;
            };
            let location = read_text(key, &name, "InstallLocation").unwrap_or_default();
            let location = location.trim().trim_matches('"');
            let dir = if location.is_empty() {
                uninstaller.parent().map(Path::to_path_buf).unwrap_or_default()
            } else {
                PathBuf::from(location)
            };
            out.push(Entry { name: display, dir, uninstaller, args });
        }
        let _ = RegCloseKey(key);
    }
}

unsafe fn read_text(key: HKEY, sub: &[u16], value: &str) -> Option<String> {
    let value = wide(value);
    let mut buf = vec![0u16; 2048];
    let mut size = (buf.len() * 2) as u32;
    RegGetValueW(
        key,
        PCWSTR(sub.as_ptr()),
        PCWSTR(value.as_ptr()),
        RRF_RT_REG_SZ,
        None,
        Some(buf.as_mut_ptr() as *mut _),
        Some(&mut size),
    )
    .ok()
    .ok()?;
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len])).filter(|s| !s.trim().is_empty())
}

/// `"C:\...\Uninstall tIDM.exe" /allusers` → (yol, `/allusers`)
fn split_command(command: &str) -> Option<(PathBuf, String)> {
    let command = command.trim();
    let (exe, rest) = if let Some(quoted) = command.strip_prefix('"') {
        quoted.split_once('"')?
    } else {
        let end = command.to_ascii_lowercase().find(".exe")? + 4;
        command.split_at(end)
    };
    Some((PathBuf::from(exe), rest.trim().to_string()))
}

/// Adı verilenlerden biri olan ya da onunla başlayıp sürümle süren (`tIDM 0.1.7`) kurulumların klasörleri.
pub fn registered_dirs(names: &[&str]) -> Vec<PathBuf> {
    entries()
        .iter()
        .filter(|e| names.iter().any(|n| is_named(&e.name, n)))
        .map(|e| e.dir.clone())
        .collect()
}

fn is_named(display: &str, name: &str) -> bool {
    match display.strip_prefix(name) {
        Some("") => true,
        Some(rest) => rest.strip_prefix(' ').is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit())),
        None => false,
    }
}

// ---------------------------------------------------------------------------
// Kaldırma
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Uninstaller {
    exe: PathBuf,
    args: String,
}

fn same_dir(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| p.to_string_lossy().trim_end_matches('\\').to_lowercase();
    norm(a) == norm(b)
}

fn silent_args(exe: &Path, own: &str) -> String {
    let name = exe.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let quiet = if name.starts_with("unins0") {
        "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART" // Inno Setup
    } else {
        "/S" // NSIS
    };
    format!("{} {}", own, quiet).trim().to_string()
}

/// Klasördeki uygulamanın kaldırma programı: önce Windows'un listesindeki komut, yoksa klasördeki bilinen adlar
/// (`uninstall.exe`, `unins000.exe`, Electron'da `Uninstall <Ad>.exe`). Yalnız o klasörün içindeki dosya kabul edilir.
pub fn find_uninstaller(dir: &Path) -> Option<Uninstaller> {
    for e in entries().iter() {
        if e.uninstaller.parent().is_some_and(|p| same_dir(p, dir)) && e.uninstaller.is_file() {
            return Some(Uninstaller { args: silent_args(&e.uninstaller, &e.args), exe: e.uninstaller.clone() });
        }
    }
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|f| f.path())
        .filter(|p| {
            let n = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            n == "uninstall.exe" || n == "unins000.exe" || (n.starts_with("uninstall ") && n.ends_with(".exe"))
        })
        .collect();
    found.sort();
    let exe = found.into_iter().next()?;
    Some(Uninstaller { args: silent_args(&exe, ""), exe })
}

/// NSIS kaldırıcısı kendini geçici klasöre kopyalayıp hemen döner; asıl iş bu adlarla sürer.
fn uninstall_in_progress() -> bool {
    super::running_process_names()
        .iter()
        .any(|n| n == "au_.exe" || (n.starts_with("un_") && n.ends_with(".exe")) || n.starts_with("_iu14d2n"))
}

/// Kaldırma programını sessiz çalıştırır ve uygulama gerçekten silinene kadar bekler.
pub fn run_uninstaller(u: &Uninstaller, app_exe: &Path) -> Result<(), String> {
    let code = run_with_permission(&u.exe, &u.args)?;
    if code != 0 {
        forget_registry();
        return Err(format!("kaldırma programı hata verdi (kod {})", code));
    }
    let start = Instant::now();
    let mut idle_since = Instant::now();
    loop {
        let busy = uninstall_in_progress();
        if busy {
            idle_since = Instant::now();
        }
        let gone = !app_exe.exists();
        if gone && (!busy || start.elapsed() > Duration::from_secs(60)) {
            break;
        }
        if !gone && (idle_since.elapsed() > Duration::from_secs(6) || start.elapsed() > Duration::from_secs(180)) {
            forget_registry();
            return Err("dosyalar silinmedi, uygulama açıksa kapatıp yeniden dene".to_string());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    forget_registry();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn komut_ayrilir() {
        let (e, a) = split_command("\"C:\\Program Files\\tIDM\\Uninstall tIDM.exe\" /allusers").unwrap();
        assert_eq!((e, a.as_str()), (PathBuf::from("C:\\Program Files\\tIDM\\Uninstall tIDM.exe"), "/allusers"));
        let (e, a) = split_command("C:\\Program Files\\tSes\\uninstall.exe").unwrap();
        assert_eq!((e, a.as_str()), (PathBuf::from("C:\\Program Files\\tSes\\uninstall.exe"), ""));
        assert!(split_command("MsiExec").is_none());
    }

    #[test]
    fn ad_eslesmesi() {
        assert!(is_named("tIDM 0.1.7", "tIDM"));
        assert!(is_named("tSes", "tSes"));
        assert!(!is_named("tSes Yardımcısı", "tSes"));
        assert!(!is_named("tAraç", "tAra"));
    }

    #[test]
    fn electron_kaldiricisi_bulunur() {
        let dir = std::env::temp_dir().join(format!("thub-deneme-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(find_uninstaller(&dir), None);
        std::fs::write(dir.join("Uninstall tIDM.exe"), b"").unwrap();
        let u = find_uninstaller(&dir).unwrap();
        assert_eq!(u.args, "/S");
        assert!(u.exe.ends_with("Uninstall tIDM.exe"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn kabuk_calistirip_cikis_kodunu_bekler() {
        let cmd = PathBuf::from(std::env::var("ComSpec").unwrap());
        assert_eq!(run_shell("open", &cmd, "/c exit 7"), Ok(7));
        assert_eq!(run_with_permission(&cmd, "/c exit 0"), Ok(0));
    }

    /// NSIS gibi davranır: hemen döner, dosyayı sonradan siler.
    #[test]
    fn gec_silen_kaldirici_beklenir() {
        let dir = std::env::temp_dir().join(format!("thub-kaldir-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let app = dir.join("deneme.exe");
        std::fs::write(&app, b"x").unwrap();
        let cmd = PathBuf::from(std::env::var("ComSpec").unwrap());
        let del = Uninstaller {
            exe: cmd.clone(),
            args: format!("/c start \"\" /b cmd /c \"ping -n 3 127.0.0.1 >nul & del \"{}\"\"", app.display()),
        };
        assert_eq!(run_uninstaller(&del, &app), Ok(()));
        assert!(!app.exists());

        // Silmeyen kaldırıcı "kaldırıldı" sayılmaz.
        std::fs::write(&app, b"x").unwrap();
        let nop = Uninstaller { exe: cmd.clone(), args: "/c exit 0".to_string() };
        assert!(run_uninstaller(&nop, &app).is_err());
        let fail = Uninstaller { exe: cmd, args: "/c exit 2".to_string() };
        assert!(run_uninstaller(&fail, &app).unwrap_err().contains("kod 2"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn inno_ve_nsis_bayraklari() {
        assert_eq!(silent_args(Path::new("C:\\x\\unins000.exe"), ""), "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART");
        assert_eq!(silent_args(Path::new("C:\\x\\Uninstall tRar.exe"), "/allusers"), "/allusers /S");
    }
}
