//! Self-contained WebView2Loader shim for `x86_64-pc-windows-gnu`.
//! Eliminates the hard PE import dependency on `WebView2Loader.dll` beside
//! `tarus-hub.exe` by embedding the official loader DLL and resolving its
//! 5 exported bootstrap entry points dynamically at runtime.

#![allow(non_snake_case, non_upper_case_globals)]

use std::ffi::c_void;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

static WEBVIEW2_LOADER_BYTES: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/WebView2Loader.dll"));

const E_FAIL: i32 = -2147467259i32; // 0x80004005

type FnCompareBrowserVersions =
    unsafe extern "system" fn(*const u16, *const u16, *mut i32) -> i32;
type FnCreateCoreWebView2Environment = unsafe extern "system" fn(*mut c_void) -> i32;
type FnCreateCoreWebView2EnvironmentWithOptions =
    unsafe extern "system" fn(*const u16, *const u16, *mut c_void, *mut c_void) -> i32;
type FnGetAvailableVersion = unsafe extern "system" fn(*const u16, *mut *mut u16) -> i32;
type FnGetAvailableVersionWithOptions =
    unsafe extern "system" fn(*const u16, *mut c_void, *mut *mut u16) -> i32;

struct LoaderApi {
    compare: FnCompareBrowserVersions,
    create_env: FnCreateCoreWebView2Environment,
    create_env_opts: FnCreateCoreWebView2EnvironmentWithOptions,
    get_ver: FnGetAvailableVersion,
    get_ver_opts: FnGetAvailableVersionWithOptions,
}

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> *mut c_void;
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *const c_void;
}

#[link(name = "ole32")]
extern "system" {
    fn CoTaskMemFree(pv: *mut c_void);
}

pub fn verify_loader_version() -> Result<String, String> {
    let mut ver_ptr: *mut u16 = std::ptr::null_mut();
    let hr = unsafe { GetAvailableCoreWebView2BrowserVersionString(std::ptr::null(), &mut ver_ptr) };
    if hr < 0 || ver_ptr.is_null() {
        return Err(format!("WebView2 probe failed: HRESULT 0x{:08X}", hr as u32));
    }
    let version = unsafe {
        let mut len = 0usize;
        while *ver_ptr.add(len) != 0 {
            len += 1;
        }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(ver_ptr, len));
        CoTaskMemFree(ver_ptr as *mut c_void);
        s
    };
    Ok(version)
}

static LOADER_API: OnceLock<Option<LoaderApi>> = OnceLock::new();

fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    s.encode_wide().chain(Some(0)).collect()
}

fn ensure_loader_dll_path() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let beside = dir.join("WebView2Loader.dll");
            if beside.exists() {
                return Some(beside);
            }
        }
    }

    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Tarus")
        .join("Runtime");
    let _ = fs::create_dir_all(&base);

    let target = base.join("WebView2Loader-0.39.1-x64.dll");
    let needs_write = match fs::metadata(&target) {
        Ok(m) => m.len() != WEBVIEW2_LOADER_BYTES.len() as u64,
        Err(_) => true,
    };
    if needs_write {
        let tmp = base.join(format!("WebView2Loader-{}.tmp", std::process::id()));
        if fs::write(&tmp, WEBVIEW2_LOADER_BYTES).is_ok() {
            if fs::rename(&tmp, &target).is_err() && !target.exists() {
                let _ = fs::copy(&tmp, &target);
            }
            let _ = fs::remove_file(&tmp);
        }
    }

    if target.exists() {
        Some(target)
    } else {
        None
    }
}

fn api() -> Option<&'static LoaderApi> {
    LOADER_API
        .get_or_init(|| unsafe {
            let path = ensure_loader_dll_path()?;
            let wpath = wide(path.as_os_str());
            let mut hmod = LoadLibraryW(wpath.as_ptr());
            if hmod.is_null() {
                let fallback: Vec<u16> = "WebView2Loader.dll\0".encode_utf16().collect();
                hmod = LoadLibraryW(fallback.as_ptr());
            }
            if hmod.is_null() {
                return None;
            }

            let p_cmp = GetProcAddress(hmod, b"CompareBrowserVersions\0".as_ptr());
            let p_env = GetProcAddress(hmod, b"CreateCoreWebView2Environment\0".as_ptr());
            let p_env_opts =
                GetProcAddress(hmod, b"CreateCoreWebView2EnvironmentWithOptions\0".as_ptr());
            let p_ver = GetProcAddress(
                hmod,
                b"GetAvailableCoreWebView2BrowserVersionString\0".as_ptr(),
            );
            let p_ver_opts = GetProcAddress(
                hmod,
                b"GetAvailableCoreWebView2BrowserVersionStringWithOptions\0".as_ptr(),
            );

            if p_cmp.is_null()
                || p_env.is_null()
                || p_env_opts.is_null()
                || p_ver.is_null()
                || p_ver_opts.is_null()
            {
                return None;
            }

            Some(LoaderApi {
                compare: std::mem::transmute(p_cmp),
                create_env: std::mem::transmute(p_env),
                create_env_opts: std::mem::transmute(p_env_opts),
                get_ver: std::mem::transmute(p_ver),
                get_ver_opts: std::mem::transmute(p_ver_opts),
            })
        })
        .as_ref()
}

#[no_mangle]
pub unsafe extern "system" fn CompareBrowserVersions(
    version1: *const u16,
    version2: *const u16,
    result: *mut i32,
) -> i32 {
    match api() {
        Some(a) => (a.compare)(version1, version2, result),
        None => E_FAIL,
    }
}

#[no_mangle]
pub unsafe extern "system" fn CreateCoreWebView2Environment(handler: *mut c_void) -> i32 {
    match api() {
        Some(a) => (a.create_env)(handler),
        None => E_FAIL,
    }
}

#[no_mangle]
pub unsafe extern "system" fn CreateCoreWebView2EnvironmentWithOptions(
    browser_executable_folder: *const u16,
    user_data_folder: *const u16,
    environment_options: *mut c_void,
    handler: *mut c_void,
) -> i32 {
    match api() {
        Some(a) => (a.create_env_opts)(
            browser_executable_folder,
            user_data_folder,
            environment_options,
            handler,
        ),
        None => E_FAIL,
    }
}

#[no_mangle]
pub unsafe extern "system" fn GetAvailableCoreWebView2BrowserVersionString(
    browser_executable_folder: *const u16,
    version_info: *mut *mut u16,
) -> i32 {
    match api() {
        Some(a) => (a.get_ver)(browser_executable_folder, version_info),
        None => E_FAIL,
    }
}

#[no_mangle]
pub unsafe extern "system" fn GetAvailableCoreWebView2BrowserVersionStringWithOptions(
    browser_executable_folder: *const u16,
    environment_options: *mut c_void,
    version_info: *mut *mut u16,
) -> i32 {
    match api() {
        Some(a) => (a.get_ver_opts)(browser_executable_folder, environment_options, version_info),
        None => E_FAIL,
    }
}

#[used]
#[export_name = "__imp_CompareBrowserVersions"]
pub static __IMP_CompareBrowserVersions: FnCompareBrowserVersions = CompareBrowserVersions;

#[used]
#[export_name = "__imp_CreateCoreWebView2Environment"]
pub static __IMP_CreateCoreWebView2Environment: FnCreateCoreWebView2Environment =
    CreateCoreWebView2Environment;

#[used]
#[export_name = "__imp_CreateCoreWebView2EnvironmentWithOptions"]
pub static __IMP_CreateCoreWebView2EnvironmentWithOptions:
    FnCreateCoreWebView2EnvironmentWithOptions = CreateCoreWebView2EnvironmentWithOptions;

#[used]
#[export_name = "__imp_GetAvailableCoreWebView2BrowserVersionString"]
pub static __IMP_GetAvailableCoreWebView2BrowserVersionString: FnGetAvailableVersion =
    GetAvailableCoreWebView2BrowserVersionString;

#[used]
#[export_name = "__imp_GetAvailableCoreWebView2BrowserVersionStringWithOptions"]
pub static __IMP_GetAvailableCoreWebView2BrowserVersionStringWithOptions:
    FnGetAvailableVersionWithOptions = GetAvailableCoreWebView2BrowserVersionStringWithOptions;
