mod state;
mod updater;

use crate::state::{load_config, save_config, to_snapshot, HubConfig, HubSettings, HubSnapshot};
use crate::updater::ReleaseCheckResult;
use std::sync::{Arc, Mutex};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State};

struct AppState(Arc<Mutex<HubConfig>>);

fn tray_labels(lang: &str) -> (&'static str, &'static str, &'static str) {
    if lang == "en" {
        ("Open tHub", "Quit", "tHub · Module Center")
    } else {
        ("tHub'ı Aç", "Çıkış", "tHub · Modül Merkezi")
    }
}

fn build_tray_menu(app: &AppHandle, lang: &str) -> tauri::Result<(Menu<tauri::Wry>, &'static str)> {
    let (open_lbl, quit_lbl, tip_lbl) = tray_labels(lang);
    let open_hub = MenuItem::with_id(app, "open_hub", open_lbl, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", quit_lbl, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_hub, &quit])?;
    Ok((menu, tip_lbl))
}

#[tauri::command]
async fn get_hub_snapshot(state: State<'_, AppState>) -> Result<HubSnapshot, String> {
    let arc = Arc::clone(&state.0);
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = arc.lock().unwrap();
        to_snapshot(&cfg)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_hub_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: HubSettings,
) -> Result<HubSnapshot, String> {
    let arc = Arc::clone(&state.0);
    let new_lang = settings.language.clone();
    let snap = tauri::async_runtime::spawn_blocking(move || {
        let mut cfg = arc.lock().unwrap();
        let prev_startup = cfg.settings.start_at_login;
        cfg.settings = settings;
        if cfg.settings.start_at_login != prev_startup {
            updater::apply_windows_startup(cfg.settings.start_at_login);
        }
        save_config(&cfg);
        to_snapshot(&cfg)
    })
    .await
    .map_err(|e| e.to_string())?;

    if let Some(tray) = app.tray_by_id("main-tray") {
        if let Ok((menu, tip)) = build_tray_menu(&app, &new_lang) {
            let _ = tray.set_menu(Some(menu));
            let _ = tray.set_tooltip(Some(tip));
        }
    }

    Ok(snap)
}

#[tauri::command]
async fn set_module_autostart(
    state: State<'_, AppState>,
    module_id: String,
    auto_start: bool,
) -> Result<HubSnapshot, String> {
    let arc = Arc::clone(&state.0);
    tauri::async_runtime::spawn_blocking(move || {
        let mut cfg = arc.lock().unwrap();
        for m in &mut cfg.modules {
            if m.id == module_id && m.kind != "planned" {
                m.auto_start = auto_start;
            }
        }
        save_config(&cfg);
        to_snapshot(&cfg)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn hub_launch_module(state: State<'_, AppState>, module_id: String) -> Result<String, String> {
    let (settings, m) = {
        let cfg = state.0.lock().unwrap();
        let found = cfg
            .modules
            .iter()
            .find(|m| m.id == module_id)
            .cloned()
            .ok_or_else(|| "Modül bulunamadı.".to_string())?;
        (cfg.settings.clone(), found)
    };
    tauri::async_runtime::spawn_blocking(move || updater::launch_module(&settings, &m))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn hub_stop_module(
    state: State<'_, AppState>,
    module_id: String,
) -> Result<HubSnapshot, String> {
    let arc = Arc::clone(&state.0);
    let m = {
        let cfg = arc.lock().unwrap();
        cfg.modules
            .iter()
            .find(|m| m.id == module_id)
            .cloned()
            .ok_or_else(|| "Modül bulunamadı.".to_string())?
    };
    tauri::async_runtime::spawn_blocking(move || {
        updater::stop_module(&m)?;
        let cfg = arc.lock().unwrap();
        Ok::<HubSnapshot, String>(to_snapshot(&cfg))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn hub_install_module(
    state: State<'_, AppState>,
    module_id: String,
    mode: Option<String>,
) -> Result<HubSnapshot, String> {
    let arc = Arc::clone(&state.0);
    let (settings, module) = {
        let cfg = arc.lock().unwrap();
        let m = cfg
            .modules
            .iter()
            .find(|m| m.id == module_id)
            .cloned()
            .ok_or_else(|| "Modül bulunamadı.".to_string())?;
        (cfg.settings.clone(), m)
    };
    tauri::async_runtime::spawn_blocking(move || {
        let mode = match mode.as_deref() {
            Some("installed") => "installed".to_string(),
            Some("portable") => "portable".to_string(),
            _ => settings.install_mode.clone(),
        };
        updater::install_module(&settings, &module, &mode)?;
        let cfg = arc.lock().unwrap();
        Ok::<HubSnapshot, String>(to_snapshot(&cfg))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn hub_uninstall_module(
    state: State<'_, AppState>,
    module_id: String,
) -> Result<HubSnapshot, String> {
    let arc = Arc::clone(&state.0);
    let (settings, module) = {
        let cfg = arc.lock().unwrap();
        let m = cfg
            .modules
            .iter()
            .find(|m| m.id == module_id)
            .cloned()
            .ok_or_else(|| "Modül bulunamadı.".to_string())?;
        (cfg.settings.clone(), m)
    };
    tauri::async_runtime::spawn_blocking(move || {
        updater::uninstall_module(&settings, &module)?;
        let cfg = arc.lock().unwrap();
        Ok::<HubSnapshot, String>(to_snapshot(&cfg))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn hub_open_module_folder(
    state: State<'_, AppState>,
    module_id: String,
) -> Result<String, String> {
    let (settings, m) = {
        let cfg = state.0.lock().unwrap();
        let found = cfg
            .modules
            .iter()
            .find(|m| m.id == module_id)
            .cloned()
            .ok_or_else(|| "Modül bulunamadı.".to_string())?;
        (cfg.settings.clone(), found)
    };
    tauri::async_runtime::spawn_blocking(move || updater::open_module_folder(&settings, &m))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn hub_check_updates(state: State<'_, AppState>) -> Result<Vec<ReleaseCheckResult>, String> {
    let (settings, modules) = {
        let cfg = state.0.lock().unwrap();
        (cfg.settings.clone(), cfg.modules.clone())
    };
    tauri::async_runtime::spawn_blocking(move || updater::check_all_updates(&settings, &modules))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn hub_self_update(app: tauri::AppHandle) -> Result<String, String> {
    let ver = tauri::async_runtime::spawn_blocking(updater::self_update_hub)
        .await
        .map_err(|e| e.to_string())??;
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        app.exit(0);
    });
    Ok(ver)
}

#[tauri::command]
fn hub_open_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("mailto:"))
    {
        return Err("Desteklenmeyen bağlantı biçimi.".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd")
            .args(["/C", "start", "", trimmed])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn uninstall_cli(id: &str) -> i32 {
    match updater::uninstall_cli(id) {
        Ok(_) => 0,
        Err(e) => {
            eprintln!("{}", e);
            1
        }
    }
}

/// `--updates`: her modülün kurulu ve yayınlanan sürümünü yazar.
pub fn updates_cli() {
    let cfg = load_config();
    for r in updater::check_all_updates(&cfg.settings, &cfg.modules) {
        println!(
            " - {} {} -> {} update={} {}",
            r.name,
            r.current_version,
            r.latest_version,
            r.has_update,
            r.error.unwrap_or_default()
        );
    }
}

pub fn probe_cli() {
    let cfg = load_config();
    let snap = to_snapshot(&cfg);
    println!("tHub {} ({})", snap.hub_version, snap.platform);
    println!("Modules Dir: {}", snap.settings.modules_dir);
    println!("Install Mode: {}", snap.settings.install_mode);
    for m in &snap.modules {
        println!(
            " - {} [{}] kind={} installed={} installKind={} running={} path={}",
            m.name,
            m.id,
            m.kind,
            m.installed,
            m.install_kind.as_deref().unwrap_or("-"),
            m.running,
            m.install_path.as_deref().unwrap_or("-")
        );
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    updater::cleanup_old_hub_binary();
    let mut cfg = load_config();
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--lang") {
        if let Some(val) = args.get(pos + 1) {
            if val == "en" || val == "tr" {
                cfg.settings.language = val.clone();
            }
        }
    }
    let initial = Arc::new(Mutex::new(cfg));
    tauri::Builder::default()
        .manage(AppState(Arc::clone(&initial)))
        .setup(move |app| {
            let bg_cfg = Arc::clone(&initial);
            std::thread::spawn(move || {
                let (settings, mut snap_mods) = {
                    let cfg = bg_cfg.lock().unwrap();
                    (cfg.settings.clone(), cfg.modules.clone())
                };
                if snap_mods.iter().any(|m| m.auto_start) {
                    updater::refresh_module_runtime_status(&settings, &mut snap_mods);
                    for m in &snap_mods {
                        if m.auto_start && m.installed && !m.running {
                            let _ = updater::launch_module(&settings, m);
                        }
                    }
                }
            });

            let init_lang = initial.lock().unwrap().settings.language.clone();
            let (menu, tip_lbl) = build_tray_menu(app.handle(), &init_lang)?;

            let tray_bytes: &[u8] = {
                #[cfg(target_os = "windows")]
                {
                    let light_taskbar = {
                        use windows::Win32::System::Registry::{
                            RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD,
                        };
                        let sub: Vec<u16> =
                            "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
                                .encode_utf16()
                                .collect();
                        let val_name: Vec<u16> =
                            "SystemUsesLightTheme\0".encode_utf16().collect();
                        let mut data: u32 = 0;
                        let mut cb: u32 = std::mem::size_of::<u32>() as u32;
                        let ok = unsafe {
                            RegGetValueW(
                                HKEY_CURRENT_USER,
                                windows::core::PCWSTR(sub.as_ptr()),
                                windows::core::PCWSTR(val_name.as_ptr()),
                                RRF_RT_REG_DWORD,
                                None,
                                Some(&mut data as *mut u32 as *mut std::ffi::c_void),
                                Some(&mut cb),
                            )
                        };
                        ok.is_ok() && data == 1
                    };
                    if light_taskbar {
                        include_bytes!("../icons/tray-dark.png")
                    } else {
                        include_bytes!("../icons/tray-white.png")
                    }
                }
                // macOS: tek renkli şablon simge; menü çubuğu açık/koyu temasına göre sistem boyar.
                #[cfg(target_os = "macos")]
                {
                    include_bytes!("../icons/tray-dark.png")
                }
                #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                {
                    include_bytes!("../icons/tray-white.png")
                }
            };

            let mut tray_builder = TrayIconBuilder::with_id("main-tray")
                .menu(&menu)
                .tooltip(tip_lbl);
            if let Ok(tray_img) = tauri::image::Image::from_bytes(tray_bytes) {
                #[cfg(target_os = "macos")]
                {
                    tray_builder = tray_builder.icon_templated(tray_img);
                }
                #[cfg(not(target_os = "macos"))]
                {
                    tray_builder = tray_builder.icon(tray_img);
                }
            } else if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            tray_builder
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open_hub" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.unminimize();
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.unminimize();
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                })
                .build(app)?;

            // Varsayılan boy 960 mantıksal piksel; küçük ekranda çalışma alanının %96'sına iner (gereksiz kaydırma çubuğu çıkmasın).
            if let Some(w) = app.get_webview_window("main") {
                if let Ok(Some(m)) = w.current_monitor() {
                    let sf = m.scale_factor();
                    let wa = m.work_area();
                    let max_w = wa.size.width as f64 / sf * 0.96;
                    let max_h = wa.size.height as f64 / sf * 0.96;
                    let _ = w.set_size(tauri::LogicalSize::new(1360f64.min(max_w).max(1020f64.min(max_w)), 960f64.min(max_h).max(620f64.min(max_h))));
                    let _ = w.center();
                }
            }

            // Pencere gizli başlar; yalnız oturum açılışında (--minimized) tepside kalır, elle açılışta gösterilir.
            if !std::env::args().any(|a| a == "--minimized") {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.show();
                }
            } else if initial.lock().unwrap().settings.start_at_login {
                // Güncelleme/yeniden kurulum başlangıç kaydını silmiş olabilir; açılışta yeniden yaz.
                updater::apply_windows_startup(true);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_hub_snapshot,
            update_hub_settings,
            set_module_autostart,
            hub_launch_module,
            hub_stop_module,
            hub_install_module,
            hub_uninstall_module,
            hub_open_module_folder,
            hub_check_updates,
            hub_self_update,
            hub_open_url
        ])
        .run(tauri::generate_context!())
        .expect("error while running tarus-hub application");
}
