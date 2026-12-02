import React, { useEffect, useState } from "react";
import { DownloadCloud, Globe, LayoutGrid, RefreshCw, Settings } from "lucide-react";
import {
  INITIAL_SNAPSHOT,
  getHubSnapshot,
  installModule,
  launchModule,
  openModuleFolder,
  setModuleAutostart,
  stopModule,
  uninstallModule,
  updateHubSettings
} from "./api/tauri";
import { HubOverview } from "./components/HubOverview";
import { SettingsPanel } from "./components/SettingsPanel";
import { UpdatesPanel } from "./components/UpdatesPanel";
import { getModuleText, t } from "./i18n";
import type { HubSettings, HubSnapshot, ModuleState, ThemeId } from "./types/hub";

type TabId = "modules" | "updates" | "settings";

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
    } catch (err) {
      setStatusMessage({ type: "err", text: String(err) });
    }
  };

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", resolveDomTheme(INITIAL_SNAPSHOT.settings.theme));
    void loadSnapshot();
  }, []);

  useEffect(() => {
    if (tab !== "modules") return;
    const id = window.setInterval(() => {
      void loadSnapshot();
    }, 3000);
    return () => window.clearInterval(id);
  }, [tab]);

  const lang = snapshot.settings.language;

  const handleSettingsChange = async (next: HubSettings) => {
    document.documentElement.setAttribute("data-theme", resolveDomTheme(next.theme));
    const updated = await updateHubSettings(next);
    setSnapshot(updated);
  };

  const handleInstall = async (mod: ModuleState) => {
    setBusyId(mod.id);
    setStatusMessage(null);
    try {
      const updated = await installModule(mod.id);
      setSnapshot(updated);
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

  const handleToggleAutostart = async (mod: ModuleState, next: boolean) => {
    const updated = await setModuleAutostart(mod.id, next);
    setSnapshot(updated);
  };

  const navItems: Array<{ id: TabId; label: string; icon: React.ReactNode }> = [
    { id: "modules", label: t(lang, "navModules"), icon: <LayoutGrid size={16} /> },
    { id: "updates", label: t(lang, "navUpdates"), icon: <DownloadCloud size={16} /> },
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
            <div style={{ fontSize: 11, color: "var(--text-muted)" }}>v{snapshot.hubVersion}</div>
          </div>
        </div>

        <nav className="hub-nav">
          {navItems.map((n) => (
            <button
              key={n.id}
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
          ))}
        </nav>

        <div style={{ padding: "8px 10px", fontSize: 11, color: "var(--text-muted)", borderTop: "1px solid var(--border-subtle)" }}>
          tarus.tr · {snapshot.platform}
        </div>
      </aside>

      <main className="hub-main">
        <header className="hub-topbar">
          <span style={{ fontSize: 12.5, color: "var(--text-muted)" }}>{t(lang, "hubSubtitle")}</span>
          <div className="hub-topbar-actions">
            <button
              type="button"
              className="btn btn-sm"
              title={t(lang, "languageLabel")}
              onClick={() =>
                void handleSettingsChange({
                  ...snapshot.settings,
                  language: lang === "tr" ? "en" : "tr"
                })
              }
            >
              <Globe size={13} />
              <span>{lang === "tr" ? "EN" : "TR"}</span>
            </button>
            <button type="button" className="btn btn-sm" onClick={() => void loadSnapshot()}>
              <RefreshCw size={13} />
              <span>{t(lang, "refreshStatus")}</span>
            </button>
          </div>
        </header>

        <div className="hub-content">
          {tab === "modules" && (
            <HubOverview
              lang={lang}
              modules={snapshot.modules}
              busyId={busyId}
              statusMessage={statusMessage}
              onInstall={(m) => void handleInstall(m)}
              onUninstall={(m) => void handleUninstall(m)}
              onLaunch={(m) => void handleLaunch(m)}
              onStop={(m) => void handleStop(m)}
              onOpenFolder={(m) => void handleOpenFolder(m)}
              onToggleAutostart={(m, next) => void handleToggleAutostart(m, next)}
            />
          )}

          {tab === "updates" && (
            <UpdatesPanel
              lang={lang}
              hubVersion={snapshot.hubVersion}
              modules={snapshot.modules}
              onInstallOrUpdate={(m) => {
                setTab("modules");
                void handleInstall(m);
              }}
            />
          )}

          {tab === "settings" && (
            <SettingsPanel lang={lang} settings={snapshot.settings} onChange={(next) => void handleSettingsChange(next)} />
          )}
        </div>
      </main>
    </div>
  );
};
