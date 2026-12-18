use crate::*;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Shape {
    Line(Pt, Pt, i64),
    Rect(Pt, i64, i64),
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Copper {
    pub shape: Shape,
    pub net: usize,
    pub mask: u8,
    pub kind: u8,
}
impl Copper {
    pub fn pad(p: &Pad) -> Self {
        Self {
            shape: if p.drill > 0 {
                Shape::Line(p.pos, p.pos, p.w / 2)
            } else {
                Shape::Rect(p.pos, p.w / 2, p.h / 2)
            },
            net: p.net,
            mask: if p.drill > 0 { 3 } else { 1 },
            kind: 1,
        }
    }
    pub fn track(t: &Trace) -> Self {
        Self {
            shape: Shape::Line(t.a, t.b, t.width / 2),
            net: t.net,
            mask: t.layer,
            kind: 0,
        }
    }
    pub fn via(p: Pt, n: usize, r: &Rules) -> Self {
        Self {
            shape: Shape::Line(p, p, nm(r.via) / 2),
            net: n,
            mask: 3,
            kind: 2,
        }
    }
    pub fn inside(&self, size: Pt, e: i64) -> bool {
        let in_box = |p: Pt, w, h| {
            p.0 >= e + w && p.1 >= e + h && p.0 <= size.0 - e - w && p.1 <= size.1 - e - h
        };
        match self.shape {
            Shape::Rect(p, w, h) => in_box(p, w, h),
            Shape::Line(a, b, r) => in_box(a, r, r) && in_box(b, r, r),
        }
    }
    pub fn gap(&self, b: &Self) -> f64 {
        gap(self.shape, b.shape)
    }
}
fn pt_line(p: Pt, a: Pt, b: Pt) -> f64 {
    let (x, y) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
    let (u, v) = ((p.0 - a.0) as f64, (p.1 - a.1) as f64);
    let t = ((x * u + y * v) / (x * x + y * y).max(1.)).clamp(0., 1.);
    (u - x * t).hypot(v - y * t)
}
fn lines(a: Pt, b: Pt, c: Pt, d: Pt) -> f64 {
    let cross =
        |p: Pt, q: Pt, r: Pt| ((q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)).signum();
    if cross(a, b, c) * cross(a, b, d) < 0 && cross(c, d, a) * cross(c, d, b) < 0 {
        return 0.;
    }
    pt_line(a, c, d)
        .min(pt_line(b, c, d))
        .min(pt_line(c, a, b))
        .min(pt_line(d, a, b))
}
fn gap(x: Shape, y: Shape) -> f64 {
    use Shape::*;
    match (x, y) {
        (Line(a, b, r), Line(c, d, s)) => lines(a, b, c, d) - (r + s) as f64,
        (Rect(p, w, h), Rect(q, u, v)) => (((p.0 - q.0).abs() - w - u).max(0) as f64)
            .hypot(((p.1 - q.1).abs() - h - v).max(0) as f64),
        (Line(a, b, r), Rect(p, w, h)) | (Rect(p, w, h), Line(a, b, r)) => {
            if (a.0 - p.0).abs() <= w && (a.1 - p.1).abs() <= h {
                return -(r as f64);
            }
            let corners = [
                p.offset(-w, -h),
                p.offset(w, -h),
                p.offset(w, h),
                p.offset(-w, h),
            ];
            (0..4)
                .map(|i| lines(a, b, corners[i], corners[(i + 1) % 4]))
                .fold(f64::INFINITY, f64::min)
                - r as f64
        }
    }
}
impl Board {
    pub(crate) fn copper(&self) -> Vec<Copper> {
        self.pads
            .iter()
            .map(Copper::pad)
            .chain(self.traces.iter().map(Copper::track))
            .chain(
                self.vias
                    .iter()
                    .map(|v| Copper::via(v.pos, v.net, &self.rules)),
            )
            .collect()
    }
    pub fn drc(&self) -> Vec<String> {
        let mut errors = BTreeSet::new();
        let r = &self.rules;
        let items = self.copper();
        let mut groups: Vec<usize> = (0..items.len()).collect();
        for (i, a) in items.iter().enumerate() {
            if !a.inside(self.size, nm(r.edge)) {
                errors.insert(format!("D07 kenar #{i}"));
            }
            for (j, b) in items[..i].iter().enumerate() {
                if a.mask & b.mask == 0 {
                    continue;
                }
                let d = a.gap(b);
                if a.net == b.net {
                    if d <= 0.01 {
                        let old = groups[i];
                        let new = groups[j];
                        for g in &mut groups {
                            if *g == old {
                                *g = new
                            }
                        }
                    }
                    if a.kind == 2 && b.kind != 0 && d < nm(r.clearance) as f64 {
                        errors.insert(format!("D04 via-pad #{i}/{j}"));
                    }
                } else if d + 0.01 < nm(r.clearance) as f64 {
                    let code = if d <= 0. {
                        "D09"
                    } else if a.kind == 2 || b.kind == 2 {
                        "D04"
                    } else {
                        ["D01", "D02", "D03"][(a.kind + b.kind) as usize]
                    };
                    errors.insert(format!("{code} #{i}/#{j} {:.4} mm", d / 1e6));
                }
            }
        }
        for (n, net) in self.circuit.nets.iter().enumerate() {
            let ids: BTreeSet<_> = items
                .iter()
                .enumerate()
                .filter(|(_, x)| x.net == n)
                .map(|(i, _)| groups[i])
                .collect();
            if ids.len() != 1 || self.pads.iter().filter(|p| p.net == n).count() != net.pins.len() {
                errors.insert(format!("D08 açık net {}", net.name));
            }
        }
        for t in &self.traces {
            if t.width < r.width(&self.circuit.nets[t.net]) {
                errors.insert(format!("D05 iz {}", t.net));
            }
        }
        for p in &self.pads {
            if p.drill > 0 && (p.drill < nm(r.drill) || p.w.min(p.h) - p.drill < 2 * nm(r.ring)) {
                errors.insert(format!("D06 delik {}.{}", p.component, p.number));
            }
        }
        if !self.vias.is_empty() && nm(r.via) - nm(r.drill) < 2 * nm(r.ring) {
            errors.insert("D06 via".into());
        }
        if !self.fits() {
            errors.insert("D10 yerleşim çakışması".into());
        }
        errors.into_iter().collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intersection() {
        for (a, b, c, d, e) in [
            (Pt(0, 0), Pt(10, 10), Pt(0, 10), Pt(10, 0), 0.),
            (Pt(0, 0), Pt(5, 0), Pt(5, 0), Pt(7, 0), 0.),
            (Pt(2, 0), Pt(2, 0), Pt(5, 0), Pt(8, 0), 3.),
        ] {
            assert_eq!(lines(a, b, c, d), e);
            assert_eq!(lines(c, d, a, b), e);
        }
    }
}
