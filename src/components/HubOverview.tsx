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
  Info,
  Monitor,
  Play,
  Square,
  Trash2,
  Volume2
} from "lucide-react";
import { getModuleText, t } from "../i18n";
import type { LanguageId, ModuleState } from "../types/hub";

interface Props {
  lang: LanguageId;
  modules: ModuleState[];
  busyId: string | null;
  statusMessage: { type: "ok" | "err"; text: string } | null;
  onInstall: (m: ModuleState) => void;
  onUninstall: (m: ModuleState) => void;
  onLaunch: (m: ModuleState) => void;
  onStop: (m: ModuleState) => void;
  onOpenFolder: (m: ModuleState) => void;
  onToggleAutostart: (m: ModuleState, next: boolean) => void;
}

type FilterId = "all" | "installed" | "available" | "planned";

function getModuleIcon(id: string) {
  switch (id) {
    case "parla":
      return <Monitor size={17} />;
    case "sesle":
      return <Volume2 size={17} />;
    case "screenshot":
      return <Camera size={17} />;
    case "bt-battery":
      return <BatteryCharging size={17} />;
    case "resource-bar":
      return <Cpu size={17} />;
    case "indirme-yoneticisi":
      return <HardDriveDownload size={17} />;
    case "sikistirma-yoneticisi":
      return <Archive size={17} />;
    default:
      return <Monitor size={17} />;
  }
}

export const HubOverview: React.FC<Props> = ({
  lang,
  modules,
  busyId,
  statusMessage,
  onInstall,
  onUninstall,
  onLaunch,
  onStop,
  onOpenFolder,
  onToggleAutostart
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
      <div
        className="card"
        style={{
          display: "flex",
          alignItems: "center",
          gap: 10,
          background: "var(--accent-soft)",
          borderColor: "var(--border-strong)",
          padding: "10px 14px"
        }}
      >
        <Info size={16} style={{ color: "var(--link-blue)", flexShrink: 0 }} />
        <span style={{ fontSize: 12, color: "var(--text-primary)" }}>{t(lang, "modulesArchBanner")}</span>
      </div>

      {statusMessage && (
        <div
          className="card"
          style={{
            padding: "9px 13px",
            fontSize: 12,
            borderColor: statusMessage.type === "err" ? "var(--danger)" : "var(--success)",
            color: statusMessage.type === "err" ? "var(--danger)" : "var(--success)"
          }}
        >
          {statusMessage.text}
        </div>
      )}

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

      {visibleStandalones.length > 0 && (
        <section>
          <h2 style={{ fontSize: 15, fontWeight: 600, color: "var(--text-strong)", marginBottom: 10 }}>
            {t(lang, "standaloneModulesTitle")}
          </h2>
          <div className="grid-2">
            {visibleStandalones.map((m) => {
              const isBusy = busyId === m.id;
              const confirmingUninstall = confirmUninstallId === m.id;
              const copy = getModuleText(lang, m);
              return (
                <div
                  key={m.id}
                  className="card"
                  style={{ display: "flex", flexDirection: "column", justifyContent: "space-between", gap: 12 }}
                >
                  <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                    <div style={{ display: "flex", alignItems: "flex-start", justifyContent: "space-between", gap: 10 }}>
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
                            <span className="badge mono">v{m.version}</span>
                            {m.installed ? (
                              <span className="badge badge-success">
                                <CheckCircle2 size={10} />
                                {t(lang, "installedBadge")}
                              </span>
                            ) : (
                              <span className="badge badge-muted">{t(lang, "notInstalledBadge")}</span>
                            )}
                            {m.running && <span className="badge">{t(lang, "runningBadge")}</span>}
                          </div>
                          <p style={{ fontSize: 11.5, color: "var(--text-muted)", marginTop: 4 }}>{copy.tagline}</p>
                        </div>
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
                        {m.running ? t(lang, "confirmUninstallRunning") : t(lang, "confirmUninstallStopped")}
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

                  <div
                    style={{
                      display: "flex",
                      flexWrap: "wrap",
                      gap: 8,
                      paddingTop: 8,
                      borderTop: "1px solid var(--border-subtle)",
                      alignItems: "center",
                      justifyContent: "space-between"
                    }}
                  >
                    {m.installed ? (
                      <>
                        <label
                          style={{
                            display: "flex",
                            alignItems: "center",
                            gap: 6,
                            fontSize: 11.5,
                            color: "var(--text-muted)",
                            cursor: "pointer"
                          }}
                        >
                          <input
                            type="checkbox"
                            checked={m.autoStart}
                            onChange={(e) => onToggleAutostart(m, e.target.checked)}
                          />
                          <span>{t(lang, "autoStartModule")}</span>
                        </label>

                        <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
                          <button
                            type="button"
                            className="btn btn-sm"
                            title={t(lang, "openFolder")}
                            onClick={() => onOpenFolder(m)}
                          >
                            <FolderOpen size={13} />
                            <span>{t(lang, "openFolder")}</span>
                          </button>

                          {m.managedByHub && (
                            <button
                              type="button"
                              className="btn btn-sm"
                              disabled={isBusy}
                              onClick={() =>
                                setConfirmUninstallId(confirmingUninstall ? null : m.id)
                              }
                            >
                              <Trash2 size={13} />
                              <span>{t(lang, "uninstallModule")}</span>
                            </button>
                          )}

                          {m.running ? (
                            <>
                              <button
                                type="button"
                                className="btn btn-sm"
                                disabled={isBusy}
                                onClick={() => onLaunch(m)}
                              >
                                <ArrowUpRight size={13} />
                                <span>{t(lang, "openApp")}</span>
                              </button>
                              <button
                                type="button"
                                className="btn btn-sm"
                                style={{ borderColor: "var(--danger)", color: "var(--danger)" }}
                                disabled={isBusy}
                                onClick={() => onStop(m)}
                              >
                                <Square size={11} fill="currentColor" />
                                <span>{t(lang, "stopApp")}</span>
                              </button>
                            </>
                          ) : (
                            <button
                              type="button"
                              className="btn btn-sm btn-primary"
                              disabled={isBusy}
                              onClick={() => onLaunch(m)}
                            >
                              <Play size={12} fill="currentColor" />
                              <span>{t(lang, "launchApp")}</span>
                            </button>
                          )}
                        </div>
                      </>
                    ) : (
                      <>
                        <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
                          {copy.platformSupportNote ?? m.exeName}
                        </span>
                        <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                          {m.repoSlug && (
                            <a
                              href={`https://github.com/${m.repoSlug}/releases`}
                              target="_blank"
                              rel="noreferrer"
                              className="btn btn-sm"
                              style={{ textDecoration: "none" }}
                            >
                              <span>Releases</span>
                              <ExternalLink size={12} />
                            </a>
                          )}
                          <button
                            type="button"
                            className="btn btn-sm btn-primary"
                            disabled={isBusy}
                            onClick={() => onInstall(m)}
                          >
                            <Download size={13} />
                            <span>{isBusy ? t(lang, "installingModule") : t(lang, "installModule")}</span>
                          </button>
                        </div>
                      </>
                    )}
                  </div>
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
