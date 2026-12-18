use super::*;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};
type Cell = (Pt, u8);
type Node = (Pt, u8, u8);
const DIR: [(i64, i64); 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];
#[cfg(test)]
mod tests {
    use super::*;
    fn base() -> Board {
        let mut b = place(&serde_json::from_str(DEMO).unwrap(), &Rules::default(), 0).unwrap();
        b.size = Pt(12 * MM, 8 * MM);
        b.pads.truncate(2);
        for (i, p) in b.pads.iter_mut().enumerate() {
            p.net = 0;
            p.drill = 0;
            p.pos = Pt((2 + 8 * i as i64) * MM, 4 * MM);
            p.w = MM;
            p.h = MM;
        }
        b
    }
    fn search(b: &Board) -> Option<Vec<Node>> {
        astar(b, 0, 1, &HashMap::new(), 0, true)
    }
    #[test]
    fn direct_and_obstacle() {
        let mut b = base();
        let straight = search(&b).unwrap();
        assert_eq!(straight.len(), 33);
        b.traces.push(Trace {
            a: Pt(6 * MM, 3 * MM),
            b: Pt(6 * MM, 5 * MM),
            width: MM,
            net: 1,
            layer: 1,
        });
        let around = search(&b).unwrap();
        assert!(around.iter().any(|n| n.0.1 != 4 * MM));
    }
    #[test]
    fn layer_change_and_impossible() {
        let mut b = base();
        let barrier = Trace {
            a: Pt(6 * MM, 0),
            b: Pt(6 * MM, 8 * MM),
            width: MM,
            net: 1,
            layer: 1,
        };
        b.traces.push(barrier.clone());
        let path = search(&b).unwrap();
        assert_eq!(path.iter().filter(|n| n.2 == 8).count(), 3);
        b.traces.push(Trace {
            layer: 2,
            ..barrier
        });
        assert!(search(&b).is_none())
    }
}
fn mst(b: &Board, n: usize) -> Vec<(usize, usize)> {
    let mut todo: Vec<_> = b
        .pads
        .iter()
        .enumerate()
        .filter(|(_, p)| p.net == n)
        .map(|(i, _)| i)
        .collect();
    let mut tree = vec![todo.remove(0)];
    let mut edges = vec![];
    while !todo.is_empty() {
        let (_, a, k) = tree
            .iter()
            .flat_map(|&a| {
                todo.iter().enumerate().map(move |(k, &j)| {
                    let (p, q) = (b.pads[a].pos, b.pads[j].pos);
                    ((p.0 - q.0).abs() + (p.1 - q.1).abs(), a, k)
                })
            })
            .min()
            .unwrap();
        let j = todo.remove(k);
        tree.push(j);
        edges.push((a, j))
    }
    edges
}
fn endpoint(p: &Pad, g: i64) -> Pt {
    let snap = |x| ((x + g / 2) / g) * g;
    Pt(snap(p.pos.0), snap(p.pos.1))
}
fn astar(
    b: &Board,
    i: usize,
    j: usize,
    hist: &HashMap<Cell, i64>,
    penalty: i64,
    hard: bool,
) -> Option<Vec<Node>> {
    let (s, t) = (&b.pads[i], &b.pads[j]);
    let n = s.net;
    let r = &b.rules;
    let step = nm(r.grid);
    let dest = endpoint(t, step);
    let width = r.width(&b.circuit.nets[n]);
    let obstacles = b.copper();
    let clearance = nm(r.clearance) as f64;
    let h = |p: Pt| {
        let dx = (p.0 - dest.0).abs() / step;
        let dy = (p.1 - dest.1).abs() / step;
        100 * dx.max(dy) + 41 * dx.min(dy)
    };
    let mut q = BinaryHeap::new();
    let mut prev = HashMap::new();
    let mut costs = HashMap::new();
    let mut cache = HashMap::new();
    for layer in 1..=if s.drill > 0 { 2 } else { 1 } {
        let start = (endpoint(s, step), layer, 8u8);
        q.push(Reverse((h(start.0), 0, start)));
        costs.insert(start, 0);
    }
    while let Some(Reverse((_, g, cur @ (p, l, dir)))) = q.pop() {
        if costs[&cur] != g {
            continue;
        }
        if p == dest && (l == 1 || t.drill > 0) {
            let mut path = vec![cur];
            let mut at = cur;
            while let Some(&a) = prev.get(&at) {
                path.push(a);
                at = a
            }
            path.reverse();
            return Some(path);
        }
        if costs.len() > 180000 {
            return None;
        }
        for d in 0..=8u8 {
            let via = d == 8;
            let (v, z, extra) = if via {
                (p, 3 - l, 2200)
            } else {
                let (x, y) = DIR[d as usize];
                let wrong = if l == 1 { x == 0 } else { y == 0 };
                (
                    p.offset(x * step, y * step),
                    l,
                    (if x == 0 || y == 0 { 100 } else { 141 })
                        + if dir != 8 && d != dir { 220 } else { 0 }
                        + if wrong { 12 } else { 0 },
                )
            };
            let fee = *cache.entry((p, l, d)).or_insert_with(|| {
                let obj = if via {
                    Copper::via(p, n, r)
                } else {
                    Copper::track(&Trace {
                        a: p,
                        b: v,
                        layer: l,
                        width,
                        net: n,
                    })
                };
                if !obj.inside(b.size, nm(r.edge)) {
                    return -1;
                }
                let mut fee = 0;
                for (k, o) in obstacles.iter().enumerate() {
                    if obj.mask & o.mask == 0 || o.net == n && !(via && o.kind != 0) {
                        continue;
                    }
                    if obj.gap(o) + 0.01 < clearance {
                        if hard || k < b.pads.len() || o.net == n {
                            return -1;
                        }
                        fee += penalty;
                    }
                }
                fee
            });
            if fee < 0 {
                continue;
            }
            let next = (v, z, d);
            let next_cost = g + extra + fee + hist.get(&(v, z)).copied().unwrap_or(0);
            if next_cost < *costs.get(&next).unwrap_or(&i64::MAX) {
                costs.insert(next, next_cost);
                prev.insert(next, cur);
                q.push(Reverse((next_cost + h(v), next_cost, next)));
            }
        }
    }
    None
}
fn draw(b: &mut Board, n: usize, path: &[Node]) {
    let width = b.rules.width(&b.circuit.nets[n]);
    let mut last = None;
    for pair in path.windows(2) {
        let (a, layer, _) = pair[0];
        let (p, _, dir) = pair[1];
        if dir == 8 {
            b.vias.push(Via { pos: a, net: n });
            last = None
        } else if last == Some(dir) {
            b.traces.last_mut().unwrap().b = p
        } else {
            b.traces.push(Trace {
                a,
                b: p,
                layer,
                width,
                net: n,
            });
            last = Some(dir)
        }
    }
}
pub fn route(placed: &Board) -> Result<Board> {
    let mut b = placed.clone();
    if carrier::active(&b.circuit) {
        b.traces.clear();
        b.vias.clear();
        carrier::buses(&mut b)?;
        let hist = HashMap::new();
        for n in 0..b.circuit.nets.len() {
            if b.circuit.nets[n].class != "signal" {
                continue;
            }
            for (i, j) in mst(&b, n) {
                let path = astar(&b, i, j, &hist, 0, true)
                    .with_context(|| format!("YOL_YOK {}", b.circuit.nets[n].name))?;
                draw(&mut b, n, &path);
            }
        }
        let errors = b.drc();
        ensure!(errors.is_empty(), "DRC {errors:?}");
        return Ok(b);
    }
    let mut hist = HashMap::new();
    let mut order: VecDeque<_> = (0..b.circuit.nets.len()).collect();
    let mut err = String::new();
    for k in 0..b.rules.iterations {
        b.traces.clear();
        b.vias.clear();
        let mut failed = false;
        for &n in &order {
            for (i, j) in mst(&b, n) {
                let Some(path) = astar(
                    &b,
                    i,
                    j,
                    &hist,
                    100 * (1 << k.min(8)),
                    k == 0 || k + 1 == b.rules.iterations,
                ) else {
                    failed = true;
                    err = format!("YOL_YOK: {}", b.circuit.nets[n].name);
                    break;
                };
                draw(&mut b, n, &path)
            }
            if failed {
                break;
            }
        }
        if !failed {
            let errors = b.drc();
            if errors.is_empty() {
                return Ok(b);
            }
            err = errors.join(", ");
            // PathFinder history is charged at every conflicting grid point, including diagonal crossings.
            let copper = b.copper();
            let step = nm(b.rules.grid);
            for tr in &b.traces {
                let dx = (tr.b.0 - tr.a.0).signum() * step;
                let dy = (tr.b.1 - tr.a.1).signum() * step;
                let mut p = tr.a;
                while p != tr.b {
                    let q = p.offset(dx, dy);
                    let c = Copper::track(&Trace { a: p, b: q, ..*tr });
                    if copper.iter().any(|o| {
                        o.net != tr.net
                            && o.mask & tr.layer != 0
                            && o.gap(&c) < nm(b.rules.clearance) as f64
                    }) {
                        *hist.entry((q, tr.layer)).or_insert(0) += 600;
                    }
                    p = q
                }
            }
        }
        order.rotate_left(1);
    }
    bail!("ROTA: {err}")
}
#[derive(Serialize, Debug, Clone)]
pub struct Score {
    pub total: f64,
    pub length_mm: f64,
    pub vias: usize,
    pub bends: usize,
    pub wrong_direction: f64,
    pub block_crossings: usize,
    pub ground_bottom_fraction: f64,
    pub ground_continuity_estimate: f64,
    pub seed: u64,
}
impl Board {
    // Conservative flood fill on the bottom layer. Only cells reachable from a
    // plated GND pad count, and each obstacle is inflated by half a cell diagonal.
    pub fn ground_area(&self) -> f64 {
        let Some(n) = self.circuit.nets.iter().position(|v| v.class == "ground") else {
            return 0.;
        };
        let g = nm(self.rules.grid.max(0.25));
        let w = (self.size.0 / g) as usize;
        let h = (self.size.1 / g) as usize;
        let blocked: Vec<_> = self
            .copper()
            .into_iter()
            .filter(|o| o.mask & 2 != 0 && o.net != n)
            .collect();
        let mut free = vec![false; w * h];
        let mut total = 0;
        for y in 0..h {
            for x in 0..w {
                let p = Pt(x as i64 * g + g / 2, y as i64 * g + g / 2);
                let obj = Copper {
                    mask: 2,
                    shape: Shape::Line(p, p, (g as f64 * 0.708) as i64),
                    net: n,
                    kind: 0,
                };
                if obj.inside(self.size, nm(self.rules.edge + 0.13)) {
                    total += 1;
                    free[y * w + x] = blocked
                        .iter()
                        .all(|o| obj.gap(o) >= nm(self.rules.clearance) as f64);
                }
            }
        }
        let mut largest = 0;
        for p in self.pads.iter().filter(|p| p.net == n && p.drill > 0) {
            let mut q = vec![(p.pos.0 / g) as usize + (p.pos.1 / g) as usize * w];
            let mut count = 0;
            while let Some(i) = q.pop() {
                if i >= free.len() || !free[i] {
                    continue;
                }
                free[i] = false;
                count += 1;
                if !i.is_multiple_of(w) {
                    q.push(i - 1)
                }
                if i % w + 1 < w {
                    q.push(i + 1)
                }
                if i >= w {
                    q.push(i - w)
                }
                if i + w < w * h {
                    q.push(i + w)
                }
            }
            largest = largest.max(count);
        }
        largest as f64 / total.max(1) as f64
    }
    pub fn score(&self) -> Result<Score> {
        ensure!(
            self.drc().is_empty(),
            "DRC: önce tüm bağlantıları tamamlayın"
        );
        let (mut len, mut wrong, mut ground, mut bottom, mut crosses) = (0., 0., 0., 0., 0);
        for t in &self.traces {
            let d = t.a.dist(t.b);
            len += d;
            if (t.layer == 1 && t.a.0 == t.b.0) || (t.layer == 2 && t.a.1 == t.b.1) {
                wrong += d
            }
            if self.circuit.nets[t.net].class == "ground" {
                ground += d;
                if t.layer == 2 {
                    bottom += d
                }
            }
            for (i, c) in self.circuit.components.iter().enumerate() {
                if self.pads.iter().any(|p| {
                    p.net == t.net && self.circuit.components[p.component].block == c.block
                }) {
                    continue;
                }
                let s = part(&c.part)?.size;
                let area = Copper {
                    shape: Shape::Rect(self.centers[i], nm(s[0]) / 2, nm(s[1]) / 2),
                    kind: 0,
                    net: 0,
                    mask: 3,
                };
                if Copper::track(t).gap(&area) <= 0. {
                    crosses += 1
                }
            }
        }
        let bends = self
            .traces
            .windows(2)
            .filter(|w| {
                w[0].net == w[1].net
                    && w[0].b == w[1].a
                    && w[0].layer == w[1].layer
                    && (w[0].b.0 - w[0].a.0) * (w[1].b.1 - w[1].a.1)
                        != (w[0].b.1 - w[0].a.1) * (w[1].b.0 - w[1].a.0)
            })
            .count();
        let via = self.vias.len();
        let w = &self.rules.weights;
        let ratio = bottom / ground.max(1e-9);
        let bad = wrong / len.max(1e-9);
        let continuity = self.ground_area();
        let total = w.length * len / self.hpwl().max(1e-9)
            + w.via * via as f64
            + w.bend * bends as f64
            + w.direction * bad
            + w.block * crosses as f64
            + w.ground * (1. - continuity);
        Ok(Score {
            total,
            length_mm: len,
            vias: via,
            bends,
            wrong_direction: bad,
            block_crossings: crosses,
            ground_bottom_fraction: ratio,
            ground_continuity_estimate: continuity,
            seed: self.seed,
        })
    }
}
pub fn design(c: &Circuit, r: &Rules) -> Result<Board> {
    let mut best = None;
    let mut lowest = f64::INFINITY;
    let mut last = String::new();
    for seed in 0..r.candidates {
        match route(&place(c, r, seed as u64)?) {
            Ok(b) => {
                let score = b.score()?.total;
                if score < lowest {
                    lowest = score;
                    best = Some(b)
                }
            }
            Err(e) => last = e.to_string(),
        }
    }
    best.context(last)
}
