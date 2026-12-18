//! EasyEDA Standard source. Keep unrecognised fields and primitives intact on round trips.
use crate::*;
use serde_json::{Value, json};
use std::fmt::Write;

pub fn read(src: &str) -> Result<Value> {
    let v: Value = serde_json::from_str(src.trim_start_matches('\u{feff}'))?;
    let kind = v["head"]["docType"]
        .as_str()
        .or_else(|| v["head"].as_str().and_then(|s| s.split('~').next()));
    ensure!(
        matches!(kind, Some("1" | "3"))
            && v["shape"]
                .as_array()
                .is_some_and(|s| s.iter().all(Value::is_string)),
        "FORMAT: Standard şema veya PCB bekleniyor"
    );
    Ok(v)
}
pub fn write(v: &Value) -> Result<String> {
    let s = serde_json::to_string_pretty(v)?;
    read(&s)?;
    Ok(s)
}
pub fn stats(v: &Value) -> Value {
    let mut counts = BTreeMap::new();
    let mut widths = BTreeMap::new();
    let mut layer_mm = [0.; 2];
    let mut drills = vec![];
    for s in v["shape"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .flat_map(|s| s.split("#@$"))
    {
        let a: Vec<_> = s.split('~').collect();
        *counts.entry(a[0]).or_insert(0) += 1;
        if a[0] == "VIA"
            && a.len() > 5
            && let Ok(d) = a[5].parse::<f64>()
        {
            drills.push(d * 0.508)
        }
        if a[0] == "TRACK" && a.len() > 4 && matches!(a[2], "1" | "2") {
            if let Ok(w) = a[1].parse::<f64>() {
                *widths.entry(format!("{:.3}", w * 0.254)).or_insert(0) += 1;
            }
            let pts: Vec<f64> = a[4]
                .split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
            for p in pts.windows(4).step_by(2) {
                layer_mm[usize::from(a[2] == "2")] += (p[0] - p[2]).hypot(p[1] - p[3]) * 0.254
            }
        }
    }
    json!({"objects":counts,"track_width_mm":widths,"layer_length_mm":layer_mm,"via_drills_mm":drills})
}
fn unit(n: i64) -> String {
    format!("{:.7}", n as f64 / 254000.)
}
fn coord(p: Pt) -> (String, String) {
    (unit(p.0 + 4000 * 254000), unit(p.1 + 3000 * 254000))
}
fn id(i: usize) -> String {
    format!("gge{:016x}", 0x100000000u64 + i as u64)
}
fn attr(p: &Part) -> String {
    if p.lcsc.is_empty() {
        return format!(
            "package`{}`Value`{}`Manufacturer Part`{}`",
            p.pkg, p.value, p.mpn
        );
    }
    format!(
        "package`{}`Value`{}`Manufacturer Part`{}`Supplier`LCSC`Supplier Part`{}`",
        p.pkg, p.value, p.mpn, p.lcsc
    )
}
fn point_list(pts: &[Pt]) -> String {
    pts.iter()
        .map(|&p| {
            let (x, y) = coord(p);
            format!("{x} {y}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}
fn boundary(size: Pt, inset: i64) -> [Pt; 5] {
    let (w, h) = (size.0 - inset, size.1 - inset);
    [
        Pt(inset, inset),
        Pt(w, inset),
        Pt(w, h),
        Pt(inset, h),
        Pt(inset, inset),
    ]
}
// Native PCB TEXT stores a stroke path in addition to the editable string.
fn lettering(origin: Pt, text: &str) -> String {
    let mut path = String::new();
    for (i, ch) in text.to_ascii_uppercase().chars().enumerate() {
        let glyph = match ch {
            'A' => "60285 37",
            'B' => "602548760 35",
            'C' => "2068",
            'D' => "601586",
            'E' => "2068 34",
            'F' => "206 34",
            'G' => "206854",
            'H' => "06 28 35",
            'I' => "02 17 68",
            'J' => "2873",
            'K' => "06 2348",
            'L' => "068",
            'M' => "60428",
            'N' => "6082",
            'O' | '0' => "02860",
            'P' => "60253",
            'Q' => "02860 48",
            'R' => "60253 48",
            'S' | '5' => "203586",
            'T' => "02 17",
            'U' => "0682",
            'V' => "072",
            'W' => "06482",
            'X' => "08 26",
            'Y' => "047 24",
            'Z' | '2' => "025368",
            '1' => "317 68",
            '3' => "0286 35",
            '4' => "035 28",
            '6' => "206853",
            '7' => "027",
            '8' => "02860 35",
            '9' => "85302 68",
            ' ' => "",
            '+' => "17 35",
            '-' => "35",
            _ => "68",
        };
        for segment in glyph.split_whitespace() {
            for (j, d) in segment.bytes().enumerate() {
                let n = (d - b'0') as i64;
                let p = origin.offset(i as i64 * 900000 + (n % 3) * 300000, n / 3 * 475000);
                let (x, y) = coord(p);
                write!(path, "{} {x} {y} ", if j == 0 { "M" } else { "L" }).unwrap();
            }
        }
    }
    path.trim().to_string()
}
pub(crate) fn ref_pos(b: &Board, i: usize) -> Pt {
    let c = &b.circuit.components[i];
    let p = part(&c.part).unwrap();
    let center = b.centers[i];
    if carrier::active(&b.circuit) {
        let (dx, dy) = match c.part.as_str() {
            carrier::MCU => (0., -8.),
            "WIRE_SERVO_L" => (8., -1.8),
            "WIRE_SERVO_R" => (-8., -1.8),
            "WIRE_UART" => (0., -3.25),
            "WIRE_5V" => (0., -3.7),
            "CP_D10_P5" => (0., -7.),
            "LED_0805" => (0.9, -2.55),
            _ => (0., -2.55),
        };
        return center.offset(nm(dx - 0.45 * c.reference.len() as f64), nm(dy));
    }
    let y = match c.part.as_str() {
        "CR2032_HOLDER" => -7.,
        "LED_0805" => 1.6,
        _ => -p.size[1] / 2. - 1.35,
    };
    center.offset(-nm(0.45 * c.reference.len() as f64), nm(y))
}
pub fn pcb(b: &Board) -> Value {
    let mut seq = 1000;
    let mut next = || {
        seq += 1;
        format!("gge{seq}")
    };
    let mut shapes = vec![format!(
        "TRACK~0.4~10~~{}~{}~0",
        point_list(&boundary(b.size, 0)),
        next()
    )];
    for (i, c) in b.circuit.components.iter().enumerate() {
        let p = part(&c.part).unwrap();
        let ctr = b.centers[i];
        let (x, y) = coord(ctr);
        let mut lib = vec![format!(
            "LIB~{x}~{y}~{}~~0~{}~1~{}~~0~~{}~0",
            attr(p),
            id(i),
            p.uuid,
            id(i)
        )];
        let origin = ref_pos(b, i);
        let (tx, ty) = coord(origin);
        let strokes = lettering(origin, &c.reference);
        lib.push(format!(
            "TEXT~P~{tx}~{ty}~0.55~0~~3~~4~{}~{strokes}~~{}~~0~",
            c.reference,
            next()
        ));
        lib.push(format!(
            "TEXT~N~{tx}~{ty}~0.5~0~~3~~4~{}~~none~{}~~0~",
            p.value,
            next()
        ));
        for pad in b.pads.iter().filter(|v| v.component == i) {
            let (x, y) = coord(pad.pos);
            let (w, h) = (unit(pad.w), unit(pad.h));
            let (kind, layer, corners) = if pad.drill > 0 {
                ("ELLIPSE", 11, String::new())
            } else {
                let (a, d) = (pad.w / 2, pad.h / 2);
                (
                    "RECT",
                    1,
                    point_list(&[
                        pad.pos.offset(-a, -d),
                        pad.pos.offset(a, -d),
                        pad.pos.offset(a, d),
                        pad.pos.offset(-a, d),
                    ]),
                )
            };
            lib.push(format!(
                "PAD~{kind}~{x}~{y}~{w}~{h}~{layer}~{}~{}~{}~{corners}~0~{}~0~~Y~0~0~0.2~{x},{y}",
                b.circuit.nets.get(pad.net).map_or("", |n| n.name.as_str()),
                pad.number,
                unit(pad.drill / 2),
                next()
            ));
        }
        for (dx, dy, text) in carrier_labels::markings(c) {
            let org = ctr.offset(nm(dx - 0.45 * text.len() as f64), nm(dy));
            let (tx, ty) = coord(org);
            let strokes = lettering(org, text);
            lib.push(format!(
                "TEXT~L~{tx}~{ty}~0.55~0~~3~~4~{text}~{strokes}~~{}~~0~",
                next()
            ));
        }
        let mut silk = |pts: &[(f64, f64)]| {
            lib.push(format!(
                "TRACK~0.6~3~~{}~{}~0",
                point_list(
                    &pts.iter()
                        .map(|&(x, y)| ctr.offset(nm(x), nm(y)))
                        .collect::<Vec<_>>()
                ),
                next()
            ))
        };
        match c.part.as_str() {
            carrier::MCU => {
                silk(&[(-14.5, -19.3), (-14.5, 19.4), (14.5, 19.4), (14.5, -19.3)]);
                silk(&[(-3.8, 21.), (-3.8, 23.), (3.8, 23.), (3.8, 21.)]);
            }
            "CP_D10_P5" => silk(
                &(0..=72)
                    .map(|i| {
                        let t = (i as f64 * 5.).to_radians();
                        (5. * t.cos(), 5. * t.sin())
                    })
                    .collect::<Vec<_>>(),
            ),
            s if s.starts_with("WIRE_") => {}
            "LED_0805" if carrier::active(&b.circuit) => {
                silk(&[(1.8, -1.), (-2., -1.), (-2., 1.), (1.8, 1.)])
            }
            "CR2032_HOLDER" => {
                silk(&[(7., 0.), (8.6, 0.)]);
                silk(&[(7.8, -0.8), (7.8, 0.8)]);
                silk(&[(-8.6, 0.), (-7., 0.)]);
                for sign in [-1., 1.] {
                    let arc: Vec<_> = (9..=171)
                        .step_by(3)
                        .map(|a| {
                            let rad = (a as f64).to_radians();
                            (-1. + 10.9 * rad.cos(), sign * 10.9 * rad.sin())
                        })
                        .collect();
                    silk(&arc);
                }
            }
            "TACT_6x6" => {
                for sign in [-1., 1.] {
                    silk(&[(-2., 3. * sign), (2., 3. * sign)]);
                    silk(&[(3. * sign, -1.), (3. * sign, 1.)]);
                }
            }
            _ => {
                for sign in [-1., 1.] {
                    silk(&[(-1.8, sign), (1.8, sign)])
                }
                if c.part == "LED_0805" {
                    silk(&[(2., -1.), (2., 1.)])
                }
            }
        }
        shapes.push(lib.join("#@$"));
    }
    for t in &b.traces {
        shapes.push(format!(
            "TRACK~{}~{}~{}~{}~{}~0",
            unit(t.width),
            t.layer,
            b.circuit.nets[t.net].name,
            point_list(&[t.a, t.b]),
            next()
        ));
    }
    for v in &b.vias {
        let (x, y) = coord(v.pos);
        shapes.push(format!(
            "VIA~{x}~{y}~{}~{}~{}~{}~0",
            unit(nm(b.rules.via)),
            b.circuit.nets[v.net].name,
            unit(nm(b.rules.drill) / 2),
            next()
        ));
    }
    let e = unit(nm(b.rules.edge));
    let cl = unit(nm(b.rules.clearance));
    let minw = unit(nm(b.rules.signal.min(b.rules.power)));
    if let Some(gnd) = b.circuit.nets.iter().find(|n| n.class == "ground") {
        let mut pts = boundary(b.size, nm(b.rules.edge + 0.13)).to_vec();
        if carrier::active(&b.circuit) {
            let top = pts[0].1;
            pts.splice(
                1..1,
                [
                    Pt(nm(31.), top),
                    Pt(nm(31.), nm(6.)),
                    Pt(nm(53.), nm(6.)),
                    Pt(nm(53.), top),
                ],
            );
        }
        let (x, y) = coord(pts[0]);
        let path = point_list(&pts[1..pts.len() - 1]);
        shapes.push(format!(
            "COPPERAREA~1~2~{}~M {x} {y} L {path} Z~{cl}~solid~{}~spoke~none~~0~~1~1~1~{e}~yes~1",
            gnd.name,
            next()
        ));
    }
    let layers: Vec<String> = [
        "TopLayer",
        "BottomLayer",
        "TopSilkLayer",
        "BottomSilkLayer",
        "TopPasteMaskLayer",
        "BottomPasteMaskLayer",
        "TopSolderMaskLayer",
        "BottomSolderMaskLayer",
        "Ratlines",
        "BoardOutline",
        "Multi-Layer",
        "Document",
    ]
    .iter()
    .zip([
        "FF0000", "0000FF", "FFCC00", "808000", "808080", "800000", "800080", "AA00FF", "6464FF",
        "FF00FF", "C0C0C0", "FFFFFF",
    ])
    .enumerate()
    .map(|(i, (name, color))| format!("{}~{name}~#{color}~true~{}~true~", i + 1, i == 0))
    .collect();
    json!({"head":{"docType":"3","editorVersion":"6.5.51","newgId":true,"hasIdFlag":true,"c_para":{},"x":4000,"y":3000},"canvas":"CA~1000~1000~#000000~yes~#FFFFFF~10~1000~1000~line~0.5~mm~1~45~~0.5~4000~3000~0~yes","shape":shapes,"layers":layers,
 "BBox":{"x":4000,"y":3000,"width":mm(b.size.0)/0.254,"height":mm(b.size.1)/0.254},"preference":{"hideFootprints":"","hideNets":""},"netColors":{},
 "DRCRULE":{"Default":{"trackWidth":minw.parse::<f64>().unwrap(),"clearance":b.rules.clearance/0.254,"viaHoleDiameter":b.rules.via/0.254,"viaHoleD":b.rules.drill/0.508},"isRealtime":true,"checkObjectToCopperarea":true,"checkObjectToBoardoutline":true}})
}
/// Geometry is shared by the SVG preview and the native schematic.
pub struct Symbol {
    pub x: i32,
    pub y: i32,
    pub lines: Vec<Vec<(i32, i32)>>,
    pub pins: Vec<(i32, i32, i32)>,
}
pub fn symbol(i: usize, c: &Component) -> Symbol {
    let x = 120 + (i as i32 % 4) * 200;
    let y = 140 + (i as i32 / 4) * 160;
    let mut pins = vec![(-30, 0, 1), (30, 0, -1)];
    let lines = match c.part.as_str() {
        "CR2032_HOLDER" => {
            pins.reverse();
            vec![
                vec![(-10, -6), (-10, 6)],
                vec![(-4, -12), (-4, 12)],
                vec![(4, -6), (4, 6)],
                vec![(10, -12), (10, 12)],
                vec![(15, -10), (21, -10)],
                vec![(18, -13), (18, -7)],
                vec![(-21, -10), (-15, -10)],
            ]
        }
        "TACT_6x6" => {
            pins = vec![(-30, -10, 1), (30, -10, -1), (-30, 10, 1), (30, 10, -1)];
            vec![
                vec![(-10, -10), (10, -10)],
                vec![(-10, 10), (10, 10)],
                vec![(0, -10), (0, -5)],
                vec![(0, 10), (0, 5), (-6, -4)],
            ]
        }
        "R_0805" => vec![vec![
            (-10, 0),
            (-10, -6),
            (10, -6),
            (10, 6),
            (-10, 6),
            (-10, 0),
        ]],
        _ => vec![
            vec![(-10, 0), (-10, -9), (10, 0), (-10, 9), (-10, 0)],
            vec![(10, -9), (10, 9)],
            vec![(-3, -11), (5, -19), (1, -19)],
            vec![(5, -19), (5, -15)],
            vec![(5, -11), (13, -19), (9, -19)],
            vec![(13, -19), (13, -15)],
        ],
    };
    Symbol { x, y, lines, pins }
}
pub fn net_for(b: &Board, i: usize, pin: usize) -> &str {
    let p = b.pads.iter().filter(|p| p.component == i).nth(pin).unwrap();
    b.circuit.nets.get(p.net).map_or("", |n| n.name.as_str())
}
pub fn schematic(b: &Board) -> Value {
    let mut shapes = vec![];
    let mut seq = 2000;
    let mut next = || {
        seq += 1;
        format!("gge{seq}")
    };
    for (i, c) in b.circuit.components.iter().enumerate() {
        let p = part(&c.part).unwrap();
        let carrier = carrier::active(&b.circuit);
        let mut sym = symbol(i, c);
        if carrier {
            sym = carrier_labels::symbol(c, sym);
        }
        let Symbol { x, y, lines, pins } = sym;
        let mut lib = vec![format!(
            "LIB~{x}~{y}~{}~~0~{}~{}~{}~0~~yes~yes~{}~~",
            attr(p),
            id(i),
            p.uuid,
            p.symbol,
            id(i)
        )];
        for (kind, text, dy) in [("P", &c.reference, -42), ("N", &p.value, -29)] {
            let dy = dy
                + match c.part.as_str() {
                    carrier::MCU => -210,
                    "WIRE_UART" | "WIRE_SERVO_L" | "WIRE_SERVO_R" => -8,
                    _ => 0,
                };
            lib.push(format!(
                "T~{kind}~{}~{}~0~#16416C~Arial~9pt~~~~comment~{text}~1~start~{}~0~",
                x - 14,
                y + dy,
                next()
            ))
        }
        for line in lines {
            let mut pts = String::new();
            for (a, d) in line {
                write!(pts, "{} {} ", x + a, y + d).unwrap()
            }
            lib.push(format!("PL~{}~#880000~1.5~0~none~{}~0", pts.trim(), next()))
        }
        for (j, (dx, dy, sign)) in pins.into_iter().enumerate() {
            let (a, d) = (x + dx, y + dy);
            let k = j + 1;
            let angle = if sign > 0 { 180 } else { 0 };
            let anchor = if sign > 0 { "end" } else { "start" };
            lib.push(format!("P~show~0~{k}~{a}~{d}~{angle}~{}~0^^{a}~{d}^^M {a} {d} h {}~#880000^^0~{x}~{d}~0~{k}~start~~~#000000^^1~{}~{}~0~{k}~{anchor}~~~#0000FF^^0~{a}~{d}^^0~",next(),sign*20,a+sign*9,d-2));
            if c.part == carrier::MCU {
                let name = carrier::PINS[j];
                let side = if sign == 1 { "start" } else { "end" };
                lib.push(format!(
                    "T~L~{}~{}~0~#16416C~Arial~9pt~~~~comment~{name}~1~{side}~{}~0~",
                    a + sign * 26,
                    d + 4,
                    next()
                ));
            }
            let end = a - sign * 15;
            let net = net_for(b, i, j);
            if net.is_empty() {
                continue;
            }
            shapes.push(format!("W~{a} {d} {end} {d}~#008800~1~0~none~{}~0", next()));
            shapes.push(format!(
                "N~{end}~{d}~0~#0000ff~{net}~{}~{anchor}~{}~{}~Arial~8pt~0",
                next(),
                end - sign * 2,
                d - 2
            ));
        }
        shapes.push(lib.join("#@$"));
    }
    let mut doc = json!({"head":{"docType":"1","editorVersion":"6.5.51","newgId":true,"c_para":{"Prefix Start":"1"}},"canvas":"CA~1000~1000~#FFFFFF~yes~#CCCCCC~5~1000~1000~line~5~pixel~5~0~0","shape":shapes,"BBox":{"x":20,"y":55,"width":800,"height":160*b.centers.len().div_ceil(4)}});
    if carrier::active(&b.circuit) {
        doc["BBox"] = json!({"x":10,"y":25,"width":915,"height":1050});
    }
    doc
}
