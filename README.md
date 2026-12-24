# Stoll Kalıp Editörü

[![Sürüm](https://img.shields.io/badge/S%C3%BCr%C3%BCm-v2.0.3-0F766E.svg)](https://github.com/gokhantr/Stoll-Kalip-Editoru/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%20(x64)-1E3A5F.svg)](https://github.com/gokhantr/Stoll-Kalip-Editoru/releases/latest)
[![Lisans: MIT](https://img.shields.io/badge/Lisans-MIT-10B981.svg)](LICENSE)

[Türkçe](#türkçe) | [English](#english)

> **The English language support you've been waiting for is here!** (v1.1.7+)

---

## Türkçe

**Stoll Kalıp Editörü**, düz örme (triko) makineleri için geliştirilmiş, **Stoll M1plus** `.shp` (İlmek) ve `.shv` (mm) kalıp dosyalarını herhangi bir lisans/dongle bağımlılığı olmadan yerel olarak açabilen, sıfırdan oluşturup düzenleyebilen, açık kaynaklı ve taşınabilir (tek `.exe`) bir Windows masaüstü kalıp editörüdür.

Triko desinatörlerinin ve teknik personelinin günlük kalıp hazırlama, reglan/yaka kavisi hesaplama, ölçü revizyonu ve format dönüştürme işlerini hızlandırmak için **Gökhan Yücel** tarafından geliştirilmiştir.

### Tanıtım Videosu

[![Stoll Kalıp Editörü — Tanıtım Videosu](https://img.youtube.com/vi/9A0cwahFotU/maxresdefault.jpg)](https://www.youtube.com/watch?v=9A0cwahFotU)

- 🎬 **[YouTube'da İzle (16:9 Detaylı Tanıtım)](https://www.youtube.com/watch?v=9A0cwahFotU)** · 📱 **[YouTube Shorts (Dikey Özet)](https://youtube.com/shorts/tufg4BkKEpQ)**

### İndirme ve Kurulum

Kurulum gerektirmez, harici DLL istemez:

- **[En Son Sürümü İndir — Stoll Kalıp Editörü (GitHub Releases)](https://github.com/gokhantr/Stoll-Kalip-Editoru/releases/latest)**

İndirdiğiniz `Stoll_Kalip_Editoru.exe` dosyasını doğrudan çalıştırabilirsiniz.

### Ekran Görüntüleri

**Modern Stüdyo Teması — Ana Kalıp Editörü ve Canlı Çizim**
![Modern Stüdyo Ana Ekran](docs/screenshots/modern-ana-ekran.png)

**Klasik Stoll M1plus Teması — Tek Tıkla Alışılmış Stoll Renkleri**
![Klasik Stoll Ana Ekran](docs/screenshots/klasik-ana-ekran.png)

**Bağımsız Çizgi & Form Editörü — Hazır Kavisler, Serbest Kontrol Noktaları ve Basamak Tablosu**
![Çizgi ve Form Editörü](docs/screenshots/%C3%A7izgi-form-editoru.png)

**Kalıp Karşılaştırma Modu (Hayalet) — Çoklu Beden ve Satır Fark Analizi**
![Kalıp Karşılaştırma Modu](docs/screenshots/karsilastirma.png)

### Birlikte Geliştirelim

Bu proje üzerinde büyük bir emek vardır ve triko desinatörlerinin günlük işlerini ciddi anlamda kolaylaştırmak için düzenli olarak güncellenip yeni özellikler kazanmaya devam edecektir. Özellikle kişisel bir marka adı kullanmadan doğrudan **"Stoll Kalıp Editörü"** adıyla yayınlanmasının sebebi tek amacımızın meslektaşların işini kolaylaştırmak olmasıdır. Projeyi ayrı kopyalara bölüp parçalamak yerine **Issue** ve **Pull Request**'lerle tek çatı altında hep birlikte geliştirmemiz herkes için en yararlısı olacaktır.

### Program Ne İşe Yarar?

- M1plus yüklü olmayan bilgisayarlarda bile `.shp` ve `.shv` form kalıplarını birebir uyumlu şekilde görüntüler, düzenler ve kaydeder.
- Yeni kesim elemanları (`Ana Kesim`, `Yaka Kesimi`, `Delik`, `Tiktak`, `Açıklık`, `Pens`, `Remayözleme`, `Kenar Düzeltme`) oluşturur; sol/sağ çizgileri, fonksiyon özelliklerini ve işaretleme noktalarını yönetir.
- Birden fazla kalıbı tek pencerede açabilir (`Pencere` menüsü / `Ctrl+Tab`) ve **Kalıp Karşılaştırma Modu (Hayalet)** ile beden/ölçü farklarını üst üste inceleyebilirsiniz.
- İlmek / sıra yoğunluğuna göre otomatik ölçü ve format (`İlmek` ↔ `Basamak`) hesaplamaları yapar.
- M1plus kurulu bilgisayarlarda ise tek tıkla **M1plus'ın varsayılan kalıp editörü (`K` tuşu)** olarak çalışabilir; istendiğinde aynı yerden orijinal Stoll editörüne geri dönülebilir.

### Orijinal Stoll Kalıp Editöründen Farkları ve Öne Çıkan Özellikler

| Özellik / İş Akışı | Orijinal Stoll Editörü | Stoll Kalıp Editörü |
| :--- | :--- | :--- |
| **Çalışma Ortamı** | M1plus kurulumu ve lisansı gerektirir | Kurulumsuz tek `.exe`, lisanssız her bilgisayarda çalışır |
| **Kalıp Karşılaştırma** | Aynı anda tek kalıp görünür | **Hayalet Karşılaştırma Modu** ile birden fazla bedeni üst üste koyup en/boy ve satır farklarını canlı gösterir |
| **Çoklu Kalıp** | Her dosya ayrı pencerede açılır | Gezgin'den seçilen birden fazla kalıp tek pencerede açılır (`Pencere` menüsü / `Ctrl+Tab`) |
| **M1plus Modül Sürükle-Bırak** | Sadece kendi iç penceresi | M1plus Modül Gezgini'nden sürüklenen modülleri (yerel modüller dâhil) doğrudan özellikler penceresine bırakır |
| **Kavis & Reglan Hesabı** | Temel kavis seçenekleri | `Doğru`, `J` (4 şiddet: Yumuşak–Çok Derin), `Ters J`, `S-Eğrisi`, `Çift May` / `Sol/Sağ Kayık` |
| **Akıllı Min May** | Sınır dışı adımlarda elle düzenleme gerekir | Ana formu bozmadan en uygun yakın komşudan otomatik dengeler |
| **Grafikten Kavis Düzenleme** | Tablo değerleri üzerinden düzenlenir | Önizleme çizgisine sağ tıkla nokta ekleyip sürükleyerek (`PCHIP`) özel kavis |
| **Toplam Boy / En Hesabı** | Satırlar üzerinden tek tek değiştirilir | Tablo başlığındaki toplam **Boy / En** kutularını değiştirerek eğriyi anında yeniden hesaplar |
| **Canlı Ölçüm (`+` Cetvel)** | Çizgi editörü açıkken kısıtlıdır | Bağımsız OS penceresi olan Çizgi Editörü açıkken ana çizimde `+` cetveli, zoom ve pan |
| **Taşıma & Eksen Kilidi** | Serbest nokta hareketi | Varsayılan **Eksen Kilidi** (`Shift` ile serbest) + sağ tık **Taşı** modunda yön tuşlarıyla `±1` (`Shift: ±10`) hassas taşıma |
| **Dış Veri Aktarımı** | Yalnızca kendi formatları | `.dxf`, `.csv` / `.tsv` içe ve dışa aktarım + tam `.shp` / `.shv` uyumu |
| **M1plus Entegrasyonu** | Yalnızca kendi editörünü açar | Sürüm-bağımsız otomatik algılama, tek tıkla varsayılan editör (`K` tuşu) ve `defaultform_user.shp` 1:1 şablon eşitleme |
| **Doubling Kontrolü** | Sınırlı standart yerleşim | **Sıralı dabling** (`Önce sağ, sonra sol`), **Eşit şekilde yay**, **Rapor en katı** (`Otomatik` / `Tek` / `Çift` / `3'ün katı`), **Jakar kırma** (`1'li` / `2'li` / `3'lü`), **Yerleşimi kaydır**, **Sol/Sağ kenar boşluğu** ve mekik tokatlamasını önleyen otomatik kenar temizliği |
| **Kalıptan NP / NPJ Açıklaması** | Sadece sayısal değer | Ön/Arka NP için ayrı açıklama kutuları (`FF - Açıklama` olarak M1plus'a aktarılır, aynı NP satırları otomatik güncellenir) |
| **Satır Özellik Kopyalama** | Tek tek düzenleme | Yenilenen **Özellikleri Başka Çizgiden Al** penceresi: çoklu seçim, **Kenar düzeltme** sütunu ve sağ tıkta **Yapıştır / Temizle** alt menüleri |

### v2.0.3 Yenilikleri

- **Orta dabling boşluğu (`Orta`):** Dabling paneline `Sol` ve `Sağ` yanına **`Orta`** alanı eklendi; merkez ekseni etrafında girilen toplam iğne sayısı kadar boşluk bırakır (ör. `20` = `10` sol + `10` sağ). Çift ve tek taraflı dablingde çalışır, mevcut açıklık yeterliyse ek boşluk açmaz.
- **Yönergeler kalıpla kaydediliyor:** Satır bazlı `Reglan`, `Artırma` ve `Boy` değerleri eski Stoll ile aynı şekilde kalıba kaydedilir ve geri açıldığında korunur.
- **Güncel modül isimleri:** Açılır listelerde (özellikle Kenar düzeltme, Başlama ve Bitiş) eski sürümler yerine artık en güncel modül adları listelenir.
- **İşaret tutarlılığı:** `+: Artır, -: Reglan` modunda sol çizgilerin işareti Çizgi editörü ve sürükleme göstergelerinde de ana tabloyla aynı görünür.

### v2.0.2 Yenilikleri

- **Son çalışılan kalıp klasörü M1plus ile eşitlendi:** Kalıp editöründe bir kalıp açıp kaydettiğinizde, M1plus'ta **`Alt+F2`** ile kalıp çağırırken doğrudan en son çalıştığınız modelin klasörü açılır. Birden fazla M1plus sürümü kurulu olan bilgisayarlarda mevcut tüm sürümler aynı klasöre güncellenir.
- **Tutarlı `Aç` / `F12` dosya pencereleri:** `Aç`, `F12 (Farklı Kaydet)`, `Format Dönüştür`, `Karşılaştır`, `CSV` ve `DXF` pencereleri artık M1plus ve editörde en son çalışılan kalıp klasöründen açılır; yanlış modelin klasöründe işlem yapma riski ortadan kalkar.

### v2.0.1 Yenilikleri

- **Sıralı dabling (`Önce sağ taraf, sonra sol`):** Her iki tarafta dabling olan satırlarda tek bir onay kutusuyla patlatma sırasında sağ ve sol otomatik ayrılır; önce sağ taraf altta tamamlanır, ardından sol taraf üstte devam eder (örgü satırındaysa önce örgü örülür, boş satırdaysa doğrudan transfer başlar). Desen Sıraları görünümünde tek grupta kapanır.
- **Varsayılan dabling ayarları (`Ayarlar → Tablo & Şablon`):** Yeni `Reglan M` satırları için **Rapor en katı**, **Eşit şekilde yay** ve **Sıralı dabling** varsayılanları kaydedilebilir; mevcut kalıplardaki satırlara dokunulmaz.
- **Çoklu M1plus sürümü ve eklenti düzeltmeleri:** Birden fazla M1plus sürümü yüklüyken Ayarlar penceresindeki kayma ve tek sürüm aktifken çıkan gereksiz uyarılar giderildi; eklenti kullanılmadan `Otomatik` modda engelsiz çalışma sağlandı.
- **Arayüz iyileştirmeleri:** Fonksiyon, modal ve uyarı pencereleri yalnızca üst başlık çubuğundan taşınır; Ayarlar'da **Kapat** butonu sabitlendi; dabling paneline ikonlar ve daha net aralıklar eklendi; **Genel** sekmesinde NP/genişlik kutuları `Backspace`/`Delete` ile kolayca temizlenebilir; gereksiz **Yardım** butonları kaldırıldı ve yeni mesajların İngilizce çevirileri tamamlandı.

### v2.0.0 Yenilikleri (İsteğe Bağlı M1plus Eklentisi ve Kolaylıklar)

- **Gelişmiş Doubling Yerleşimi:**
  - **Eşit şekilde yay:** İkonları tek veya çift taraflı parçanın kendi alanına (orta birleşim dahil) dengeli dağıtır; tek taraflı yığılma olmaz. Kapalıyken artan boşluklar kenarlara verilir.
  - **Rapor en katı:** Aralıkları orta birleşim dahil **Otomatik**, **Tek katı (3, 5, 7...)**, **Çift katı (2, 4, 6...)** veya **3'ün katı (3, 6, 9...)** olacak şekilde hizalar.
  - **Jakar kırma:** Doğrudan kalıptan **Otomatik (1'li)**, **2'li (adet/2)** ve **3'lü (adet/3)** jakar seçimi.
  - **Yerleşimi kaydır & Sol/Sağ kenar boşluğu:** İkonları iğne bazında kaydırma ve pat/bant bölgelerini korumak için sol ve sağdan ayrı boşluk bırakma.
  - **Mekik tokatlaması için kenar temizliği:** Doubling kenarlarında şekil dışına taşan kısımlar patlatma sırasında otomatik temizlenir.
- **Kalıptan NP / NPJ İlmek Uzunluğu Açıklaması:** Ön ve arka NP kutularına girilen açıklamalar (Türkçe karakterler otomatik uyarlanır) M1plus ilmek uzunluğu tablosuna **`FF - Açıklama`** olarak yerleşir; aynı NP değiştiğinde ilgili tüm satırlar güncellenir.
- **Kenar Düzeltme ve Satır Özellik Kopyalama:** **Özellikleri Başka Çizgiden Al** penceresinde büyütülebilir düzen, ayarlanabilir sütunlar, `Ctrl`/sürükleme ile çoklu seçim ve sağ tıkta ikonlu **Yapıştır / Temizle** (`Fonksiyon`, `İlmek uzunluğu`, `Kenar düzeltme`, `Açıklama`, `Tümü`; `Temizle` aktif şablon ayarlarına döndürür).
- **Ek Kolaylıklar:** Sintral çıktısında **111. satıra otomatik `C`** desteği; varsayılan editör atandığında M1plus eklentisinin birlikte etkinleşmesi ve orijinale dönüldüğünde tüm dosyaların güvenle eski hâline alınması.

> **Eklenti Notu:** İsteğe bağlı M1plus eklentisi **M1plus 8.0.010** ve **M1plus 8.0.022** sürümlerini destekler. Diğer sürümlerde dosyalara dokunulmaz, bağımsız kalıp editörü özellikleri sorunsuz çalışır.

#### Günlük İş Akışını Hızlandıran Diğer Detaylar
- **M1plus Varsayılan Editör Entegrasyonu:** İlk açılış penceresinden veya **Kalıp Ayarları**'ndan tek tıkla M1plus'ın varsayılan editörü yapılabilir. Yeni bir sürüm indirildiğinde M1plus içindeki kopyayı **Kalıp Ayarları → Kopyayı Güncelle** ile kolayca güncelleyebilir; **Orijinal Stoll Editörüne Dön** butonuyla her zaman eski editöre dönebilirsiniz.
- **Tablo & Görünüm Kontrolleri:** Çoklu satır seçimi, sağ tık **Simetrik Yapıştır**, `Görünüm` menüsünden veya `Ctrl + Mouse Tekerleği` ile satır yüksekliği ayarlama desteği.
- **Tam Kayıpsız & Atomik `.shp` / `.shv` Kayıt:** UTF-16LE OLE2 Compound File Binary (CFB v3) yapısını korur; ağ veya USB kopmasında dosyayı bozmayan güvenli atomik kayıt yapar.
- **Klavye Dostu Kullanım:** Değişiklik sonrası çıkış onayında **Evet** varsayılan seçilidir (`Enter`/`Space` ile kaydedip çıkar); tüm uyarı ve ayar pencereleri `Esc` tuşuyla kapanır.
- **Hızlı Değer Girişi:** Üst şeritten canlı `Yönergeler` (`Reglan`, `Artırma`, `Boy`), tüm açılır listelerde fare tekerleği desteği, modül asansöründe seçili modüle otomatik odaklanma ve ortalanmış `+ Satır Ekle | + Bitiş Çizgisi Ekle` çubuğu.
- **Otomatik Güncelleme Denetimi:** Açılışta arka planda (ve `? -> Hakkında & Güncellemeler` menüsünden manuel olarak) yeni GitHub sürümlerini kontrol eder.

### Sık Sorulanlar (SSS)

- **Windows Defender / SmartScreen uyarısı çıkarsa ne yapmalıyım?**
  Açık kaynaklı bağımsız bir `.exe` olduğu için Windows ilk çalıştırmada *"Windows kişisel bilgisayarınızı korudu"* uyarısı gösterebilir. **Ek bilgi → Yine de çalıştır** diyerek güvenle açabilirsiniz; tüm kaynak kod bu depoda herkese açıktır ve release dosyaları doğrudan GitHub Actions tarafından derlenir.
- **Orijinal Stoll editörüne nasıl geri dönerim?**
  Program içinden **Kalıp Ayarları → Orijinal Stoll Editörüne Dön** butonuna tıklamanız yeterlidir. İlk kurulumda otomatik yedeklenen `vecformeditor_orj.exe` anında geri yüklenir.
- **Hangi Stoll M1plus sürümlerini destekliyor?**
  Bağımsız kalıp editörü sürüm bağımsızdır; bilgisayarda kurulu olan tüm M1plus sürümlerini (`7.x`, `8.0.010`, `8.0.022`, `9.x` vb.) dinamik olarak algılar ve M1plus kurulu olmayan bilgisayarlarda da çalışır. İsteğe bağlı M1plus eklentisi ise **M1plus 8.0.010** ve **M1plus 8.0.022** sürümlerini destekler.

### Gizlilik

Kalıp dosyalarınız, dosya adlarınız, bilgisayar/kullanıcı adınız veya IP adresiniz hiçbir şekilde toplanmaz, saklanmaz ve paylaşılmaz. Uygulama yalnızca:
- Güncelleme kontrolü için GitHub Releases API'sine okuma isteği gönderir.
- İsteğe bağlı olarak günde en fazla 1 kez anonim kullanım özeti (sürüm numarası ve ülke/şehir düzeyi) iletir (`? -> Hakkında & Güncellemeler` penceresinden tek tıkla kapatılabilir).

### Lisans ve Kullanım Koşulları (MIT)

Bu proje **[MIT Lisansı](LICENSE)** altında tamamen açık kaynaklıdır.

- **Özgür Kullanım:** İsteyen herkes (bireysel veya ticari amaçla) programı ücretsiz olarak kullanabilir, kaynak kodunu inceleyebilir, değiştirebilir, kendi projesine uyarlayabilir ve dağıtabilir.
- **Kaynak Gösterme Şartı:** Yalnızca yazılımın orijinal telif hakkı bildirimini (`Copyright (c) 2026 Gökhan` / **Gökhan Yücel** — [Stoll-Kalip-Editoru](https://github.com/gokhantr/Stoll-Kalip-Editoru)) ve [MIT Lisans metnini](LICENSE) kaynak göstererek korumanız yeterlidir.

---

## English

**Stoll Kalıp Editörü** is an open-source, portable (single `.exe`) Windows desktop knitting shape editor for **Stoll M1plus** `.shp` (stitches) and `.shv` (mm) pattern files—working completely offline without requiring an M1plus installation or license dongle.

Created by **Gökhan Yücel** to make flat-knitting designers' and technicians' daily shaping, raglan/neckline curve calculation, grading revision, and format conversion workflows dramatically faster.

### Demo Video

[![Stoll Kalıp Editörü — Demo Video](https://img.youtube.com/vi/9A0cwahFotU/maxresdefault.jpg)](https://www.youtube.com/watch?v=9A0cwahFotU)

- 🎬 **[Watch on YouTube (16:9 Full Demo)](https://www.youtube.com/watch?v=9A0cwahFotU)** · 📱 **[YouTube Shorts (Vertical Overview)](https://youtube.com/shorts/tufg4BkKEpQ)**

### Download & Run

No installation or external DLLs required:

- **[Download Latest Release — Stoll Kalıp Editörü (GitHub Releases)](https://github.com/gokhantr/Stoll-Kalip-Editoru/releases/latest)**

Simply download `Stoll_Kalip_Editoru.exe` and run it directly.

### Screenshots

**Modern Studio Theme — Main Shape Editor & Live CAD Preview**
![Modern Studio Main Editor](docs/screenshots/modern-ana-ekran.png)

**Classic Stoll M1plus Theme — One-Click Traditional Stoll Colors**
![Classic Stoll Main Editor](docs/screenshots/klasik-ana-ekran.png)

**Standalone Curve Editor — Preset Curves, Interactive Control Points & Step Table**
![Curve Editor](docs/screenshots/%C3%A7izgi-form-editoru.png)

**Ghost Compare Mode — Multi-Size Overlay & Per-Row Grading Diffs**
![Compare Mode](docs/screenshots/karsilastirma.png)

### Let's Build It Together

Significant effort has gone into building this tool, and it will continue to receive regular updates and new capabilities to make knitwear pattern designers' lives easier. It is intentionally released without personal branding simply as **"Stoll Kalıp Editörü"** because our sole goal is helping colleagues across the industry. Instead of fragmenting or cloning the project separately, contributing together through **Issues** and **Pull Requests** in this repository benefits everyone most.

### What Does It Do?

- Opens, creates, edits, and saves `.shp` and `.shv` shape files with 1:1 M1plus compatibility even on PCs without M1plus installed.
- Creates and manages pattern elements (`Main Cut`, `Neckline`, `Hole`, `Pin/Tuck`, `Slit`, `Dart`, `Linking`, `Edge Correction`), left/right shaping lines, line functions, and markers.
- Opens multiple patterns in one window (`Window` menu / `Ctrl+Tab`) and compares sizes side-by-side via **Ghost Compare Mode**.
- Automatically calculates stitch/course gauge conversions and `Stitches` ↔ `Steps` format changes.
- On machines with M1plus installed, it can be set as the **default M1plus shape editor (`K` shortcut)** with one click and reverted back to the original Stoll editor at any time.

### Key Differences vs. Original Stoll Editor

| Feature / Workflow | Original Stoll Editor | Stoll Kalıp Editörü |
| :--- | :--- | :--- |
| **Environment** | Requires M1plus installation & license | Standalone single `.exe`, works on any Windows PC without a license |
| **Pattern Comparison** | Single pattern at a time | **Ghost Compare Mode** overlays multiple sizes with live width/height & per-row diff cards |
| **Multi-Pattern Workflow** | Separate windows per file | Multi-selected files open in a single window (`Window` menu / `Ctrl+Tab`) |
| **M1plus Drag & Drop** | Internal only | Drag modules directly from M1plus Module Explorer (including local modules) into Line Properties |
| **Curve & Raglan Calculation** | Basic curve tools | `Line`, `J` (4 intensities: Soft–Extra Deep), `Reverse J`, `S-Curve`, `Double Stitch` / `Left/Right Offset` |
| **Smart Min Stitch Balancing** | Manual step adjustments needed | Automatically balances sub-minimum steps from optimal neighbors while preserving the overall silhouette |
| **Interactive Graph Control Points** | Edited via numeric table values | Right-click the curve preview to add/delete and drag control points (`PCHIP` monotonic spline) |
| **Recalculate from Total Height / Width** | Edited row by row | Click total **Height / Width** in the table header to recalculate the entire curve immediately |
| **Live Ruler (`+` Crosshair)** | Limited while line editor is open | Standalone OS Curve Editor window with live `+` ruler, zoom & pan on the main canvas |
| **Moving & Axis Lock** | Free point movement | Default horizontal/vertical **Axis Lock** (`Shift` for free) + arrow-key nudging `±1` (`Shift: ±10`) in Move mode |
| **External Data Exchange** | Native formats only | `.dxf` and `.csv` / `.tsv` import & export plus lossless atomic `.shp` / `.shv` support |
| **M1plus Integration** | Opens only the built-in editor | Version-independent auto-discovery, one-click default editor (`K` key) & 1:1 `defaultform_user.shp` sync |
| **Doubling Control** | Basic standard placement | **Sequential doubling** (`Right first, then left`), **Equal spread**, **Repeat multiple** (`Auto` / `Odd` / `Even` / `Multiple of 3`), **Jacquard split** (`1x` / `2x` / `3x`), **Shift placement**, **Left/Right edge margins**, and automatic edge cleanup to prevent yarn-carrier slap |
| **Shape NP / NPJ Descriptions** | Numeric value only | Separate Front/Back NP description boxes (imported into M1plus as `FF - Description`; editing a shared NP updates all matching lines) |
| **Row Property Copying** | Manual row-by-row editing | Redesigned **Copy Properties from Another Line** dialog with multi-select, **Edge correction** column, and right-click **Paste / Clear** submenus |

### What's New in v2.0.3

- **Center doubling gap (`Center`):** Added a **`Center`** field next to `Left` and `Right` to leave the entered total needles empty around the center axis (e.g. `20` = `10` left + `10` right) on both dual- and single-sided doubling.
- **Persistent row directives:** `Narrowing`, `Widening`, and `Height` directives are now saved in the `.shp` file matching original Stoll behavior.
- **Latest module names:** Dropdowns (notably Fade-out, Start, and End) now show the newest active module names.
- **Consistent signs:** Left-side widths in `+: Widen, -: Narrow` mode now match the main table across the Curve editor and drag labels.

### What's New in v2.0.2

- **Synced last-used shape folder with M1plus:** Opening or saving a shape in the editor now updates the last-used folder so pressing **`Alt+F2`** in M1plus opens the exact model folder you worked on last. When multiple M1plus versions are installed, all existing versions stay in sync.
- **Consistent `Open` / `F12` dialogs:** `Open`, `F12 (Save As)`, `Convert Format`, `Compare`, `CSV`, and `DXF` dialogs now all start in the last-used shape folder shared with M1plus, preventing accidental edits in the wrong model folder.

### What's New in v2.0.1

- **Sequential doubling (`Right side first, then left`):** Single checkbox splits dual-sided doubling during explode so the right side finishes below before the left side continues above (knits first on a knit row, starts transferring immediately on a blank row), collapsing cleanly into one group in Pattern Rows view.
- **Default doubling settings (`Settings → Table & Template`):** Save persistent **Repeat multiple**, **Spread evenly**, and **Sequential doubling** defaults for new `Narrowing M` lines without altering existing `.shp` files.
- **Multi-version M1plus & add-on fixes:** Fixed Settings scrolling/jumping when multiple M1plus versions are installed, stopped unnecessary add-on prompts when one version is already active or in `Auto` mode, and added clearer TR/EN diagnostics.
- **UI & workflow polish:** Function, modal, and warning windows now drag strictly by the titlebar; pinned the Settings **Close** button; improved doubling panel spacing and icons; enabled quick `Backspace`/`Delete` clearing on `General` tab NP/width fields; removed redundant **Help** buttons; completed English translations for new messages.

### What's New in v2.0.0 (Optional M1plus Add-on & Workflow)

- **Advanced Doubling Controls:**
  - **Equal spread:** Evenly distributes icons across single- or double-sided shapes (including the center seam) without piling up on one side. When disabled, leftover space goes to the outer edges.
  - **Repeat multiple:** Aligns intervals—including across the center seam—to **Auto**, **Odd (3, 5, 7...)**, **Even (2, 4, 6...)**, or **Multiple of 3 (3, 6, 9...)**.
  - **Jacquard split:** Choose **Auto (1x)**, **2x (count/2)**, or **3x (count/3)** directly from the shape.
  - **Shift placement & Left/Right edge margins:** Shift icons by needle count and keep side plackets/bands clear with independent left and right margins.
  - **Automatic edge cleanup for carrier slap:** Automatically trims doubling edges extending outside the shape during explode so yarn carriers clear cleanly.
- **Shape-Driven NP / NPJ Stitch Length Descriptions:** Front and back NP descriptions (automatically normalized for machine compatibility) are placed into M1plus as **`FF - Description`**; changing a shared NP value or name updates every row using that NP.
- **Edge Correction & Line Property Copying:** Resizable **Copy Properties from Another Line** window with adjustable columns, `Ctrl`/drag multi-select, and right-click **Paste / Clear** submenus (`Function`, `Stitch length`, `Edge correction`, `Description`, `All`; `Clear` restores the active preset defaults).
- **Additional Improvements:** Automatic **`C` on Sintral line 111**, plus one-click add-on activation alongside default-editor setup and safe full restore when reverting to the original Stoll editor.

> **Add-on Note:** The optional M1plus add-on supports **M1plus 8.0.010** and **M1plus 8.0.022**. On other versions, M1plus files are left untouched and all standalone editor features work normally.

### Frequently Asked Questions (FAQ)

- **Windows Defender / SmartScreen shows a warning — is it safe?**
  Because this is an independent open-source `.exe`, Windows may show *"Windows protected your PC"* on first launch. Click **More info → Run anyway**; all source code is public here and official binaries are built directly by GitHub Actions.
- **How do I restore the original Stoll editor?**
  Open **Kalıp Ayarları (Settings) → Orijinal Stoll Editörüne Dön** to immediately restore the automatically backed-up `vecformeditor_orj.exe`.
- **Which Stoll M1plus versions are supported?**
  The standalone editor is version-independent—dynamically detecting installed M1plus versions (`7.x`, `8.0.010`, `8.0.022`, `9.x`, etc.) and running completely standalone without M1plus. The optional M1plus add-on supports **M1plus 8.0.010** and **M1plus 8.0.022**.

### Privacy

Your pattern files, file names, computer/user names, and IP addresses are never collected, stored, or shared. Network access is strictly limited to:
- Checking the GitHub Releases API for updates.
- An optional, once-per-day anonymous usage ping (version number and country/city level only), which can be disabled in `? -> Hakkında & Güncellemeler`.

### License & Attribution (MIT)

This project is open source under the **[MIT License](LICENSE)**.

Anyone is free to use (including commercially), inspect, modify, and distribute this software, provided that the original copyright notice (`Copyright (c) 2026 Gökhan` / **Gökhan Yücel** — [Stoll-Kalip-Editoru](https://github.com/gokhantr/Stoll-Kalip-Editoru)) and the [MIT License](LICENSE) text are preserved as attribution.

