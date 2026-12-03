export type ThemeId =
  | "system"
  | "karanlik"
  | "modern"
  | "sage"
  | "ocean"
  | "forest"
  | "sunset"
  | "violet"
  | "sand"
  | "dark"
  | "light";

export type LanguageId = "tr" | "en";

export type ModuleKind = "standalone" | "planned";

export type InstallMode = "installed" | "portable";

export interface ModuleState {
  id: string;
  name: string;
  tagline: string;
  controlsNote: string;
  kind: ModuleKind;
  version: string;
  exeName: string;
  autoStart: boolean;
  installed: boolean;
  installPath?: string;
  managedByHub: boolean;
  installKind?: InstallMode;
  running: boolean;
  repoSlug?: string;
  latestVersion?: string;
  updateAvailable?: boolean;
  supportedPlatforms: string[];
  platformSupportNote?: string;
}

export interface HubSettings {
  language: LanguageId;
  theme: ThemeId;
  accentColorHex?: string;
  startAtLogin: boolean;
  autoCheckUpdates: boolean;
  modulesDir: string;
  installMode: InstallMode;
}

export interface ReleaseCheckResult {
  id: string;
  name: string;
  currentVersion: string;
  latestVersion: string;
  hasUpdate: boolean;
  releaseUrl: string;
  error?: string;
}

export interface HubSnapshot {
  platform: string;
  hubVersion: string;
  settings: HubSettings;
  modules: ModuleState[];
}
