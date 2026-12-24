use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleState {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub controls_note: String,
    pub kind: String, // "standalone" | "planned"
    pub version: String,
    pub exe_name: String,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default)]
    pub installed: bool,
    #[serde(default)]
    pub install_path: Option<String>,
    #[serde(default)]
    pub managed_by_hub: bool,
    #[serde(default)]
    pub install_kind: Option<String>, // "installed" | "portable"
    #[serde(default)]
    pub running: bool,
    pub repo_slug: Option<String>,
    pub latest_version: Option<String>,
    #[serde(default)]
    pub update_available: bool,
    pub supported_platforms: Vec<String>,
    pub platform_support_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HubSettings {
    pub language: String,
    pub theme: String,
    #[serde(default)]
    pub accent_color_hex: String,
    pub start_at_login: bool,
    pub auto_check_updates: bool,
    #[serde(default = "default_modules_dir")]
    pub modules_dir: String,
    #[serde(default = "default_install_mode")]
    pub install_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HubConfig {
    pub settings: HubSettings,
    pub modules: Vec<ModuleState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HubSnapshot {
    pub platform: String,
    pub hub_version: String,
    pub settings: HubSettings,
    pub modules: Vec<ModuleState>,
}

pub fn default_install_mode() -> String {
    "installed".to_string()
}

pub fn default_modules_dir() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local)
                .join("Tarus")
                .join("Modules")
                .to_string_lossy()
                .to_string();
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Tarus")
                .join("Modules")
                .to_string_lossy()
                .to_string();
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("tarus")
            .join("modules")
            .to_string_lossy()
            .to_string();
    }
    "modules".to_string()
}

pub fn default_modules() -> Vec<ModuleState> {
    vec![
        ModuleState {
            id: "parla".to_string(),
            name: "Parla".to_string(),
            tagline: "Ekran parlaklığı, kontrast ve renk sıcaklığı".to_string(),
            controls_note: "Parlaklık, kontrast, modlar ve kısayollar Parla uygulamasının kendi penceresinden ve ayarlarından kontrol edilir.".to_string(),
            kind: "standalone".to_string(),
            version: "0.2.1".to_string(),
            exe_name: "Parla.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/parla".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string()],
            platform_support_note: Some("Windows: WMI + DDC/CI + Gamma · Bağımsız uygulama".to_string()),
        },
        ModuleState {
            id: "batarya-yoneticisi".to_string(),
            name: "tBatarya".to_string(),
            tagline: "Pil durumu ve Bluetooth cihazlar".to_string(),
            controls_note: "Pil sağlığı, bağlı cihaz yüzdeleri ve güç seçenekleri tBatarya uygulamasından yönetilir.".to_string(),
            kind: "standalone".to_string(),
            version: "0.1.4".to_string(),
            exe_name: "batarya-yoneticisi.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/tBatarya".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string()],
            platform_support_note: Some("Windows: WMI + DDC/CI + Gamma · Bağımsız uygulama".to_string()),
        },
        ModuleState {
            id: "port-yoneticisi".to_string(),
            name: "tPort".to_string(),
            tagline: "Açık portlar ve geliştirme sunucuları".to_string(),
            controls_note: "Portlar ve geliştirme sunucuları tPort'un kendi açılır penceresinden yönetilir.".to_string(),
            kind: "standalone".to_string(),
            version: "0.1.0".to_string(),
            exe_name: "port-yoneticisi.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/tPort".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string()],
            platform_support_note: Some("Windows · Bağımsız Tarus uygulaması".to_string()),
        },
        ModuleState {
            id: "ses-yoneticisi".to_string(),
            name: "tSes".to_string(),
            tagline: "Ses düzeyi ve çıkış cihazı".to_string(),
            controls_note: "Ses düzeyi, çıkış seçimi ve ses ayarları tSes uygulamasının kendi penceresinden yönetilir.".to_string(),
            kind: "standalone".to_string(),
            version: "0.1.4".to_string(),
            exe_name: "ses-yoneticisi.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/tSes".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string()],
            platform_support_note: Some("Windows: WMI + DDC/CI + Gamma · Bağımsız uygulama".to_string()),
        },
        ModuleState {
            id: "sesle".to_string(),
            name: "Sesle".to_string(),
            tagline: "Ses mikseri ve ekolayzır".to_string(),
            controls_note: "Ana ses, uygulama mikseri ve ekolayzır ayarları Sesle uygulamasının kendi arayüzünden kontrol edilir.".to_string(),
            kind: "standalone".to_string(),
            version: "0.2.1".to_string(),
            exe_name: "Sesle.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/sesle".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string(), "linux".to_string(), "macos".to_string()],
            platform_support_note: Some("Windows: WASAPI + APO EQ · Simge durumu + Tarus Pencere".to_string()),
        },
        ModuleState {
            id: "monitor-yoneticisi".to_string(),
            name: "tMonitor".to_string(),
            tagline: "Parlaklık, giriş ve çoklu monitör".to_string(),
            controls_note: "Parlaklık, monitör profilleri ve ekran ayarları tMonitor penceresinden kontrol edilir.".to_string(),
            kind: "standalone".to_string(),
            version: "0.1.4".to_string(),
            exe_name: "monitor-yoneticisi.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/tMonitor".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string()],
            platform_support_note: Some("Windows: WMI + DDC/CI + Gamma · Bağımsız uygulama".to_string()),
        },
        ModuleState {
            id: "ekran-alintisi-araci".to_string(),
            name: "tShot".to_string(),
            tagline: "Ekran görüntüsü, kırpma ve paylaşım".to_string(),
            controls_note: "Alan seçimi, kısayollar ve yakalama ayarları tShot penceresinden yönetilir.".to_string(),
            kind: "standalone".to_string(),
            version: "0.1.4".to_string(),
            exe_name: "ekran-alintisi-yoneticisi.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/tShot".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string()],
            platform_support_note: Some("Windows: WMI + DDC/CI + Gamma · Bağımsız uygulama".to_string()),
        },
        ModuleState {
            id: "indirme-yoneticisi".to_string(),
            name: "tIDM".to_string(),
            tagline: "Çok parçacıklı indirme yöneticisi".to_string(),
            controls_note: "İndirme kuyruğu, hız sınırları ve bağlantılar uygulamanın kendi ayarlarından yönetilir.".to_string(),
            kind: "standalone".to_string(),
            version: "0.1.6".to_string(),
            exe_name: "tIDM.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/tIDM".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string(), "macos".to_string(), "linux".to_string()],
            platform_support_note: Some("Bağımsız Tarus masaüstü uygulaması".to_string()),
        },
        ModuleState {
            id: "sikistirma-yoneticisi".to_string(),
            name: "tRar".to_string(),
            tagline: "Arşivleme ve sıkıştırma".to_string(),
            controls_note: "Arşiv formatı, şifreleme ve sıkıştırma profilleri uygulamanın kendi penceresinden ayarlanır.".to_string(),
            kind: "standalone".to_string(),
            version: "0.0.7".to_string(),
            exe_name: "tRar.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/tRar".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string(), "macos".to_string(), "linux".to_string()],
            platform_support_note: Some("Bağımsız Tarus masaüstü uygulaması".to_string()),
        },
        ModuleState {
            id: "tara".to_string(),
            name: "tAra".to_string(),
            tagline: "Hızlı dosya arama".to_string(),
            controls_note: "Dizinleme, kısayol ve arama ayarları uygulamanın kendi penceresinden yönetilir.".to_string(),
            kind: "standalone".to_string(),
            version: "0.1.0".to_string(),
            exe_name: "tara.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/tAra".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string(), "macos".to_string()],
            platform_support_note: Some("Bağımsız Tarus masaüstü uygulaması".to_string()),
        },
        ModuleState {
            id: "pdf-editor".to_string(),
            name: "tPDF".to_string(),
            tagline: "PDF görüntüleme ve düzenleme".to_string(),
            controls_note: "PDF düzenleme, imzalama ve sayfa araçları tPDF uygulamasının kendi penceresinden yönetilir.".to_string(),
            kind: "standalone".to_string(),
            version: "1.0.0".to_string(),
            exe_name: "open-pdf-studio.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/tPDF".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string()],
            platform_support_note: Some("Windows: WMI + DDC/CI + Gamma · Bağımsız uygulama".to_string()),
        },
        ModuleState {
            id: "atolye".to_string(),
            name: "tKit".to_string(),
            tagline: "Çok amaçlı araç kutusu".to_string(),
            controls_note: "Dönüştürme, üretkenlik ve geliştirici araçları tKit uygulamasının kendi penceresinden yönetilir.".to_string(),
            kind: "standalone".to_string(),
            version: "0.0.4".to_string(),
            exe_name: "atolye.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/tKit".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string()],
            platform_support_note: Some("Windows: WMI + DDC/CI + Gamma · Bağımsız uygulama".to_string()),
        },
        ModuleState {
            id: "tmasa".to_string(),
            name: "tMasa".to_string(),
            tagline: "Masaüstü kutuları ve hızlı arama".to_string(),
            controls_note: "Kutular, arama çubuğu ve tema tMasa'nın kendi ayarlarından yönetilir.".to_string(),
            kind: "standalone".to_string(),
            version: "0.1.0".to_string(),
            exe_name: "tMasa.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: Some("tarusatolye/tMasa-yayin".to_string()),
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string()],
            platform_support_note: Some("Windows · Bağımsız Tarus uygulaması".to_string()),
        },
        ModuleState {
            id: "resource-bar".to_string(),
            name: "Sistem Kaynakları".to_string(),
            tagline: "CPU, RAM ve ağ kullanımı".to_string(),
            controls_note: "Ayrı modül uygulaması olarak hazırlanıyor.".to_string(),
            kind: "planned".to_string(),
            version: "0.0.1".to_string(),
            exe_name: "TarusKaynak.exe".to_string(),
            auto_start: false,
            installed: false,
            install_path: None,
            managed_by_hub: false,
            install_kind: None,
            running: false,
            repo_slug: None,
            latest_version: None,
            update_available: false,
            supported_platforms: vec!["windows".to_string(), "linux".to_string(), "macos".to_string()],
            platform_support_note: None,
        },
    ]
}

pub fn default_config() -> HubConfig {
    HubConfig {
        settings: HubSettings {
            language: "tr".to_string(),
            theme: "karanlik".to_string(),
            accent_color_hex: String::new(),
            start_at_login: false,
            auto_check_updates: true,
            modules_dir: default_modules_dir(),
            install_mode: default_install_mode(),
        },
        modules: default_modules(),
    }
}

pub fn config_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("TarusHub").join("config.json");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("TarusHub")
                .join("config.json");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join(".config")
            .join("tarus-hub")
            .join("config.json");
    }
    PathBuf::from("tarus-hub-config.json")
}

pub fn load_config() -> HubConfig {
    let path = config_path();
    let defaults = default_config();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut parsed) = serde_json::from_str::<HubConfig>(&raw) {
            // Merge defaults so schema stays aligned with latest module catalog.
            let existing = parsed.modules;
            let mut merged = defaults.modules;
            for def in &mut merged {
                if let Some(old) = existing.iter().find(|m| m.id == def.id) {
                    def.auto_start = old.auto_start;
                    def.latest_version = old.latest_version.clone();
                    def.update_available = old.update_available;
                }
            }
            parsed.modules = merged;
            parsed.settings.install_mode = "installed".to_string();
            if parsed.settings.modules_dir.trim().is_empty() {
                parsed.settings.modules_dir = defaults.settings.modules_dir;
            }
            return parsed;
        }
    }
    defaults
}

pub fn save_config(cfg: &HubConfig) {
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(path, json);
    }
}

pub fn to_snapshot(cfg: &HubConfig) -> HubSnapshot {
    let mut snapshot = HubSnapshot {
        platform: std::env::consts::OS.to_string(),
        hub_version: env!("CARGO_PKG_VERSION").to_string(),
        settings: cfg.settings.clone(),
        modules: cfg.modules.clone(),
    };
    crate::updater::refresh_module_runtime_status(&cfg.settings, &mut snapshot.modules);
    snapshot
}
