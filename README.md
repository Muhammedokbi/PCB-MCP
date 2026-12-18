# PCB-MCP

Türkçe bir devre tarifini Codex veya Claude Desktop üzerinden düzenlenebilir EasyEDA Standard şeması ve PCB'sine dönüştüren yerel prototip. Dil modelinin görevi tarifi bağlantı listesine çevirmek. Rust motoru tek başına da aynı listeyi işleyebilir.

## İlk deneme

Bu proje için Codex'te yeni bir sohbet başlatın veya Claude Desktop'ı tamamen kapatıp yeniden açın. MCP sunucusunun adı `pcb_ai`. Şu isteği yazın.

> PCB-MCP ile bir CR2032 pil, bir buton ve sadece basıldığında yanan kırmızı LED içeren kart tasarla. pil-buton-led örneğini kullan, önizlemeyi göster ve dosyaları ver.

İstemci `devre_tasarla` aracına `{"ornek":"pil-buton-led"}` gönderir. Sonuçtaki `oturum_id` ile önizleme ve DRC araçları çağrılabilir. Her çağrı yeni bir çıktı dizini kullanır. Araçların kendisi ayrı bir model servisine bağlanmaz. Oturumlar bellekte kalır, süreç kapatılınca silinir.

### Komut satırı

Rust 2024 ve otomasyon için Python 3.11+ kullanılır. Windows'ta Visual Studio C++ Build Tools ve MSVC Rust ile test edildi. Bu klasörde MSVC derleyicisi seçildi. Yeni Windows kurulumunda gerekirse `rustup override set stable-msvc` kullanın.

```powershell
cargo build --workspace --release --locked
.\target\release\pcb-ai.exe demo
.\target\release\pcb-ai.exe design examples/pil-buton-led.json output/deneme rules.toml
.\target\release\pcb-ai.exe inspect output/deneme/pcb.json
.\target\release\pcb-ai.exe roundtrip output/deneme/pcb.json output/kopya.json
```

`demo` varsayılan olarak `output/pil-buton-led` içindeki yedi çıktıyı yeniler. Düzenlediğiniz kaynakları ayrı bir dizinde tutun. `roundtrip` Standard JSON belgelerinin bilinmeyen alanlarını ve şekil dizilerini korur. Mevcut bir EasyEDA kartını otomatik yeniden yönlendirme bu sürümde desteklenmez.

### MCP kurulumu

Windows'ta ilk kurulumda veya sunucu kodunu güncelledikten sonra `python scripts/configure.py` çalıştırın. Betik derlenmiş sunucuyu `local/bin` altına kopyalar. Codex proje yapılandırmasına ve mevcut Claude Desktop ayarlarına `pcb_ai` kaydını ekler. Claude dosyasında değişiklik öncesi aynı dizine tarih damgalı yedek alır. Farklı bir `pcb_ai` kaydını değiştirmez. İstemcileri yeniden başlatmak gerekebilir. Bağlantıyı kaldırmak için ilgili iki ayardan yalnızca bu sunucuyu kaldırın.

Diğer platformlarda komut `target/release/pcb-mcp`, sıralı argümanlar ise çıktı klasörü ve `rules.toml` dosyasının mutlak yollarıdır. Yerel stdio kullanılır.

## EasyEDA'da açma

1. [Standard editörde](https://easyeda.com/editor) **Dosya → Aç → EasyEDA** yolunu seçin. Önce `pcb.json` ve sonra `schematic.json` dosyasını içe aktarın.
2. PCB sekmesinde **Shift+B** ile GND dolgusunu oluşturun. **Tasarım → DRC Kontrol Et** komutunu çalıştırın. Tasarım yöneticisinde bileşenleri ve ağları yenileyin.
3. Şemadan güncelleme için iki belgeyi aynı projede kaydetmek gerekir. D1 özel ayak izidir. Gerekirse PCB'den kütüphaneyi çıkarın ve şemada `SM0805HCL_1A_2K` ile eşleyin. Değişiklikleri uygulamadan önce parça kimliklerini, polariteyi ve beklenmeyen silme veya eklemeleri kontrol edin.

18 Aralık 2026 tarihinde Standard 6.5.61 web editöründe [referans PCB](examples/verified/pcb.json) ve [şema](examples/verified/schematic.json) ayrı ayrı açıldı. Dört parça ve dört ağ görüldü. Yeniden dolgu sonrası PCB DRC 0 hata verdi. Rapor bu gözlemi sadece iki dosyanın da SHA-256 özeti eşleşirse gösterir. Canlı editör kontrolü otomatik çalıştırılmaz. Kayıtlı projede çift yönlü eşleme, üretim ve fiziksel çalışma denenmedi.

## Motor ve kapsam

- Yerel katalog `library/parts.json` içinde CR2032 yuvası, normalde açık buton, 560 Ω direnç ve kırmızı LED içerir. Pad satırları numara, X, Y, genişlik, yükseklik ve delik çapından oluşur. Ölçüler mm. D1 için 1 anot ve 2 katot, SW1 için 1–2 ve 3–4 eş uçlardır.
- İki katmanlı dikdörtgen kartta tek CR2032 beslemesi, üstte sabit yönlü parçalar ve en fazla 16 bileşen desteklenir. Satır başlangıcı bileşen sırasını izler. Esnek ölçü satırdan çıkarılır. Satır sığmazsa arama başlamadan hata döner. Mekanik ve elektriksel doğrulama katalogdaki örnek devre ailesiyle sınırlıdır.
- Tam sayı nanometre koordinatları, sabit tohumlu tavlama, Manhattan MST, yön bilgili A*, iki katman ve via, sıkışma maliyetiyle yeniden yönlendirme kullanılır. Şema, bağlantıları aynı adlı ağ etiketleriyle gösterir.
- Motorun D01–D10 kontrolleri izleri, yuvarlak delikli ve dikdörtgen SMD pad'leri, viaları, kart kenarlarını ve yerleşim alanlarını sınar. Açık devreler bakır teması üzerinden denetlenir. DRC'yi geçmeyen kart dışa aktarılmaz. Kontrol serigrafi, ısıl analiz, mekanik tolerans ve üretici onayını kapsamaz.
- Alt katman GND poligonunu EasyEDA doldurur. Motor açık netleri dolgu olmadan da bağlar. `ground_continuity_estimate` alt katmandaki erişilebilir alanı örnekler. `ground_bottom_fraction` yalnızca çizilmiş GND izlerinin alt katmandaki oranıdır. Örnek kartta bütün izler üsttedir.
- Kişisel profil için `python scripts/profile.py kart1.json kart2.json` ile genişlik, katman ve delik istatistiklerini alın. `output/profile.toml` en sık iki iz genişliğinden öneri çıkarır. Dosya varsa üzerine yazmaz. Gözden geçirdikten sonra `design` komutunun son argümanı olarak verin. Kullanıcı kartlarıyla ağırlık kalibrasyonu henüz yapılmadı.

## Araçlar

| İşlem | MCP araçları |
|---|---|
| Oturum ve katalog | `kart_olustur`, `kutuphane_ara` |
| Devre | `parca_ekle`, `net_bagla`, `netlist_dogrula` |
| Geometri | `yerlestir`, `yol_ciz` |
| Kontrol | `drc_calistir`, `puan_al`, `onizleme` |
| Teslim | `disa_aktar`, `devre_tasarla` |

Özel tasarımda `devre_tasarla` girdisi `devre` altında `components` ve `nets` ile isteğe bağlı `width_mm` ve `height_mm` içerir. CLI örneğinde ölçüler `board` altındadır. Adım adım araçlar tek tohumla, otomatik araç varsayılan olarak sekiz tohumla çalışır. Desteklenmeyen parça veya bağlantı için araç hata döndürür.

## Test

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --release --all-targets -- -D warnings
cargo test --workspace --release
python scripts/test_mcp.py
```

## Kaynaklar

**JLCEDA/EasyEDA Official Library** · [JLCEDA](https://lceda.cn/) · [EasyEDA](https://easyeda.com/). BT1, SW1 ve R1 paket kimlikleri ve boyutları bu kütüphane ile karşılaştırıldı. Semboller, çizgiler ve serigrafi bu projede oluşturuldu.

- [Standard kaynak biçimi](https://docs.easyeda.com/en/DocumentFormat/EasyEDA-Format-Standard/) ve [kılavuzdaki iki JSON örneği](https://docs.easyeda.com/en/DocumentFormat/1-Common-Information/)
- [Pil yuvası C964746](https://www.lcsc.com/product-detail/Battery-Connectors_MYOUNG_C964746.html), [buton teknik çizimi, sayfa 2](https://atta.szlcsc.com/upload/public/pdf/source/20251011/5D1D602034220B4A407D3A01D10A5F9D.pdf), [direnç C28636](https://www.lcsc.com/product-detail/C28636.html), [Bivar SM0805HCL teknik çizimi](https://datasheet.lcsc.com/datasheet/pdf/4056aaecd66630c9988cfe26bb8932fc.pdf?productCode=C5342090)

