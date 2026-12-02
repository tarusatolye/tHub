import type { LanguageId, ModuleState } from "./types/hub";

const TR: Record<string, string> = {
  hubTitle: "Tarus Hub",
  hubSubtitle: "Bağımsız Tarus modülleri kurulum ve yönetim merkezi",
  navModules: "Modüller",
  navUpdates: "Güncellemeler",
  navSettings: "Ayarlar",
  refreshStatus: "Durumu Yenile",
  modulesArchBanner:
    "Tarus Hub yalnızca modül kurulum ve başlatma merkezidir. Her modül ayrı bir uygulama olarak çalışır ve kendi ayarlarını kendi penceresinden veya sistem tepsisinden yönetir.",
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
  launchApp: "Başlat",
  openApp: "Aç",
  stopApp: "Durdur",
  openFolder: "Konum",
  uninstallModule: "Kaldır",
  confirmUninstallBtn: "Evet, Kaldır",
  confirmUninstallRunning: "Çalışan uygulama önce durdurulup kaldırılacak. Onaylıyor musunuz?",
  confirmUninstallStopped: "Modül Hub klasöründen kaldırılacak. Onaylıyor musunuz?",
  cancelBtn: "Vazgeç",
  autoStartModule: "Hub açılışında başlat",
  checkUpdates: "Tüm Güncellemeleri Denetle",
  checking: "Denetleniyor...",
  upToDate: "Güncel",
  updateAvailable: "Güncelleme var",
  themeLabel: "Tema",
  languageLabel: "Dil",
  startupLabel: "Sistem başlangıcında Hub'ı başlat",
  autoUpdateLabel: "Güncellemeleri otomatik denetle",
  modulesDirLabel: "Varsayılan modül kurulum klasörü",
  modulesDirNote: "Hub üzerinden kurulan bağımsız modüller bu klasör altında saklanır.",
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
  hubTitle: "Tarus Hub",
  hubSubtitle: "Standalone Tarus modules installer & launcher hub",
  navModules: "Modules",
  navUpdates: "Updates",
  navSettings: "Settings",
  refreshStatus: "Refresh Status",
  modulesArchBanner:
    "Tarus Hub only installs, updates, and launches modules. Every module runs as a standalone application and manages its own controls and settings from its own window or tray icon.",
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
  launchApp: "Start",
  openApp: "Open",
  stopApp: "Stop",
  openFolder: "Folder",
  uninstallModule: "Uninstall",
  confirmUninstallBtn: "Confirm Uninstall",
  confirmUninstallRunning: "Running app will be stopped and removed. Continue?",
  confirmUninstallStopped: "This module will be removed from the Hub folder. Continue?",
  cancelBtn: "Cancel",
  autoStartModule: "Launch when Hub starts",
  checkUpdates: "Check All Updates",
  checking: "Checking...",
  upToDate: "Up to date",
  updateAvailable: "Update available",
  themeLabel: "Theme",
  languageLabel: "Language",
  startupLabel: "Start Tarus Hub at login",
  autoUpdateLabel: "Automatically check for updates",
  modulesDirLabel: "Default module installation directory",
  modulesDirNote: "Standalone modules installed via Tarus Hub are stored inside this folder.",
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
  "indirme-yoneticisi": {
    name: "Download Manager",
    tagline: "Tarus multi-threaded desktop download manager application",
    controlsNote: "Download queues, speed limits, and connections are managed inside its own settings.",
    platformSupportNote: "Standalone Tarus desktop app"
  },
  "sikistirma-yoneticisi": {
    name: "Archive Manager",
    tagline: "Tarus file archiving and compression desktop application",
    controlsNote: "Archive formats, encryption, and compression profiles are managed in its own window.",
    platformSupportNote: "Standalone Tarus desktop app"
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
