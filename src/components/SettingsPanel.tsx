import React, { useState } from "react";
import { t } from "../i18n";
import type { HubSettings, InstallMode, LanguageId, ThemeId } from "../types/hub";

interface ThemePreview {
  id: ThemeId;
  bg: string;
  card: string;
  accent: string;
}

const THEMES: ThemePreview[] = [
  { id: "system", bg: "#181c22", card: "#23272e", accent: "#2f6feb" },
  { id: "karanlik", bg: "#0a0a0c", card: "#18191d", accent: "#2563eb" },
  { id: "modern", bg: "#f1f5f9", card: "#ffffff", accent: "#2563eb" },
  { id: "sage", bg: "#f3f7f4", card: "#fbfdfb", accent: "#287b52" },
  { id: "ocean", bg: "#0f172a", card: "#1e293b", accent: "#3b82f6" },
  { id: "forest", bg: "#0b1310", card: "#16241e", accent: "#059669" },
  { id: "sunset", bg: "#16100d", card: "#261d18", accent: "#ea580c" },
  { id: "violet", bg: "#0f0518", card: "#2a1248", accent: "#d946ef" },
  { id: "sand", bg: "#f4ece0", card: "#fdf8f0", accent: "#b45309" }
];

const ACCENT_SWATCHES = ["#2F6FEB", "#287B52", "#059669", "#EA580C", "#D946EF", "#B45309"];

interface Props {
  lang: LanguageId;
  settings: HubSettings;
  onChange: (next: HubSettings) => void;
}

export const SettingsPanel: React.FC<Props> = ({ lang, settings, onChange }) => {
  const [subTab, setSubTab] = useState<"behavior" | "appearance">("behavior");

  const normalizedTheme =
    settings.theme === "dark" ? "karanlik" : settings.theme === "light" ? "modern" : settings.theme;
  const accentOverride = settings.accentColorHex ?? "";

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 14 }}>
      {/* Parla-style segmented control (Davranış | Görünüm) */}
      <div
        className="card"
        style={{
          padding: 3,
          display: "grid",
          gridTemplateColumns: "1fr 1fr",
          gap: 3
        }}
      >
        <button
          type="button"
          className={`btn btn-sm ${subTab === "behavior" ? "btn-primary" : ""}`}
          style={
            subTab === "behavior"
              ? { borderColor: "transparent" }
              : { borderColor: "transparent", background: "transparent" }
          }
          onClick={() => setSubTab("behavior")}
        >
          {t(lang, "segBehavior")}
        </button>
        <button
          type="button"
          className={`btn btn-sm ${subTab === "appearance" ? "btn-primary" : ""}`}
          style={
            subTab === "appearance"
              ? { borderColor: "transparent" }
              : { borderColor: "transparent", background: "transparent" }
          }
          onClick={() => setSubTab("appearance")}
        >
          {t(lang, "segAppearance")}
        </button>
      </div>

      {subTab === "behavior" ? (
        <div className="card" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
          <div>
            <div style={{ fontSize: 13.5, fontWeight: 600, color: "var(--text-strong)" }}>
              {t(lang, "behaviorTitle")}
            </div>
            <p style={{ fontSize: 11.5, color: "var(--text-muted)", marginTop: 2 }}>
              {t(lang, "behaviorDesc")}
            </p>
          </div>

          <div style={{ height: 1, background: "var(--border-subtle)" }} />

          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
            <span>{t(lang, "startupLabel")}</span>
            <button
              type="button"
              className={`switch ${settings.startAtLogin ? "on" : ""}`}
              onClick={() => onChange({ ...settings, startAtLogin: !settings.startAtLogin })}
            >
              <span className="switch-knob" />
            </button>
          </div>

          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
            <span>{t(lang, "autoUpdateLabel")}</span>
            <button
              type="button"
              className={`switch ${settings.autoCheckUpdates ? "on" : ""}`}
              onClick={() => onChange({ ...settings, autoCheckUpdates: !settings.autoCheckUpdates })}
            >
              <span className="switch-knob" />
            </button>
          </div>

          <div
            style={{
              display: "flex",
              flexDirection: "column",
              gap: 8,
              paddingTop: 10,
              borderTop: "1px solid var(--border-subtle)"
            }}
          >
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 10, flexWrap: "wrap" }}>
              <span style={{ fontWeight: 500 }}>{t(lang, "installModeLabel")}</span>
              <div style={{ display: "flex", gap: 6 }}>
                {(["installed", "portable"] as InstallMode[]).map((mode) => (
                  <button
                    key={mode}
                    type="button"
                    className={`btn btn-sm ${settings.installMode === mode ? "btn-primary" : ""}`}
                    title={mode === "installed" ? t(lang, "installTitleInstalled") : t(lang, "installTitlePortable")}
                    onClick={() => onChange({ ...settings, installMode: mode })}
                  >
                    {mode === "installed" ? t(lang, "installModeInstalled") : t(lang, "installModePortable")}
                  </button>
                ))}
              </div>
            </div>
            <span style={{ fontSize: 11, color: "var(--text-muted)" }}>{t(lang, "installModeNote")}</span>
          </div>

          <div
            style={{
              display: "flex",
              flexDirection: "column",
              gap: 6,
              paddingTop: 10,
              borderTop: "1px solid var(--border-subtle)"
            }}
          >
            <span style={{ fontWeight: 500 }}>{t(lang, "modulesDirLabel")}</span>
            <input
              type="text"
              className="mono"
              value={settings.modulesDir}
              onChange={(e) => onChange({ ...settings, modulesDir: e.target.value })}
              style={{
                width: "100%",
                padding: "7px 10px",
                borderRadius: 6,
                border: "1px solid var(--border-strong)",
                background: "var(--bg-input)",
                color: "var(--text-primary)",
                fontSize: 12
              }}
            />
            <span style={{ fontSize: 11, color: "var(--text-muted)" }}>{t(lang, "modulesDirNote")}</span>
          </div>
        </div>
      ) : (
        <div className="card" style={{ display: "flex", flexDirection: "column", gap: 14 }}>
          <div>
            <div style={{ fontSize: 13.5, fontWeight: 600, color: "var(--text-strong)" }}>
              {t(lang, "themeTitle")}
            </div>
            <p style={{ fontSize: 11.5, color: "var(--text-muted)", marginTop: 2 }}>
              {t(lang, "themeDesc")}
            </p>
          </div>

          {/* Parla 3x3 split swatch theme grid (40x28: 50% bg + 50% card + 14x5 accent pill + checkmark) */}
          <div style={{ display: "grid", gridTemplateColumns: "repeat(3, 1fr)", gap: 8 }}>
            {THEMES.map((th) => {
              const active = normalizedTheme === th.id;
              return (
                <button
                  key={th.id}
                  type="button"
                  onClick={() => onChange({ ...settings, theme: th.id, accentColorHex: "" })}
                  style={{
                    borderRadius: 8,
                    padding: "7px 9px",
                    border: `${active ? "1.5px" : "1px"} solid ${
                      active ? "var(--accent)" : "var(--border-subtle)"
                    }`,
                    background: active ? "var(--accent-soft)" : "var(--bg-card)",
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "space-between",
                    gap: 8,
                    cursor: "pointer",
                    textAlign: "left"
                  }}
                >
                  <div style={{ display: "flex", alignItems: "center", gap: 8, minWidth: 0 }}>
                    <div
                      style={{
                        width: 40,
                        height: 28,
                        borderRadius: 5,
                        border: "1px solid var(--border-strong)",
                        overflow: "hidden",
                        position: "relative",
                        display: "grid",
                        gridTemplateColumns: "1fr 1fr",
                        flexShrink: 0
                      }}
                    >
                      <span style={{ background: th.bg }} />
                      <span style={{ background: th.card }} />
                      <span
                        style={{
                          position: "absolute",
                          top: "50%",
                          left: "50%",
                          transform: "translate(-50%, -50%)",
                          width: 14,
                          height: 5,
                          borderRadius: 3,
                          background: th.accent
                        }}
                      />
                    </div>
                    <span
                      style={{
                        fontSize: 12,
                        fontWeight: active ? 600 : 400,
                        color: "var(--text-strong)",
                        whiteSpace: "nowrap",
                        overflow: "hidden",
                        textOverflow: "ellipsis"
                      }}
                    >
                      {t(lang, `theme_${th.id}`)}
                    </span>
                  </div>
                  {active && (
                    <span style={{ fontSize: 12, fontWeight: 700, color: "var(--accent)" }}>✓</span>
                  )}
                </button>
              );
            })}
          </div>

          <div style={{ height: 1, background: "var(--border-subtle)" }} />

          {/* Language pill buttons matching Parla */}
          <div>
            <div style={{ fontSize: 13, fontWeight: 600, color: "var(--text-strong)" }}>
              {t(lang, "languageLabel")}
            </div>
            <p style={{ fontSize: 11.5, color: "var(--text-muted)", marginTop: 2, marginBottom: 8 }}>
              {t(lang, "languageDesc")}
            </p>
            <div style={{ display: "flex", gap: 8 }}>
              {(["tr", "en"] as LanguageId[]).map((code) => {
                const active = settings.language === code;
                return (
                  <button
                    key={code}
                    type="button"
                    className={`btn btn-sm ${active ? "btn-primary" : ""}`}
                    onClick={() => onChange({ ...settings, language: code })}
                  >
                    {code === "tr" ? "Türkçe" : "English"}
                  </button>
                );
              })}
            </div>
          </div>

          <div style={{ height: 1, background: "var(--border-subtle)" }} />

          {/* Accent Color override swatches matching Parla */}
          <div>
            <div style={{ fontSize: 13, fontWeight: 600, color: "var(--text-strong)", marginBottom: 8 }}>
              {t(lang, "accentColorLabel")}
            </div>
            <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
              <button
                type="button"
                className={`btn btn-sm ${!accentOverride ? "btn-primary" : ""}`}
                onClick={() => onChange({ ...settings, accentColorHex: "" })}
              >
                {t(lang, "themeAccentDefault")}
              </button>
              {ACCENT_SWATCHES.map((hex) => {
                const selected = accentOverride.toUpperCase() === hex.toUpperCase();
                return (
                  <button
                    key={hex}
                    type="button"
                    aria-label={hex}
                    onClick={() => onChange({ ...settings, accentColorHex: hex })}
                    style={{
                      width: 26,
                      height: 26,
                      borderRadius: "50%",
                      background: hex,
                      border: selected ? "2.5px solid var(--text-strong)" : "2px solid transparent",
                      cursor: "pointer"
                    }}
                  />
                );
              })}
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
