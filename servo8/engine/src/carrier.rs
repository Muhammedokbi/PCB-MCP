//! 30-pin DOIT carrier. Numbers run counterclockwise from EN (top left).
use super::*;
pub const MCU: &str = "DOIT_V1_30";
pub const PINS: [&str; 30] = [
    "EN", "VP", "VN", "IO34", "IO35", "IO32", "IO33", "IO25", "IO26", "IO27", "IO14", "IO12",
    "IO13", "GND_L", "VIN", "3V3", "GND_R", "IO15", "IO2", "IO4", "IO16", "IO17", "IO5", "IO18",
    "IO19", "IO21", "RX0", "TX0", "IO22", "IO23",
];
pub fn active(c: &Circuit) -> bool {
    c.components.iter().any(|p| p.part == MCU)
}
pub fn extras() -> Vec<Part> {
    let mut parts = Vec::new();
    let mut make = |id: &str,
                    value: &str,
                    mpn: &str,
                    size: [f64; 2],
                    pads: Vec<(&str, f64, f64, f64, f64)>| {
        let mut p = Part {
            id: id.into(),
            value: value.into(),
            lcsc: String::new(),
            mpn: mpn.into(),
            pkg: id.into(),
            uuid: String::new(),
            symbol: String::new(),
            size,
            pads: vec![],
            aliases: BTreeMap::new(),
            keywords: "Servo8 custom THT".into(),
        };
        for (name, x, y, d, h) in pads {
            let n = (p.pads.len() + 1).to_string();
            p.aliases.insert(name.into(), n.clone());
            p.pads.push((n, x, y, d, d, h));
        }
        parts.push(p)
    };
    let headers = PINS
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let row = if i < 15 { i } else { 29 - i };
            (
                *name,
                if i < 15 { -12.7 } else { 12.7 },
                mm(nm((row as f64 - 7.) * 2.54)),
                1.8,
                1.1,
            )
        })
        .collect();
    make(
        MCU,
        "ESP32-DevKit-V1",
        "DOIT ESP32 DevKit V1 30-pin",
        [29., 39.],
        headers,
    );
    for (id, s) in [("WIRE_SERVO_L", -1.), ("WIRE_SERVO_R", 1.)] {
        make(
            id,
            "MG995-PADS",
            "",
            [13., 4.],
            vec![
                ("GND", 5. * s, 0., 3.4, 1.5),
                ("V5", 0., 0., 3.4, 1.5),
                ("SIG", -5. * s, 0., 3.4, 1.5),
            ],
        );
    }
    make(
        "WIRE_5V",
        "5V-IN",
        "",
        [9., 5.],
        vec![("V5", -2.5, 0., 3.8, 1.8), ("GND", 2.5, 0., 3.8, 1.8)],
    );
    make(
        "WIRE_UART",
        "UART2-3V3",
        "",
        [11., 4.],
        vec![
            ("RX", -4., 0., 2.6, 1.2),
            ("TX", 0., 0., 2.6, 1.2),
            ("GND", 4., 0., 2.6, 1.2),
        ],
    );
    make(
        "CP_D10_P5",
        "1000uF-10V",
        "EEUFR1A102B",
        [11., 11.],
        vec![("PLUS", 2.5, 0., 2.4, 1.), ("MINUS", -2.5, 0., 2.4, 1.)],
    );
    parts
}
// Constrain the dedicated placement profile to these interfaces. Unused module
// pins are plated, separately isolated obstacles in the router and DRC.
pub fn validate(c: &Circuit) -> Result<()> {
    let mut expected = BTreeMap::new();
    let mut check = |r: &str, id: &str, signals: &[&str]| -> Result<()> {
        let p = c
            .components
            .iter()
            .find(|v| v.reference == r)
            .with_context(|| format!("EKSIK {r}"))?;
        ensure!(p.part == id, "PARCA: {r} {id}");
        for (i, s) in signals.iter().enumerate() {
            if !s.is_empty() {
                expected.insert(format!("{}.{}", r, i + 1), s.to_string());
            }
        }
        Ok(())
    };
    ensure!(c.components.len() == 26, "SERVO8: 26 yerleşim bekleniyor");
    check(
        "U1",
        MCU,
        &[
            "", "", "", "", "", "IO32", "IO33", "IO25", "IO26", "IO27", "IO14", "", "IO13", "GND",
            "V5", "", "GND", "", "", "", "RX2", "TX2", "", "", "IO19", "IO21", "", "", "IO22",
            "IO23",
        ],
    )?;
    check("IN1", "WIRE_5V", &["V5", "GND"])?;
    check("C1", "CP_D10_P5", &["V5", "GND"])?;
    check("J1", "WIRE_UART", &["RX2", "TX2", "GND"])?;
    for (j, io) in [32, 33, 25, 26, 23, 22, 21, 19, 27, 14, 13]
        .iter()
        .enumerate()
    {
        let k = j + 1;
        let gpio = format!("IO{io}");
        let out = if k <= 8 {
            format!("PWM{k}")
        } else {
            format!("LED{}", k - 8)
        };
        if k <= 8 {
            check(
                &format!("S{k}"),
                if k <= 4 {
                    "WIRE_SERVO_L"
                } else {
                    "WIRE_SERVO_R"
                },
                &["GND", "V5", &out],
            )?;
        } else {
            check(&format!("D{}", k - 8), "LED_0805", &[&out, "GND"])?;
        }
        let ends = if k <= 4 || k > 8 {
            [out.as_str(), gpio.as_str()]
        } else {
            [gpio.as_str(), out.as_str()]
        };
        check(&format!("R{k}"), "R_0805", &ends)?;
    }
    for n in &c.nets {
        ensure!(
            n.class
                == match n.name.as_str() {
                    "GND" => "ground",
                    "V5" => "power",
                    _ => "signal",
                },
            "SINIF {}",
            n.name
        );
        for pin in &n.pins {
            ensure!(
                expected.remove(pin).as_ref() == Some(&n.name),
                "HATALI BAGLANTI {pin} {}",
                n.name
            );
        }
    }
    ensure!(expected.is_empty(), "ACIK_PIN {expected:?}");
    Ok(())
}
pub fn arrange(b: &mut Board) -> Result<()> {
    ensure!(b.size == Pt(nm(84.), nm(48.)), "SERVO8: 84 x 48 mm");
    let spacing = 6.;
    let lane = |i: usize| 8. + ((i - 1) % 4) as f64 * spacing;
    let indicators = |k: usize| 31. + (k - 1) as f64 * 4.5;
    for (i, c) in b.circuit.components.iter().enumerate() {
        let name = c.reference.as_str();
        let (x, y) = match name {
            "U1" => (42., 20.32),
            "IN1" => (77.5, 40.),
            "J1" => (66., 34.),
            "C1" => (6.5, 39.),
            _ => {
                let k = name[1..].parse::<usize>()?;
                match name.as_bytes()[0] {
                    b'S' => (if k <= 4 { 9. } else { 75. }, lane(k)),
                    b'R' if k <= 8 => (if k <= 4 { 20.5 } else { 63.5 }, lane(k)),
                    b'R' => (21., indicators(k - 8)),
                    b'D' => (15.5, indicators(k)),
                    _ => bail!("YER {name}"),
                }
            }
        };
        b.centers[i] = Pt(nm(x), nm(y));
    }
    Ok(())
}
pub fn buses(b: &mut Board) -> Result<()> {
    let mut path = |name: &str, layer: u8, width: f64, points: &[(f64, f64)]| {
        let net = b.circuit.nets.iter().position(|n| n.name == name).unwrap();
        let pt = |v: (f64, f64)| Pt(nm(v.0), nm(v.1));
        for pair in points.windows(2) {
            b.traces.push(Trace {
                net,
                layer,
                width: nm(width),
                a: pt(pair[0]),
                b: pt(pair[1]),
            });
        }
    };
    for (net, layer, left) in [("V5", 1, 9.), ("GND", 2, 4.)] {
        let right = 84. - left;
        if layer == 1 {
            path(
                net,
                layer,
                3.,
                &[
                    (left, 8.),
                    (left, 40.),
                    (left + 3., 43.),
                    (right, 43.),
                    (right, 8.),
                ],
            );
            continue;
        }
        let y = 46.;
        path(
            net,
            layer,
            3.,
            &[
                (left, 8.),
                (left, y - 3.),
                (left + 3., y),
                (right - 3., y),
                (right, y - 3.),
                (right, 8.),
            ],
        );
    }
    path("V5", 1, 1., &[(29.3, 38.1), (29.3, 43.)]);
    for (x, dx) in [(29.3, 2.54), (54.7, -2.54)] {
        path("GND", 2, 1., &[(x, 35.56), (x + dx, 38.1), (x + dx, 46.)]);
    }
    path("GND", 2, 0.6, &[(70., 34.), (70., 46.)]);
    path("GND", 1, 0.5, &[(14.45, 31.), (14.45, 40.)]);
    path("GND", 2, 0.5, &[(14.45, 37.75), (14.45, 46.)]);
    b.vias.push(Via {
        pos: Pt(nm(14.45), nm(37.75)),
        net: b.circuit.nets.iter().position(|n| n.name == "GND").unwrap(),
    });
    Ok(())
}
