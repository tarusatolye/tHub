import type { LanguageId, ModuleState } from "./types/hub";

const TR: Record<string, string> = {
  hubTitle: "tHub",
  hubSubtitle: "Bağımsız Tarus modülleri kurulum ve yönetim merkezi",
  navModules: "Modüller",
  navUpdates: "Güncellemeler",
  navSettings: "Ayarlar",
  navAbout: "Hakkında",
  segBehavior: "Davranış",
  segAppearance: "Görünüm",
  behaviorTitle: "Uygulama Davranışı",
  behaviorDesc: "tHub başlangıç, güncelleme ve modül kurulum tercihlerini yönetin.",
  appearanceTitle: "Dil ve Tema",
  appearanceDesc: "tHub ve tüm Tarus araçlarıyla uyumlu arayüz görünümünü seçin.",
  aboutTagline: "Tüm Tarus masaüstü araçları için merkezi modül kurulum ve güncelleme uygulaması.",
  aboutLicenseTitle: "Açık Kaynak Lisansı",
  aboutLicenseDesc: "Kaynak kodu GitHub üzerinde MIT lisansı ile herkese açık olarak sunulur.",
  aboutCopyright: "MIT License · tarus.tr",
  aboutEngineTitle: "Uygulama Altyapısı",
  aboutEngineDesc: "Tauri v2, React ve Rust ile geliştirildi. Modüller bağımsız süreçlerde çalışır, güncellemeler GitHub Releases'tan alınır.",
  aboutPublisher: "Tarus Yazılım Atölyesi",
  aboutPrivacyTitle: "Gizlilik ve Veri",
  aboutPrivacyDesc: "Tüm tercihler yerel config.json dosyasında saklanır. Uzaktan telemetri veya takip verisi toplanmaz.",
  aboutLinksTitle: "Web ve Geri Bildirim",
  aboutLinksDesc: "Proje hakkında daha fazla bilgi veya geri bildirim için:",
  themeTitle: "Tema",
  themeDesc: "tHub ve tüm modüller için görünüm temasını seçin.",
  languageDesc: "Arayüz dilini anında değiştirin.",
  accentColorLabel: "Vurgu Rengi",
  themeAccentDefault: "Tema varsayılanı",
  refreshStatus: "Durumu Yenile",
  modulesArchBanner:
    "tHub yalnızca modül kurulum ve başlatma merkezidir. Her modül ayrı bir uygulama olarak çalışır ve kendi ayarlarını kendi penceresinden veya sistem tepsisinden yönetir.",
  filterAll: "Tümü",
  filterInstalled: "Kurulu",
  filterAvailable: "Kurulabilir",
  filterPlanned: "Yakında",
  standaloneModulesTitle: "Modül Uygulamaları",
  plannedModulesTitle: "Planlanan Bağımsız Modüller",
  installedBadge: "Kurulu",
  notInstalledBadge: "Kurulu Değil",
  runningBadge: "Çalışıyor",
  plannedBadge: "Yakında",
  externalBadge: "Harici Konum",
  installModule: "Kur",
  installingModule: "Kuruluyor...",
  reinstallToHub: "Hub Dizinine Kur",
  launchApp: "Uygulamayı Aç",
  stopApp: "Durdurmaya Zorla",
  releasesBtn: "Sürümler",
  openFolder: "Konum",
  uninstallModule: "Kaldır",
  confirmUninstallBtn: "Evet, Kaldır",
  confirmUninstallRunning: "Çalışan uygulama önce durdurulup kaldırılacak. Onaylıyor musunuz?",
  confirmUninstallStopped: "Modül Hub klasöründen kaldırılacak. Onaylıyor musunuz?",
  confirmUninstallInstalled: "Modül bilgisayardan kaldırılacak (program dosyaları ve kısayol). Onaylıyor musunuz?",
  cancelBtn: "Vazgeç",
  autoStartModule: "Hub açılışında başlat",
  checkUpdates: "Tüm Güncellemeleri Denetle",
  checking: "Denetleniyor...",
  upToDate: "Güncel",
  updateAvailable: "Güncelleme var",
  updateBtn: "Güncelle",
  updatingHub: "Hub güncelleniyor...",
  themeLabel: "Tema",
  languageLabel: "Dil",
  startupLabel: "Sistem başlangıcında Hub'ı başlat",
  autoUpdateLabel: "Güncellemeleri otomatik denetle",
  modulesDirLabel: "Varsayılan modül kurulum klasörü",
  modulesDirNote: "Hub üzerinden kurulan bağımsız modüller bu klasör altında saklanır.",
  installModeLabel: "Varsayılan kurulum türü",
  installModeNote: "Setup / Kurulu: Setup dosyası varsa onunla kurar; yoksa Programs klasörüne kurup Başlat menüsüne ekler. Portable: kısayol/kayıt yok, ayarlar data klasöründe tutulur.",
  installModeInstalled: "Setup / Kurulu",
  installModePortable: "Portable",
  installPortable: "Portable kur",
  installTitleInstalled: "Setup dosyası varsa onunla kurar; yoksa Başlat menüsü kısayolu ile Programs klasörüne kurar",
  installTitlePortable: "Portable: kısayol ve kayıt oluşturmadan taşınır klasöre kurar",
  portableBadge: "Portable",
  setupBadge: "Setup / Kurulu",
  switchToSetup: "Setup ile kur",
  switchToPortable: "Portable'a geç",
  msgInstalled: "{name} kuruldu. Başlatmak için \"Başlat\" butonunu kullanabilirsiniz.",
  msgUninstalled: "{name} Hub modül klasöründen kaldırıldı.",
  msgLaunched: "{name} ayrı uygulama olarak başlatıldı.",
  msgStopped: "{name} durduruldu.",
  theme_system: "Sistem",
  theme_karanlik: "Karanlık",
  theme_modern: "Modern",
  theme_sage: "Adaçayı",
  theme_ocean: "Okyanus",
  theme_forest: "Orman",
  theme_sunset: "Günbatımı",
  theme_violet: "Menekşe",
  theme_sand: "Kum"
};

const EN: Record<string, string> = {
  hubTitle: "tHub",
  hubSubtitle: "Standalone Tarus modules installer & launcher hub",
  navModules: "Modules",
  navUpdates: "Updates",
  navSettings: "Settings",
  navAbout: "About",
  segBehavior: "Behavior",
  segAppearance: "Appearance",
  behaviorTitle: "Application Behavior",
  behaviorDesc: "Configure tHub startup, update checks, and module installation paths.",
  appearanceTitle: "Language & Theme",
  appearanceDesc: "Choose an interface theme unified across tHub and Tarus desktop utilities.",
  aboutTagline: "Central module installer, launcher, and updater for Tarus desktop utilities.",
  aboutLicenseTitle: "Open Source License",
  aboutLicenseDesc: "Source code is publicly available on GitHub under the MIT license.",
  aboutCopyright: "MIT License · tarus.tr",
  aboutEngineTitle: "Application Engine",
  aboutEngineDesc: "Built with Tauri v2, React, and Rust. Modules run independently and pull releases directly from GitHub.",
  aboutPublisher: "Tarus Software Workshop",
  aboutPrivacyTitle: "Privacy & Local Data",
  aboutPrivacyDesc: "All preferences are stored locally in config.json. Zero telemetry or tracking is collected.",
  aboutLinksTitle: "Web & Feedback",
  aboutLinksDesc: "For more information or to share feedback about the project:",
  themeTitle: "Theme",
  themeDesc: "Select a visual theme consistent across tHub and Tarus modules.",
  languageDesc: "Switch interface language immediately.",
  accentColorLabel: "Accent Color",
  themeAccentDefault: "Theme default",
  refreshStatus: "Refresh Status",
  modulesArchBanner:
    "tHub only installs, updates, and launches modules. Every module runs as a standalone application and manages its own controls and settings from its own window or tray icon.",
  filterAll: "All",
  filterInstalled: "Installed",
  filterAvailable: "Available",
  filterPlanned: "Upcoming",
  standaloneModulesTitle: "Module Applications",
  plannedModulesTitle: "Planned Standalone Modules",
  installedBadge: "Installed",
  notInstalledBadge: "Not Installed",
  runningBadge: "Running",
  plannedBadge: "Planned",
  externalBadge: "External Path",
  installModule: "Install",
  installingModule: "Installing...",
  reinstallToHub: "Install to Hub Folder",
  launchApp: "Open App",
  stopApp: "Force Stop",
  releasesBtn: "Releases",
  openFolder: "Folder",
  uninstallModule: "Uninstall",
  confirmUninstallBtn: "Confirm Uninstall",
  confirmUninstallRunning: "Running app will be stopped and removed. Continue?",
  confirmUninstallStopped: "This module will be removed from the Hub folder. Continue?",
  confirmUninstallInstalled: "This module will be uninstalled (program files and shortcut). Continue?",
  cancelBtn: "Cancel",
  autoStartModule: "Launch when Hub starts",
  checkUpdates: "Check All Updates",
  checking: "Checking...",
  upToDate: "Up to date",
  updateAvailable: "Update available",
  updateBtn: "Update",
  updatingHub: "Updating Hub...",
  themeLabel: "Theme",
  languageLabel: "Language",
  startupLabel: "Start tHub at login",
  autoUpdateLabel: "Automatically check for updates",
  modulesDirLabel: "Default module installation directory",
  modulesDirNote: "Standalone modules installed via tHub are stored inside this folder.",
  installModeLabel: "Default install type",
  installModeNote: "Setup / Installed: runs the release Setup installer if available, or installs to Programs with Start Menu shortcut. Portable: no shortcut/registry; settings stay in a data folder.",
  installModeInstalled: "Setup / Installed",
  installModePortable: "Portable",
  installPortable: "Install portable",
  installTitleInstalled: "Runs Setup installer if available, or installs to Programs with Start Menu shortcut",
  installTitlePortable: "Portable: installs without shortcuts or registry entries",
  portableBadge: "Portable",
  setupBadge: "Setup / Installed",
  switchToSetup: "Switch to Setup",
  switchToPortable: "Switch to Portable",
  msgInstalled: "{name} has been installed. Click \"Start\" to launch it.",
  msgUninstalled: "{name} has been removed from the Hub modules folder.",
  msgLaunched: "{name} started as a standalone application.",
  msgStopped: "{name} stopped.",
  theme_system: "System",
  theme_karanlik: "Dark",
  theme_modern: "Modern",
  theme_sage: "Sage",
  theme_ocean: "Ocean",
  theme_forest: "Forest",
  theme_sunset: "Sunset",
  theme_violet: "Violet",
  theme_sand: "Sand"
};

interface LocalizedModuleCopy {
  name: string;
  tagline: string;
  controlsNote: string;
  platformSupportNote?: string;
}

const MODULE_COPY_EN: Record<string, LocalizedModuleCopy> = {
  parla: {
    name: "Parla",
    tagline: "Standalone display brightness, contrast, color temperature, and hotkey app",
    controlsNote:
      "Brightness, contrast, presets, and hotkeys are controlled from Parla's own window and settings.",
    platformSupportNote: "Windows: WMI + DDC/CI + Gamma · Standalone app"
  },
  sesle: {
    name: "Sesle",
    tagline: "Standalone audio mixer, output switcher, and 10-band equalizer app",
    controlsNote:
      "Master volume, per-app mixer, and equalizer presets are managed inside Sesle's own window.",
    platformSupportNote: "Windows: WASAPI + APO EQ · Standalone app package"
  },
  "ses-yoneticisi": {
    name: "tSes",
    tagline: "Audio level, output device, and sound manager for macOS and Windows",
    controlsNote:
      "Audio levels, output device selection, and sound settings are managed inside tSes's own window.",
    platformSupportNote: "Windows & macOS · Standalone Tarus app"
  },
  "batarya-yoneticisi": {
    name: "tBatarya",
    tagline: "Battery status, Bluetooth devices, and power manager for macOS and Windows",
    controlsNote:
      "Battery health, connected device percentages, and power options are managed inside tBatarya.",
    platformSupportNote: "Windows & macOS · Standalone Tarus app"
  },
  "monitor-yoneticisi": {
    name: "tMonitor",
    tagline: "Display brightness, input, and multi-monitor manager for macOS and Windows",
    controlsNote:
      "Brightness, monitor profiles, and display settings are controlled from tMonitor's own window.",
    platformSupportNote: "Windows & macOS · Standalone Tarus app"
  },
  "ekran-alintisi-araci": {
    name: "tShot",
    tagline: "Fast screenshot capture, cropping, and sharing tool for macOS and Windows",
    controlsNote:
      "Region selection, shortcuts, and capture options are managed from tShot's own window.",
    platformSupportNote: "Windows & macOS · Standalone Tarus app"
  },
  "indirme-yoneticisi": {
    name: "tIDM",
    tagline: "Tarus multi-threaded desktop download manager application",
    controlsNote: "Download queues, speed limits, and connections are managed inside its own settings.",
    platformSupportNote: "Standalone Tarus desktop app"
  },
  "sikistirma-yoneticisi": {
    name: "tRar",
    tagline: "Tarus file archiving and compression desktop application",
    controlsNote: "Archive formats, encryption, and compression profiles are managed in its own window.",
    platformSupportNote: "Standalone Tarus desktop app"
  },
  tara: {
    name: "tAra",
    tagline: "Tarus fast file search desktop application",
    controlsNote: "Indexing, shortcut, and search settings are managed in its own window.",
    platformSupportNote: "Windows & macOS · Standalone Tarus app"
  },
  "pdf-editor": {
    name: "tPDF",
    tagline: "Advanced PDF viewing and editing application for macOS and Windows",
    controlsNote: "PDF editing, signing, and page tools are managed inside tPDF's own window.",
    platformSupportNote: "Windows & macOS · Standalone Tarus app"
  },
  atolye: {
    name: "tKit",
    tagline: "Multi-purpose Tarus desktop toolbox for macOS and Windows",
    controlsNote: "Conversion, productivity, and developer tools are managed inside tKit's own window.",
    platformSupportNote: "Windows & macOS · Standalone Tarus app"
  },
  screenshot: {
    name: "Screen Capture",
    tagline: "Quick region capture, cropping, and clipboard tool",
    controlsNote: "In development as a standalone module app."
  },
  "bt-battery": {
    name: "Bluetooth Battery",
    tagline: "Displays headset, mouse, and keyboard battery levels in the tray",
    controlsNote: "In development as a standalone module app."
  },
  "resource-bar": {
    name: "System Monitor",
    tagline: "Compact CPU, RAM, and network usage monitor bar",
    controlsNote: "In development as a standalone module app."
  }
};

export function t(lang: LanguageId, key: string, vars?: Record<string, string>): string {
  const dict = lang === "en" ? EN : TR;
  let text = dict[key] ?? key;
  if (vars) {
    for (const [k, v] of Object.entries(vars)) {
      text = text.replace(`{${k}}`, v);
    }
  }
  return text;
}

export function getModuleText(lang: LanguageId, m: ModuleState): LocalizedModuleCopy {
  if (lang === "en" && MODULE_COPY_EN[m.id]) {
    return MODULE_COPY_EN[m.id];
  }
  return {
    name: m.name,
    tagline: m.tagline,
    controlsNote: m.controlsNote,
    platformSupportNote: m.platformSupportNote
  };
}
