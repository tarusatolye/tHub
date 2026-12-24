<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/afis-koyu.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/readme/afis-acik.svg">
  <img alt="tHub — Windows" src="docs/readme/afis-koyu.svg" width="100%">
</picture>

<p align="center">
  <a href="LICENSE"><img alt="Lisans: MIT" src="https://img.shields.io/badge/lisans-MIT-c8b89a?style=flat-square&labelColor=0c0b0a"></a>
  <img alt="Platform: Windows" src="https://img.shields.io/badge/platform-Windows-c8b89a?style=flat-square&labelColor=0c0b0a">
  <a href="https://github.com/tarusatolye/tHub/releases/latest"><img alt="Son sürüm" src="https://img.shields.io/github/v/release/tarusatolye/tHub?style=flat-square&color=c8b89a&labelColor=0c0b0a&label=s%C3%BCr%C3%BCm"></a>
</p>

<p align="center"><a href="README.md">Türkçe</a> · <b>English</b></p>

**tHub** is a lightweight desktop control center that installs, updates, and launches standalone Tarus desktop utilities (`Parla`, `Sesle`, `tSes`, `tBatarya`, `tMonitor`, `tShot`, `tIDM`, `tRar`, `tKit`, `tPort`, `tMasa`, and upcoming modules) from one place.

### ◢ Screenshot

![tHub Overview](docs/screenshots/hub-overview-en.png)

### ◢ What it does

- **Installed (Setup) & Portable Modes**:
  - **Setup / Installed**: Runs the release Setup installer when provided (e.g. `*-Setup-*.exe`), or installs into `%LOCALAPPDATA%\Programs\<Module>\` with a Start Menu shortcut and Windows Apps uninstall entry.
  - **Portable**: Installs cleanly into the module folder without shortcuts or registry entries and creates `portable.flag` so modules store settings in a local `data` folder next to the executable.
- **Standalone Single-Executable Build**: Embedded `WebView2` loader shim lets `tarus-hub.exe` run standalone without shipping a separate `WebView2Loader.dll`.
- **Module & Self Updates**: Check GitHub Releases (`tarusatolye/*`) and update both modules and **tHub** itself directly from the Updates tab.
- **Standalone Module Architecture**: tHub handles installation, updates, and launching; each utility runs independently with its own tray icon and settings.
- **Themes & Bilingual UI**: 9 Tarus themes (including Windows System), custom accent color, and instant **Turkish / English** switching.

### ◢ Supported Modules

| Module | Description | Repository |
|---|---|---|
| **Parla** | Display brightness, contrast, color temperature & DDC/CI input switcher | [`tarusatolye/parla`](https://github.com/tarusatolye/parla) |
| **Sesle** | Master/per-app WASAPI mixer, output switcher & 10-band Equalizer APO | [`tarusatolye/sesle`](https://github.com/tarusatolye/sesle) |
| **tSes** | Audio level, output device, and sound manager for macOS and Windows | [`tarusatolye/tSes`](https://github.com/tarusatolye/tSes) |
| **tBatarya** | Battery status, Bluetooth devices, and power manager for macOS and Windows | [`tarusatolye/tBatarya`](https://github.com/tarusatolye/tBatarya) |
| **tMonitor** | Display brightness, input, and multi-monitor manager for macOS and Windows | [`tarusatolye/tMonitor`](https://github.com/tarusatolye/tMonitor) |
| **tShot** | Fast screenshot capture, cropping, and sharing tool for macOS and Windows | [`tarusatolye/tShot`](https://github.com/tarusatolye/tShot) |
| **tIDM** | Multi-threaded desktop download manager | [`tarusatolye/tIDM`](https://github.com/tarusatolye/tIDM) |
| **tRar** | Desktop archiving & compression utility | [`tarusatolye/tRar`](https://github.com/tarusatolye/tRar) |
| **tPDF** | Advanced PDF viewing and editing application for macOS and Windows | [`tarusatolye/tPDF`](https://github.com/tarusatolye/tPDF) |
| **tKit** | Multi-purpose Tarus desktop toolbox for macOS and Windows | [`tarusatolye/tKit`](https://github.com/tarusatolye/tKit) |
| **tPort** | Open ports and dev servers for Windows | [`tarusatolye/tPort`](https://github.com/tarusatolye/tPort) |
| **tMasa** | Desktop organizer with boxes and quick search for Windows | [`tarusatolye/tMasa-yayin`](https://github.com/tarusatolye/tMasa-yayin) |

### ◢ Install

[**Download the latest release →**](https://github.com/tarusatolye/tHub/releases/latest)

- **Windows 10/11:** download `tHub.exe` and run it. If SmartScreen warns about an unsigned build, choose *More info → Run anyway*.

### ◢ Build from source

```bash
npm install
npm run tauri build -- --no-bundle
```

### ◢ License

- Terms & Disclaimer (TR): [KULLANIM-SOZLESMESI.md](KULLANIM-SOZLESMESI.md)
- Open-source license: [LICENSE](LICENSE)

<p align="center"><sub><a href="https://tarus.tr">tarus.tr</a> · <a href="mailto:bilgi@tarus.tr">bilgi@tarus.tr</a> · PAFTA 09 · MERKEZ · ÇARŞAMBA, SAMSUN</sub></p>
