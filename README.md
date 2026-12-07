# Tarus Hub

🇹🇷 **Türkçe** | [🇬🇧 English](README.en.md)

[![Sürüm](https://img.shields.io/badge/s%C3%BCr%C3%BCm-0.3.0-2c7be5?style=flat-square)](https://github.com/tarusatolye/tarus-hub/releases/tag/0.3.0)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0f172a?style=flat-square)](#)
[![Lisans](https://img.shields.io/badge/lisans-MIT-16a34a?style=flat-square)](LICENSE)

**Tarus Hub**, Tarus masaüstü araçlarını (`Ses Yöneticisi`, `Batarya Yöneticisi`, `Monitör Yöneticisi`, `Ekran Alıntısı Aracı`, `İndirme Yöneticisi`, `Sıkıştırma Yöneticisi` ve yakında eklenecek bağımsız modüller) tek merkezden kuran, güncelleyen ve yöneten hafif masaüstü kontrol merkezidir.

## Ekran Görüntüsü

![Tarus Hub Ana Ekran](docs/screenshots/hub-overview.png)

## Öne Çıkan Özellikler

- **Kurulu (Setup) ve Portable Kurulum Modları**:
  - **Setup / Kurulu**: Sürümde Setup dosyası varsa (ör. `Indirme-Yoneticisi-Setup-*.exe`) onu çalıştırır; yoksa `%LOCALAPPDATA%\Programs\<Modül>\` altına kurar, Başlat menüsü kısayolu ve Windows Uygulamalar kaldırma kaydı ekler.
  - **Portable**: Kayıt defteri veya kısayol oluşturmadan modül klasörüne kurar ve yanına `portable.flag` dosyası bırakır (böylece modül ayarlarını kendi yanındaki `data` klasöründe saklar).
- **Tek Dosya Çalışabilir Yapı**: Gömülü `WebView2` yükleyici uyumluluğu sayesinde harici `WebView2Loader.dll` dosyasına ihtiyaç duymadan doğrudan çalışır.
- **Otomatik Güncelleme & Kendi Kendini Güncelleme**: Tüm modüller ve `Tarus Hub` için GitHub Releases üzerinden tek tıkla sürüm kontrolü ve güncelleme.
- **Bağımsız Modül Mimarisi**: Tarus Hub yalnızca kurar, günceller ve başlatır; her modül kendi penceresinden ve sistem tepsisi simgesinden bağımsız çalışır.
- **Tema ve Dil Desteği**: 9 Tarus teması (Sistem dahil), özel vurgu rengi ve anında **Türkçe / English** dil geçişi.

## Desteklenen Modüller

| Modül | Açıklama | Depo |
|---|---|---|
| **Parla** | Ekran parlaklık, kontrast, renk sıcaklığı ve DDC/CI giriş kaynağı kontrolü | [`tarusatolye/parla`](https://github.com/tarusatolye/parla) |
| **Sesle** | Sistem/uygulama ses mikseri, çıkış cihazı seçimi ve 10-bant Equalizer APO | [`tarusatolye/sesle`](https://github.com/tarusatolye/sesle) |
| **Ses Yöneticisi** | macOS ve Windows için ses düzeyi, çıkış cihazı ve ses yönetimi | [`tarusatolye/ses-yoneticisi`](https://github.com/tarusatolye/ses-yoneticisi) |
| **Batarya Yöneticisi** | macOS ve Windows için pil durumu, Bluetooth cihazlar ve güç yönetimi | [`tarusatolye/batarya-yoneticisi`](https://github.com/tarusatolye/batarya-yoneticisi) |
| **Monitör Yöneticisi** | macOS ve Windows için ekran parlaklığı, giriş ve çoklu monitör yönetimi | [`tarusatolye/monitor-yoneticisi`](https://github.com/tarusatolye/monitor-yoneticisi) |
| **Ekran Alıntısı Aracı** | macOS ve Windows için hızlı ekran görüntüsü alma ve kırpma aracı | [`tarusatolye/ekran-alintisi-araci`](https://github.com/tarusatolye/ekran-alintisi-araci) |
| **İndirme Yöneticisi** | Çok parçacıklı masaüstü indirme yöneticisi | [`tarusatolye/indirme-yoneticisi`](https://github.com/tarusatolye/indirme-yoneticisi) |
| **Sıkıştırma Yöneticisi** | Masaüstü arşivleme ve sıkıştırma uygulaması | [`tarusatolye/sikistirma-yoneticisi`](https://github.com/tarusatolye/sikistirma-yoneticisi) |
| **PDF Editor** | macOS ve Windows için gelişmiş PDF görüntüleme ve düzenleme | [`tarusatolye/pdf-editor`](https://github.com/tarusatolye/pdf-editor) |
| **Atölye** | macOS ve Windows için çok amaçlı Tarus araç kutusu | [`tarusatolye/atolye`](https://github.com/tarusatolye/atolye) |

## Derleme

```bash
npm install
npm run tauri build -- --no-bundle
```

## Kullanım Sözleşmesi ve Lisans

- Kullanım koşulları ve sorumluluk reddi: [KULLANIM-SOZLESMESI.md](KULLANIM-SOZLESMESI.md)
- Açık kaynak lisansı: [LICENSE](LICENSE)
