import React from "react";
import { openExternalUrl } from "../api/tauri";
import { t } from "../i18n";
import type { LanguageId } from "../types/hub";

interface Props {
  lang: LanguageId;
  hubVersion: string;
}

export const AboutPanel: React.FC<Props> = ({ lang, hubVersion }) => {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
      <div className="card" style={{ display: "flex", alignItems: "center", gap: 14 }}>
        <div
          style={{
            width: 46,
            height: 46,
            borderRadius: 9,
            background: "var(--accent)",
            color: "#ffffff",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            flexShrink: 0
          }}
        >
          <svg width="24" height="24" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <path d="M12 2.4c-.35 0-.7.13-.98.38l-8 7.2A2.2 2.2 0 0 0 2.3 11.6v8.1A2.3 2.3 0 0 0 4.6 22h4.1a1.2 1.2 0 0 0 1.2-1.2v-5.3a2.1 2.1 0 0 1 4.2 0v5.3A1.2 1.2 0 0 0 15.3 22h4.1a2.3 2.3 0 0 0 2.3-2.3v-8.1c0-.61-.26-1.2-.72-1.62l-8-7.2A1.45 1.45 0 0 0 12 2.4Z" />
          </svg>
        </div>
        <div>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <span style={{ fontSize: 15, fontWeight: 600, color: "var(--text-strong)" }}>
              {t(lang, "hubTitle")}
            </span>
            <span className="mono" style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
              {hubVersion}
            </span>
          </div>
          <p style={{ fontSize: 11.5, color: "var(--text-muted)", marginTop: 3 }}>
            {t(lang, "aboutTagline")}
          </p>
        </div>
      </div>

      <div className="grid-2" style={{ gap: 10 }}>
        <div className="card" style={{ display: "flex", flexDirection: "column", justifyContent: "space-between", gap: 6 }}>
          <div>
            <div style={{ fontSize: 12.5, fontWeight: 600, color: "var(--text-strong)" }}>
              {t(lang, "aboutLicenseTitle")}
            </div>
            <p style={{ fontSize: 11.5, color: "var(--text-muted)", marginTop: 3 }}>
              {t(lang, "aboutLicenseDesc")}
            </p>
          </div>
          <span className="mono" style={{ fontSize: 11, color: "var(--link-blue)" }}>
            {t(lang, "aboutCopyright")}
          </span>
        </div>

        <div className="card" style={{ display: "flex", flexDirection: "column", justifyContent: "space-between", gap: 6 }}>
          <div>
            <div style={{ fontSize: 12.5, fontWeight: 600, color: "var(--text-strong)" }}>
              {t(lang, "aboutEngineTitle")}
            </div>
            <p style={{ fontSize: 11.5, color: "var(--text-muted)", marginTop: 3 }}>
              {t(lang, "aboutEngineDesc")}
            </p>
          </div>
          <span style={{ fontSize: 11, color: "var(--text-primary)" }}>
            {t(lang, "aboutPublisher")}
          </span>
        </div>
      </div>

      <div className="grid-2" style={{ gap: 10 }}>
        <div className="card" style={{ display: "flex", flexDirection: "column", gap: 4 }}>
          <div style={{ fontSize: 12.5, fontWeight: 600, color: "var(--text-strong)" }}>
            {t(lang, "aboutPrivacyTitle")}
          </div>
          <p style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
            {t(lang, "aboutPrivacyDesc")}
          </p>
        </div>

        <div className="card" style={{ display: "flex", flexDirection: "column", gap: 8 }}>
          <div style={{ fontSize: 12.5, fontWeight: 600, color: "var(--text-strong)" }}>
            {t(lang, "aboutLinksTitle")}
          </div>
          <p style={{ fontSize: 11.5, color: "var(--text-muted)" }}>{t(lang, "aboutLinksDesc")}</p>
          <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
            <button
              type="button"
              className="btn btn-sm mono"
              style={{ color: "var(--link-blue)" }}
              onClick={() => void openExternalUrl("https://tarus.tr")}
            >
              tarus.tr
            </button>
            <button
              type="button"
              className="btn btn-sm mono"
              style={{ color: "var(--link-blue)" }}
              onClick={() => void openExternalUrl("mailto:yazilim@tarus.tr")}
            >
              yazilim@tarus.tr
            </button>
            <button
              type="button"
              className="btn btn-sm"
              style={{ color: "var(--link-blue)" }}
              onClick={() =>
                void openExternalUrl("https://github.com/tarusatolye/tarus-hub/blob/main/KULLANIM-SOZLESMESI.md")
              }
            >
              Kullanım Sözleşmesi
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
