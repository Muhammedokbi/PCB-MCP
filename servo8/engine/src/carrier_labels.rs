use super::*;
use crate::easyeda::Symbol;

pub fn markings(c: &Component) -> Vec<(f64, f64, &'static str)> {
    match c.part.as_str() {
        "WIRE_SERVO_L" => vec![(-5., -3.3, "GND"), (0., -3.3, "5V"), (5., -3.3, "SIG")],
        "WIRE_SERVO_R" => vec![(-5., -3.3, "SIG"), (0., -3.3, "5V"), (5., -3.3, "GND")],
        "WIRE_UART" => vec![
            (-4., 2.1, "RX"),
            (0., 2.1, "TX"),
            (4., 2.1, "GND"),
            (0., -5., "UART 3V3"),
        ],
        "WIRE_5V" => vec![(-2.5, 2.6, "+5V"), (2.5, 2.6, "GND"), (0., -5.8, "3A MAX")],
        "CP_D10_P5" => vec![(-2.5, -3., "-"), (2.5, -3., "+")],
        carrier::MCU => vec![
            (0., -12., "ANT"),
            (0., -5., "ESP32"),
            (0., -2.5, "DEVKIT V1"),
            (0., 0., "30 PIN"),
            (0., 20., "USB"),
            (-9.8, -18.3, "EN"),
            (9.8, -18.3, "23"),
            (-9.8, 17.2, "VIN"),
            (9.8, 17.2, "3V3"),
        ],
        _ => vec![],
    }
}
pub fn symbol(c: &Component, mut s: Symbol) -> Symbol {
    let name = c.reference.as_str();
    let rect = |w: i32, h: i32| vec![vec![(-w, -h), (w, -h), (w, h), (-w, h), (-w, -h)]];
    let (x, y) = match name {
        "U1" => {
            s.pins = (0..30)
                .map(|i| {
                    if i < 15 {
                        (-95, (i - 7) * 30, 1)
                    } else {
                        (95, (22 - i) * 30, -1)
                    }
                })
                .collect();
            s.lines = rect(75, 225);
            (205, 320)
        }
        "C1" => {
            s.pins.reverse();
            s.lines = vec![
                vec![(-10, 0), (-4, 0)],
                vec![(4, 0), (10, 0)],
                vec![(-4, -12), (-4, 12)],
                vec![(4, -12), (4, 12)],
                vec![(9, -8), (17, -8)],
                vec![(13, -12), (13, -4)],
            ];
            (300, 650)
        }
        "IN1" => {
            s.lines = rect(10, 12);
            (110, 650)
        }
        "J1" => {
            s.pins = vec![(-30, -20, 1), (-30, 0, 1), (-30, 20, 1)];
            s.lines = rect(10, 27);
            (300, 785)
        }
        _ => {
            let k = name[1..].parse::<i32>().unwrap();
            match name.as_bytes()[0] {
                b'R' => {
                    if k <= 4 || k > 8 {
                        s.pins.reverse();
                    }
                    (520, 95 + (k - 1) * 92)
                }
                b'S' => {
                    s.pins = vec![(30, 20, -1), (30, -20, -1), (-30, 0, 1)];
                    s.lines = rect(10, 22);
                    (765, 95 + (k - 1) * 92)
                }
                _ => (765, 95 + (k + 7) * 92),
            }
        }
    };
    s.x = x;
    s.y = y;
    s
}

pub fn scheme(b: &Board) -> String {
    use std::fmt::Write;
    let mut s = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1100" height="900" viewBox="0 0 1100 900">
 <rect width="1100" height="900" fill="#101c2b"/>
 <g font-family="Segoe UI, Arial, sans-serif" fill="#e6f1ff" font-size="16">
 <text x="46" y="51" font-size="25" font-weight="bold">ESP32 DevKit V1  /  8 × MG995</text>
 <text x="1054" y="50" fill="#ffd189" text-anchor="end">Tek giriş  ·  5 V / 3 A  ·  Sınırlı yük</text>
 <path d="M46 76 H1054" stroke="#465974"/>
 <rect x="48" y="115" width="214" height="706" rx="8" fill="#1a3047" stroke="#42607b"/>
 <text x="68" y="150" font-weight="bold" font-size="19">U1</text><text x="68" y="177" fill="#9ab8cf">30 pin</text>
 <g fill="#9ab8cf" font-size="14"><text x="390" y="118" text-anchor="middle">Seri direnç</text><text x="576" y="118">Lehim padleri</text><text x="817" y="118" fill="#ffaf76">+5 V</text><text x="916" y="118" fill="#80b6ff">GND</text></g>
 <path d="M835 137 V800 H1024 M835 800 V831 H276 V796 H262" fill="none" stroke="#ffaf76" stroke-width="3"/>
 <path d="M934 137 V754 H1024 M934 754 V776 H262" fill="none" stroke="#80b6ff" stroke-width="3"/>
 <text x="242" y="801" text-anchor="end">VIN</text><text x="242" y="781" text-anchor="end">GND × 2</text>
 <g stroke="#e5f0fc" fill="#101c2b" stroke-width="2"><circle cx="1024" cy="800" r="6"/><circle cx="1024" cy="754" r="6"/></g>
 <text x="1040" y="806">+</text><text x="1040" y="759">−</text><text x="1024" y="729" text-anchor="middle">IN1</text>
 <path d="M835 800 H735 V794 M720 794 H750 M720 785 H750 M735 785 V776" fill="none" stroke="#f3f6ff" stroke-width="2"/>
 <circle cx="735" cy="776" r="4" fill="#80b6ff"/><circle cx="835" cy="800" r="4" fill="#ffaf76"/>
 <text x="702" y="810" text-anchor="end">C1   1000 µF / 10 V</text><text x="753" y="794">+</text>
 "##,
    );
    for k in 1..=11 {
        let y = 149 + 45 * (k - 1) + if k > 8 { 22 } else { 0 };
        let ri = b
            .circuit
            .components
            .iter()
            .position(|v| v.reference == format!("R{k}"))
            .unwrap();
        let input = usize::from(!(5..=8).contains(&k));
        let io = easyeda::net_for(b, ri, input);
        let net = easyeda::net_for(b, ri, 1 - input);
        write!(
            s,
            r##"<g transform="translate(0 {y})">
 <text x="242" y="5" text-anchor="end">{io}</text>
 <path d="M262 0 H363 M417 0 H566" fill="none" stroke="#70e1cd" stroke-width="2"/>
 <rect x="363" y="-9" width="54" height="18" fill="#243648" stroke="#fed088" stroke-width="1.8"/>
 <text x="390" y="5" font-size="14" text-anchor="middle">560 Ω</text>
 <text x="346" y="-6" fill="#9ab8cf" font-size="13" text-anchor="end">R{k}</text>
 <text x="473" y="-6" fill="#70e1cd" font-size="13">{net}</text>"##
        )
        .unwrap();
        if k <= 8 {
            write!(s,r##"<rect x="555" y="-16" width="195" height="32" rx="4" fill="#1a3047" stroke="#42607b"/>
 <text x="589" y="6" font-weight="bold">S{k}</text>
 <circle cx="566" r="5" stroke="#70e1cd" fill="#101c2b" stroke-width="2"/>
 <path d="M661 0 V-8 H835" fill="none" stroke="#ffaf76" stroke-width="2"/><circle cx="835" cy="-8" r="4" fill="#ffaf76"/>
 <circle cx="661" r="5" stroke="#ffaf76" stroke-width="2" fill="#101c2b"/>
 <path d="M732 0 V10 H934" stroke="#80b6ff" fill="none" stroke-width="2"/><circle cx="934" cy="10" r="4" fill="#80b6ff"/>
 <circle cx="732" r="5" stroke="#80b6ff" stroke-width="2" fill="#101c2b"/>"##).unwrap();
        } else {
            write!(s,r##"<path d="M566 0 H934" stroke="#80b6ff" stroke-width="2"/><circle cx="934" r="4" fill="#80b6ff"/>
 <path d="M566 -10 V10 L586 0 Z M586 -10 V10" stroke="#ff8580" stroke-width="2" fill="#ac4949"/>
 <path d="M575 -11 l10 -9 h-5 M583 -9 l10 -9 h-5" stroke="#ff8580" stroke-width="1.6" fill="none"/>
 <text x="609" y="-6">D{}</text>"##,k-8).unwrap();
        }
        s.push_str("</g>");
    }
    s.push_str(r##"<text x="242" y="692" text-anchor="end">IO16</text><text x="242" y="734" text-anchor="end">IO17</text>
 <path d="M262 687 H555 M262 729 H555" stroke="#70e1cd" stroke-width="2"/>
 <g fill="#70e1cd"><text x="318" y="679">RX2</text><text x="318" y="721">TX2</text></g>
 <rect x="555" y="670" width="195" height="75" rx="5" fill="#1a3047" stroke="#42607b"/>
 <text x="577" y="699">J1   UART2</text><text x="577" y="726" fill="#9ab8cf">3,3 V TTL</text>
 <path d="M750 708 H934" stroke="#80b6ff" stroke-width="2"/><circle cx="934" cy="708" r="4" fill="#80b6ff"/>
 <g fill="#101c2b" stroke="#70e1cd" stroke-width="2"><circle cx="555" cy="687" r="5"/><circle cx="555" cy="729" r="5"/><circle cx="750" cy="708" r="5" stroke="#80b6ff"/></g>
 <text x="48" y="874" fill="#9ab8cf" font-size="15">İşlev şeması   ·   Bağlantısız pinler gizli   ·   Lehim sırası için kart üzerindeki SIG, 5V ve GND işaretlerini izleyin.</text>
 </g></svg>"##);
    s
}
pub fn template(b: &Board) -> String {
    use std::fmt::Write;
    let mut s = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="210mm" height="297mm" viewBox="0 0 210 297">
 <rect width="210" height="297" fill="white"/>
 <g font-family="Arial, sans-serif" fill="#142332" font-size="3.5">
 <text x="22" y="25" font-size="6" font-weight="bold">ESP32 DevKit V1  /  Montaj kontrolü</text>
 <text x="22" y="36">A4, dikey, %100 boyutta yazdırın. Sayfaya sığdırma seçeneğini kapatın.</text>
 <text x="22" y="43">Önce iki dik çizginin merkezi arasını ölçün. Sonuç 50 mm olmalı.</text>
 <path d="M80 59 H130 M80 56 V62 M130 56 V62" stroke="#162737" stroke-width=".2"/>
 <text x="105" y="56" text-anchor="middle">50 mm</text>
 <g transform="translate(63 94)" text-anchor="middle" font-size="2.2">
 <rect width="84" height="48" fill="none" stroke="#111" stroke-width=".15"/>
 <path d="M29.3 -1 V-7 M54.7 -1 V-7 M29.3 -5 H54.7" stroke="#315265" stroke-width=".15"/>
 <text x="42" y="-7">25,40 mm</text>
 <text x="42" y="4">ANTEN ↑</text><text x="42" y="44">USB ↓</text>
 <text x="42" y="20">U1 • 2 × 15 pin</text>
 <text x="42" y="24">2,54 mm</text>
 <text x="25" y="3.3">EN</text><text x="59" y="3.3">23</text>
 <text x="25" y="39">VIN</text><text x="59" y="39">3V3</text>
 <text x="42" y="55">84 × 48 mm   /   Üst görünüm</text>"##,
    );
    for p in b.pads.iter().filter(|p| p.drill > 0) {
        write!(s,r##"<circle cx="{}" cy="{}" r="{}" stroke="#162737" stroke-width=".15" fill="none"/><circle cx="{}" cy="{}" r=".12"/>"##,mm(p.pos.0),mm(p.pos.1),mm(p.drill)/2.,mm(p.pos.0),mm(p.pos.1)).unwrap();
    }
    s.push_str(r##"</g><text x="22" y="175" font-size="4.2" font-weight="bold">Lehimlemeden önce</text>
 <text x="22" y="185">1. USB aşağı bakarken 30 pinin tamamını delik merkezleriyle hizalayın.</text>
 <text x="22" y="194">2. Sol sıranın başında EN, sonunda VIN olmalı. Sağda aynı konumlarda 23 ve 3V3 var.</text>
 <text x="22" y="203">3. Pin sıraları 22,86 mm olan kart bu tasarıma uymaz. Pimleri bükerek takmayın.</text>
 <text x="22" y="212">4. Anten üst kenardan taşabilir. USB kablosunun ve kart gövdesinin boşluğunu kontrol edin.</text>
 <text x="22" y="226">Şablon yalnızca delik konumlarını gösterir. Üretim veya bakır katman dosyası değildir.</text>
 </g></svg>"##);
    s
}
