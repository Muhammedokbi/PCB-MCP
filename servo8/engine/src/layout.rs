use crate::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

impl Board {
    fn half(&self, i: usize) -> Pt {
        let s = part(&self.circuit.components[i].part).unwrap().size;
        Pt(nm(s[0]) / 2, nm(s[1]) / 2)
    }
    pub(crate) fn fits(&self) -> bool {
        for (i, &p) in self.centers.iter().enumerate() {
            let s = self.half(i);
            let e = nm(self.rules.edge);
            if p.0 < s.0 + e
                || p.0 + s.0 + e > self.size.0
                || p.1 < s.1 + e
                || p.1 + s.1 + e > self.size.1
            {
                return false;
            }
            for (j, q) in self.centers[..i].iter().enumerate() {
                let t = self.half(j);
                if (p.0 - q.0).abs() < s.0 + t.0 && (p.1 - q.1).abs() < s.1 + t.1 {
                    return false;
                }
            }
        }
        true
    }
    fn pads_at(&mut self) {
        for p in &mut self.pads {
            let def = part(&self.circuit.components[p.component].part)
                .unwrap()
                .pads
                .iter()
                .find(|a| a.0 == p.number)
                .unwrap();
            let rotated = carrier::active(&self.circuit)
                && self.circuit.components[p.component].part == "LED_0805";
            p.pos = self.centers[p.component]
                .offset(nm(if rotated { -def.1 } else { def.1 }), nm(def.2));
        }
    }
    pub fn hpwl(&self) -> f64 {
        (0..self.circuit.nets.len())
            .map(|i| {
                let (mut lo, mut hi) = (self.size, Pt(0, 0));
                for p in self.pads.iter().filter(|p| p.net == i) {
                    lo.0 = lo.0.min(p.pos.0);
                    lo.1 = lo.1.min(p.pos.1);
                    hi.0 = hi.0.max(p.pos.0);
                    hi.1 = hi.1.max(p.pos.1)
                }
                mm(hi.0 - lo.0 + hi.1 - lo.1)
            })
            .sum()
    }
    fn cost(&self, origin: &[Pt]) -> f64 {
        let mut cost = self.hpwl();
        for (i, &p) in self.centers.iter().enumerate() {
            cost += 0.18 * p.dist(origin[i]).powi(2);
            for (j, &q) in self.centers[..i].iter().enumerate() {
                if self.circuit.components[i].block == self.circuit.components[j].block {
                    cost += 0.35 * p.dist(q)
                }
            }
        }
        cost
    }
}
pub fn place(c: &Circuit, r: &Rules, seed: u64) -> Result<Board> {
    r.validate()?;
    let c = c.validate()?;
    let mut b = Board {
        circuit: c,
        rules: r.clone(),
        size: Pt(0, 0),
        centers: vec![],
        pads: vec![],
        traces: vec![],
        vias: vec![],
        seed,
    };
    let carrier = carrier::active(&b.circuit);
    let n = b.circuit.components.len();
    let edge = nm(r.edge).max(MM);
    let width = (0..n).map(|i| 2 * b.half(i).0).sum::<i64>() + 2 * edge + (n as i64 - 1) * MM;
    let height = (0..n).map(|i| 2 * b.half(i).1).max().unwrap() + 2 * edge;
    b.size = Pt(
        b.circuit
            .board
            .width_mm
            .map(nm)
            .unwrap_or(if carrier { 84 * MM } else { width }),
        b.circuit
            .board
            .height_mm
            .map(nm)
            .unwrap_or(if carrier { 48 * MM } else { height }),
    );
    let mut x = (b.size.0 - width) / 2 + edge;
    for (i, c) in b.circuit.components.iter().enumerate() {
        let s = b.half(i);
        b.centers.push(Pt(x + s.0, b.size.1 / 2));
        x += 2 * s.0 + MM;
        for (number, _, _, w, h, d) in &part(&c.part)?.pads {
            let pin = format!("{}.{}", c.reference, number);
            let net = b
                .circuit
                .nets
                .iter()
                .position(|n| n.pins.contains(&pin))
                .unwrap_or(b.circuit.nets.len() + b.pads.len());
            b.pads.push(Pad {
                pos: Pt(0, 0),
                w: nm(*w),
                h: nm(*h),
                drill: nm(*d),
                component: i,
                net,
                number: number.clone(),
            });
        }
    }
    if carrier {
        carrier::arrange(&mut b)?;
        ensure!(b.fits(), "YER_YOK");
        b.pads_at();
        return Ok(b);
    }
    ensure!(
        b.fits(),
        "YER_YOK: satır yerleşimi için {:.1} × {:.1} mm önerilir",
        mm(width),
        mm(height)
    );
    b.pads_at();
    let origin = b.centers.clone();
    let mut best = origin.clone();
    let mut current = b.cost(&origin);
    let mut lowest = current;
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let step = nm(r.grid);
    for k in 0..1800 {
        let t = 4. * 0.997_f64.powi(k);
        let i = rng.random_range(0..n);
        let old = b.centers[i];
        b.centers[i] = old.offset(
            rng.random_range(-3..=3) * step,
            rng.random_range(-4..=4) * step,
        );
        if b.fits() {
            b.pads_at();
            let cost = b.cost(&origin);
            if cost < current || rng.random::<f64>() < ((current - cost) / t).exp() {
                current = cost;
                if cost < lowest {
                    lowest = cost;
                    best = b.centers.clone()
                }
                continue;
            }
        }
        b.centers[i] = old;
    }
    b.centers = best;
    b.pads_at();
    Ok(b)
}
