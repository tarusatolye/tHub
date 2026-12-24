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

<p align="center"><b>Türkçe</b> · <a href="README.en.md">English</a></p>

**tHub**, Tarus masaüstü araçlarını (`Parla`, `Sesle`, `tSes`, `tBatarya`, `tMonitor`, `tShot`, `tIDM`, `tRar`, `tKit`, `tPort`, `tMasa` ve yakında eklenecek bağımsız modüller) tek merkezden kuran, güncelleyen ve yöneten hafif masaüstü kontrol merkezidir.

### ◢ Ekran Görüntüsü

![tHub Ana Ekran](docs/screenshots/hub-overview.png)

### ◢ Ne yapar

- **Kurulu (Setup) ve Portable Kurulum Modları**:
  - **Setup / Kurulu**: Sürümde Setup dosyası varsa (ör. `Indirme-Yoneticisi-Setup-*.exe`) onu çalıştırır; yoksa `%LOCALAPPDATA%\Programs\<Modül>\` altına kurar, Başlat menüsü kısayolu ve Windows Uygulamalar kaldırma kaydı ekler.
  - **Portable**: Kayıt defteri veya kısayol oluşturmadan modül klasörüne kurar ve yanına `portable.flag` dosyası bırakır (böylece modül ayarlarını kendi yanındaki `data` klasöründe saklar).
- **Tek Dosya Çalışabilir Yapı**: Gömülü `WebView2` yükleyici uyumluluğu sayesinde harici `WebView2Loader.dll` dosyasına ihtiyaç duymadan doğrudan çalışır.
- **Otomatik Güncelleme & Kendi Kendini Güncelleme**: Tüm modüller ve `tHub` için GitHub Releases üzerinden tek tıkla sürüm kontrolü ve güncelleme.
- **Bağımsız Modül Mimarisi**: tHub yalnızca kurar, günceller ve başlatır; her modül kendi penceresinden ve sistem tepsisi simgesinden bağımsız çalışır.
- **Tema ve Dil Desteği**: 9 Tarus teması (Sistem dahil), özel vurgu rengi ve anında **Türkçe / English** dil geçişi.

### ◢ Desteklenen Modüller

| Modül | Açıklama | Depo |
|---|---|---|
| **Parla** | Ekran parlaklık, kontrast, renk sıcaklığı ve DDC/CI giriş kaynağı kontrolü | [`tarusatolye/parla`](https://github.com/tarusatolye/parla) |
| **Sesle** | Sistem/uygulama ses mikseri, çıkış cihazı seçimi ve 10-bant Equalizer APO | [`tarusatolye/sesle`](https://github.com/tarusatolye/sesle) |
| **tSes** | macOS ve Windows için ses düzeyi, çıkış cihazı ve ses yönetimi | [`tarusatolye/tSes`](https://github.com/tarusatolye/tSes) |
| **tBatarya** | macOS ve Windows için pil durumu, Bluetooth cihazlar ve güç yönetimi | [`tarusatolye/tBatarya`](https://github.com/tarusatolye/tBatarya) |
| **tMonitor** | macOS ve Windows için ekran parlaklığı, giriş ve çoklu monitör yönetimi | [`tarusatolye/tMonitor`](https://github.com/tarusatolye/tMonitor) |
| **tShot** | macOS ve Windows için hızlı ekran görüntüsü alma ve kırpma aracı | [`tarusatolye/tShot`](https://github.com/tarusatolye/tShot) |
| **tIDM** | Çok parçacıklı masaüstü indirme yöneticisi | [`tarusatolye/tIDM`](https://github.com/tarusatolye/tIDM) |
| **tRar** | Masaüstü arşivleme ve sıkıştırma uygulaması | [`tarusatolye/tRar`](https://github.com/tarusatolye/tRar) |
| **tPDF** | macOS ve Windows için gelişmiş PDF görüntüleme ve düzenleme | [`tarusatolye/tPDF`](https://github.com/tarusatolye/tPDF) |
| **tKit** | macOS ve Windows için çok amaçlı Tarus araç kutusu | [`tarusatolye/tKit`](https://github.com/tarusatolye/tKit) |
| **tPort** | Açık portlar ve geliştirme sunucuları | [`tarusatolye/tPort`](https://github.com/tarusatolye/tPort) |
| **tMasa** | Masaüstü simgelerini kutulara ayıran düzenleyici ve hızlı arama | [`tarusatolye/tMasa-yayin`](https://github.com/tarusatolye/tMasa-yayin) |

### ◢ Kurulum

[**Son sürümü indir →**](https://github.com/tarusatolye/tHub/releases/latest)

- **Windows 10/11:** `tHub.exe` dosyasını indirip çalıştırın. İmzasız sürümde SmartScreen uyarı verirse *Ek bilgi → Yine de çalıştır*ı seçin.

### ◢ Kaynaktan derleme

```bash
npm install
npm run tauri build -- --no-bundle
```

### ◢ Lisans ve atıf

- Kullanım koşulları ve sorumluluk reddi: [KULLANIM-SOZLESMESI.md](KULLANIM-SOZLESMESI.md)
- Açık kaynak lisansı: [LICENSE](LICENSE)

<p align="center"><sub><a href="https://tarus.tr">tarus.tr</a> · <a href="mailto:bilgi@tarus.tr">bilgi@tarus.tr</a> · PAFTA 09 · MERKEZ · ÇARŞAMBA, SAMSUN</sub></p>
