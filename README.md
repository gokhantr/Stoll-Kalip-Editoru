# Stoll Kalıp Editörü

[![Sürüm](https://img.shields.io/badge/S%C3%BCr%C3%BCm-v1.0.5-0F766E.svg)](https://github.com/gokhantr/Stoll-Kalip-Editoru/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%20(x64)-1E3A5F.svg)](https://github.com/gokhantr/Stoll-Kalip-Editoru/releases/latest)
[![Lisans: MIT](https://img.shields.io/badge/Lisans-MIT-10B981.svg)](LICENSE)

**Stoll Kalıp Editörü**, düz örme (triko) makineleri için geliştirilmiş, **Stoll M1plus** `.shp` (İlmek) ve `.shv` (mm) kalıp dosyalarını herhangi bir lisans/dongle bağımlılığı olmadan yerel olarak açabilen, sıfırdan oluşturup düzenleyebilen, açık kaynaklı ve taşınabilir (tek `.exe`) bir Windows masaüstü kalıp editörüdür.

Triko desinatörlerinin ve teknik personelinin günlük kalıp hazırlama, reglan/yaka kavisi hesaplama, ölçü revizyonu ve format dönüştürme işlerini hızlandırmak için **Gökhan Yücel** tarafından geliştirilmiştir.

> 🎬 **Tanıtım Videosu:** Programın kurulumunu ve tüm özelliklerini anlatan tanıtım videosu yakında buraya eklenecektir.

---

## İndirme ve Kurulum

Kurulum gerektirmez, harici DLL istemez:

- **[En Son Sürümü İndir — Stoll Kalıp Editörü (GitHub Releases)](https://github.com/gokhantr/Stoll-Kalip-Editoru/releases/latest)**

İndirdiğiniz `Stoll_Kalip_Editoru.exe` dosyasını doğrudan çalıştırabilirsiniz.

---

## Program Ne İşe Yarar?

- M1plus yüklü olmayan bilgisayarlarda bile `.shp` ve `.shv` form kalıplarını birebir uyumlu şekilde görüntüler, düzenler ve kaydeder.
- Yeni kesim elemanları (`Ana Kesim`, `Yaka Kesimi`, `Delik`, `Tiktak`, `Açıklık`, `Pens`, `Remayözleme`, `Kenar Düzeltme`) oluşturur; sol/sağ çizgileri, fonksiyon özelliklerini ve işaretleme noktalarını yönetir.
- İlmek / sıra yoğunluğuna göre otomatik ölçü ve format (`İlmek` ↔ `Basamak`) hesaplamaları yapar.
- M1plus kurulu bilgisayarlarda ise tek tıkla **M1plus'ın varsayılan kalıp editörü (`K` tuşu)** olarak çalışabilir; istendiğinde aynı yerden orijinal Stoll editörüne geri dönülebilir.

---

## Orijinal Stoll Kalıp Editöründen Farkları ve Öne Çıkan Özellikler

| Özellik / İş Akışı | Orijinal Stoll Editörü | Stoll Kalıp Editörü |
| :--- | :--- | :--- |
| **Çalışma Ortamı** | M1plus kurulumu ve lisansı gerektirir | Kurulumsuz tek `.exe`, lisanssız her bilgisayarda çalışır |
| **Kavis & Reglan Hesabı** | Temel kavis seçenekleri | `Doğru`, `J` (4 şiddet: Yumuşak–Çok Derin), `Ters J`, `S-Eğrisi`, `Çift May` / `Tek Sistem` |
| **Akıllı Min May** | Sınır dışı adımlarda elle düzenleme gerekir | Ana formu bozmadan en uygun yakın komşudan otomatik dengeler |
| **Grafikten Kavis Düzenleme** | Tablo değerleri üzerinden düzenlenir | Önizleme çizgisine sağ tıkla nokta ekleyip sürükleyerek (`PCHIP`) özel kavis |
| **Toplam Boy / En Hesabı** | Satırlar üzerinden tek tek değiştirilir | Tablo başlığındaki toplam **Boy / En** kutularını değiştirerek eğriyi anında yeniden hesaplar |
| **Canlı Ölçüm (`+` Cetvel)** | Çizgi editörü açıkken kısıtlıdır | Çizgi Editörü açıkken `Uygula` sonrası ana çizimde `+` cetveli, zoom ve pan |
| **Sürükleme & Eksen Kilidi** | Serbest nokta hareketi | Köşe ve eleman taşımada varsayılan **Eksen Kilidi** (`Shift` ile serbest) |
| **Dış Veri Aktarımı** | Yalnızca kendi formatları | `.dxf`, `.csv` / `.tsv` içe ve dışa aktarım + tam `.shp` / `.shv` uyumu |
| **M1plus Entegrasyonu** | Yalnızca kendi editörünü açar | İlk açılışta veya ayarlardan tek tıkla varsayılan olur (`K` tuşu) ve istenince orijinale döner |

### Günlük İş Akışını Hızlandıran Diğer Detaylar
- **Bitiş Çizgisi Korumalı Satır Ekleme:** Sona satır eklerken mevcut bitiş çizgisini (`Satır = 0`) bozmaz; yeni satırı hemen üstüne ekleyerek bitiş çizgisini aşağı kaydırır.
- **M1plus Varsayılan Editör Entegrasyonu:** İlk açılış penceresinden veya **Kalıp Ayarları**'ndan tek tıkla M1plus'ın varsayılan editörü yapılabilir. Yeni bir sürüm indirildiğinde M1plus içindeki kopyayı güncellemenizi önerir; **Kalıp Ayarları** içindeki *"Orijinal Stoll Editörüne Dön"* butonuyla her zaman eski editöre dönebilirsiniz.
- **Tam Kayıpsız `.shp` / `.shv` Uyumluluğu:** UTF-16LE OLE2 Compound File Binary (CFB v3) yapısını koruyarak M1plus ile birebir uyumlu kayıt yapar.
- **Klavye Dostu Kullanım:** Değişiklik sonrası çıkış onayında **Evet** varsayılan seçilidir (`Enter`/`Space` ile kaydedip çıkar); tüm uyarı ve ayar pencereleri `Esc` tuşuyla kapanır.
- **Hızlı Değer Girişi:** Tüm açılır listelerde fare tekerleği desteği, yazılabilir + seçilebilir `Yarım Şekil Mesafesi`, fonksiyon penceresi açıkken satırlar arası sekme koruma ve ortalanmış `+ Satır Ekle | + Bitiş Çizgisi Ekle` çubuğu.
- **Otomatik Güncelleme Denetimi:** Açılışta arka planda (ve `? -> Hakkında & Güncellemeler` menüsünden manuel olarak) yeni GitHub sürümlerini kontrol eder.

---

## Kaynaktan Derleme

### Gereksinimler
- Rust (`stable`, `x86_64-pc-windows-msvc` veya `x86_64-pc-windows-gnullvm`)

### Testler ve Derleme

```powershell
# Birim ve entegrasyon testlerini çalıştır
cargo test

# Release ikili dosyasını derle
cargo build --release --bin Stoll_Kalip_Editoru
```

Derlenen dosya `target\release\Stoll_Kalip_Editoru.exe` konumunda oluşturulur.

---

## Gizlilik

Kalıp dosyalarınız, dosya adlarınız, bilgisayar/kullanıcı adınız veya IP adresiniz hiçbir şekilde toplanmaz, saklanmaz ve paylaşılmaz. Uygulama yalnızca:
- Güncelleme kontrolü için GitHub Releases API'sine okuma isteği gönderir.
- İsteğe bağlı olarak günde en fazla 1 kez anonim kullanım özeti (sürüm numarası ve ülke/şehir düzeyi) iletir (`? -> Hakkında & Güncellemeler` penceresinden tek tıkla kapatılabilir).

---

## Lisans ve Kullanım Koşulları (MIT)

Bu proje **[MIT Lisansı](LICENSE)** altında tamamen açık kaynaklıdır.

- **Özgür Kullanım:** İsteyen herkes (bireysel veya ticari amaçla) programı ücretsiz olarak kullanabilir, kaynak kodunu inceleyebilir, değiştirebilir, kendi projesine uyarlayabilir ve dağıtabilir.
- **Kaynak Gösterme Şartı:** Yalnızca yazılımın orijinal telif hakkı bildirimini (`Copyright (c) 2026 Gökhan` / **Gökhan Yücel** — [Stoll-Kalip-Editoru](https://github.com/gokhantr/Stoll-Kalip-Editoru)) ve [MIT Lisans metnini](LICENSE) kaynak göstererek korumanız yeterlidir.

Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).
