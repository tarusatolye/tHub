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
      tagline: "Bağımsız ekran parlaklık, kontrast, renk sıcaklığı ve kısayol uygulaması",
      controlsNote:
        "Parlaklık, kontrast, modlar ve kısayollar Parla uygulamasının kendi penceresinden ve ayarlarından kontrol edilir.",
      kind: "standalone",
      version: "0.2.0",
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
      tagline: "Bağımsız ses mikseri, çıkış seçimi ve 10-bant ekolayzır uygulaması",
      controlsNote:
        "Ana ses, uygulama mikseri ve ekolayzır ayarları Sesle uygulamasının kendi arayüzünden kontrol edilir.",
      kind: "standalone",
      version: "0.2.0",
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
      name: "Ses Yöneticisi",
      tagline: "macOS ve Windows için ses düzeyi, çıkış cihazı ve ses yönetimi uygulaması",
      controlsNote:
        "Ses düzeyi, çıkış seçimi ve ses ayarları Ses Yöneticisi uygulamasının kendi penceresinden yönetilir.",
      kind: "standalone",
      version: "0.1.2",
      exeName: "ses-yoneticisi.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/ses-yoneticisi",
      supportedPlatforms: ["windows", "macos"],
      platformSupportNote: "Windows & macOS · Bağımsız Tarus uygulaması"
    },
    {
      id: "batarya-yoneticisi",
      name: "Batarya Yöneticisi",
      tagline: "macOS ve Windows için pil durumu, Bluetooth cihazlar ve güç yönetimi uygulaması",
      controlsNote:
        "Pil sağlığı, bağlı cihaz yüzdeleri ve güç seçenekleri Batarya Yöneticisi uygulamasından yönetilir.",
      kind: "standalone",
      version: "0.1.2",
      exeName: "batarya-yoneticisi.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/batarya-yoneticisi",
      supportedPlatforms: ["windows", "macos"],
      platformSupportNote: "Windows & macOS · Bağımsız Tarus uygulaması"
    },
    {
      id: "monitor-yoneticisi",
      name: "Monitör Yöneticisi",
      tagline: "macOS ve Windows için ekran parlaklığı, giriş ve çoklu monitör yönetimi",
      controlsNote:
        "Parlaklık, monitör profilleri ve ekran ayarları Monitör Yöneticisi penceresinden kontrol edilir.",
      kind: "standalone",
      version: "0.1.2",
      exeName: "monitor-yoneticisi.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/monitor-yoneticisi",
      supportedPlatforms: ["windows", "macos"],
      platformSupportNote: "Windows & macOS · Bağımsız Tarus uygulaması"
    },
    {
      id: "ekran-alintisi-araci",
      name: "Ekran Alıntısı Aracı",
      tagline: "macOS ve Windows için hızlı ekran görüntüsü alma, kırpma ve paylaşım aracı",
      controlsNote:
        "Alan seçimi, kısayollar ve yakalama ayarları Ekran Alıntısı Aracı penceresinden yönetilir.",
      kind: "standalone",
      version: "0.1.3",
      exeName: "ekran-alintisi-yoneticisi.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/ekran-alintisi-araci",
      supportedPlatforms: ["windows", "macos"],
      platformSupportNote: "Windows & macOS · Bağımsız Tarus uygulaması"
    },
    {
      id: "pdf-editor",
      name: "PDF Editor",
      tagline: "macOS ve Windows için gelişmiş PDF görüntüleme ve düzenleme uygulaması",
      controlsNote:
        "PDF düzenleme, imzalama ve sayfa araçları PDF Editor uygulamasının kendi penceresinden yönetilir.",
      kind: "standalone",
      version: "2026.49.4",
      exeName: "open-pdf-studio.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/pdf-editor",
      supportedPlatforms: ["windows", "macos"],
      platformSupportNote: "Windows & macOS · Bağımsız Tarus uygulaması"
    },
    {
      id: "atolye",
      name: "Atölye",
      tagline: "macOS ve Windows için çok amaçlı Tarus araç kutusu uygulaması",
      controlsNote:
        "Dönüştürme, üretkenlik ve geliştirici araçları Atölye uygulamasının kendi penceresinden yönetilir.",
      kind: "standalone",
      version: "0.0.2",
      exeName: "atolye.exe",
      autoStart: false,
      installed: false,
      managedByHub: false,
      running: false,
      repoSlug: "tarusatolye/atolye",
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
