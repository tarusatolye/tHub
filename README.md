# Tarus Hub

Tarus masaüstü araçlarını (`Parla`, `Sesle`, `İndirme Yöneticisi`, `Sıkıştırma Yöneticisi` ve yakında eklenecek bağımsız modüller) tek merkezden kuran, güncelleyen ve başlatan modüler kontrol ve yönetim merkezi.

## Mimari

- **Tarus Hub** yalnızca bir modül yöneticisi ve başlatıcıdır.
- Her modül bağımsız bir uygulama olarak çalışır; parlaklık, ses, kısayol veya ekolayzır gibi tüm kontroller modülün kendi penceresinden ve ayarlarından yönetilir.
- Güncellemeler doğrudan **GitHub Releases** üzerinden (`tarusatolye/*`) denetlenir ve indirilir.

## Derleme

```bash
npm install
npm run tauri build -- --no-bundle
```
