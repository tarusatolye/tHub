# tHub

[🇹🇷 Türkçe](README.md) | 🇬🇧 **English**

[![Version](https://img.shields.io/badge/version-0.3.1-2c7be5?style=flat-square)](https://github.com/tarusatolye/tHub/releases/tag/0.3.1)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0f172a?style=flat-square)](#)
[![License](https://img.shields.io/badge/license-MIT-16a34a?style=flat-square)](LICENSE)

**tHub** is a lightweight desktop control center that installs, updates, and launches standalone Tarus desktop utilities (`Sound Manager`, `Battery Manager`, `Monitor Manager`, `Screen Capture Tool`, `tIDM`, `tRar`, and upcoming modules) from one place.

## Screenshot

![tHub Overview](docs/screenshots/hub-overview-en.png)

## Key Features

- **Installed (Setup) & Portable Modes**:
  - **Setup / Installed**: Runs the release Setup installer when provided (e.g. `*-Setup-*.exe`), or installs into `%LOCALAPPDATA%\Programs\<Module>\` with a Start Menu shortcut and Windows Apps uninstall entry.
  - **Portable**: Installs cleanly into the module folder without shortcuts or registry entries and creates `portable.flag` so modules store settings in a local `data` folder next to the executable.
- **Standalone Single-Executable Build**: Embedded `WebView2` loader shim lets `tarus-hub.exe` run standalone without shipping a separate `WebView2Loader.dll`.
- **Module & Self Updates**: Check GitHub Releases (`tarusatolye/*`) and update both modules and **tHub** itself directly from the Updates tab.
- **Standalone Module Architecture**: tHub handles installation, updates, and launching; each utility runs independently with its own tray icon and settings.
- **Themes & Bilingual UI**: 9 Tarus themes (including Windows System), custom accent color, and instant **Turkish / English** switching.

## Supported Modules

| Module | Description | Repository |
|---|---|---|
| **Parla** | Display brightness, contrast, color temperature & DDC/CI input switcher | [`tarusatolye/parla`](https://github.com/tarusatolye/parla) |
| **Sesle** | Master/per-app WASAPI mixer, output switcher & 10-band Equalizer APO | [`tarusatolye/sesle`](https://github.com/tarusatolye/sesle) |
| **Sound Manager** | Audio level, output device, and sound manager for macOS and Windows | [`tarusatolye/tSes`](https://github.com/tarusatolye/tSes) |
| **Battery Manager** | Battery status, Bluetooth devices, and power manager for macOS and Windows | [`tarusatolye/tBatarya`](https://github.com/tarusatolye/tBatarya) |
| **Monitor Manager** | Display brightness, input, and multi-monitor manager for macOS and Windows | [`tarusatolye/tMonitor`](https://github.com/tarusatolye/tMonitor) |
| **Screen Capture Tool** | Fast screenshot capture, cropping, and sharing tool for macOS and Windows | [`tarusatolye/tShot`](https://github.com/tarusatolye/tShot) |
| **tIDM** | Multi-threaded desktop download manager | [`tarusatolye/tIDM`](https://github.com/tarusatolye/tIDM) |
| **tRar** | Desktop archiving & compression utility | [`tarusatolye/tRar`](https://github.com/tarusatolye/tRar) |
| **PDF Editor** | Advanced PDF viewing and editing application for macOS and Windows | [`tarusatolye/pdf-editor`](https://github.com/tarusatolye/pdf-editor) |
| **Atölye** | Multi-purpose Tarus desktop toolbox for macOS and Windows | [`tarusatolye/atolye`](https://github.com/tarusatolye/atolye) |

## Build

```bash
npm install
npm run tauri build -- --no-bundle
```

## User Agreement & License

- Terms & Disclaimer (TR): [KULLANIM-SOZLESMESI.md](KULLANIM-SOZLESMESI.md)
- Open-source license: [LICENSE](LICENSE)
