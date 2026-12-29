//! Vetri che si rompono, tramezzi in cui si aprono buchi e colpi che attraversano i muri.
//! Ogni pannello e' una griglia di celle: chi ospita decide quali cadono, in rete viaggiano solo i bit.
use crate::physics::{trace_hit, Brush};
use macroquad::math::{vec2, Vec2, Vec3};

pub const GLASS: usize = 34;
/// Cartongesso: i tramezzi in cui si possono aprire buchi (solo in CQB).
pub const SOFT: usize = 32;
const GLASS_CELL: f32 = 22.0;
const SOFT_CELL: f32 = 16.0;
const MAX_CELLS: usize = 480;
/// Pannelli per mappa: una mappa malevola non deve farne nascere all'infinito.
pub const MAX_PANELS: usize = 400;
/// Bordo del tramezzo che resta sempre in piedi, e altezza oltre la quale non si rompe.
/// Pannelli rotti in ogni pacchetto di rete.
const PER_PACKET: usize = 4;
const FRAME: f32 = 8.0;
const TOP: f32 = 80.0;
const SOFT_LIFE: f32 = 46.0;

#[derive(Clone, Debug)]
pub struct Panel {
    /// Solido della mappa a cui appartiene.
    pub brush: usize,
    pub glass: bool,
    pub min: Vec3,
    pub max: Vec3,
    /// Assi: spessore, larghezza, altezza (0 = x, 1 = y, 2 = z).
    pub axis: [usize; 3],
    /// Angolo della griglia lungo larghezza e altezza, lato delle celle, quante sono.
    pub from: Vec2,
    pub cell: Vec2,
    pub count: [usize; 2],
    /// Danno che ogni cella regge ancora; `gone` = caduta; `fixed` = non puo' cadere (ci si appoggia un altro muro).
    life: Vec<f32>,
    pub gone: Vec<bool>,
    fixed: Vec<bool>,
    /// Cambia a ogni modifica: serve a chi disegna e a chi spedisce.
    pub version: u32,
}

impl Panel {
    fn new(index: usize, b: &Brush) -> Option<Panel> {
        if b.ramp || b.hidden || !b.mesh.is_empty() || !matches!(b.material, GLASS | SOFT) { return None; }
        let size = b.max - b.min;
        let t = (0..3).min_by(|a, c| size[*a].total_cmp(&size[*c]))?;
        let glass = b.material == GLASS;
        if size[t] > if glass { 8.0 } else { 16.5 } || !glass && t == 1 { return None; }
        let axis = [t, if t == 0 { 2 } else { 0 }, if t == 1 { 2 } else { 1 }];
        let flat = |v: Vec3| vec2(v[axis[1]], v[axis[2]]);
        let (mut lo, mut hi) = (flat(b.min), flat(b.max));
        if !glass {
            (lo, hi) = (lo + FRAME, hi - FRAME);
            hi.y = hi.y.min(b.min.y + TOP);
            if (hi - lo).x < SOFT_CELL * 2.0 || (hi - lo).y < SOFT_CELL * 2.0 { return None; }
        }
        let mut side = if glass { GLASS_CELL } else { SOFT_CELL };
        let grid = |side: f32| [((hi.x - lo.x) / side).round().max(1.0) as usize, ((hi.y - lo.y) / side).round().max(1.0) as usize];
        while { let c = grid(side); c[0].saturating_mul(c[1]) > MAX_CELLS } { side *= 1.25; }
        let count = grid(side);
        let n = count[0] * count[1];
        Some(Panel { brush: index, glass, min: b.min, max: b.max, axis, from: lo, cell: (hi - lo) / vec2(count[0] as f32, count[1] as f32), count,
            life: vec![if glass { 1.0 } else { SOFT_LIFE }; n], gone: vec![false; n], fixed: vec![false; n], version: 0 })
    }

    fn flat(&self, p: Vec3) -> Vec2 { vec2(p[self.axis[1]], p[self.axis[2]]) }
    fn rect(&self, k: usize) -> (Vec2, Vec2) {
        let a = self.from + vec2((k % self.count[0]) as f32, (k / self.count[0]) as f32) * self.cell;
        (a, a + self.cell)
    }
    pub fn center(&self, k: usize) -> Vec3 {
        let (a, b) = self.rect(k);
        let mut p = (self.min + self.max) * 0.5;
        (p[self.axis[1]], p[self.axis[2]]) = ((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
        p
    }
    /// Celle cadute sul bordo di un buco: (estremi, verso l'interno del buco).
    pub fn edges(&self) -> Vec<(Vec2, Vec2, Vec2)> {
        let (w, h) = (self.count[0], self.count[1]);
        let mut out = vec![];
        for k in (0..self.gone.len()).filter(|k| self.gone[*k]) {
            let ((x, y), (a, b)) = ((k % w, k / w), self.rect(k));
            if x == 0 || !self.gone[k - 1] { out.push((a, vec2(a.x, b.y), Vec2::X)); }
            if x + 1 == w || !self.gone[k + 1] { out.push((vec2(b.x, a.y), b, -Vec2::X)); }
            if y == 0 || !self.gone[k - w] { out.push((a, vec2(b.x, a.y), Vec2::Y)); }
            if y + 1 == h || !self.gone[k + w] { out.push((vec2(a.x, b.y), b, -Vec2::Y)); }
        }
        out
    }
    pub fn normal(&self) -> Vec3 { let mut n = Vec3::ZERO; n[self.axis[0]] = 1.0; n }
    pub fn damaged(&self) -> bool { self.version > 0 && self.gone.iter().any(|g| *g) }
    pub fn holes(&self) -> Vec<(Vec2, Vec2)> { (0..self.gone.len()).filter(|k| self.gone[*k]).map(|k| self.rect(k)).collect() }

    /// Toglie una cella; con piu' di meta' del vetro a terra cade anche il resto.
    fn drop(&mut self, k: usize) -> bool {
        if self.gone[k] || self.fixed[k] { return false; }
        self.gone[k] = true;
        self.version = self.version.wrapping_add(1).max(1);
        true
    }

    /// Danno in un punto: pieno al centro, meno fino a `radius`. Ritorna le celle cadute.
    fn hurt(&mut self, at: Vec3, damage: f32, radius: f32) -> Vec<usize> {
        let p = self.flat(at);
        let mut fell = vec![];
        for k in 0..self.gone.len() {
            if self.gone[k] || self.fixed[k] { continue; }
            let (a, b) = self.rect(k);
            let d = p.distance(p.clamp(a, b));
            if d > radius { continue; }
            self.life[k] -= damage * (1.0 - d / radius.max(0.01)).max(0.0);
            if self.life[k] <= 0.0 { fell.push(k); }
        }
        // celle rimaste appese senza niente attorno: cadono anche loro
        for &k in &fell { self.drop(k); }
        let around = |k: usize| { let (x, y, w, h) = (k % self.count[0], k / self.count[0], self.count[0], self.count[1]);
            [(x > 0).then(|| k - 1), (x + 1 < w).then_some(k + 1), (y > 0).then(|| k - w), (y + 1 < h).then_some(k + w)] };
        let loose: Vec<usize> = (0..self.gone.len()).filter(|&k| !self.gone[k] && !self.fixed[k] && around(k).iter().all(|n| n.is_some_and(|n| self.gone[n]))).collect();
        for k in loose { if self.drop(k) { fell.push(k); } }
        if self.glass && self.gone.iter().filter(|g| **g).count() * 2 > self.gone.len() {
            for k in 0..self.gone.len() { if self.drop(k) { fell.push(k); } }
        }
        fell
    }

    /// Cio' che resta in piedi, in pochi rettangoli.
    pub fn solid(&self) -> Vec<(Vec2, Vec2)> { without((self.flat(self.min), self.flat(self.max)), &self.holes()) }

    fn pieces(&self) -> impl Iterator<Item = Brush> + '_ {
        self.solid().into_iter().map(|(a, b)| {
            let (mut lo, mut hi) = (self.min, self.max);
            (lo[self.axis[1]], lo[self.axis[2]], hi[self.axis[1]], hi[self.axis[2]]) = (a.x, a.y, b.x, b.y);
            let mut b = Brush::block(lo, hi);
            (b.material, b.piece) = (if self.glass { GLASS } else { SOFT }, true);
            b
        })
    }
}

/// Toglie i rettangoli `holes` da `r` (minimo, massimo) e ricompone il resto in pochi rettangoli.
pub fn without(r: (Vec2, Vec2), holes: &[(Vec2, Vec2)]) -> Vec<(Vec2, Vec2)> {
    if holes.is_empty() { return vec![r]; }
    let cuts = |a: f32, b: f32, f: &dyn Fn(&(Vec2, Vec2)) -> [f32; 2]| {
        let mut v: Vec<f32> = holes.iter().flat_map(f).filter(|x| *x > a + 0.02 && *x < b - 0.02).chain([a, b]).collect();
        v.sort_by(f32::total_cmp);
        v.dedup_by(|x, y| (*x - *y).abs() < 0.02);
        v
    };
    let (xs, ys) = (cuts(r.0.x, r.1.x, &|h| [h.0.x, h.1.x]), cuts(r.0.y, r.1.y, &|h| [h.0.y, h.1.y]));
    let (w, h) = (xs.len() - 1, ys.len() - 1);
    let mut free = vec![true; w * h];
    for q in holes {
        for j in 0..h {
            let y = (ys[j] + ys[j + 1]) * 0.5;
            if y < q.0.y || y > q.1.y { continue; }
            for i in 0..w { let x = (xs[i] + xs[i + 1]) * 0.5; if x > q.0.x && x < q.1.x { free[j * w + i] = false; } }
        }
    }
    let mut out = vec![];
    for j in 0..h {
        for i in 0..w {
            if !free[j * w + i] { continue; }
            let mut i2 = i + 1;
            while i2 < w && free[j * w + i2] { i2 += 1; }
            let mut j2 = j + 1;
            while j2 < h && (i..i2).all(|x| free[j2 * w + x]) { j2 += 1; }
            for y in j..j2 { free[y * w + i..y * w + i2].fill(false); }
            out.push((vec2(xs[i], ys[j]), vec2(xs[i2], ys[j2])));
        }
    }
    out
}

/// Pannelli della mappa, sempre nello stesso ordine per tutti.
pub fn find(map: &[Brush]) -> Vec<Panel> {
    let mut out: Vec<Panel> = map.iter().enumerate().filter(|(_, b)| !b.piece).filter_map(|(i, b)| Panel::new(i, b)).take(MAX_PANELS).collect();
    for p in out.iter_mut().filter(|p| !p.glass) {
        // Dove si appoggia un altro muro o un solaio la cella resta: dietro non ci sarebbe la faccia.
        for (_, o) in map.iter().enumerate().filter(|(i, o)| *i != p.brush && !o.piece && o.material != GLASS
            && o.min.cmple(p.max + 0.6).all() && o.max.cmpge(p.min - 0.6).all()) {
            let (a, b) = (p.flat(o.min), p.flat(o.max));
            for k in 0..p.gone.len() {
                let (lo, hi) = p.rect(k);
                if a.cmplt(hi - 0.1).all() && b.cmpgt(lo + 0.1).all() { p.fixed[k] = true; }
            }
        }
    }
    // Ogni tanto un montante che resta in piedi: anche la bomba non butta giu' una parete intera.
    for p in out.iter_mut().filter(|p| !p.glass && p.count[0] > 7) {
        for k in 0..p.gone.len() { p.fixed[k] |= k % p.count[0] % 6 == 5; }
    }
    // un pannello tutto bloccato non serve
    out.retain(|p| p.glass || p.fixed.iter().filter(|f| !**f).count() >= 4);
    out
}

pub fn signature(panels: &[Panel]) -> u64 { panels.iter().fold(7, |h, p| h.wrapping_mul(1_000_003) ^ p.version as u64) }

/// Cella caduta, per chi disegna e per i suoni.
#[derive(Clone, Copy, Debug)]
pub struct Fall { pub glass: bool, pub at: Vec3, pub normal: Vec3, pub size: f32 }

#[derive(Default)]
pub struct Walls {
    pub panels: Vec<Panel>,
    /// Quanti solidi ha la mappa intera: oltre ci sono i resti dei pannelli rotti.
    whole: usize,
    /// Cambia quando si rimette tutto a posto.
    pub epoch: u32,
    pub fallen: Vec<Fall>,
}

impl Walls {
    pub fn new(map: &[Brush]) -> Self { Walls { panels: find(map), whole: map.len(), ..Default::default() } }

    /// Tutto di nuovo intero.
    pub fn repair(&mut self, map: &mut Vec<Brush>) {
        if self.whole == 0 { return; }
        map.truncate(self.whole);
        self.epoch = (self.epoch + 1) % 1024;
        for p in &mut self.panels {
            let full = if p.glass { 1.0 } else { SOFT_LIFE };
            if p.damaged() { p.version = p.version.wrapping_add(1).max(1); }
            p.gone.fill(false);
            p.life.fill(full);
            map[p.brush].off = false;
        }
        self.fallen.clear();
    }

    /// Rimette nella mappa i resti dei pannelli rotti.
    fn rebuild(&mut self, map: &mut Vec<Brush>) {
        map.truncate(self.whole);
        for p in &self.panels {
            let broken = p.gone.iter().any(|g| *g);
            map[p.brush].off = broken;
            if broken { map.extend(p.pieces()); }
        }
    }

    fn fell(&mut self, i: usize, cells: &[usize]) {
        let p = &self.panels[i];
        for &k in cells { if self.fallen.len() < 400 { self.fallen.push(Fall { glass: p.glass, at: p.center(k), normal: p.normal(), size: p.cell.max_element() }); } }
    }

    /// Colpisce il pannello a cui appartiene il solido `index` della mappa.
    pub fn strike(&mut self, map: &mut Vec<Brush>, index: usize, at: Vec3, damage: f32, soft: bool) {
        let Some(i) = self.panel_of(index, at) else { return };
        let p = &mut self.panels[i];
        if !p.glass && !soft { return; }
        let fell = if p.glass { p.hurt(at, 100.0, 46.0) } else { p.hurt(at, damage, 11.0) };
        if fell.is_empty() { return; }
        self.fell(i, &fell);
        self.rebuild(map);
    }

    fn panel_of(&self, index: usize, at: Vec3) -> Option<usize> {
        if index < self.whole { return self.panels.iter().position(|p| p.brush == index); }
        self.panels.iter().position(|p| at.cmpge(p.min - 0.5).all() && at.cmple(p.max + 0.5).all())
    }

    /// Esplosione: apre buchi in tutto cio' che si rompe entro `radius`.
    pub fn blast(&mut self, map: &mut Vec<Brush>, at: Vec3, radius: f32, damage: f32, soft: bool) {
        let mut any = false;
        for i in 0..self.panels.len() {
            let p = &mut self.panels[i];
            if !p.glass && !soft { continue; }
            let reach = if p.glass { radius * 1.6 } else { radius };
            let gap = at.distance(at.clamp(p.min, p.max));
            if gap >= reach { continue; }
            // sul pannello l'onda disegna un cerchio
            let circle = (reach * reach - gap * gap).sqrt();
            let fell = p.hurt(at, if p.glass { 500.0 } else { damage * (1.0 - gap / reach) }, circle);
            any |= !fell.is_empty();
            self.fell(i, &fell);
        }
        if any { self.rebuild(map); }
    }

    /// Cambia ogni volta che cambia qualcosa: chi disegna rifa' la geometria solo allora.
    pub fn signature(&self) -> u64 { signature(&self.panels) }

    // ------------------------------------------------------------ rete
    /// Qualche pannello rotto per pacchetto, a turno: [quanti, epoca, pannelli della mappa, (numero, celle a gruppi di 24)...].
    pub fn pack(&self, turn: usize) -> Vec<f32> {
        let broken: Vec<usize> = (0..self.panels.len()).filter(|&i| self.panels[i].damaged()).collect();
        let n = broken.len().min(PER_PACKET);
        let mut out = vec![n as f32, self.epoch as f32, self.panels.len() as f32];
        for j in 0..n {
            let i = broken[(turn * n + j) % broken.len()];
            out.push(i as f32);
            out.extend(self.panels[i].gone.chunks(24).map(|c| c.iter().enumerate().map(|(b, g)| (*g as u32) << b).sum::<u32>() as f32));
        }
        out
    }

    /// Legge cio' che scrive `pack`; None (e non tocca niente) se non torna.
    pub fn unpack(&mut self, map: &mut Vec<Brush>, v: &[f32]) -> Option<()> {
        let whole = |x: f32, max: usize| (x.fract() == 0.0 && (0.0..=max as f32).contains(&x)).then_some(x as usize);
        let (n, epoch) = (whole(*v.first()?, PER_PACKET)?, whole(*v.get(1)?, 1023)? as u32);
        if v.get(2) != Some(&(self.panels.len() as f32)) { return None; } // altra mappa
        // prima si controlla tutto, poi si tocca la mappa
        let (mut at, mut list) = (3, vec![]);
        for _ in 0..n {
            let i = whole(*v.get(at)?, MAX_PANELS)?;
            let Some(p) = self.panels.get(i) else { return None };
            let words = p.gone.len().div_ceil(24);
            let bits = v.get(at + 1..at + 1 + words)?;
            if !bits.iter().all(|x| whole(*x, (1 << 24) - 1).is_some()) { return None; }
            list.push((i, bits.to_vec()));
            at += 1 + words;
        }
        if at != v.len() { return None; }
        if epoch != self.epoch { self.repair(map); self.epoch = epoch; }
        let mut any = false;
        for (i, bits) in list {
            let p = &mut self.panels[i];
            let fresh: Vec<usize> = (0..p.gone.len()).filter(|&k| bits[k / 24] as u32 >> (k % 24) & 1 == 1 && p.drop(k)).collect();
            any |= !fresh.is_empty();
            self.fell(i, &fresh);
        }
        if any { self.rebuild(map); }
        Some(())
    }
}

// ------------------------------------------------------------ colpi attraverso i muri

/// Quanto un materiale frena un colpo, per unita' di spessore (32 unita' = 1 m).
fn hardness(b: &Brush) -> f32 { if b.material == 0 && b.hidden { 1.6 } else { hardness_of(b.material) } } // 1.6: arredi
fn hardness_of(material: usize) -> f32 {
    match material {
        GLASS => 0.05,
        SOFT | 31 | 33 => 0.8,               // cartongesso, moquette, controsoffitto
        14 | 15 | 26 | 35 => 1.3,            // legno, casse, siepi
        3..=6 => 2.4,                        // intonaco
        16..=21 => 4.0,                      // lamiere e acciaio
        _ => 5.0,                            // cemento, mattoni, pietra, terra
    }
}

/// Forza di penetrazione dell'arma (0 = si ferma al primo ostacolo).
pub fn power(weapon: usize) -> f32 { match weapon { 1 | 2 => 9.0, 3 => 14.0, 9 => 78.0, 10 => 26.0, 11 => 42.0, _ => 0.0 } }

/// Un muro attraversato (o quello che ferma il colpo, con `exit` = None).
#[derive(Clone, Copy, Debug)]
pub struct Pierce { pub entry: Vec3, pub normal: Vec3, pub exit: Option<Vec3>, pub index: usize, /** Forza rimasta dopo, 0..1. */ pub left: f32 }

/// Muri incontrati da un colpo, in ordine, fino a quello che lo ferma.
pub fn pierce(map: &[Brush], from: Vec3, to: Vec3, power: f32) -> Vec<Pierce> {
    let dir = (to - from).normalize_or_zero();
    let (mut at, mut force, mut out) = (from, power, vec![]);
    for _ in 0..8 {
        let Some((f, normal, index)) = trace_hit(at, to, map) else { break };
        let entry = at.lerp(to, f);
        let b = &map[index];
        if let Some(s) = &b.soup {
            // Triangoli: il muro finisce alla prima faccia vista da dietro; se la prossima si vede davanti, era una lastra sottile.
            let reach = 64.0;
            let depth = match trace_hit(entry + dir * 0.3, entry + dir * reach, map) { Some((f, n, _)) if n.dot(dir) < 0.0 => Some(f * reach + 0.3), _ => None };
            let cost = depth.unwrap_or(0.0) * hardness_of(s.material(entry));
            let Some(depth) = depth.filter(|_| power > 0.0 && cost < force) else { out.push(Pierce { entry, normal, exit: None, index, left: 0.0 }); break };
            force -= cost;
            let exit = entry + dir * (depth + 0.1);
            out.push(Pierce { entry, normal, exit: Some(exit), index, left: force / power });
            if (to - exit).dot(dir) <= 0.0 { break; }
            at = exit;
            continue;
        }
        // spessore lungo il colpo: dove la retta esce da tutti i piani del solido
        let depth = b.planes.iter().filter(|(n, _)| n.dot(dir) > 1e-4).map(|(n, d)| (d - n.dot(entry)) / n.dot(dir)).fold(f32::INFINITY, f32::min).max(0.0);
        let cost = depth * hardness(b);
        if !b.mesh.is_empty() || !depth.is_finite() || power <= 0.0 && b.material != GLASS || b.material != GLASS && cost >= force {
            out.push(Pierce { entry, normal, exit: None, index, left: 0.0 });
            break;
        }
        force = (force - cost).max(0.0);
        let exit = entry + dir * (depth + 0.1);
        out.push(Pierce { entry, normal, exit: Some(exit), index, left: if power > 0.0 { force / power } else { 1.0 } });
        if (to - exit).dot(dir) <= 0.0 { break; }
        at = exit;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::math::vec3;

    fn wall(material: usize, thick: f32) -> Vec<Brush> {
        let mut floor = Brush::block(vec3(-500.0, -32.0, -500.0), vec3(500.0, 0.0, 500.0));
        floor.material = 2;
        let mut b = Brush::block(vec3(0.0, 0.0, -100.0), vec3(thick, 104.0, 100.0));
        b.material = material;
        vec![floor, b]
    }
    fn open(map: &[Brush], y: f32, z: f32) -> bool { crate::physics::trace(vec3(-50.0, y, z), vec3(50.0, y, z), Vec3::ZERO, map).0 >= 1.0 }

    #[test]
    fn il_vetro_cade_dove_lo_si_colpisce_e_torna_intero() {
        let mut map = wall(GLASS, 2.0);
        let mut w = Walls::new(&map);
        assert_eq!(w.panels.len(), 1);
        w.strike(&mut map, 1, vec3(0.0, 40.0, -60.0), 10.0, false);
        assert!(open(&map, 40.0, -60.0) && !open(&map, 40.0, 60.0));
        assert!(!w.fallen.is_empty() && map.len() > 2);
        // colpendo il pezzo rimasto si trova lo stesso pannello
        let (_, _, i) = trace_hit(vec3(-50.0, 40.0, 60.0), vec3(50.0, 40.0, 60.0), &map).unwrap();
        w.strike(&mut map, i, vec3(0.0, 40.0, 60.0), 10.0, false);
        assert!(open(&map, 40.0, 60.0));
        w.blast(&mut map, vec3(-30.0, 40.0, 0.0), 100.0, 100.0, false);
        assert!(open(&map, 100.0, 95.0), "con meta' vetro a terra cade tutto");
        w.repair(&mut map);
        assert!(map.len() == 2 && !open(&map, 40.0, -60.0));
    }

    #[test]
    fn nel_tramezzo_si_aprono_buchi_ma_la_struttura_resta() {
        let mut map = wall(SOFT, 9.6);
        let mut w = Walls::new(&map);
        for _ in 0..3 { w.strike(&mut map, 1, vec3(0.0, 40.0, 38.0), 14.0, true); }
        assert!(!open(&map, 40.0, 38.0), "tre colpi non bastano");
        w.strike(&mut map, 1, vec3(0.0, 40.0, 38.0), 14.0, false);
        for _ in 0..2 { w.strike(&mut map, 1, vec3(0.0, 40.0, 38.0), 14.0, true); }
        assert!(open(&map, 40.0, 38.0) && !open(&map, 40.0, 70.0));
        w.blast(&mut map, vec3(-10.0, 40.0, 0.0), 9000.0, 1e9, true);
        for (y, z) in [(40.0, 60.0), (20.0, -85.0), (70.0, 25.0)] { assert!(open(&map, y, z)); }
        for (y, z) in [(3.0, 0.0), (90.0, 0.0), (40.0, 97.0), (40.0, -97.0), (40.0, -8.0)] { assert!(!open(&map, y, z), "{y} {z} deve restare"); }
        // dal buco grande passa una persona
        let mut p = crate::physics::Player { pos: vec3(-60.0, 0.1, 38.0), tactical: true, ..Default::default() };
        for _ in 0..80 { p.tick(&crate::physics::Input { forward: 1.0, ..Default::default() }, &map); }
        assert!(p.pos.x > 60.0, "{}", p.pos);
    }

    #[test]
    fn un_muro_appoggiato_blocca_le_celle() {
        let mut map = wall(SOFT, 9.6);
        let mut o = Brush::block(vec3(9.6, 0.0, -5.0), vec3(200.0, 104.0, 5.0));
        o.material = 4;
        map.push(o);
        let mut w = Walls::new(&map);
        w.blast(&mut map, vec3(-10.0, 40.0, 0.0), 9000.0, 1e9, true);
        assert!(!open(&map, 40.0, 0.0) && open(&map, 40.0, 60.0));
    }

    #[test]
    fn i_colpi_attraversano_secondo_materiale_spessore_e_arma() {
        let through = |material: usize, thick: f32, weapon: usize| {
            let map = wall(material, thick);
            let l = pierce(&map, vec3(-50.0, 40.0, 0.0), vec3(400.0, 40.0, 0.0), power(weapon));
            assert_eq!(l[0].index, 1);
            l[0].exit.map(|e| { assert!((e.x - thick).abs() < 0.5); l[0].left })
        };
        assert!(through(SOFT, 9.6, 10).unwrap() > 0.6);
        assert!(through(4, 9.6, 10).unwrap() < 0.2, "l'MP5K passa a fatica l'intonaco");
        assert!(through(4, 9.6, 11).unwrap() > through(4, 9.6, 10).unwrap());
        assert!(through(1, 9.6, 11).is_none() && through(1, 9.6, 9).is_some(), "il cemento sottile solo il cecchino");
        assert!(through(1, 32.0, 9).is_none() && through(7, 32.0, 9).is_none());
        assert!(through(GLASS, 2.0, 1).unwrap() > 0.9);
        assert!(through(SOFT, 9.6, 6).is_none());
        // due tramezzi di fila
        let mut map = wall(SOFT, 9.6);
        let mut b = Brush::block(vec3(100.0, 0.0, -100.0), vec3(109.6, 104.0, 100.0));
        b.material = SOFT;
        map.push(b);
        let l = pierce(&map, vec3(-50.0, 40.0, 0.0), vec3(400.0, 40.0, 0.0), power(10));
        assert!(l.len() == 2 && l[1].left < l[0].left && l[1].exit.is_some());
    }

    #[test]
    fn le_mappe_hanno_vetri_e_tramezzi() {
        for (name, text) in crate::maps::all() {
            let panels = find(&crate::maps::parse(&text).0);
            let (glass, soft) = (panels.iter().filter(|p| p.glass).count(), panels.iter().filter(|p| !p.glass).count());
            println!("{name}: {glass} vetri, {soft} tramezzi, {} celle", panels.iter().map(|p| p.gone.len()).sum::<usize>());
            if std::env::var("ELENCO").is_ok_and(|m| name.starts_with(&m)) { for p in &panels { println!("  {} {:?} {:?} blocco {:?}..{:?} fisse {}/{}", if p.glass { "vetro" } else { "tramezzo" }, p.axis, p.count, p.min / 32.0, p.max / 32.0, p.fixed.iter().filter(|f| **f).count(), p.gone.len()); } }
        }
    }

    #[test]
    fn tutto_distrutto_la_mappa_resta_maneggevole() {
        for (name, text) in crate::maps::all().into_iter().filter(|m| m.0.contains("CQB")) {
            let mut map = crate::maps::parse(&text).0;
            let (mut w, whole) = (Walls::new(&map), map.len());
            let at: Vec<Vec3> = w.panels.iter().map(|p| p.center(p.gone.len() / 2)).collect();
            for p in at { w.blast(&mut map, p, 70.0, 300.0, true); }
            println!("{name}: {whole} solidi, {} con tutto rotto", map.len());
            assert!(map.len() < whole * 4);
        }
    }

    #[test]
    fn la_rete_porta_gli_stessi_buchi() {
        let text = crate::maps::all().into_iter().find(|m| m.0.starts_with("Uffici")).unwrap().1;
        let (mut a, mut b) = (crate::maps::parse(&text).0, crate::maps::parse(&text).0);
        let (mut host, mut guest) = (Walls::new(&a), Walls::new(&b));
        println!("{} pannelli, {} celle", host.panels.len(), host.panels.iter().map(|p| p.gone.len()).sum::<usize>());
        for k in 0..12 { let p = host.panels[k * 5 % host.panels.len()].center(3); host.blast(&mut a, p, 90.0, 300.0, true); }
        let n = host.panels.iter().filter(|p| p.damaged()).count();
        assert!(n > 8);
        for turn in 0..n { let v = host.pack(turn); assert!(v.len() < 100); assert!(guest.unpack(&mut b, &v).is_some()); }
        assert!(host.panels.iter().zip(&guest.panels).all(|(x, y)| x.gone == y.gone) && a.len() == b.len());
        assert!(!guest.fallen.is_empty());
        host.repair(&mut a);
        guest.unpack(&mut b, &host.pack(0));
        assert!(guest.panels.iter().all(|p| !p.damaged()) && b.len() == a.len());
        let n = guest.panels.len() as f32;
        for bad in [vec![], vec![1.0], vec![0.0, 0.0, n + 1.0], vec![0.0, 0.0, n, 7.0], vec![1.0, 0.0, n, 999.0], vec![9.0, 0.0, n], vec![1.0, 0.0, n, 0.0], vec![1.0, 0.0, n, 0.0, 0.5], vec![1.0, 0.0, n, 0.0, 1e9], vec![0.0, f32::NAN, n]] { assert!(guest.unpack(&mut b, &bad).is_none(), "{bad:?}"); }
    }
}
