//! Luce precalcolata: albero di volumi (BVH), lightmap e griglia di luce per gli oggetti mobili.
//! Canali (radice quadrata, per avere piu' precisione nel buio): R sole visibile, G cielo visibile,
//! B sole rimbalzato, A lampade.
use crate::gfx::Light;
use macroquad::math::Vec3A;
use macroquad::prelude::{ivec3, vec2, vec3, IVec3, Vec2, Vec3, Vec4};
use std::sync::atomic::{AtomicUsize, Ordering};

pub enum Shape { Box, Convex(Vec<(Vec3, f32)>), Triangle([Vec3; 3]) }

/// Solido che ferma la luce. `albedo` = quanta ne riflette, `glow` = quanta ne emette (pannelli),
/// `opacity` < 1 per reti e fogliame.
pub struct Prim { pub min: Vec3, pub max: Vec3, pub shape: Shape, pub albedo: f32, pub glow: f32, pub opacity: f32 }

impl Prim {
    pub fn triangle(t: [Vec3; 3], opacity: f32) -> Self {
        Prim { min: t[0].min(t[1]).min(t[2]), max: t[0].max(t[1]).max(t[2]), shape: Shape::Triangle(t), albedo: 0.35, glow: 0.0, opacity }
    }
    /// Distanza e normale del primo contatto; un raggio che nasce dentro il solido non lo tocca.
    fn hit(&self, o: Vec3, d: Vec3, inv: Vec3, far: f32) -> Option<(f32, Vec3)> {
        match &self.shape {
            Shape::Box => {
                let (a, b) = ((self.min - o) * inv, (self.max - o) * inv);
                let (lo, hi) = (a.min(b), a.max(b));
                let t = lo.max_element();
                if t <= 0.0 || t > hi.min_element() || t >= far { return None; }
                let n = if t == lo.x { Vec3::X * -d.x.signum() } else if t == lo.y { Vec3::Y * -d.y.signum() } else { Vec3::Z * -d.z.signum() };
                Some((t, n))
            }
            Shape::Convex(planes) => {
                let (mut enter, mut leave, mut normal) = (0.0f32, far, Vec3::ZERO);
                for &(n, k) in planes {
                    let (gap, speed) = (k - n.dot(o), n.dot(d));
                    if speed.abs() < 1e-8 { if gap < 0.0 { return None; } continue; }
                    let t = gap / speed;
                    if speed < 0.0 { if t > enter { (enter, normal) = (t, n); } } else { leave = leave.min(t); }
                }
                (enter > 0.0 && enter <= leave && enter < far).then_some((enter, normal))
            }
            Shape::Triangle([a, b, c]) => {
                let (e1, e2) = (*b - *a, *c - *a);
                let p = d.cross(e2);
                let det = e1.dot(p);
                if det.abs() < 1e-7 { return None; }
                let s = (o - *a) / det;
                let u = s.dot(p);
                if !(0.0..=1.0).contains(&u) { return None; }
                let q = s.cross(e1);
                let v = d.dot(q);
                let t = e2.dot(q);
                (v >= 0.0 && u + v <= 1.0 && t > 0.0 && t < far).then(|| (t, e1.cross(e2).normalize_or_zero() * -det.signum()))
            }
        }
    }
    fn contains(&self, p: Vec3) -> bool {
        p.cmpge(self.min).all() && p.cmple(self.max).all() && match &self.shape { Shape::Box => true, Shape::Convex(planes) => planes.iter().all(|(n, k)| n.dot(p) <= *k), Shape::Triangle(_) => false }
    }
}

/// `count` > 0: foglia con le primitive da `first`; altrimenti i figli sono il nodo dopo e `first`.
struct Node { min: Vec3A, max: Vec3A, first: u32, count: u32 }

pub struct Bvh { nodes: Vec<Node>, pub prims: Vec<Prim> }

impl Bvh {
    pub fn new(prims: Vec<Prim>) -> Self {
        let mut order: Vec<u32> = (0..prims.len() as u32).collect();
        let mut nodes = Vec::with_capacity(prims.len() * 2);
        if !prims.is_empty() { Self::split(&prims, &mut order, 0, &mut nodes); }
        let mut slots: Vec<Option<Prim>> = prims.into_iter().map(Some).collect();
        Bvh { nodes, prims: order.iter().map(|&i| slots[i as usize].take().unwrap()).collect() }
    }

    fn split(prims: &[Prim], order: &mut [u32], start: usize, nodes: &mut Vec<Node>) {
        let bounds = |ids: &[u32]| ids.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), &i| (a.min(prims[i as usize].min), b.max(prims[i as usize].max)));
        let area = |(a, b): (Vec3, Vec3)| { let s = (b - a).max(Vec3::ZERO); s.x * s.y + s.y * s.z + s.z * s.x };
        let (min, max) = bounds(order);
        let index = nodes.len();
        nodes.push(Node { min: min.into(), max: max.into(), first: start as u32, count: order.len() as u32 });
        if order.len() <= 2 { return; }
        let center = |i: u32| prims[i as usize].min + prims[i as usize].max;
        let (lo, hi) = order.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), &i| (a.min(center(i)), b.max(center(i))));
        // Taglio con il costo minore tra 12 fette per asse.
        const BINS: usize = 12;
        let mut best = (area((min, max)) * order.len() as f32, 0, 0.0);
        for axis in 0..3 {
            let size = hi[axis] - lo[axis];
            if size < 1e-3 { continue; }
            let mut bins = [((Vec3::INFINITY, Vec3::NEG_INFINITY), 0usize); BINS];
            for &i in order.iter() {
                let k = (((center(i)[axis] - lo[axis]) / size * BINS as f32) as usize).min(BINS - 1);
                let p = &prims[i as usize];
                bins[k] = ((bins[k].0.0.min(p.min), bins[k].0.1.max(p.max)), bins[k].1 + 1);
            }
            let join = |r: &[((Vec3, Vec3), usize)]| r.iter().fold(((Vec3::INFINITY, Vec3::NEG_INFINITY), 0), |a, b| ((a.0.0.min(b.0.0), a.0.1.max(b.0.1)), a.1 + b.1));
            for cut in 1..BINS {
                let (l, r) = (join(&bins[..cut]), join(&bins[cut..]));
                if l.1 == 0 || r.1 == 0 { continue; }
                let cost = area(l.0) * l.1 as f32 + area(r.0) * r.1 as f32 + area((min, max)) * 0.5;
                if cost < best.0 { best = (cost, axis, lo[axis] + size * cut as f32 / BINS as f32); }
            }
        }
        let mut middle = 0;
        if best.2 != 0.0 || best.0 < area((min, max)) * order.len() as f32 {
            for k in 0..order.len() { if center(order[k])[best.1] < best.2 { order.swap(k, middle); middle += 1; } }
        }
        if middle == 0 || middle == order.len() {
            if order.len() <= 8 { return; }
            middle = order.len() / 2;
        }
        let (left, right) = order.split_at_mut(middle);
        nodes[index].count = 0;
        Self::split(prims, left, start, nodes);
        nodes[index].first = nodes.len() as u32;
        Self::split(prims, right, start + middle, nodes);
    }

    /// Visita le primitive toccate dal raggio; `visit` accorcia la portata.
    fn walk(&self, o: Vec3, d: Vec3, far: f32, mut visit: impl FnMut(&Prim, Vec3, &mut f32)) {
        if self.nodes.is_empty() { return; }
        let inv = d.recip();
        let (oa, ia, da) = (Vec3A::from(o), Vec3A::from(inv), Vec3A::from(d));
        let mut far = far;
        let mut stack = [0u32; 64];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let i = stack[top] as usize;
            let n = &self.nodes[i];
            let (a, b) = ((n.min - oa) * ia, (n.max - oa) * ia);
            if a.min(b).max_element().max(0.0) > a.max(b).min_element().min(far) { continue; }
            if n.count > 0 {
                for p in &self.prims[n.first as usize..(n.first + n.count) as usize] { visit(p, inv, &mut far); }
            } else if top + 2 <= stack.len() {
                // Prima il figlio piu' vicino lungo il raggio.
                let (l, r) = (i as u32 + 1, n.first);
                let swap = (self.nodes[l as usize].min - self.nodes[r as usize].min).dot(da) > 0.0;
                stack[top] = if swap { l } else { r };
                stack[top + 1] = if swap { r } else { l };
                top += 2;
            }
        }
    }

    /// Frazione di luce che passa lungo il raggio.
    pub fn light(&self, o: Vec3, d: Vec3, far: f32) -> f32 {
        let mut pass = 1.0;
        self.walk(o, d, far, |p, inv, far| if let Some(_) = p.hit(o, d, inv, *far) {
            pass *= 1.0 - p.opacity;
            if pass < 0.05 { (pass, *far) = (0.0, -1.0); }
        });
        pass
    }

    fn closest(&self, o: Vec3, d: Vec3, far: f32) -> Option<(f32, Vec3, &Prim)> {
        // Il riferimento alla primitiva si ricava dalla posizione: `walk` non puo' prestarlo fuori.
        let (mut best, mut at) = ((far, Vec3::ZERO), usize::MAX);
        let base = self.prims.as_ptr() as usize;
        self.walk(o, d, far, |p, inv, far| if let Some(h) = p.hit(o, d, inv, *far) {
            (best, *far) = (h, h.0);
            at = (p as *const Prim as usize - base) / size_of::<Prim>();
        });
        self.prims.get(at).map(|p| (best.0, best.1, p))
    }

    pub fn inside(&self, p: Vec3) -> bool {
        let mut found = false;
        self.walk(p, vec3(1e-3, 1.0, 1e-3), 0.01, |q, _, _| found |= q.contains(p));
        found
    }
}

pub struct Lamp { pub pos: Vec3, pub radius: f32, pub power: f32 }

/// Rettangolo della lightmap steso su una superficie piana.
pub struct Chart { pub origin: Vec3, pub u: Vec3, pub v: Vec3, pub size: Vec2, pub normal: Vec3, pub w: usize, pub h: usize, pub x: usize, pub y: usize }

impl Chart {
    /// Coordinate nella lightmap di un punto della superficie (in texel).
    pub fn texel(&self, p: Vec3) -> Vec2 {
        let d = p - self.origin;
        let f = (vec2(d.dot(self.u), d.dot(self.v)) / self.size.max(Vec2::splat(1e-3))).clamp(Vec2::ZERO, Vec2::ONE);
        vec2(self.x as f32 + 0.5 + f.x * (self.w - 1) as f32, self.y as f32 + 0.5 + f.y * (self.h - 1) as f32)
    }
    fn point(&self, i: f32, j: f32, w: usize, h: usize) -> Vec3 {
        // Mai proprio sul bordo: li' si toccano le superfici vicine.
        let inset = |k: f32, n: usize, size: f32| (k / (n - 1) as f32 * size).clamp(size.min(1.2) * 0.5, size - size.min(1.2) * 0.5);
        self.origin + self.u * inset(i, w, self.size.x) + self.v * inset(j, h, self.size.y) + self.normal * 0.6
    }
}

/// Dispone i rettangoli in una lightmap larga `width`; rende l'altezza usata.
pub fn pack(charts: &mut [Chart], width: usize) -> usize {
    let mut order: Vec<usize> = (0..charts.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse((charts[i].h, charts[i].w)));
    let (mut x, mut y, mut row) = (0, 0, 0);
    for i in order {
        let c = &mut charts[i];
        if x + c.w > width { (x, y, row) = (0, y + row, 0); }
        (c.x, c.y) = (x, y);
        x += c.w;
        row = row.max(c.h);
    }
    y + row
}

/// Quello che serve per calcolare la luce in un punto qualsiasi.
pub struct Baker<'a> {
    /// Tutta la geometria, arredi veri compresi: per le ombre del sole.
    pub fine: &'a Bvh,
    /// Solo i volumi grandi: per cielo e rimbalzi.
    pub coarse: &'a Bvh,
    pub light: Light,
    pub lamps: Vec<Lamp>,
    /// Luce diffusa di riserva: quanto rende un raggio che finisce su una parete.
    pub ambient: f32,
    /// Oltre questo istante si usa una luce uniforme: una mappa malevola non deve bloccare il gioco.
    pub until: std::time::Instant,
}

const FAR: f32 = 16000.0;

/// Numero pseudocasuale 0..1 da due indici (sequenza R2 con scarto per punto).
fn jitter(i: usize, seed: usize) -> Vec2 {
    let s = (seed.wrapping_mul(0x9E37_79B9) ^ (seed >> 3).wrapping_mul(0x85EB_CA6B)) & 0xFFFF;
    let r = vec2(s as f32 / 65536.0, (s * 7919 & 0xFFFF) as f32 / 65536.0);
    (vec2(0.754_877_7, 0.569_840_3) * (i as f32 + 0.5) + r).fract()
}

impl Baker<'_> {
    pub fn late(&self) -> bool { std::time::Instant::now() > self.until }

    fn lamps_at(&self, p: Vec3, n: Vec3) -> f32 {
        self.lamps.iter().map(|l| {
            let d = l.pos - p;
            let len = d.length();
            if len >= l.radius { return 0.0; }
            let cos = if n == Vec3::ZERO { 0.5 } else { (n.dot(d) / len.max(1.0)).max(0.0) };
            if cos <= 0.0 { return 0.0; }
            let fade = 1.0 - (len / l.radius).powi(4);
            l.power * cos * fade * fade / (1.0 + (len / 70.0).powi(2)) * self.fine.light(p, d / len.max(0.01), (len - 14.0).max(0.0))
        }).sum()
    }

    /// Un raggio di raccolta: (cielo, sole rimbalzato, lampade).
    fn gather(&self, p: Vec3, d: Vec3) -> Vec3 {
        let Some((t, n, prim)) = self.coarse.closest(p, d, FAR) else {
            return if d.y > -0.05 { Vec3::X } else { vec3(0.35, 0.0, 0.0) };
        };
        let at = p + d * t + n * 0.6;
        let nl = n.dot(self.light.sun_dir);
        let sun = if nl > 0.0 { nl * self.coarse.light(at, self.light.sun_dir, FAR) } else { 0.0 };
        let near = (t / 220.0).min(1.0);
        vec3(self.ambient * near, prim.albedo * sun, prim.glow + prim.albedo * self.lamps_at(at, n))
    }

    /// Luce indiretta e lampade su una superficie.
    fn surface(&self, p: Vec3, n: Vec3, rays: usize, seed: usize) -> Vec3 {
        let (t, b) = n.any_orthonormal_pair();
        let mut sum = Vec3::ZERO;
        for i in 0..rays {
            let r = jitter(i, seed);
            let (s, c) = (r.x * std::f32::consts::TAU).sin_cos();
            let k = r.y.sqrt();
            sum += self.gather(p, (t * (c * k) + b * (s * k) + n * (1.0 - r.y).sqrt()).normalize());
        }
        lift(sum / rays as f32) + vec3(0.0, 0.0, self.lamps_at(p, n))
    }

    /// Sole con bordi morbidi: raggi sparsi sul disco solare e su un'area larga `spread`.
    pub fn sun(&self, p: Vec3, u: Vec3, v: Vec3, spread: f32, rays: usize, seed: usize) -> f32 {
        let l = self.light.sun_dir;
        let (a, b) = l.any_orthonormal_pair();
        (0..rays).map(|i| {
            let (r, q) = (jitter(i, seed) - 0.5, jitter(i, seed + 77) - 0.5);
            self.fine.light(p + (u * r.x + v * r.y) * spread, (l + (a * q.x + b * q.y) * 0.022).normalize(), FAR)
        }).sum::<f32>() / rays as f32
    }

    fn chart(&self, c: &Chart, luxel: f32) -> Vec<[u8; 4]> {
        let (w, h) = (c.w, c.h);
        // Indiretta su una griglia tre volte piu' larga.
        let (cw, ch) = ((w - 1).div_ceil(3) + 1, (h - 1).div_ceil(3) + 1);
        let mut soft: Vec<Option<Vec3>> = (0..cw * ch).map(|k| {
            if self.late() { return Some(vec3(0.5, 0.1, 0.0)); }
            let p = c.point((k % cw) as f32, (k / cw) as f32, cw, ch);
            (!self.coarse.inside(p)).then(|| self.surface(p, c.normal, 20, (k % cw) % 4 + (k / cw) % 4 * 4))
        }).collect();
        fill(&mut soft, ivec3(cw as i32, ch as i32, 1));
        let soft = blur(&soft, cw, ch);
        let lit = c.normal.dot(self.light.sun_dir) > 0.01;
        let at = |i: usize, j: usize| c.point(i as f32, j as f32, w, h);
        let mut hard: Vec<Option<f32>> = (0..w * h).map(|k| {
            if !lit { return Some(0.0); }
            if self.late() { return Some(1.0); }
            let p = at(k % w, k / w);
            (!self.coarse.inside(p)).then(|| self.fine.light(p, self.light.sun_dir, FAR))
        }).collect();
        if lit { fill(&mut hard, ivec3(w as i32, h as i32, 1)); }
        let hard: Vec<f32> = hard.into_iter().map(Option::unwrap_or_default).collect();
        let step = vec2(c.size.x / (w - 1) as f32, c.size.y / (h - 1) as f32).min(Vec2::splat(luxel));
        (0..w * h).map(|k| {
            let (i, j) = (k % w, k / w);
            let mut sun = hard[k];
            let edge = lit && (j.saturating_sub(1)..(j + 2).min(h)).any(|y| (i.saturating_sub(1)..(i + 2).min(w)).any(|x| (hard[y * w + x] - sun).abs() > 0.1));
            if edge && !self.late() && !self.coarse.inside(at(i, j)) { sun = self.sun(at(i, j), c.u * step.x, c.v * step.y, 1.7, 12, k); }
            let f = vec2(i as f32 / (w - 1) as f32 * (cw - 1) as f32, j as f32 / (h - 1) as f32 * (ch - 1) as f32);
            let (x, y) = ((f.x as usize).min(cw - 2), (f.y as usize).min(ch - 2));
            let (fx, fy) = (f.x - x as f32, f.y - y as f32);
            let s = |x: usize, y: usize| soft[y * cw + x];
            let m = s(x, y).lerp(s(x + 1, y), fx).lerp(s(x, y + 1).lerp(s(x + 1, y + 1), fx), fy);
            encode(m.extend(0.0).truncate().extend(sun))
        }).collect()
    }

    /// Calcola la lightmap (RGBA) su tutti i processori.
    pub fn lightmap(&self, charts: &[Chart], width: usize, height: usize, luxel: f32, progress: impl Fn(f32) + Sync) -> Vec<u8> {
        // Prima i pezzi grossi, cosi' i processori finiscono insieme.
        let mut order: Vec<usize> = (0..charts.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(charts[i].w * charts[i].h));
        let total = charts.iter().map(|c| c.w * c.h).sum::<usize>().max(1) as f32;
        let texels = AtomicUsize::new(0);
        let done = parallel(order.len(), |k| {
            let c = &charts[order[k]];
            let out = self.chart(c, luxel);
            progress(texels.fetch_add(c.w * c.h, Ordering::Relaxed) as f32 / total);
            out
        });
        let mut out = vec![255u8; width * height * 4];
        for (&i, texels) in order.iter().zip(done) {
            let c = &charts[i];
            for (j, line) in texels.chunks(c.w).enumerate() {
                let at = ((c.y + j) * width + c.x) * 4;
                out[at..at + c.w * 4].copy_from_slice(line.as_flattened());
            }
        }
        out
    }
}

/// Solleva i punti piu' bui: pochi raggi e un solo rimbalzo lascerebbero gli interni quasi neri.
fn lift(v: Vec3) -> Vec3 { let k = 1.0 - v.x.clamp(0.0, 1.0); vec3(v.x + 0.32 * k * k, v.y, v.z) }

/// xyz = cielo, rimbalzo, lampade; w = sole.
fn encode(v: Vec4) -> [u8; 4] { [v.w, v.x, v.y, v.z].map(|x| (x.clamp(0.0, 1.0).sqrt() * 255.0 + 0.5) as u8) }

/// Media pesata 3 x 3: toglie la grana dei pochi raggi per punto.
fn blur(cells: &[Option<Vec3>], w: usize, h: usize) -> Vec<Vec3> {
    (0..w * h).map(|k| {
        let (x, y) = (k % w, k / w);
        let (mut sum, mut total) = (Vec3::ZERO, 0.0);
        for j in y.saturating_sub(1)..(y + 2).min(h) {
            for i in x.saturating_sub(1)..(x + 2).min(w) {
                let Some(c) = cells[j * w + i] else { continue };
                let weight = (2 - i.abs_diff(x)) as f32 * (2 - j.abs_diff(y)) as f32;
                sum += c * weight;
                total += weight;
            }
        }
        if total > 0.0 { sum / total } else { Vec3::ZERO }
    }).collect()
}

/// Riempie i punti finiti dentro un solido con la media dei vicini.
fn fill<T: Copy + Default + std::ops::Add<Output = T> + std::ops::Mul<f32, Output = T>>(cells: &mut [Option<T>], n: IVec3) {
    if cells.iter().all(Option::is_some) { return; }
    for _ in 0..4 {
        let old = cells.to_vec();
        for (k, cell) in cells.iter_mut().enumerate().filter(|c| c.1.is_none()) {
            let k = k as i32;
            let p = ivec3(k % n.x, k / n.x % n.y, k / n.x / n.y);
            let near = [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y, IVec3::Z, IVec3::NEG_Z].iter().map(|d| p + *d)
                .filter(|q| q.cmpge(IVec3::ZERO).all() && q.cmplt(n).all()).filter_map(|q| old[(q.x + n.x * (q.y + n.y * q.z)) as usize]);
            let (sum, count) = near.fold((T::default(), 0.0), |(s, c), x| (s + x, c + 1.0));
            if count > 0.0 { *cell = Some(sum * (1.0 / count)); }
        }
    }
}

/// Esegue `f(0..n)` su tutti i processori, nell'ordine.
pub fn parallel<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(2, |x| x.get()).min(16);
    let mut all: Vec<(usize, T)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..workers).map(|_| s.spawn(|| {
            let mut out = vec![];
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n { return out; }
                out.push((i, f(i)));
            }
        })).collect();
        handles.into_iter().flat_map(|h| h.join().expect("luce")).collect()
    });
    all.sort_by_key(|x| x.0);
    all.into_iter().map(|x| x.1).collect()
}

/// Luce ambiente (cielo, rimbalzo, lampade) su una griglia 3D, per attori e arredi.
pub struct Volume { origin: Vec3, cell: f32, n: IVec3, cells: Vec<Vec3> }

impl Volume {
    pub fn new(baker: &Baker, min: Vec3, max: Vec3) -> Self {
        let size = (max - min).max(Vec3::ONE);
        let cell = (size.x * size.y * size.z / 24000.0).cbrt().max(56.0);
        let n = (size / cell).ceil().as_ivec3() + IVec3::ONE;
        let mut cells = parallel((n.y * n.z) as usize, |row| (0..n.x).map(|x| {
            if baker.late() { return Some(vec3(0.5, 0.1, 0.0)); }
            let row = row as i32;
            let p = min + vec3(x as f32, (row % n.y) as f32 + 0.25, (row / n.y) as f32) * cell;
            if baker.coarse.inside(p) { return None; }
            // Distribuzione uniforme sulla sfera (spirale); il cielo aperto vale 1.
            let rays = 24;
            let sum: Vec3 = (0..rays).map(|i| {
                let y = 1.0 - (i as f32 + 0.5) * 2.0 / rays as f32;
                let (s, c) = (i as f32 * 2.399_963).sin_cos();
                let r = (1.0 - y * y).sqrt();
                baker.gather(p, vec3(r * c, y, r * s))
            }).sum();
            Some(lift(sum / rays as f32 * vec3(1.6, 1.4, 1.4)) + vec3(0.0, 0.0, baker.lamps_at(p, Vec3::ZERO)))
        }).collect::<Vec<_>>()).concat();
        fill(&mut cells, n);
        Volume { origin: min, cell, n, cells: cells.into_iter().map(|c| c.unwrap_or_default().min(Vec3::ONE)).collect() }
    }

    /// Da valori gia' calcolati (mappe private).
    pub fn ready(origin: Vec3, cell: f32, n: IVec3, cells: Vec<Vec3>) -> Self { Volume { origin: origin - vec3(0.0, 0.25 * cell, 0.0), cell, n, cells } }

    pub fn at(&self, p: Vec3) -> Vec3 {
        let g = ((p - self.origin) / self.cell - vec3(0.0, 0.25, 0.0)).clamp(Vec3::ZERO, self.n.as_vec3() - 1.001);
        let (b, f) = (g.floor().as_ivec3(), g.fract());
        let c = |x, y, z| { let q = (b + ivec3(x, y, z)).min(self.n - 1); self.cells[(q.x + self.n.x * (q.y + self.n.y * q.z)) as usize] };
        let row = |y, z| c(0, y, z).lerp(c(1, y, z), f.x);
        row(0, 0).lerp(row(1, 0), f.y).lerp(row(0, 1).lerp(row(1, 1), f.y), f.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(min: Vec3, max: Vec3) -> Prim { Prim { min, max, shape: Shape::Box, albedo: 0.4, glow: 0.0, opacity: 1.0 } }

    #[test]
    fn a_tempo_scaduto_la_luce_e_uniforme_e_immediata() {
        // 2000 lastre una sull'altra: ogni raggio le tocca tutte.
        let bvh = Bvh::new((0..2000).map(|_| block(vec3(-9000.0, -1.0, -9000.0), vec3(9000.0, 0.0, 9000.0))).collect());
        let light = crate::gfx::Light { sun_dir: Vec3::Y, ..Default::default() };
        let started = std::time::Instant::now();
        let baker = Baker { fine: &bvh, coarse: &bvh, light, lamps: vec![], ambient: 0.3, until: started };
        let chart = Chart { origin: vec3(-9000.0, 0.0, 9000.0), u: Vec3::X, v: Vec3::NEG_Z, size: Vec2::splat(18000.0), normal: Vec3::Y, w: 900, h: 900, x: 0, y: 0 };
        assert_eq!(baker.lightmap(&[chart], 2048, 900, 20.0, |_| ()).len(), 2048 * 900 * 4);
        Volume::new(&baker, vec3(-9000.0, -1.0, -9000.0), vec3(9000.0, 500.0, 9000.0));
        assert!(started.elapsed().as_secs_f32() < 20.0);
    }

    #[test]
    fn raggi_ombre_e_interni() {
        let bvh = Bvh::new((0..40).map(|i| { let x = i as f32 * 10.0; block(vec3(x, 0.0, 0.0), vec3(x + 5.0, 5.0, 5.0)) }).collect());
        assert_eq!(bvh.light(vec3(202.0, 50.0, 2.0), -Vec3::Y, 1000.0), 0.0);
        assert_eq!(bvh.light(vec3(207.0, 50.0, 2.0), -Vec3::Y, 1000.0), 1.0);
        assert!(bvh.inside(vec3(202.0, 2.0, 2.0)) && !bvh.inside(vec3(207.0, 2.0, 2.0)));
        let (t, n, _) = bvh.closest(vec3(-10.0, 2.0, 2.0), Vec3::X, 1000.0).unwrap();
        assert!((t - 10.0).abs() < 1e-3 && n == -Vec3::X);
        let net = Bvh::new(vec![Prim::triangle([vec3(-9.0, 0.0, -9.0), vec3(9.0, 0.0, -9.0), vec3(0.0, 0.0, 9.0)], 0.5)]);
        assert_eq!(net.light(vec3(0.0, 5.0, 0.0), -Vec3::Y, 100.0), 0.5);
    }
}
