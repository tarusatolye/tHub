import { invoke } from "@tauri-apps/api/core";
import type { HubSettings, HubSnapshot, InstallMode, ReleaseCheckResult } from "../types/hub";

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const INITIAL_SNAPSHOT: HubSnapshot = {
  platform: "windows",
  hubVersion: "0.3.0",
  settings: {
    language: "tr",
    theme: "karanlik",
    accentColorHex: "",
    startAtLogin: false,
    autoCheckUpdates: true,
    modulesDir: "%LOCALAPPDATA%\\Tarus\\Modules",
    installMode: "installed"
  },
  modules: [
    {
      id: "parla",
      name: "Parla",
      tagline: "Ekran parlaklığı, kontrast ve renk sıcaklığı",
      controlsNote:
        "Parlaklık, kontrast, modlar ve kısayollar Parla uygulamasının kendi penceresinden ve ayarlarından kontrol edilir.",
      kind: "standalone",
      version: "0.2.1",
      exeName: "Parla.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/parla",
      supportedPlatforms: ["windows"],
      platformSupportNote: "Windows: WMI + DDC/CI + Gamma · Bağımsız uygulama"
    },
    {
      id: "sesle",
      name: "Sesle",
      tagline: "Ses mikseri ve ekolayzır",
      controlsNote:
        "Ana ses, uygulama mikseri ve ekolayzır ayarları Sesle uygulamasının kendi arayüzünden kontrol edilir.",
      kind: "standalone",
      version: "0.2.1",
      exeName: "Sesle.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/sesle",
      supportedPlatforms: ["windows", "linux", "macos"],
      platformSupportNote: "Windows: WASAPI + APO EQ · Simge durumu + Tarus Pencere"
    },
    {
      id: "ses-yoneticisi",
      name: "tSes",
      tagline: "Ses düzeyi ve çıkış cihazı",
      controlsNote:
        "Ses düzeyi, çıkış seçimi ve ses ayarları tSes uygulamasının kendi penceresinden yönetilir.",
      kind: "standalone",
      version: "0.1.4",
      exeName: "ses-yoneticisi.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/tSes",
      supportedPlatforms: ["windows", "macos"],
      platformSupportNote: "Windows & macOS · Bağımsız Tarus uygulaması"
    },
    {
      id: "batarya-yoneticisi",
      name: "tBatarya",
      tagline: "Pil durumu ve Bluetooth cihazlar",
      controlsNote:
        "Pil sağlığı, bağlı cihaz yüzdeleri ve güç seçenekleri tBatarya uygulamasından yönetilir.",
      kind: "standalone",
      version: "0.1.4",
      exeName: "batarya-yoneticisi.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/tBatarya",
      supportedPlatforms: ["windows", "macos"],
      platformSupportNote: "Windows & macOS · Bağımsız Tarus uygulaması"
    },
    {
      id: "port-yoneticisi",
      name: "tPort",
      tagline: "Açık portlar ve geliştirme sunucuları",
      controlsNote: "Portlar ve geliştirme sunucuları tPort'un kendi açılır penceresinden yönetilir.",
      kind: "standalone",
      version: "0.1.0",
      exeName: "port-yoneticisi.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/tPort",
      supportedPlatforms: ["windows"],
      platformSupportNote: "Windows · Bağımsız Tarus uygulaması"
    },
    {
      id: "tmasa",
      name: "tMasa",
      tagline: "Masaüstü kutuları ve hızlı arama",
      controlsNote: "Kutular, arama çubuğu ve tema tMasa'nın kendi ayarlarından yönetilir.",
      kind: "standalone",
      version: "0.1.0",
      exeName: "tMasa.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/tMasa-yayin",
      supportedPlatforms: ["windows"],
      platformSupportNote: "Windows · Bağımsız Tarus uygulaması"
    },
    {
      id: "monitor-yoneticisi",
      name: "tMonitor",
      tagline: "Parlaklık, giriş ve çoklu monitör",
      controlsNote:
        "Parlaklık, monitör profilleri ve ekran ayarları tMonitor penceresinden kontrol edilir.",
      kind: "standalone",
      version: "0.1.4",
      exeName: "monitor-yoneticisi.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/tMonitor",
      supportedPlatforms: ["windows", "macos"],
      platformSupportNote: "Windows & macOS · Bağımsız Tarus uygulaması"
    },
    {
      id: "ekran-alintisi-araci",
      name: "tShot",
      tagline: "Ekran görüntüsü, kırpma ve paylaşım",
      controlsNote:
        "Alan seçimi, kısayollar ve yakalama ayarları tShot penceresinden yönetilir.",
      kind: "standalone",
      version: "0.1.4",
      exeName: "ekran-alintisi-yoneticisi.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/tShot",
      supportedPlatforms: ["windows", "macos"],
      platformSupportNote: "Windows & macOS · Bağımsız Tarus uygulaması"
    },
    {
      id: "pdf-editor",
      name: "tPDF",
      tagline: "PDF görüntüleme ve düzenleme",
      controlsNote:
        "PDF düzenleme, imzalama ve sayfa araçları tPDF uygulamasının kendi penceresinden yönetilir.",
      kind: "standalone",
      version: "1.0.0",
      exeName: "open-pdf-studio.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/tPDF",
      supportedPlatforms: ["windows", "macos"],
      platformSupportNote: "Windows & macOS · Bağımsız Tarus uygulaması"
    },
    {
      id: "atolye",
      name: "tKit",
      tagline: "Çok amaçlı araç kutusu",
      controlsNote:
        "Dönüştürme, üretkenlik ve geliştirici araçları tKit uygulamasının kendi penceresinden yönetilir.",
      kind: "standalone",
      version: "0.0.4",
      exeName: "atolye.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/tKit",
      supportedPlatforms: ["windows", "macos"],
      platformSupportNote: "Windows & macOS · Bağımsız Tarus uygulaması"
    }
  ]
};

export async function getHubSnapshot(): Promise<HubSnapshot> {
  if (!isTauriRuntime()) return INITIAL_SNAPSHOT;
  return invoke<HubSnapshot>("get_hub_snapshot");
}

export async function updateHubSettings(settings: HubSettings): Promise<HubSnapshot> {
  if (!isTauriRuntime()) return { ...INITIAL_SNAPSHOT, settings };
  return invoke<HubSnapshot>("update_hub_settings", { settings });
}

export async function setModuleAutostart(moduleId: string, autoStart: boolean): Promise<HubSnapshot> {
  if (!isTauriRuntime()) return INITIAL_SNAPSHOT;
  return invoke<HubSnapshot>("set_module_autostart", { moduleId, autoStart });
}

export async function launchModule(moduleId: string): Promise<string> {
  if (!isTauriRuntime()) return "";
  return invoke<string>("hub_launch_module", { moduleId });
}

export async function stopModule(moduleId: string): Promise<HubSnapshot> {
  if (!isTauriRuntime()) return INITIAL_SNAPSHOT;
  return invoke<HubSnapshot>("hub_stop_module", { moduleId });
}

export async function installModule(moduleId: string, mode?: InstallMode): Promise<HubSnapshot> {
  if (!isTauriRuntime()) return INITIAL_SNAPSHOT;
  return invoke<HubSnapshot>("hub_install_module", { moduleId, mode });
}

export async function uninstallModule(moduleId: string): Promise<HubSnapshot> {
  if (!isTauriRuntime()) return INITIAL_SNAPSHOT;
  return invoke<HubSnapshot>("hub_uninstall_module", { moduleId });
}

export async function openModuleFolder(moduleId: string): Promise<string> {
  if (!isTauriRuntime()) return "";
  return invoke<string>("hub_open_module_folder", { moduleId });
}

export async function checkModuleUpdates(): Promise<ReleaseCheckResult[]> {
  if (!isTauriRuntime()) return [];
  return invoke<ReleaseCheckResult[]>("hub_check_updates");
}

export async function selfUpdateHub(): Promise<string> {
  if (!isTauriRuntime()) return "";
  return invoke<string>("hub_self_update");
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauriRuntime()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  await invoke("hub_open_url", { url });
}
