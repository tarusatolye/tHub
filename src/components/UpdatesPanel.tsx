import React, { useState } from "react";
import { Download, DownloadCloud, ExternalLink, RefreshCw } from "lucide-react";
import { checkModuleUpdates, openExternalUrl, selfUpdateHub } from "../api/tauri";
import { getModuleText, t } from "../i18n";
import type { InstallMode, LanguageId, ModuleState, ReleaseCheckResult } from "../types/hub";

interface Props {
  lang: LanguageId;
  hubVersion: string;
  modules: ModuleState[];
  defaultInstallMode: InstallMode;
  onInstallOrUpdate: (m: ModuleState, mode?: InstallMode) => void;
}

export const UpdatesPanel: React.FC<Props> = ({
  lang,
  hubVersion,
  modules,
  defaultInstallMode,
  onInstallOrUpdate
}) => {
  const [checking, setChecking] = useState(false);
  const [updatingHub, setUpdatingHub] = useState(false);
  const [hubError, setHubError] = useState<string | null>(null);
  const [results, setResults] = useState<ReleaseCheckResult[]>([]);

  const runCheck = async () => {
    setChecking(true);
    setHubError(null);
    try {
      const list = await checkModuleUpdates();
      setResults(list);
    } finally {
      setChecking(false);
    }
  };

  const runHubSelfUpdate = async () => {
    setUpdatingHub(true);
    setHubError(null);
    try {
      await selfUpdateHub();
    } catch (e) {
      setHubError(String(e));
      setUpdatingHub(false);
    }
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 14 }}>
      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
        <div>
          <h2 style={{ fontSize: 15, fontWeight: 600, color: "var(--text-strong)" }}>
            {t(lang, "navUpdates")}
          </h2>
          <p style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
            Tarus Hub {hubVersion} · tarusatolye GitHub Releases
          </p>
        </div>
        <button type="button" className="btn btn-primary" disabled={checking} onClick={() => void runCheck()}>
          <RefreshCw size={14} />
          <span>{checking ? t(lang, "checking") : t(lang, "checkUpdates")}</span>
        </button>
      </div>

      <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
        {hubError && (
          <div className="card" style={{ borderColor: "var(--danger)", color: "var(--danger)", fontSize: 12 }}>
            {hubError}
          </div>
        )}
        {(results.length > 0
          ? results
          : [
              {
                id: "tarus-hub",
                name: "Tarus Hub",
                currentVersion: hubVersion,
                latestVersion: hubVersion,
                hasUpdate: false,
                releaseUrl: "https://github.com/tarusatolye/tarus-hub/releases"
              },
              ...modules
                .filter((m) => m.kind !== "planned")
                .map<ReleaseCheckResult>((m) => ({
                  id: m.id,
                  name: m.name,
                  currentVersion: m.version,
                  latestVersion: m.latestVersion ?? m.version,
                  hasUpdate: Boolean(m.updateAvailable),
                  releaseUrl: m.repoSlug ? `https://github.com/${m.repoSlug}/releases` : "https://tarus.tr"
                }))
            ]
        ).map((item) => {
          const mod = modules.find((m) => m.id === item.id);
          return (
            <div
              key={item.id}
              className="card"
              style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 10, flexWrap: "wrap" }}
            >
              <div>
                <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                  <span style={{ fontWeight: 600, color: "var(--text-strong)" }}>
                    {mod ? getModuleText(lang, mod).name : item.name}
                  </span>
                  <span className="badge mono">{item.currentVersion}</span>
                  {item.id === "tarus-hub" || mod?.installed ? (
                    <>
                      <span className="badge badge-success">{t(lang, "installedBadge")}</span>
                      {mod?.installKind === "portable" && (
                        <span className="badge badge-muted">{t(lang, "portableBadge")}</span>
                      )}
                    </>
                  ) : (
                    <span className="badge badge-muted">{t(lang, "notInstalledBadge")}</span>
                  )}
                  {item.hasUpdate ? (
                    <span className="badge badge-success">
                      <DownloadCloud size={11} />
                      {t(lang, "updateAvailable")}: {item.latestVersion}
                    </span>
                  ) : (
                    <span className="badge badge-muted">{item.error ? item.error : t(lang, "upToDate")}</span>
                  )}
                </div>
              </div>
              <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                {mod && !mod.installed && (
                  <>
                    <button
                      type="button"
                      className={`btn btn-sm ${defaultInstallMode === "installed" ? "btn-primary" : ""}`}
                      title={t(lang, "installTitleInstalled")}
                      onClick={() => onInstallOrUpdate(mod, "installed")}
                    >
                      <Download size={12} />
                      <span>{t(lang, "installModule")}</span>
                    </button>
                    <button
                      type="button"
                      className={`btn btn-sm ${defaultInstallMode === "portable" ? "btn-primary" : ""}`}
                      title={t(lang, "installTitlePortable")}
                      onClick={() => onInstallOrUpdate(mod, "portable")}
                    >
                      <Download size={12} />
                      <span>{t(lang, "installPortable")}</span>
                    </button>
                  </>
                )}
                {item.id === "tarus-hub" && item.hasUpdate && (
                  <button
                    type="button"
                    className="btn btn-sm btn-primary"
                    disabled={updatingHub}
                    onClick={() => void runHubSelfUpdate()}
                  >
                    <Download size={12} />
                    <span>{updatingHub ? t(lang, "updatingHub") : t(lang, "updateBtn")}</span>
                  </button>
                )}
                {mod && mod.installed && item.hasUpdate && (
                  <button
                    type="button"
                    className="btn btn-sm btn-primary"
                    onClick={() => onInstallOrUpdate(mod, mod.installKind ?? defaultInstallMode)}
                  >
                    <Download size={12} />
                    <span>{t(lang, "updateBtn")}</span>
                  </button>
                )}
                <button
                  type="button"
                  className="btn btn-sm"
                  onClick={() => void openExternalUrl(item.releaseUrl)}
                >
                  <span>{t(lang, "releasesBtn")}</span>
                  <ExternalLink size={12} />
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
};
