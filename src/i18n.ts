import type { LanguageId } from "./types/hub";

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
  launchApp: "Uygulamayı Aç",
  openFolder: "Konum",
  uninstallModule: "Kaldır",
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
  modulesDirNote: "Hub üzerinden kurulan bağımsız modüller bu klasör altında saklanır."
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
  launchApp: "Open App",
  openFolder: "Folder",
  uninstallModule: "Uninstall",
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
  modulesDirNote: "Standalone modules installed via Tarus Hub are stored inside this folder."
};

export function t(lang: LanguageId, key: string): string {
  const dict = lang === "en" ? EN : TR;
  return dict[key] ?? key;
}
