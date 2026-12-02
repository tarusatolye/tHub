import React from "react";
import { t } from "../i18n";
import type { HubSettings, LanguageId, ThemeId } from "../types/hub";

const THEMES: Array<{ id: ThemeId; label: string; color: string }> = [
  { id: "system", label: "Sistem", color: "#475569" },
  { id: "karanlik", label: "Karanlık", color: "#2563eb" },
  { id: "modern", label: "Modern", color: "#f1f5f9" },
  { id: "sage", label: "Adaçayı", color: "#287b52" },
  { id: "ocean", label: "Okyanus", color: "#3b82f6" },
  { id: "forest", label: "Orman", color: "#059669" },
  { id: "sunset", label: "Günbatımı", color: "#ea580c" },
  { id: "violet", label: "Menekşe", color: "#d946ef" },
  { id: "sand", label: "Kum", color: "#b45309" }
];

interface Props {
  lang: LanguageId;
  settings: HubSettings;
  onChange: (next: HubSettings) => void;
}

export const SettingsPanel: React.FC<Props> = ({ lang, settings, onChange }) => {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 14 }}>
      <div className="card" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
          <span style={{ fontWeight: 500 }}>{t(lang, "languageLabel")}</span>
          <select
            className="tarus-select"
            value={settings.language}
            onChange={(e) => onChange({ ...settings, language: e.target.value as LanguageId })}
          >
            <option value="tr">Türkçe</option>
            <option value="en">English</option>
          </select>
        </div>

        <div>
          <div style={{ fontWeight: 500, marginBottom: 8 }}>{t(lang, "themeLabel")}</div>
          <div style={{ display: "grid", gridTemplateColumns: "repeat(3, 1fr)", gap: 6 }}>
            {THEMES.map((th) => {
              const normalizedTheme =
                settings.theme === "dark" ? "karanlik" : settings.theme === "light" ? "modern" : settings.theme;
              const active = normalizedTheme === th.id;
              return (
                <button
                  key={th.id}
                  type="button"
                  className="card"
                  onClick={() => onChange({ ...settings, theme: th.id })}
                  style={{
                    padding: "8px 10px",
                    cursor: "pointer",
                    display: "flex",
                    alignItems: "center",
                    gap: 7,
                    borderColor: active ? "var(--accent)" : "var(--border-subtle)",
                    background: active ? "var(--accent-soft)" : "var(--bg-input)"
                  }}
                >
                  <span
                    style={{
                      width: 11,
                      height: 11,
                      borderRadius: "50%",
                      background: th.color,
                      border: "1px solid var(--border-strong)",
                      flexShrink: 0
                    }}
                  />
                  <span style={{ fontSize: 11.5, color: "var(--text-primary)" }}>{t(lang, `theme_${th.id}`)}</span>
                </button>
              );
            })}
          </div>
        </div>
      </div>

      <div className="card" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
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

        <div style={{ display: "flex", flexDirection: "column", gap: 6, paddingTop: 4, borderTop: "1px solid var(--border-subtle)" }}>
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
    </div>
  );
};
