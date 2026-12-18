# ESP32 DevKit V1 • 8 × MG995

**5 V / 3 A ile sınırlı yük denemesi için prototip.** Sekiz servonun yük altında eşzamanlı çalışması için güç kapasitesi yetersiz. Bu kartta akım sınırlayıcı, kanal kapatma, sigorta, ters polarite koruması ve USB besleme ayırıcı yok. Akım sınırlamalı regüle bir kaynak kullanın. Daha yüksek akımlı kaynağa geçmeden önce dağıtım, bakır, kablo, koruma ve ısınmayı yeniden değerlendirin.

## Bağlantılar

PCB üstten görünürken anten yukarıda ve USB aşağıda olmalı. ESP32'nin sol alt VIN pini IN1 üzerindeki +5 V'a, iki GND pini ortak toprağa bağlı. 3V3 pini taşıyıcı kartta boş. Servo akımı ESP32 regülatöründen geçmez. USB ile 5 V girişini birlikte kullanmayın. USB'den servo beslemeyin. İlk programlamayı servolar ve IN1 bağlı değilken yapın.

| İşaret | İşlev | Bağlantı |
|---|---|---|
| IN1 | Tek besleme | Solda +5 V, sağda GND. 1,8 mm delikler |
| S1–S4 | Üstten alta GPIO32, 33, 25, 26 | Soldan sağa GND, 5V, SIG |
| S5–S8 | Üstten alta GPIO23, 22, 21, 19 | Soldan sağa SIG, 5V, GND |
| J1 | 3,3 V TTL UART2 | Soldan sağa RX GPIO16, TX GPIO17, GND |
| D1–D3 | GPIO27, 14, 13 | HIGH ile yanar. Her LED'in katodu solda |
| C1 | 1000 µF, 10 V | Sağ uç +5 V, sol uç GND |

Her servo için üç kablo doğrudan 1,5 mm kaplamalı deliklere lehimlenir. Pad çapı 3,4 mm, merkez aralığı 5 mm. Kablo çapını ve polariteyi doğrulayın. Kabloları çekmeye karşı kasaya sabitleyin. S1–S8, J1 ve IN1 satın alınan konnektörler olmadığı için BOM'da yer almıyor.

Karşı cihazın TX ucunu J1 RX'e, RX ucunu J1 TX'e, şasesini GND'ye bağlayın. 5 V TTL veya RS-232 bağlamayın. J1'de besleme pini yok. [DevKit V1 pin dizilimi ve VIN](https://olerast.com/en/tools/pinout/esp32-doit-devkit-v1) ile [ESP32 GPIO işlevleri](https://randomnerdtutorials.com/esp32-pinout-reference-gpios/) esas alındı.

## Güç hesabı

- 5 V × 3 A = 15 W. ESP32 kartına 0,50 A tasarım payı, LED'lere yaklaşık 7,5 mA ayrılırsa servoların toplam payı 2,49 A, eşit dağılımda kanal başına yaklaşık 312 mA. Bu bir bütçedir. Kart bu akımı sınırlamaz. [Espressif besleme önerisi](https://docs.espressif.com/projects/esp-hardware-design-guidelines/en/latest/esp32/schematic-checklist.html) ESP32'nin 3,3 V hattı için en az 500 mA kapasite belirtir. VIN akımı ayrıca ölçülmeli.
- [MG995 verileri](https://servodatabase.com/servo/towerpro/mg995) ve [ikinci ürün kaydı](https://www.filotronix.com/servo-motor/687-mg995-towerpro-servo.html) farklı yük koşullarına işaret ediyor. 4,8 V referansıyla yüksüz harekette 8 × 0,17 ≈ 1,36 A, sıkışmada 8 × (1–1,2) ≈ 8–9,6 A. Kart payıyla yaklaşık 8,5–10,1 A. Gerçek 5 V akımı model, yük ve örneğe bağlıdır. Bu değerler garanti edilen üst sınır değildir. Sırayla hareket ettirmek tutma akımını veya sıkışmayı ortadan kaldırmaz.
- [Bivar SM0805HCL](https://datasheet.lcsc.com/datasheet/pdf/4056aaecd66630c9988cfe26bb8932fc.pdf?productCode=C5342090) için yaklaşık 1,9 V ileri gerilim varsayımıyla R9–R11 akımı (3,3 − 1,9) / 560 ≈ 2,5 mA, direnç kaybı yaklaşık 3,5 mW. R1–R8 aynı 560 Ω değerinde seri sinyal dirençleridir. Seviye dönüştürmez, motor akımını sınırlamaz. MG995 girişinin 3,3 V darbeleri kablo sonunda kabul ettiğini deneyerek doğrulayın.
- [Panasonic EEUFR1A102B](https://na.industrial.panasonic.com/products/capacitors/aluminum-electrolytic-capacitors/aluminum-electrolytic-capacitors-radial-lead-type/series/83367/model/83607) 10 mm çaplı, 5 mm bacak aralıklı, 16 mm yüksekliğinde. 1000 µF ideal kapasite 1 A açıkta 0,2 V düşüşe yalnızca C × ΔV / I = 0,2 ms dayanır. Kablo ve ESR kayıpları eklenir. Kondansatör sürekli akım açığını karşılamaz.
- İki katmanlı kartta ana 5 V ve GND yolları 3 mm, ESP32 besleme kolları 1 mm, sinyaller 0,25 mm. Örnek olarak 35 µm bakır ve 20 °C'de 100 mm uzunluğunda 3 mm yol için R ≈ 0,0172 × 0,1 / (3 × 0,035) = 0,0164 Ω. 3 A akımda tek yönde 49 mV, aynı uzunlukta dönüşle yaklaşık 98 mV düşüş olur. Kablo ve bağlantılar hariçtir. Isıl test yapılmadı.

## Üretim öncesi

1. olcu-1-1.svg dosyasını A4'te %100 ölçekle yazdırın. 50 mm çizgiyi ölçüp 30 pinin tümünü karşılaştırın. Varsayılan sıra aralığı 25,40 mm, sıra içi adım 2,54 mm, delik 1,1 mm. 22,86 mm kart uymaz. Üstteki anten çıkıntısını, USB erişimini, C1 yüksekliğini ve lehim tarafı boşluğunu kontrol edin. Montaj vidası deliği yok.
2. [EasyEDA Standard](https://easyeda.com/editor) içinde pcb.json ve schematic.json dosyalarını EasyEDA kaynağı olarak ayrı ayrı açın. Alt GND dolgusunu Shift+B ile yenileyin. Anten boşluğunu ve özel ayak izlerini kontrol edip DRC çalıştırın. Şemadan PCB'ye güncellemeden önce özel paketlerin eşleştiğini doğrulayın. Kullanılmayan 14 U1 pini açık bırakıldı.
3. Enerjisizken +5 V ile GND arasında kısa devre olmadığını ve polariteleri doğrulayın. İlk açılışta servo bağlamayın. 5 V ve 3,3 V hatlarını ölçün. Enerjiyi kesip önce tek yüksüz servo ekleyin. Akımı ve en uzak servo ucundaki gerilimi kalkışta da izleyin. Akım sınırına gelirse, servo beslemesi 4,8 V altına inerse veya ESP32 yeniden başlarsa testi durdurun. Servoyu bilerek sıkıştırmayın.

## Doğrulama

Yerel pcb_ai kopyası, bu bağlantı düzenine özgü bir Rust yerleşim şablonu ve güç yolları kullanır. Sinyalleri A* yönlendirir. DevKit için 29 × 39 mm yerleşim alanı pin bölgesini temsil eder. Kartın dış zarfını ve anten taşmasını mekanik olarak doğrulamaz. Orijinal sunucuda dört parça vardır. Ek tanımlar yerel kopyadadır. WIRE ile başlayan adlar özel lehim padlerini belirtir.

Netlist, Rust DRC ve EasyEDA kaynak dosyalarındaki pin eşleşmeleri kontrol edildi. 26 ayak izi, 26 net, 89 pad, 75 bağlantılı pin ve 1 via var. Motor sadelik maliyeti 42,430. Düşük değer daha iyi. Puan bir akım, güvenlik veya üretim onayı değildir. EasyEDA editör DRC'si, fiziksel prototip, RF performansı ve ısı testi yapılmadı.
