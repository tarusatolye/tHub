import React, { useEffect, useState } from "react";
import { LayoutGrid } from "lucide-react";
import {
  INITIAL_SNAPSHOT,
  checkModuleUpdates,
  getHubSnapshot,
  installModule,
  launchModule,
  openExternalUrl,
  openModuleFolder,
  selfUpdateHub,
  stopModule,
  uninstallModule,
  updateHubSettings
} from "./api/tauri";
import { HubOverview } from "./components/HubOverview";
import {
  Anahtar,
  AyarSatiri,
  AyarlarSayfasi,
  AyarBolumu,
  Dugme,
  GenelBolumu,
  HakkindaSayfasi,
  TemaBolumu,
  UygulamaKabugu,
  YanMenu,
  YAN_AYARLAR,
  YAN_HAKKINDA,
  type AyarTemaId,
  type YanOge
} from "./components/ayarlar";
import { getModuleText, t } from "./i18n";
import type {
  HubSettings,
  HubSnapshot,
  InstallMode,
  ModuleState,
  ReleaseCheckResult,
  ThemeId
} from "./types/hub";

const REPO = "https://github.com/tarusatolye/tHub";
const MODULES = "modules";
const THEME_CLASSES = ["karanlik", "modern", "sage", "ocean", "forest", "sunset", "violet", "sand"];
const LEGACY_THEMES: Record<string, string> = { dark: "karanlik", light: "modern" };

const UCUNCU_TARAF = [
  { ad: "Tauri", lisans: "Apache-2.0 / MIT", url: "https://github.com/tauri-apps/tauri" },
  { ad: "React", lisans: "MIT", url: "https://github.com/facebook/react" },
  { ad: "lucide-react", lisans: "ISC", url: "https://github.com/lucide-icons/lucide" },
  { ad: "Tailwind CSS", lisans: "MIT", url: "https://github.com/tailwindlabs/tailwindcss" }
];

function resolveTheme(theme: ThemeId): string {
  if (theme === "system") {
    return window.matchMedia && window.matchMedia("(prefers-color-scheme: light)").matches ? "modern" : "karanlik";
  }
  const id = LEGACY_THEMES[theme] ?? theme;
  return THEME_CLASSES.includes(id) ? id : "karanlik";
}

function applyTheme(theme: ThemeId) {
  const root = document.documentElement;
  THEME_CLASSES.forEach((c) => root.classList.remove(`theme-${c}`));
  root.classList.add(`theme-${resolveTheme(theme)}`);
}

export const App: React.FC = () => {
  const [snapshot, setSnapshot] = useState<HubSnapshot>(INITIAL_SNAPSHOT);
  const [tab, setTab] = useState<string>(MODULES);
  const [busyIds, setBusyIds] = useState<string[]>([]);
  const startBusy = (id: string) => setBusyIds((p) => (p.includes(id) ? p : [...p, id]));
  const endBusy = (id: string) => setBusyIds((p) => p.filter((x) => x !== id));
  const [statusMessage, setStatusMessage] = useState<{ type: "ok" | "err"; text: string } | null>(null);

  const loadSnapshot = async () => {
    try {
      const data = await getHubSnapshot();
      setSnapshot(data);
      applyTheme(data.settings.theme);
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
    }
  };

  useEffect(() => {
    applyTheme(INITIAL_SNAPSHOT.settings.theme);
    void loadSnapshot();
    void handleCheckUpdates();
  }, []);

  useEffect(() => {
    if (tab !== MODULES) return;
    const id = window.setInterval(() => {
      void loadSnapshot();
    }, 3000);
    return () => window.clearInterval(id);
  }, [tab]);

  const [updateMap, setUpdateMap] = useState<Record<string, ReleaseCheckResult>>({});
  const [checkingUpdates, setCheckingUpdates] = useState(false);
  const [updatingHub, setUpdatingHub] = useState(false);

  const handleCheckUpdates = async () => {
    setCheckingUpdates(true);
    try {
      const list = await checkModuleUpdates();
      const next: Record<string, ReleaseCheckResult> = {};
      for (const item of list) {
        next[item.id] = item;
      }
      setUpdateMap(next);
    } catch {
    } finally {
      setCheckingUpdates(false);
    }
  };

  const handleSelfUpdateHub = async () => {
    setUpdatingHub(true);
    try {
      await selfUpdateHub();
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
      setUpdatingHub(false);
    }
  };

  useEffect(() => {
    if (!statusMessage) return;
    const timer = window.setTimeout(() => setStatusMessage(null), statusMessage.type === "err" ? 12000 : 3200);
    return () => window.clearTimeout(timer);
  }, [statusMessage]);

  const lang = snapshot.settings.language;

  const handleSettingsChange = async (next: HubSettings) => {
    applyTheme(next.theme);
    const updated = await updateHubSettings(next);
    setSnapshot(updated);
  };

  const handleInstall = async (mod: ModuleState, mode?: InstallMode) => {
    startBusy(mod.id);
    setStatusMessage(null);
    try {
      const updated = await installModule(mod.id, mode);
      setSnapshot(updated);
      setUpdateMap((prev) => {
        const cur = prev[mod.id];
        if (!cur) return prev;
        return {
          ...prev,
          [mod.id]: { ...cur, currentVersion: cur.latestVersion, hasUpdate: false }
        };
      });
      const name = getModuleText(lang, mod).name;
      setStatusMessage({
        type: "ok",
        text: t(lang, "msgInstalled", { name })
      });
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
    } finally {
      endBusy(mod.id);
    }
  };

  const handleUninstall = async (mod: ModuleState) => {
    startBusy(mod.id);
    setStatusMessage(null);
    try {
      const updated = await uninstallModule(mod.id);
      setSnapshot(updated);
      const name = getModuleText(lang, mod).name;
      setStatusMessage({ type: "ok", text: t(lang, "msgUninstalled", { name }) });
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
    } finally {
      endBusy(mod.id);
    }
  };

  const handleLaunch = async (mod: ModuleState) => {
    startBusy(mod.id);
    setStatusMessage(null);
    try {
      await launchModule(mod.id);
      const name = getModuleText(lang, mod).name;
      setStatusMessage({ type: "ok", text: t(lang, "msgLaunched", { name }) });
      await loadSnapshot();
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
    } finally {
      endBusy(mod.id);
    }
  };

  const handleStop = async (mod: ModuleState) => {
    startBusy(mod.id);
    setStatusMessage(null);
    try {
      const updated = await stopModule(mod.id);
      setSnapshot(updated);
      const name = getModuleText(lang, mod).name;
      setStatusMessage({ type: "ok", text: t(lang, "msgStopped", { name }) });
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
    } finally {
      endBusy(mod.id);
    }
  };

  const handleOpenFolder = async (mod: ModuleState) => {
    setStatusMessage(null);
    try {
      await openModuleFolder(mod.id);
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
    }
  };

  const installedCount = snapshot.modules.filter((m) => m.installed).length;
  const ogeler: YanOge[] = [{ id: MODULES, ad: t(lang, "navModules"), simge: LayoutGrid, sayac: installedCount }];
  const set = snapshot.settings;
  const hubUpdate = updateMap["tarus-hub"];
  const simge = <img src="/logo.png" alt="" />;

  return (
    <UygulamaKabugu
      uygulama="tHub"
      simge={simge}
      surum={snapshot.hubVersion}
      onBaglanti={(u) => void openExternalUrl(u)}
      yan={<YanMenu dil={lang} ogeler={ogeler} aktif={tab} onSec={setTab} />}
    >
      {tab === MODULES && (
        <HubOverview
          lang={lang}
          modules={snapshot.modules}
          busyIds={busyIds}
          defaultInstallMode={set.installMode}
          updateMap={updateMap}
          checkingUpdates={checkingUpdates}
          updatingHub={updatingHub}
          onRefresh={() => void loadSnapshot()}
          onCheckUpdates={() => void handleCheckUpdates()}
          onSelfUpdateHub={() => void handleSelfUpdateHub()}
          onInstall={(m, mode) => void handleInstall(m, mode)}
          onUninstall={(m) => void handleUninstall(m)}
          onLaunch={(m) => void handleLaunch(m)}
          onStop={(m) => void handleStop(m)}
          onOpenFolder={(m) => void handleOpenFolder(m)}
        />
      )}

      {tab === YAN_AYARLAR && (
        <AyarlarSayfasi
          dil={lang}
          tema={
            <TemaBolumu
              dil={lang}
              tema={LEGACY_THEMES[set.theme] ?? set.theme}
              onDegis={(th: AyarTemaId) => void handleSettingsChange({ ...set, theme: th, accentColorHex: "" })}
            />
          }
          genel={
            <GenelBolumu
              dil={lang}
              onDil={(l) => void handleSettingsChange({ ...set, language: l })}
              giristeBaslat={set.startAtLogin}
              onGiristeBaslat={(v) => void handleSettingsChange({ ...set, startAtLogin: v })}
              ek={
                <>
                  <AyarSatiri etiket={t(lang, "modulesDirLabel")} aciklama={t(lang, "modulesDirNote")}>
                    <input
                      className="tarus-input"
                      aria-label={t(lang, "modulesDirLabel")}
                      value={set.modulesDir}
                      onChange={(e) => void handleSettingsChange({ ...set, modulesDir: e.target.value })}
                    />
                  </AyarSatiri>
                </>
              }
            />
          }
        />
      )}

      {tab === YAN_HAKKINDA && (
        <HakkindaSayfasi
          dil={lang}
          uygulama="tHub"
          simge={simge}
          surum={snapshot.hubVersion}
          aciklama={t(lang, "aboutTagline")}
          depoUrl={REPO}
          sozlesmeUrl={`${REPO}/blob/main/KULLANIM-SOZLESMESI.md`}
          ucuncuTaraf={UCUNCU_TARAF}
          onBaglanti={(u) => void openExternalUrl(u)}
          guncelleme={
            <AyarBolumu>
              <AyarSatiri etiket={t(lang, "autoUpdateLabel")}>
                <Anahtar
                  acik={set.autoCheckUpdates}
                  etiket={t(lang, "autoUpdateLabel")}
                  onDegis={(v) => void handleSettingsChange({ ...set, autoCheckUpdates: v })}
                />
              </AyarSatiri>
              <AyarSatiri
                etiket={hubUpdate?.hasUpdate ? `${t(lang, "updateAvailable")}: ${hubUpdate.latestVersion}` : t(lang, "checkUpdates")}
              >
                {hubUpdate?.hasUpdate ? (
                  <Dugme gorunum="birincil" disabled={updatingHub} onClick={() => void handleSelfUpdateHub()}>
                    {updatingHub ? t(lang, "updatingHub") : t(lang, "updateBtn")}
                  </Dugme>
                ) : (
                  <Dugme disabled={checkingUpdates} onClick={() => void handleCheckUpdates()}>
                    {checkingUpdates ? t(lang, "checking") : t(lang, "checkUpdates")}
                  </Dugme>
                )}
              </AyarSatiri>
              <AyarSatiri etiket={lang === "en" ? "Share tHub" : "tHub'ı Paylaş"}>
                <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                  <Dugme
                    gorunum="birincil"
                    onClick={() => {
                      const url = `${REPO}/releases`;
                      void navigator.clipboard?.writeText(url).catch(() => {});
                      setStatusMessage({
                        type: "ok",
                        text: lang === "en" ? "tHub release link copied to clipboard." : "tHub paylaşım bağlantısı panoya kopyalandı."
                      });
                    }}
                  >
                    {lang === "en" ? "Share" : "Paylaş"}
                  </Dugme>
                  <Dugme onClick={() => void openExternalUrl(`${REPO}/releases`)}>
                    {lang === "en" ? "Open Release Page" : "Release Sayfasını Aç"}
                  </Dugme>
                </div>
              </AyarSatiri>
            </AyarBolumu>
          }
        />
      )}

      {statusMessage && (
        <div className={`thub-mesaj ${statusMessage.type === "err" ? "is-hata" : "is-tamam"}`}>{statusMessage.text}</div>
      )}
    </UygulamaKabugu>
  );
};
