import React, { useState } from "react";
import { Check, Download, FolderOpen, Package, Play, RefreshCw, Square, Trash2, X } from "lucide-react";
import { openExternalUrl } from "../api/tauri";
import { getModuleText, t } from "../i18n";
import type { InstallMode, LanguageId, ModuleState, ReleaseCheckResult } from "../types/hub";
import { Dugme, SimgeDugmesi } from "./ayarlar";
import logoTpdf from "../assets/moduller/pdf-editor.png";
import logoTkit from "../assets/moduller/atolye.png";
import logoTrar from "../assets/moduller/sikistirma-yoneticisi.png";
import logoTidm from "../assets/moduller/indirme-yoneticisi.png";
import logoTshot from "../assets/moduller/ekran-alintisi-araci.png";
import logoTmonitor from "../assets/moduller/monitor-yoneticisi.png";
import logoParla from "../assets/moduller/parla.png";
import logoTses from "../assets/moduller/ses-yoneticisi.png";
import logoSesle from "../assets/moduller/sesle.png";
import logoTara from "../assets/moduller/tara.png";
import logoTbatarya from "../assets/moduller/batarya-yoneticisi.png";
import logoTport from "../assets/moduller/port-yoneticisi.png";
import logoTmasa from "../assets/moduller/tmasa.png";

/** Her modülün gerçek uygulama logosu. */
const MODULE_LOGOS: Record<string, string> = {
  "pdf-editor": logoTpdf,
  atolye: logoTkit,
  "sikistirma-yoneticisi": logoTrar,
  tara: logoTara,
  "indirme-yoneticisi": logoTidm,
  "ekran-alintisi-araci": logoTshot,
  "monitor-yoneticisi": logoTmonitor,
  parla: logoParla,
  "ses-yoneticisi": logoTses,
  sesle: logoSesle,
  "batarya-yoneticisi": logoTbatarya,
  "port-yoneticisi": logoTport,
  tmasa: logoTmasa
};

/** Gruplar ve kart sırası: tPDF en üstte. Listede olmayan modüller son gruba düşer. */
const GROUPS: Array<{ id: string; tr: string; en: string; ids: string[] }> = [
  {
    id: "files",
    tr: "Dosya ve Belge",
    en: "Files and Documents",
    ids: ["pdf-editor", "atolye", "sikistirma-yoneticisi", "indirme-yoneticisi", "tara", "tmasa"]
  },
  {
    id: "devices",
    tr: "Ekran, Ses ve Cihaz",
    en: "Display, Sound and Devices",
    ids: ["ekran-alintisi-araci", "monitor-yoneticisi", "parla", "batarya-yoneticisi", "ses-yoneticisi", "sesle", "port-yoneticisi"]
  }
];

interface Props {
  lang: LanguageId;
  modules: ModuleState[];
  busyIds: string[];
  defaultInstallMode: InstallMode;
  updateMap: Record<string, ReleaseCheckResult>;
  checkingUpdates: boolean;
  updatingHub: boolean;
  onRefresh: () => void;
  onCheckUpdates: () => void;
  onSelfUpdateHub: () => void;
  onInstall: (m: ModuleState, mode?: InstallMode) => void;
  onUninstall: (m: ModuleState) => void;
  onLaunch: (m: ModuleState) => void;
  onStop: (m: ModuleState) => void;
  onOpenFolder: (m: ModuleState) => void;
}

function semverGt(a: string, b: string): boolean {
  const p = (v: string) => {
    const n = v.trim().replace(/^v/i, "").split(".").map((x) => parseInt(x, 10) || 0);
    return n[0] >= 2000 ? [0, 0, 0] : n; // tPDF'in eski, yıl numaralı sürümleri bugünkü 1.x'ten eskidir
  };
  const x = p(a), y = p(b);
  for (let i = 0; i < 3; i++) {
    if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0);
  }
  return false;
}

export const HubOverview: React.FC<Props> = ({
  lang,
  modules,
  busyIds,
  defaultInstallMode,
  updateMap,
  checkingUpdates,
  updatingHub,
  onRefresh,
  onCheckUpdates,
  onSelfUpdateHub,
  onInstall,
  onUninstall,
  onLaunch,
  onStop,
  onOpenFolder
}) => {
  const [confirmId, setConfirmId] = useState<string | null>(null);
  const hubUpdate = updateMap["tarus-hub"];

  const standalones = modules.filter((m) => m.kind === "standalone");
  const placed = new Set(GROUPS.flatMap((g) => g.ids));
  const groups = GROUPS.map((g, i) => ({
    id: g.id,
    title: lang === "en" ? g.en : g.tr,
    items: [
      ...g.ids.map((id) => standalones.find((m) => m.id === id)).filter((m): m is ModuleState => Boolean(m)),
      ...(i === GROUPS.length - 1 ? standalones.filter((m) => !placed.has(m.id)) : [])
    ]
  })).filter((g) => g.items.length > 0);

  const card = (m: ModuleState) => {
    const isBusy = busyIds.includes(m.id);
    const copy = getModuleText(lang, m);
    const upd = updateMap[m.id];
    const latest = upd && !upd.error ? upd.latestVersion : m.latestVersion;
    // Eski kayıtlı bayrak yerine kurulu sürümle GitHub'daki son sürüm doğrudan karşılaştırılır.
    const hasUpdate = Boolean(m.installed && latest && semverGt(latest, m.version));
    // Kurulu modülde sürüm exe'den okunur; kurulu değilse yalnız GitHub'daki son sürüm gösterilir (gömülü sayı gösterilmez).
    const shownVersion = m.installed ? m.version : latest;
    const logo = MODULE_LOGOS[m.id];
    const confirming = confirmId === m.id;

    // Tek ana düğme: kurulu değilse Kur, güncelleme varsa Güncelle, çalışıyorsa Durdur, değilse Başlat.
    let main: React.ReactNode;
    if (!m.installed) {
      main = (
        <Dugme
          gorunum="birincil"
          simge={Download}
          disabled={isBusy}
          title={t(lang, "installTitleInstalled")}
          onClick={() => onInstall(m, "installed")}
        >
          {isBusy ? t(lang, "installingModule") : t(lang, "installModule")}
        </Dugme>
      );
    } else if (hasUpdate) {
      main = (
        <Dugme
          gorunum="birincil"
          simge={Download}
          disabled={isBusy}
          onClick={() => onInstall(m, m.installKind === "portable" ? "portable" : defaultInstallMode)}
        >
          {isBusy ? t(lang, "installing") : t(lang, "updateBtn")}
        </Dugme>
      );
    } else if (m.running) {
      main = (
        <Dugme simge={Square} disabled={isBusy} onClick={() => onStop(m)}>
          {lang === "en" ? "Stop" : "Durdur"}
        </Dugme>
      );
    } else {
      main = (
        <Dugme simge={Play} disabled={isBusy} onClick={() => onLaunch(m)}>
          {lang === "en" ? "Start" : "Başlat"}
        </Dugme>
      );
    }

    return (
      <article key={m.id} className="thub-kart">
        <div className="thub-kart-bas">
          <div className="thub-kart-logo">
            {logo ? <img src={logo} alt="" /> : <Package size={22} aria-hidden="true" />}
          </div>
          <div className="thub-kart-ad">
            <div className="thub-kart-baslik">
              <span>{copy.name}</span>
              {shownVersion && <span className="thub-surum">{shownVersion}</span>}
              {hasUpdate && latest && <span className="thub-surum is-yeni">→ {latest}</span>}
            </div>
            <div className={`thub-durum${m.installed ? " is-acik" : ""}`}>
              <i />
              {!m.installed
                ? t(lang, "notInstalledBadge")
                : m.running
                  ? t(lang, "runningBadge")
                  : t(lang, "installedBadge")}
            </div>
          </div>
        </div>
        <p className="thub-kart-aciklama">{copy.tagline}</p>
        <div className="thub-kart-alt">
          {main}
          {m.installed && hasUpdate && (
            m.running ? (
              <SimgeDugmesi simge={Square} etiket={lang === "en" ? "Stop" : "Durdur"} disabled={isBusy} onClick={() => onStop(m)} />
            ) : (
              <SimgeDugmesi simge={Play} etiket={t(lang, "launchApp")} disabled={isBusy} onClick={() => onLaunch(m)} />
            )
          )}
          {m.installed && (
            <SimgeDugmesi
              simge={FolderOpen}
              etiket={m.installPath ? `${t(lang, "openFolder")}: ${m.installPath}` : t(lang, "openFolder")}
              onClick={() => onOpenFolder(m)}
            />
          )}
          {m.installed && m.managedByHub && (
            confirming ? (
              <>
                <SimgeDugmesi simge={X} etiket={t(lang, "cancelBtn")} disabled={isBusy} onClick={() => setConfirmId(null)} />
                <SimgeDugmesi
                  simge={Check}
                  gorunum="tehlike"
                  etiket={
                    m.running
                      ? t(lang, "confirmUninstallRunning")
                      : m.installKind === "installed"
                        ? t(lang, "confirmUninstallInstalled")
                        : t(lang, "confirmUninstallStopped")
                  }
                  disabled={isBusy}
                  onClick={() => {
                    setConfirmId(null);
                    onUninstall(m);
                  }}
                />
              </>
            ) : (
              <SimgeDugmesi simge={Trash2} etiket={t(lang, "uninstallModule")} disabled={isBusy} onClick={() => setConfirmId(m.id)} />
            )
          )}
        </div>
      </article>
    );
  };

  return (
    <div className="tarus-ayar-alan">
      <div className="tarus-ayar-icerik-kolon thub-genis">
        <div className="thub-baslik-satiri">
          <h2 className="tarus-ayar-baslik">{t(lang, "navModules")}</h2>
          <div className="thub-araclar">
            <Dugme
              simge={RefreshCw}
              disabled={checkingUpdates}
              onClick={() => {
                onRefresh();
                onCheckUpdates();
              }}
            >
              {checkingUpdates ? t(lang, "checking") : lang === "en" ? "Refresh" : "Yenile"}
            </Dugme>
          </div>
        </div>

        {hubUpdate?.hasUpdate && (
          <div className="thub-hub-guncelle">
            <div>
              <div className="thub-hub-ad">{t(lang, "hubTitle")}</div>
              <div className="thub-hub-not">
                {t(lang, "updateAvailable")}: {hubUpdate.currentVersion} → {hubUpdate.latestVersion}
              </div>
            </div>
            <div className="thub-araclar">
              <Dugme gorunum="birincil" simge={Download} disabled={updatingHub} onClick={onSelfUpdateHub}>
                {updatingHub ? t(lang, "updatingHub") : t(lang, "updateBtn")}
              </Dugme>
              <Dugme onClick={() => void openExternalUrl(hubUpdate.releaseUrl)}>{t(lang, "releasesBtn")}</Dugme>
            </div>
          </div>
        )}

        {groups.map((g) => (
          <section key={g.id}>
            <h3 className="thub-grup-baslik">{g.title}</h3>
            <div className="thub-izgara">{g.items.map(card)}</div>
          </section>
        ))}
      </div>
    </div>
  );
};
