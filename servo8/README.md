# Servo8 yerel pcb_ai sürümü

Bu alt klasör tek bir kart için ayrılmış bağımsız Rust çalışma alanıdır. Ana projedeki ayarlar ve çalışan MCP kaydı değişmedi. Kartın kullanım koşulları KILAVUZ.md içinde. Hazır dosyalar üst dizindeki output/Servo8-MG995 klasöründe.

Tekrar üretmek için bu dizinde PowerShell ile çalıştırın.

```powershell
cargo build --workspace --release --locked
python build_board.py
python verify.py
node preview.cjs
```

Python betiği yerel target/release/pcb-mcp.exe sürecine stdio üzerinden bağlanır. latest.txt son çalışmanın klasörünü gösterir. PNG üretmek için .preview dizinine kurulan @resvg/resvg-js kullanılır. SVG ve EasyEDA çıktıları için Node gerekli değildir.

engine/src/carrier.rs özel ayak izlerini, pin doğrulamasını, yerleşimi ve güç yollarını tanımlar. ESP32 pinleri sol üstte EN ile başlar ve sol tarafta aşağı, sağ tarafta yukarı ilerler. WIRE grubunda fiziksel bileşen kullanılmaz. Katalog parça bilgilerini MCP ile kutuphane_ara çağrısından okuyabilirsiniz. Bu sürümdeki şablon yalnızca verilen GPIO düzenini ve kart ölçülerini kabul eder. Diğer düzenler için doğrulama ve yerleşimi değiştirmeniz gerekir.
