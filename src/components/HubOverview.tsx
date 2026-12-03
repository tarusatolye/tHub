import React, { useState } from "react";
import {
  Archive,
  ArrowUpRight,
  BatteryCharging,
  Camera,
  CheckCircle2,
  Cpu,
  Download,
  ExternalLink,
  FolderOpen,
  HardDriveDownload,
  Monitor,
  RefreshCw,
  Square,
  Trash2
} from "lucide-react";
import { openExternalUrl } from "../api/tauri";
import { getModuleText, t } from "../i18n";
import type { InstallMode, LanguageId, ModuleState } from "../types/hub";

interface Props {
  lang: LanguageId;
  modules: ModuleState[];
  busyId: string | null;
  defaultInstallMode: InstallMode;
  onRefresh: () => void;
  onInstall: (m: ModuleState, mode?: InstallMode) => void;
  onUninstall: (m: ModuleState) => void;
  onLaunch: (m: ModuleState) => void;
  onStop: (m: ModuleState) => void;
  onOpenFolder: (m: ModuleState) => void;
}

type FilterId = "all" | "installed" | "available" | "planned";

function getModuleIcon(id: string) {
  switch (id) {
    case "parla":
      return (
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path
            d="M11 7.2A4.8 4.8 0 1 0 11 16.8A6.5 6.5 0 0 1 11 7.2Z"
            fill="currentColor"
          />
          <circle cx="16.4" cy="12" r="5.2" fill="currentColor" />
          <g stroke="currentColor" strokeWidth="1.9" strokeLinecap="round">
            <line x1="10" y1="5.2" x2="10" y2="2.6" />
            <line x1="5.7" y1="7.2" x2="3.9" y2="5.4" />
            <line x1="4.4" y1="12" x2="2.0" y2="12" />
            <line x1="5.7" y1="16.8" x2="3.9" y2="18.6" />
            <line x1="10" y1="18.8" x2="10" y2="21.4" />
          </g>
        </svg>
      );
    case "sesle":
      return (
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path d="M3 9.2H6.8L11.8 4.8V19.2L6.8 14.8H3V9.2Z" fill="currentColor" />
          <path
            d="M15.2 8.7A4.6 4.6 0 0 1 15.2 15.3M17.8 6.2A8.1 8.1 0 0 1 17.8 17.8"
            stroke="currentColor"
            strokeWidth="2.1"
            strokeLinecap="round"
          />
        </svg>
      );
    case "screenshot":
      return <Camera size={18} />;
    case "bt-battery":
      return <BatteryCharging size={18} />;
    case "resource-bar":
      return <Cpu size={18} />;
    case "indirme-yoneticisi":
      return <HardDriveDownload size={18} />;
    case "sikistirma-yoneticisi":
      return <Archive size={18} />;
    default:
      return <Monitor size={18} />;
  }
}

export const HubOverview: React.FC<Props> = ({
  lang,
  modules,
  busyId,
  defaultInstallMode,
  onRefresh,
  onInstall,
  onUninstall,
  onLaunch,
  onStop,
  onOpenFolder
}) => {
  const [filter, setFilter] = useState<FilterId>("all");
  const [confirmUninstallId, setConfirmUninstallId] = useState<string | null>(null);

  const standalones = modules.filter((m) => m.kind === "standalone");
  const planned = modules.filter((m) => m.kind === "planned");

  const visibleStandalones = standalones.filter((m) => {
    if (filter === "installed") return m.installed;
    if (filter === "available") return !m.installed;
    if (filter === "planned") return false;
    return true;
  });

  const showPlanned = filter === "all" || filter === "planned";

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8, flexWrap: "wrap" }}>
        <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
          {(
            [
              ["all", t(lang, "filterAll")],
              ["installed", t(lang, "filterInstalled")],
              ["available", t(lang, "filterAvailable")],
              ["planned", t(lang, "filterPlanned")]
            ] as Array<[FilterId, string]>
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              className={`btn btn-sm ${filter === id ? "btn-primary" : ""}`}
              onClick={() => setFilter(id)}
            >
              {label}
            </button>
          ))}
        </div>

        <button
          type="button"
          className="btn btn-sm"
          title={t(lang, "refreshStatus")}
          onClick={onRefresh}
        >
          <RefreshCw size={12} />
          <span>{t(lang, "refreshStatus")}</span>
        </button>
      </div>

      {visibleStandalones.length > 0 && (
        <section>
          <h2 style={{ fontSize: 15, fontWeight: 600, color: "var(--text-strong)", marginBottom: 10 }}>
            {t(lang, "standaloneModulesTitle")}
          </h2>
          <div
            style={{
              display: "grid",
              gridTemplateColumns: "repeat(auto-fit, minmax(430px, 1fr))",
              gap: 10
            }}
          >
            {visibleStandalones.map((m) => {
              const isBusy = busyId === m.id;
              const confirmingUninstall = confirmUninstallId === m.id;
              const copy = getModuleText(lang, m);
              return (
                <div
                  key={m.id}
                  className="card"
                  style={{ display: "flex", flexDirection: "column", justifyContent: "space-between", gap: 10 }}
                >
                  <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                    <div style={{ display: "flex", gap: 10, alignItems: "flex-start" }}>
                      <div
                        style={{
                          width: 34,
                          height: 34,
                          borderRadius: 8,
                          background: m.installed ? "var(--accent-soft)" : "var(--bg-input)",
                          color: m.installed ? "var(--link-blue)" : "var(--text-muted)",
                          display: "flex",
                          alignItems: "center",
                          justifyContent: "center",
                          flexShrink: 0
                        }}
                      >
                        {getModuleIcon(m.id)}
                      </div>
                      <div>
                        <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
                          <span style={{ fontWeight: 600, fontSize: 13.5, color: "var(--text-strong)" }}>
                            {copy.name}
                          </span>
                          <span className="badge mono">{m.version}</span>
                          {m.installed ? (
                            <>
                              <span className="badge badge-success">
                                <CheckCircle2 size={10} />
                                {t(lang, "installedBadge")}
                              </span>
                              <span className="badge badge-muted">
                                {m.installKind === "installed" ? t(lang, "setupBadge") : t(lang, "portableBadge")}
                              </span>
                              {m.managedByHub && (
                                <button
                                  type="button"
                                  className="badge"
                                  style={{ cursor: "pointer", background: "var(--bg-input)" }}
                                  disabled={isBusy}
                                  title={m.installKind === "installed" ? t(lang, "installTitlePortable") : t(lang, "installTitleInstalled")}
                                  onClick={() => onInstall(m, m.installKind === "installed" ? "portable" : "installed")}
                                >
                                  {m.installKind === "installed" ? t(lang, "switchToPortable") : t(lang, "switchToSetup")}
                                </button>
                              )}
                            </>
                          ) : (
                            <span className="badge badge-muted">{t(lang, "notInstalledBadge")}</span>
                          )}
                          {m.running && <span className="badge">{t(lang, "runningBadge")}</span>}
                        </div>
                        <p style={{ fontSize: 11.5, color: "var(--text-muted)", marginTop: 4 }}>{copy.tagline}</p>
                      </div>
                    </div>

                    <div
                      style={{
                        fontSize: 11,
                        color: "var(--text-muted)",
                        background: "var(--bg-input)",
                        border: "1px solid var(--border-subtle)",
                        borderRadius: 6,
                        padding: "6px 9px"
                      }}
                    >
                      {copy.controlsNote}
                    </div>

                    {m.installPath && (
                      <div
                        className="mono"
                        title={m.installPath}
                        style={{
                          fontSize: 10.5,
                          color: "var(--text-muted)",
                          whiteSpace: "nowrap",
                          overflow: "hidden",
                          textOverflow: "ellipsis"
                        }}
                      >
                        {m.installPath}
                      </div>
                    )}
                  </div>

                  {confirmingUninstall && (
                    <div
                      style={{
                        display: "flex",
                        flexDirection: "column",
                        gap: 8,
                        padding: "8px 10px",
                        borderRadius: 7,
                        border: "1px solid var(--danger)",
                        background: "var(--bg-input)"
                      }}
                    >
                      <span style={{ fontSize: 11.5, color: "var(--text-primary)" }}>
                        {m.running
                          ? t(lang, "confirmUninstallRunning")
                          : m.installKind === "installed"
                            ? t(lang, "confirmUninstallInstalled")
                            : t(lang, "confirmUninstallStopped")}
                      </span>
                      <div style={{ display: "flex", justifyContent: "flex-end", gap: 6 }}>
                        <button
                          type="button"
                          className="btn btn-sm"
                          disabled={isBusy}
                          onClick={() => setConfirmUninstallId(null)}
                        >
                          {t(lang, "cancelBtn")}
                        </button>
                        <button
                          type="button"
                          className="btn btn-sm"
                          style={{
                            borderColor: "var(--danger)",
                            color: "#fff",
                            background: "var(--danger)"
                          }}
                          disabled={isBusy}
                          onClick={() => {
                            setConfirmUninstallId(null);
                            onUninstall(m);
                          }}
                        >
                          <Trash2 size={12} />
                          <span>{t(lang, "confirmUninstallBtn")}</span>
                        </button>
                      </div>
                    </div>
                  )}

                  {m.installed ? (
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        justifyContent: "space-between",
                        gap: 6,
                        flexWrap: "nowrap",
                        paddingTop: 8,
                        borderTop: "1px solid var(--border-subtle)"
                      }}
                    >
                      <div style={{ display: "flex", alignItems: "center", gap: 5, flexShrink: 0 }}>
                        <button
                          type="button"
                          className="btn btn-sm"
                          style={{ padding: "0 8px", fontSize: 11.5, gap: 4 }}
                          title={t(lang, "openFolder")}
                          onClick={() => onOpenFolder(m)}
                        >
                          <FolderOpen size={12} />
                          <span>{t(lang, "openFolder")}</span>
                        </button>

                        {m.managedByHub && (
                          <button
                            type="button"
                            className="btn btn-sm"
                            style={{ padding: "0 8px", fontSize: 11.5, gap: 4 }}
                            disabled={isBusy}
                            onClick={() =>
                              setConfirmUninstallId(confirmingUninstall ? null : m.id)
                            }
                          >
                            <Trash2 size={12} />
                            <span>{t(lang, "uninstallModule")}</span>
                          </button>
                        )}
                      </div>

                      <div style={{ display: "flex", alignItems: "center", gap: 5, flexShrink: 0, marginLeft: "auto" }}>
                        {m.running && (
                          <button
                            type="button"
                            className="btn btn-sm"
                            style={{ borderColor: "var(--danger)", color: "var(--danger)", padding: "0 8px", fontSize: 11.5, gap: 4 }}
                            disabled={isBusy}
                            onClick={() => onStop(m)}
                          >
                            <Square size={10} fill="currentColor" />
                            <span>{t(lang, "stopApp")}</span>
                          </button>
                        )}

                        <button
                          type="button"
                          className="btn btn-sm btn-primary"
                          style={{ padding: "0 9px", fontSize: 11.5, gap: 4 }}
                          disabled={isBusy}
                          onClick={() => onLaunch(m)}
                        >
                          <ArrowUpRight size={12} />
                          <span>{t(lang, "launchApp")}</span>
                        </button>
                      </div>
                    </div>
                  ) : (
                    <div
                      style={{
                        display: "flex",
                        gap: 8,
                        paddingTop: 8,
                        borderTop: "1px solid var(--border-subtle)",
                        alignItems: "center",
                        justifyContent: "space-between",
                        flexWrap: "nowrap"
                      }}
                    >
                      <span
                        title={copy.platformSupportNote ?? m.exeName}
                        style={{
                          fontSize: 11,
                          color: "var(--text-muted)",
                          minWidth: 0,
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                          whiteSpace: "nowrap"
                        }}
                      >
                        {copy.platformSupportNote ?? m.exeName}
                      </span>
                      <div style={{ display: "flex", alignItems: "center", gap: 5, flexShrink: 0 }}>
                        {m.repoSlug && (
                          <button
                            type="button"
                            className="btn btn-sm"
                            style={{ padding: "0 8px", fontSize: 11.5, gap: 4 }}
                            onClick={() => void openExternalUrl(`https://github.com/${m.repoSlug}/releases`)}
                          >
                            <span>{t(lang, "releasesBtn")}</span>
                            <ExternalLink size={12} />
                          </button>
                        )}
                        <button
                          type="button"
                          className={`btn btn-sm ${defaultInstallMode === "installed" ? "btn-primary" : ""}`}
                          style={{ padding: "0 8px", fontSize: 11.5, gap: 4 }}
                          title={t(lang, "installTitleInstalled")}
                          disabled={isBusy}
                          onClick={() => onInstall(m, "installed")}
                        >
                          <Download size={12} />
                          <span>{isBusy ? t(lang, "installingModule") : t(lang, "installModule")}</span>
                        </button>
                        <button
                          type="button"
                          className={`btn btn-sm ${defaultInstallMode === "portable" ? "btn-primary" : ""}`}
                          style={{ padding: "0 8px", fontSize: 11.5, gap: 4 }}
                          title={t(lang, "installTitlePortable")}
                          disabled={isBusy}
                          onClick={() => onInstall(m, "portable")}
                        >
                          <Download size={12} />
                          <span>{isBusy ? t(lang, "installingModule") : t(lang, "installPortable")}</span>
                        </button>
                      </div>
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        </section>
      )}

      {showPlanned && planned.length > 0 && (
        <section>
          <h2 style={{ fontSize: 15, fontWeight: 600, color: "var(--text-strong)", marginBottom: 10 }}>
            {t(lang, "plannedModulesTitle")}
          </h2>
          <div className="grid-3">
            {planned.map((m) => {
              const copy = getModuleText(lang, m);
              return (
                <div key={m.id} className="card" style={{ display: "flex", flexDirection: "column", gap: 8, opacity: 0.82 }}>
                  <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
                    <div style={{ display: "flex", alignItems: "center", gap: 8, color: "var(--text-strong)", fontWeight: 600 }}>
                      {getModuleIcon(m.id)}
                      <span>{copy.name}</span>
                    </div>
                    <span className="badge badge-muted">{t(lang, "plannedBadge")}</span>
                  </div>
                  <p style={{ fontSize: 11.5, color: "var(--text-muted)" }}>{copy.tagline}</p>
                </div>
              );
            })}
          </div>
        </section>
      )}
    </div>
  );
};
