import React, { useEffect, useState } from "react";
import { Info, LayoutGrid, Settings } from "lucide-react";
import {
  INITIAL_SNAPSHOT,
  checkModuleUpdates,
  getHubSnapshot,
  installModule,
  launchModule,
  openModuleFolder,
  selfUpdateHub,
  stopModule,
  uninstallModule,
  updateHubSettings
} from "./api/tauri";
import { AboutPanel } from "./components/AboutPanel";
import { HubOverview } from "./components/HubOverview";
import { SettingsPanel } from "./components/SettingsPanel";
import { getModuleText, t } from "./i18n";
import type {
  HubSettings,
  HubSnapshot,
  InstallMode,
  ModuleState,
  ReleaseCheckResult,
  ThemeId
} from "./types/hub";

type TabId = "modules" | "settings" | "about";

function resolveDomTheme(theme: ThemeId): string {
  if (theme === "dark") return "karanlik";
  if (theme === "light") return "modern";
  if (theme === "system") {
    return window.matchMedia && window.matchMedia("(prefers-color-scheme: light)").matches
      ? "modern"
      : "karanlik";
  }
  return theme;
}

function applyAccentOverride(hex?: string) {
  const root = document.documentElement.style;
  if (hex && /^#[0-9a-fA-F]{6}$/.test(hex)) {
    root.setProperty("--accent", hex);
    root.setProperty("--accent-hover", hex);
    root.setProperty("--link-blue", hex);
    root.setProperty("--accent-soft", `${hex}28`);
  } else {
    root.removeProperty("--accent");
    root.removeProperty("--accent-hover");
    root.removeProperty("--link-blue");
    root.removeProperty("--accent-soft");
  }
}

export const App: React.FC = () => {
  const [snapshot, setSnapshot] = useState<HubSnapshot>(INITIAL_SNAPSHOT);
  const [tab, setTab] = useState<TabId>("modules");
  const [busyId, setBusyId] = useState<string | null>(null);
  const [statusMessage, setStatusMessage] = useState<{ type: "ok" | "err"; text: string } | null>(null);

  const loadSnapshot = async () => {
    try {
      const data = await getHubSnapshot();
      setSnapshot(data);
      document.documentElement.setAttribute("data-theme", resolveDomTheme(data.settings.theme));
      applyAccentOverride(data.settings.accentColorHex);
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
    }
  };

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", resolveDomTheme(INITIAL_SNAPSHOT.settings.theme));
    void loadSnapshot();
    void handleCheckUpdates();
  }, []);

  useEffect(() => {
    if (tab !== "modules") return;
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
    const timer = window.setTimeout(() => setStatusMessage(null), 3200);
    return () => window.clearTimeout(timer);
  }, [statusMessage]);

  const lang = snapshot.settings.language;

  const handleSettingsChange = async (next: HubSettings) => {
    document.documentElement.setAttribute("data-theme", resolveDomTheme(next.theme));
    applyAccentOverride(next.accentColorHex);
    const updated = await updateHubSettings(next);
    setSnapshot(updated);
  };

  const handleInstall = async (mod: ModuleState, mode?: InstallMode) => {
    setBusyId(mod.id);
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
      setBusyId(null);
    }
  };

  const handleUninstall = async (mod: ModuleState) => {
    setBusyId(mod.id);
    setStatusMessage(null);
    try {
      const updated = await uninstallModule(mod.id);
      setSnapshot(updated);
      const name = getModuleText(lang, mod).name;
      setStatusMessage({ type: "ok", text: t(lang, "msgUninstalled", { name }) });
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
    } finally {
      setBusyId(null);
    }
  };

  const handleLaunch = async (mod: ModuleState) => {
    setBusyId(mod.id);
    setStatusMessage(null);
    try {
      await launchModule(mod.id);
      const name = getModuleText(lang, mod).name;
      setStatusMessage({ type: "ok", text: t(lang, "msgLaunched", { name }) });
      await loadSnapshot();
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
    } finally {
      setBusyId(null);
    }
  };

  const handleStop = async (mod: ModuleState) => {
    setBusyId(mod.id);
    setStatusMessage(null);
    try {
      const updated = await stopModule(mod.id);
      setSnapshot(updated);
      const name = getModuleText(lang, mod).name;
      setStatusMessage({ type: "ok", text: t(lang, "msgStopped", { name }) });
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
    } finally {
      setBusyId(null);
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

  const topNavItems: Array<{ id: TabId; label: string; icon: React.ReactNode }> = [
    { id: "modules", label: t(lang, "navModules"), icon: <LayoutGrid size={16} /> },
    { id: "settings", label: t(lang, "navSettings"), icon: <Settings size={16} /> }
  ];

  const installedCount = snapshot.modules.filter((m) => m.installed).length;

  return (
    <div className="hub-shell">
      <aside className="hub-sidebar">
        <div className="hub-brand">
          <div className="hub-logo-badge">
            <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
              <path d="M12 2.4c-.35 0-.7.13-.98.38l-8 7.2A2.2 2.2 0 0 0 2.3 11.6v8.1A2.3 2.3 0 0 0 4.6 22h4.1a1.2 1.2 0 0 0 1.2-1.2v-5.3a2.1 2.1 0 0 1 4.2 0v5.3A1.2 1.2 0 0 0 15.3 22h4.1a2.3 2.3 0 0 0 2.3-2.3v-8.1c0-.61-.26-1.2-.72-1.62l-8-7.2A1.45 1.45 0 0 0 12 2.4Z" />
            </svg>
          </div>
          <div>
            <div style={{ fontWeight: 700, fontSize: 13.5, color: "var(--text-strong)" }}>
              {t(lang, "hubTitle")}
            </div>
            <div style={{ fontSize: 11, color: "var(--text-muted)" }}>{snapshot.hubVersion}</div>
          </div>
        </div>

        <nav className="hub-nav">
          {topNavItems.map((n, idx) => (
            <React.Fragment key={n.id}>
              {idx === 1 && (
                <div style={{ height: 1, background: "var(--border-subtle)", margin: "4px 6px" }} />
              )}
              <button
                type="button"
                className={`nav-item ${tab === n.id ? "active" : ""}`}
                onClick={() => setTab(n.id)}
              >
                <span className="nav-item-left">
                  {n.icon}
                  <span>{n.label}</span>
                </span>
                {n.id === "modules" && (
                  <span className="badge badge-muted">{installedCount}</span>
                )}
              </button>
            </React.Fragment>
          ))}
        </nav>

        <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
          <div style={{ height: 1, background: "var(--border-subtle)", margin: "0 6px" }} />
          <button
            type="button"
            className={`nav-item ${tab === "about" ? "active" : ""}`}
            onClick={() => setTab("about")}
          >
            <span className="nav-item-left">
              <Info size={16} />
              <span>{t(lang, "navAbout")}</span>
            </span>
          </button>
          <div style={{ padding: "6px 10px 0", fontSize: 11, color: "var(--text-muted)", borderTop: "1px solid var(--border-subtle)" }}>
            tarus.tr · {snapshot.platform}
          </div>
        </div>
      </aside>

      <main className="hub-main">
        <div className="hub-content" style={{ paddingTop: 22 }}>
          {tab === "modules" && (
            <HubOverview
              lang={lang}
              modules={snapshot.modules}
              busyId={busyId}
              defaultInstallMode={snapshot.settings.installMode}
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

          {tab === "settings" && (
            <SettingsPanel lang={lang} settings={snapshot.settings} onChange={(next) => void handleSettingsChange(next)} />
          )}

          {tab === "about" && <AboutPanel lang={lang} hubVersion={snapshot.hubVersion} />}
        </div>
      </main>

      {statusMessage && (
        <div
          className="card"
          style={{
            position: "fixed",
            bottom: 18,
            right: 20,
            zIndex: 60,
            maxWidth: 420,
            padding: "9px 14px",
            fontSize: 12,
            boxShadow: "0 8px 24px rgba(0, 0, 0, 0.38)",
            borderColor: statusMessage.type === "err" ? "var(--danger)" : "var(--success)",
            color: statusMessage.type === "err" ? "var(--danger)" : "var(--success)"
          }}
        >
          {statusMessage.text}
        </div>
      )}
    </div>
  );
};
