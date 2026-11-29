# Stoll Kalıp Editörü

[![Sürüm](https://img.shields.io/badge/S%C3%BCr%C3%BCm-v1.0.5-0F766E.svg)](https://github.com/gokhantr/Stoll-Kalip-Editoru/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%20(x64)-1E3A5F.svg)](https://github.com/gokhantr/Stoll-Kalip-Editoru/releases/latest)
[![Lisans](https://img.shields.io/badge/Lisans-MIT-10B981.svg)](LICENSE)

**Stoll Kalıp Editörü**, Stoll M1plus düz örme makineleri için geliştirilmiş, `.shp` (İlmek) ve `.shv` (mm) kalıp dosyalarını yerel olarak okuyup düzenleyebilen, bağımsız ve açık kaynaklı (MIT) tek parça Windows masaüstü kalıp editörüdür.

Triko desinatörleri ve teknisyenlerinin kalıp hazırlama, ölçü düzenleme, reglan/kavis hesaplama ve dosya dönüştürme iş akışlarını M1plus lisansına bağımlı olmadan hızlandırmak amacıyla **Gökhan Yücel** tarafından geliştirilmiştir.

---

## İndirme (GitHub Releases)

En güncel taşınabilir tek `.exe` sürümünü doğrudan indirip kurulum gerektirmeden çalıştırabilirsiniz:

- **[Stoll Kalıp Editörü — En Son Sürüm (GitHub Releases)](https://github.com/gokhantr/Stoll-Kalip-Editoru/releases/latest)**

> Kurulum gerektirmez. `Stoll_Kalip_Editoru.exe` dosyasını indirip doğrudan çalıştırabilirsiniz; harici DLL bağımlılığı yoktur.

---

## Temel Özellikler

- **Tam `.shp` / `.shv` Uyumluluğu:** UTF-16LE OLE2 Compound File Binary (CFB v3) formatında tam kayıpsız okuma ve M1plus ile birebir uyumlu kayıt.
- **İnteraktif Canlı CAD Kanvası & Dual Tablo:** Sol/sağ çizgiler ve işaretleme noktaları (`İşaretler`), anlık aynalama (`Aynalama`), köşe sürükleme ve eleman taşımada varsayılan **eksen kilidi** (`Shift` ile serbest), `+` cetveliyle canlı ölçü alma ve `+ Satır Ekle` | `+ Bitiş Çizgisi Ekle` alt çubuğu.
- **Gelişmiş Kavis & Çizgi Editörü:** Doğru (`/`), `J-Eğrisi` (`Yumuşak`, `Normal`, `Derin`, `Çok Derin` kavis şiddeti), `Ters J`, `S-Eğrisi`, `Çift May` / `Tek Sistem` / akıllı komşu dengelemeli `Min May`, önizleme grafiği üzerinde sağ tıkla kontrol noktası (`PCHIP` monoton spline) ekleme/sürükleme, düzenlenebilir toplam `Boy`/`En` kutuları ve açıkken ana çizimde `+` cetveli kullanımı.
- **Kalıp Elemanları & Özellikler:** Ana kesim, yaka kesimi, delik, tiktak, açıklık, pens, remayözleme ve kenar düzeltme (8 sekmeli çizgi özellikleri, açıkken satırlar arası sekme koruma, yazılabilir + asansörlü `Yarım şekil mesafesi`, tüm asansörlerde fare tekerleği desteği).
- **Format Dönüştürme & Yoğunluk Hesabı:** İlmek $\leftrightarrow$ Basamak dönüşümleri, 1 cm ilmek/sıra yoğunluğu değişiminde otomatik yeniden hesaplama, `.dxf` ve `.csv`/`.tsv` içe/dışa aktarma.
- **M1plus Varsayılan Kalıp Editörü Entegrasyonu (`K` tuşu):** Bilgisayardaki tüm M1plus kurulumlarını (`bin\vecformeditor.exe`) otomatik algılar; orijinal dosyayı `vecformeditor_orj.exe` olarak güvenle yedekleyip tek tıkla M1plus içinden `K` tuşuyla doğrudan bu editörün açılmasını sağlar, sürüm güncellemelerinde yedeği bozmadan kopyayı yeniler ve istenildiğinde tek tıkla orijinal Stoll editörüne geri döner.
- **Otomatik GitHub Güncelleme Denetimi & Kullanım Kolaylığı:** Açılışta arka planda (ve `? -> Hakkında & Güncellemeler` penceresinden manuel olarak) en güncel GitHub sürümünü denetler; hata/öneri bildirimi için doğrudan GitHub Issues bağlantısı sunar. Tüm uyarı/onay pencereleri `Esc` tuşuyla kapanır ve çıkış onayında `Evet` varsayılan odaklıdır.

---

## Kaynaktan Derleme

### Gereksinimler
- Rust toolchain (`stable`, `x86_64-pc-windows-msvc` veya `x86_64-pc-windows-gnullvm`)

### Testler ve Derleme

```powershell
# Birim ve entegrasyon testlerini çalıştır
cargo test

# Release ikili dosyasını derle
cargo build --release --bin Stoll_Kalip_Editoru
```

Derlenen çalıştırılabilir dosya `target\release\Stoll_Kalip_Editoru.exe` konumunda oluşturulur.

---

## Gizlilik ve Veri Güvenliği

Kalıp dosyalarınız, dosya adlarınız, bilgisayar/kullanıcı adınız ve IP adresiniz hiçbir şekilde toplanmaz, saklanmaz veya üçüncü taraflara gönderilmez. Uygulama yalnızca:
- Güncelleme denetimi için GitHub Releases API'sine okuma isteği yapar,
- Günde en fazla 1 kez (ilk açılışta) anonim kullanım istatistiği olarak yalnızca sürüm numarası, ülke/şehir düzeyi ve günlük tekil özet gönderir (`? -> Hakkında & Güncellemeler` penceresinden tek tıkla kapatılabilir).

## Lisans ve Kod İmzalama

Bu proje [MIT Lisansı](LICENSE) altında açık kaynaklı olarak sunulmuştur.

Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).
