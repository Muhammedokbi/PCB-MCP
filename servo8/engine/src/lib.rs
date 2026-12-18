pub mod carrier;
mod carrier_labels;
mod drc;
pub mod easyeda;
mod layout;
pub mod render;
mod router;
use anyhow::{Context, Result, bail, ensure};
use drc::*;
pub use layout::*;
pub use router::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

pub const DEMO: &str = include_str!("../../examples/pil-buton-led.json");
pub const MM: i64 = 1_000_000;
pub fn nm(x: f64) -> i64 {
    (x * MM as f64).round() as i64
}
pub fn mm(x: i64) -> f64 {
    x as f64 / MM as f64
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Ord, PartialOrd, Hash, Serialize)]
pub struct Pt(pub i64, pub i64);
impl Pt {
    pub fn dist(self, b: Self) -> f64 {
        mm(self.0 - b.0).hypot(mm(self.1 - b.1))
    }
    pub fn offset(self, x: i64, y: i64) -> Self {
        Pt(self.0 + x, self.1 + y)
    }
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Part {
    pub id: String,
    pub value: String,
    pub lcsc: String,
    pub mpn: String,
    pub pkg: String,
    pub uuid: String,
    pub symbol: String,
    pub size: [f64; 2],
    pub pads: Vec<(String, f64, f64, f64, f64, f64)>,
    pub aliases: BTreeMap<String, String>,
    pub keywords: String,
}
pub static LIB: LazyLock<Vec<Part>> = LazyLock::new(|| {
    let mut v: Vec<Part> = serde_json::from_str(include_str!("../../library/parts.json")).unwrap();
    v.extend(carrier::extras());
    v
});
pub fn part(id: &str) -> Result<&'static Part> {
    LIB.iter()
        .find(|p| !id.is_empty() && (p.id == id || p.lcsc == id || p.mpn == id))
        .context("PARCA_YOK: kutuphane_ara ile geçerli parça seçin")
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Component {
    #[serde(rename = "ref")]
    pub reference: String,
    pub part: String,
    pub value: String,
    pub block: String,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Net {
    pub name: String,
    pub class: String,
    pub pins: Vec<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Size {
    pub layers: u8,
    pub width_mm: Option<f64>,
    pub height_mm: Option<f64>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Circuit {
    pub board: Size,
    pub components: Vec<Component>,
    pub nets: Vec<Net>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Rules {
    pub grid: f64,
    pub edge: f64,
    pub signal: f64,
    pub power: f64,
    pub clearance: f64,
    pub via: f64,
    pub drill: f64,
    pub ring: f64,
    pub candidates: usize,
    pub iterations: usize,
    pub weights: Weights,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Weights {
    pub length: f64,
    pub via: f64,
    pub bend: f64,
    pub direction: f64,
    pub block: f64,
    pub ground: f64,
}
impl Default for Rules {
    fn default() -> Self {
        toml::from_str(include_str!("../../rules.toml")).unwrap()
    }
}
impl Rules {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            (0.15..=0.5).contains(&self.grid)
                && (1..=32).contains(&self.candidates)
                && (1..=50).contains(&self.iterations),
            "KURAL: grid 0.15–0.5 mm, candidates 1–32, iterations 1–50"
        );
        let w = &self.weights;
        ensure!(
            [
                self.edge,
                self.signal,
                self.power,
                self.clearance,
                self.via,
                self.drill,
                self.ring
            ]
            .iter()
            .all(|v| (0.05..=5.).contains(v))
                && self.via >= self.drill + 2. * self.ring
                && [w.length, w.via, w.bend, w.direction, w.block, w.ground]
                    .iter()
                    .all(|v| (0.0..=10000.).contains(v)),
            "KURAL: geçersiz ölçü veya ağırlık"
        );
        Ok(())
    }
    pub fn width(&self, n: &Net) -> i64 {
        nm(if n.class == "signal" {
            self.signal
        } else {
            self.power
        })
    }
}
fn valid(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 24
        && s.as_bytes()[0].is_ascii_alphabetic()
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
impl Circuit {
    pub fn add(&mut self, mut c: Component) -> Result<()> {
        let p = part(&c.part)?;
        ensure!(
            self.components.len() < 32
                && valid(&c.reference)
                && valid(&c.block)
                && !self
                    .components
                    .iter()
                    .any(|v| v.reference.eq_ignore_ascii_case(&c.reference)),
            "REF: benzersiz referans ve geçerli blok gerekli (en fazla 32 parça)"
        );
        ensure!(
            c.value == p.value,
            "DEGER: {} için {} kullanın",
            p.id,
            p.value
        );
        c.part = p.id.clone();
        self.components.push(c);
        Ok(())
    }
    pub fn connect(&mut self, mut n: Net) -> Result<()> {
        ensure!(
            valid(&n.name)
                && !self
                    .nets
                    .iter()
                    .any(|v| v.name.eq_ignore_ascii_case(&n.name))
                && matches!(n.class.as_str(), "signal" | "power" | "ground")
                && n.pins.len() >= 2,
            "NET: benzersiz net, sınıf ve en az iki pin gerekli"
        );
        let mut used: BTreeSet<_> = self
            .nets
            .iter()
            .flat_map(|v| v.pins.iter().cloned())
            .collect();
        for pin in &mut n.pins {
            let (r, pad) = pin.split_once('.').context("PIN: REF.PAD bekleniyor")?;
            let p = part(
                &self
                    .components
                    .iter()
                    .find(|v| v.reference == r)
                    .context("REF_YOK: önce parça ekleyin")?
                    .part,
            )?;
            let number = p.aliases.get(pad).map(String::as_str).unwrap_or(pad);
            ensure!(
                p.pads.iter().any(|a| a.0 == number),
                "PAD_YOK: {pin} pinini kutuphane_ara ile kontrol edin"
            );
            *pin = format!("{r}.{number}");
            ensure!(used.insert(pin.clone()), "PIN_TEKRAR: {pin}");
        }
        self.nets.push(n);
        Ok(())
    }
    pub fn validate(&self) -> Result<Self> {
        ensure!(
            self.board.layers == 2
                && [self.board.width_mm, self.board.height_mm]
                    .into_iter()
                    .flatten()
                    .all(|d| (5.0..=120.).contains(&d)),
            "BOYUT: iki katman ve 5–120 mm gerekli"
        );
        let mut a = Self {
            board: self.board.clone(),
            components: vec![],
            nets: vec![],
        };
        for c in &self.components {
            a.add(c.clone())?
        }
        for n in &self.nets {
            a.connect(n.clone())?
        }
        ensure!(!a.components.is_empty(), "BOS_KART");
        if carrier::active(&a) {
            carrier::validate(&a)?;
            return Ok(a);
        }
        ensure!(
            a.components.len() <= 16
                && a.components.iter().all(|c| matches!(
                    c.part.as_str(),
                    "CR2032_HOLDER" | "TACT_6x6" | "LED_0805" | "R_0805"
                )),
            "SERVO8: U1 gerekli"
        );
        for c in &a.components {
            let p = part(&c.part)?;
            let mut nets = vec![];
            for pad in &p.pads {
                let pin = format!("{}.{}", c.reference, pad.0);
                nets.push(
                    a.nets
                        .iter()
                        .position(|v| v.pins.contains(&pin))
                        .with_context(|| format!("ACIK_PIN: {pin}"))?,
                );
            }
            if c.part == "TACT_6x6" {
                ensure!(
                    nets[0] == nets[1] && nets[2] == nets[3] && nets[0] != nets[2],
                    "BUTON: 1-2 ve 3-4 kendi içinde bağlı olmalı"
                )
            } else {
                ensure!(nets[0] != nets[1], "KISA_DEVRE: {}", c.reference)
            }
            let class = |i: usize| a.nets[nets[i]].class.as_str();
            if c.part == "CR2032_HOLDER" {
                ensure!(
                    class(0) == "power" && class(1) == "ground",
                    "PIL_POLARITE: 1 pozitif, 2 GND"
                )
            }
            if c.part == "LED_0805" {
                ensure!(
                    class(0) != "ground" && class(1) == "ground",
                    "LED_POLARITE: 1=A, 2=K (GND)"
                );
                let pins = &a.nets[nets[0]].pins;
                ensure!(
                    pins.len() == 2
                        && a.components.iter().any(|r| r.part == "R_0805"
                            && pins
                                .iter()
                                .any(|pin| pin.starts_with(&format!("{}.", r.reference)))),
                    "LED_DIRENC: anoda seri 560R gerekli"
                );
            }
        }
        if !a.components.iter().any(|c| c.part == "CR2032_HOLDER") {
            bail!("BESLEME_YOK")
        }
        a.check_power_paths()?;
        Ok(a)
    }
    // This catalog has only one DC source. Follow switch contacts and resistors
    // separately to detect a short even when it occurs only on button press.
    fn check_power_paths(&self) -> Result<()> {
        let pin = |c: &Component, k: u8| {
            let key = format!("{}.{k}", c.reference);
            self.nets
                .iter()
                .position(|net| net.pins.contains(&key))
                .unwrap()
        };
        let cells: Vec<_> = self
            .components
            .iter()
            .filter(|c| c.part == "CR2032_HOLDER")
            .collect();
        ensure!(cells.len() == 1, "PIL: yalnızca tek CR2032 desteklenir");
        let positive = pin(cells[0], 1);
        let negative = pin(cells[0], 2);
        let reachable = |resistors: bool, pressed: bool| {
            let mut reached = BTreeSet::from([positive]);
            loop {
                let size = reached.len();
                for c in &self.components {
                    let k = match c.part.as_str() {
                        "TACT_6x6" if pressed => 3,
                        "R_0805" if resistors => 2,
                        _ => continue,
                    };
                    let a = pin(c, 1);
                    let b = pin(c, k);
                    if reached.contains(&a) || reached.contains(&b) {
                        reached.insert(a);
                        reached.insert(b);
                    }
                }
                if size == reached.len() {
                    break reached;
                }
            }
        };
        ensure!(
            !reachable(false, true).contains(&negative),
            "KISA_DEVRE: butona basınca pil kısa devre oluyor"
        );
        let on = reachable(true, true);
        let off = reachable(true, false);
        let switched = self.components.iter().any(|c| c.part == "TACT_6x6");
        for c in self.components.iter().filter(|c| c.part == "LED_0805") {
            ensure!(
                pin(c, 2) == negative && on.contains(&pin(c, 1)),
                "LED_ACIK: pil ile LED arasında yol yok"
            );
            ensure!(
                !switched || !off.contains(&pin(c, 1)),
                "BUTON_BYPASS: LED buton açıkken de besleniyor"
            );
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Pad {
    pub pos: Pt,
    pub w: i64,
    pub h: i64,
    pub drill: i64,
    pub net: usize,
    pub component: usize,
    pub number: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct Trace {
    pub a: Pt,
    pub b: Pt,
    pub layer: u8,
    pub width: i64,
    pub net: usize,
}
#[derive(Clone, Debug, Serialize)]
pub struct Via {
    pub pos: Pt,
    pub net: usize,
}
#[derive(Clone, Debug, Serialize)]
pub struct Board {
    pub circuit: Circuit,
    pub rules: Rules,
    pub size: Pt,
    pub centers: Vec<Pt>,
    pub pads: Vec<Pad>,
    pub traces: Vec<Trace>,
    pub vias: Vec<Via>,
    pub seed: u64,
}
