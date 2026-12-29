//! Granate (solo CQB): regole, fisica e zone attive. Le decide chi ospita; qui non c'e' niente
//! di casuale, quindi lo stesso lancio da' sempre lo stesso risultato. I disegni sono in grenades_fx.rs.
use crate::game::{look, Mode, World};
use crate::physics::{trace, Brush, TICK};
use macroquad::math::{ivec3, vec3, IVec3, Vec3};
use macroquad::rand::gen_range;

pub const FRAG: usize = 20;
pub const FLASH: usize = 21;
pub const SMOKE: usize = 22;
pub const FIRE: usize = 23;
pub const DECOY: usize = 24;
/// Nell'ordine degli id 20..=24.
pub const NAMES: [&str; 5] = ["Frammentazione", "Flash", "Fumogena", "Incendiaria", "Esca"];
pub const LIMITS: [u8; 5] = [1, 2, 1, 1, 1];
pub const MAX_CARRIED: u8 = 4;
pub const MAX_NADES: usize = 32;
pub const MAX_ZONES: usize = 16;
pub const THROW_WAIT: f32 = 0.7;

pub const SMOKE_LIFE: f32 = 15.0;
pub const FIRE_LIFE: f32 = 6.0;
pub const DECOY_LIFE: f32 = 10.0;
/// Distanza tra le celle di fumo e di fuoco.
pub const SMOKE_STEP: f32 = 44.0;
pub const FIRE_STEP: f32 = 34.0;

const SIZE: Vec3 = vec3(2.5, 2.5, 2.5);
const GRAVITY: f32 = 800.0;
const LIFT: f32 = 0.12; // si lancia un po' piu' in alto di dove si guarda

/// Eventi `game::Event` con kind = EVENT: il tipo sta in `flags`.
pub const EVENT: u8 = 5;
pub const E_BOUNCE: u8 = 0;
pub const E_FRAG: u8 = 1;
pub const E_FLASH: u8 = 2;
pub const E_SMOKE: u8 = 3;
pub const E_FIRE: u8 = 4;
pub const E_DECOY: u8 = 5; // +1 se imita la M4
pub const E_THROW: u8 = 7;
pub const E_DECOY_ON: u8 = 8;

/// Granata in volo.
#[derive(Clone)]
pub struct Nade { pub kind: usize, pub pos: Vec3, pub vel: Vec3, pub age: f32, pub owner: u32, calm: f32, floor: bool }

impl Nade {
    pub fn new(kind: usize, pos: Vec3, vel: Vec3, owner: u32) -> Self { Nade { kind, pos, vel, age: 0.0, owner, calm: 0.0, floor: false } }

    /// Un passo di fisica; ritorna vero se ha battuto forte. `bodies` = piedi dei giocatori contro cui rimbalza.
    fn step(&mut self, map: &[Brush], bodies: &[Brush]) -> bool {
        self.age += TICK;
        self.vel.y -= GRAVITY * TICK;
        let (mut left, mut loud) = (1.0f32, false);
        self.floor = false;
        for _ in 0..3 {
            let to = self.pos + self.vel * TICK * left;
            let (mut f, mut n) = trace(self.pos, to, SIZE, map);
            let (g, m) = trace(self.pos, to, SIZE, bodies);
            if g < f { (f, n) = (g, m); }
            self.pos = self.pos.lerp(to, f);
            if f >= 1.0 || n == Vec3::ZERO { break; }
            let into = self.vel.dot(n);
            let hard = into < -70.0;
            loud |= into < -120.0;
            self.vel -= n * into * if hard { 1.45 } else { 1.0 };
            let along = self.vel - n * self.vel.dot(n);
            self.vel -= along * if hard { 0.28 } else { 5.0 * TICK };
            self.floor |= n.y > 0.7;
            left *= 1.0 - f;
        }
        if self.floor && self.vel.length() < 25.0 { self.vel = Vec3::ZERO; self.calm += TICK; } else { self.calm = 0.0; }
        loud
    }

    fn ready(&self) -> bool {
        match self.kind {
            FRAG => self.age >= 1.8,
            FLASH => self.age >= 1.6,
            FIRE => self.floor || self.age >= 2.0,
            _ => self.calm > 0.1 || self.age >= 4.0,
        }
    }
}

/// Fumo, fuoco o esca a terra. Le celle dipendono solo da mappa e posizione: in rete non viaggiano.
pub struct Zone { pub id: u32, pub kind: usize, pub pos: Vec3, pub age: f32, pub owner: u32, pub cells: Vec<Vec3> }

impl Zone {
    pub fn new(id: u32, kind: usize, pos: Vec3, owner: u32, map: &[Brush]) -> Self {
        let cells = match kind { SMOKE => smoke_cells(pos, map), FIRE => fire_cells(pos, map), _ => vec![] };
        Zone { id, kind, pos, age: 0.0, owner, cells }
    }
    pub fn life(&self) -> f32 { match self.kind { SMOKE => SMOKE_LIFE, FIRE => FIRE_LIFE, _ => DECOY_LIFE } }

    /// Quanto e' presente la cella `i`, da 0 a 1: la zona si allarga in fretta e svanisce piano.
    pub fn density(&self, i: usize) -> f32 {
        let (grow, fade) = if self.kind == SMOKE { (0.9, 3.0) } else { (0.5, 1.0) };
        let born = grow * i as f32 / self.cells.len().max(1) as f32;
        ((self.age - born) * 3.0).clamp(0.0, 1.0) * ((self.life() - self.age) / fade).clamp(0.0, 1.0)
    }
}

/// Riempimento a partire da un punto: prima le celle piu' vicine, senza attraversare i muri.
fn flood(start: Vec3, steps: &[IVec3], max: usize, far: f32, next: impl Fn(Vec3, IVec3) -> Option<Vec3>) -> Vec<Vec3> {
    let mut seen = std::collections::HashSet::from([IVec3::ZERO]);
    let mut open = vec![(0.0f32, IVec3::ZERO, start)];
    let mut out = vec![];
    while out.len() < max && !open.is_empty() {
        let i = (0..open.len()).fold(0, |best, i| if open[i].0 < open[best].0 { i } else { best });
        let (_, key, at) = open.remove(i);
        out.push(at);
        for &d in steps {
            if seen.contains(&(key + d)) { continue; }
            let Some(p) = next(at, d) else { continue };
            // la nuvola e' piu' larga che alta
            let away = ((p - start) * vec3(1.0, 1.35, 1.0)).length();
            if away > far { continue; }
            seen.insert(key + d);
            open.push((away, key + d, p));
        }
    }
    out
}

const AROUND: [IVec3; 6] = [ivec3(1, 0, 0), ivec3(-1, 0, 0), ivec3(0, 0, 1), ivec3(0, 0, -1), ivec3(0, 1, 0), ivec3(0, -1, 0)];

fn smoke_cells(pos: Vec3, map: &[Brush]) -> Vec<Vec3> {
    let up = vec3(0.0, 20.0, 0.0);
    let start = pos + up * trace(pos, pos + up, SIZE, map).0;
    flood(start, &AROUND, 90, 210.0, |at, d| {
        let to = at + d.as_vec3() * SMOKE_STEP;
        (trace(at, to, Vec3::splat(4.0), map).0 >= 1.0).then_some(to)
    })
}

fn fire_cells(pos: Vec3, map: &[Brush]) -> Vec<Vec3> {
    let ext = vec3(6.0, 1.0, 6.0);
    flood(pos, &AROUND[..4], 30, 125.0, |at, d| {
        let (from, to) = (at + vec3(0.0, 18.0, 0.0), at + vec3(0.0, 18.0, 0.0) + d.as_vec3() * FIRE_STEP);
        if trace(at, from, ext, map).0 < 1.0 || trace(from, to, ext, map).0 < 1.0 { return None; }
        let down = to - vec3(0.0, 60.0, 0.0);
        let (f, n) = trace(to, down, ext, map);
        (f < 1.0 && n.y > 0.7).then(|| to.lerp(down, f))
    })
}

/// Vero se il fumo nasconde `b` a chi guarda da `a`.
pub fn smoke_between(zones: &[Zone], a: Vec3, b: Vec3) -> bool {
    let near = |p: Vec3| {
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared().max(1.0)).clamp(0.0, 1.0);
        (a + ab * t).distance(p)
    };
    zones.iter().filter(|z| z.kind == SMOKE && near(z.pos) < 260.0).any(|z| {
        z.cells.iter().enumerate().filter(|(i, c)| near(**c) < 34.0 && z.density(*i) > 0.45).count() >= 2
    })
}

/// Vero se il punto e' dentro il fumo (spegne il fuoco).
pub fn in_smoke(zones: &[Zone], p: Vec3) -> bool {
    zones.iter().filter(|z| z.kind == SMOKE && z.pos.distance(p) < 260.0)
        .any(|z| z.cells.iter().enumerate().any(|(i, c)| c.distance(p) < 42.0 && z.density(i) > 0.3))
}

/// Secondi di accecamento per chi sta a distanza `d` con il lampo a coseno `facing` dal centro dello sguardo.
pub fn flash_time(d: f32, facing: f32) -> f32 {
    // Pieno effetto solo da vicino e guardandolo: di spalle non fa niente, oltre 25 metri nemmeno.
    let near = (1.2 - d / 800.0).clamp(0.0, 1.0);
    let angle = ((facing - 0.05) / 0.75).clamp(0.0, 1.0);
    let t = 2.8 * near * angle;
    if t < 0.25 { 0.0 } else { t }
}

fn throw_velocity(yaw: f32, pitch: f32, long: bool) -> Vec3 {
    look(yaw, (pitch + LIFT).clamp(-1.5, 1.5)) * if long { 780.0 } else { 360.0 }
}

/// Dati che servono solo ai bot.
#[derive(Default)]
pub struct BotAim { wait: f32, wind: f32, pub aim: Option<(f32, f32)>, long: bool, pub foe: Option<(Vec3, f32)> }

impl World {
    /// Lancio chiesto da un giocatore o da un bot: valido solo se ha la granata e puo' lanciarla ora.
    pub fn throw_grenade(&mut self, id: u32, kind: usize, long: bool) -> bool {
        if self.mode != Mode::Siege || self.lobby || self.start > 0.0 || self.over() || self.nades.len() >= MAX_NADES { return false; }
        let Some(slot) = kind.checked_sub(FRAG).filter(|&s| s < NAMES.len()) else { return false };
        let Some(a) = self.actors.iter_mut().find(|a| a.id == id && a.hp > 0) else { return false };
        if a.nades[slot] == 0 || a.throw_wait > 0.0 || !(a.yaw.is_finite() && a.pitch.is_finite()) { return false; }
        a.nades[slot] -= 1;
        (a.throw_wait, a.holding, a.shield) = (THROW_WAIT, 0, false);
        let vel = throw_velocity(a.yaw, a.pitch, long);
        let eye = a.body.pos + a.body.eye();
        let ahead = eye + vel.normalize_or_zero() * 16.0;
        let from = eye.lerp(ahead, trace(eye, ahead, SIZE, &self.map).0);
        self.nades.push(Nade::new(kind, from, vel, id));
        self.emit_flags(EVENT, E_THROW, id, id, from);
        true
    }

    pub fn tick_grenades(&mut self) {
        for a in &mut self.actors {
            a.throw_wait = (a.throw_wait - TICK).max(0.0);
            a.blind = (a.blind - TICK).max(0.0);
        }
        if self.mode != Mode::Siege { return; }
        for mut n in std::mem::take(&mut self.nades) {
            let bodies: Vec<Brush> = self.actors.iter().filter(|a| a.id != n.owner && a.hp > 0)
                .map(|a| Brush::block(a.body.pos - vec3(16.0, 0.0, 16.0), a.body.pos + vec3(16.0, a.body.height(), 16.0))).collect();
            // Tirata forte contro un vetro lo sfonda e prosegue.
            let ahead = n.pos + n.vel * TICK * 2.0 + n.vel.normalize_or_zero() * 4.0;
            if n.vel.length() > 260.0 {
                if let Some((_, _, i)) = crate::physics::trace_hit(n.pos, ahead, &self.map).filter(|h| self.map[h.2].material == crate::walls::GLASS) {
                    self.walls.strike(&mut self.map, i, n.pos, 100.0, false);
                    n.vel *= 0.7;
                }
            }
            if n.step(&self.map, &bodies) { self.emit_flags(EVENT, E_BOUNCE, n.owner, n.owner, n.pos); }
            if n.pos.y < -600.0 { continue; }
            if n.ready() { self.detonate(n); } else { self.nades.push(n); }
        }
        let mut zones = std::mem::take(&mut self.zones);
        let mut burns = vec![];
        for z in &mut zones {
            let before = z.age;
            z.age += TICK;
            let beat = |every: f32| ((z.age / every) as u32 != (before / every) as u32).then_some((z.age / every) as u32);
            if z.kind == FIRE && beat(0.25).is_some() { burns.push((z.id, z.owner)); }
            if z.kind == DECOY {
                // raffiche irregolari ma sempre uguali per la stessa esca
                if let Some(k) = beat(0.11) {
                    let burst = (k / 6 + z.id * 7).wrapping_mul(2654435761) >> 29;
                    if burst < 3 && k % 6 <= burst + 1 { self.emit_flags(EVENT, E_DECOY + (z.id % 2) as u8, z.owner, z.owner, z.pos); }
                }
            }
        }
        zones.retain(|z| z.age < z.life());
        self.zones = zones;
        for (id, owner) in burns { self.burn(id, owner); }
    }

    fn burn(&mut self, id: u32, owner: u32) {
        let Some(z) = self.zones.iter().position(|z| z.id == id) else { return };
        let lit: Vec<Vec3> = self.zones[z].cells.iter().copied().filter(|c| !in_smoke(&self.zones, *c + vec3(0.0, 10.0, 0.0))).collect();
        if lit.is_empty() { self.zones.remove(z); return; }
        let half = FIRE_STEP * 0.5 + 12.0;
        for j in 0..self.actors.len() {
            let p = self.actors[j].body.pos;
            let touched = lit.iter().any(|c| (p.x - c.x).abs() < half && (p.z - c.z).abs() < half && (-10.0..45.0).contains(&(p.y - c.y)));
            if touched && self.actors[j].hp > 0 {
                self.cause = crate::game::BURNED;
                self.hurt(j, owner, 9.0, Vec3::ZERO, None);
                self.cause = 0;
            }
        }
    }

    fn detonate(&mut self, n: Nade) {
        let at = n.pos + vec3(0.0, 4.0, 0.0);
        match n.kind {
            FRAG => {
                self.shatter(at, 84.0, 200.0);
                for j in 0..self.actors.len() {
                    let p = self.actors[j].body.pos;
                    let center = p + vec3(0.0, 28.0, 0.0);
                    let damage = 135.0 * (1.0 - center.distance(at) / 330.0);
                    let exposed = [28.0, 50.0, 6.0].iter().any(|y| self.visible(at, p + vec3(0.0, *y, 0.0)));
                    if self.actors[j].hp > 0 && damage > 1.0 && exposed {
                        self.cause = crate::game::BLASTED;
                        self.hurt(j, n.owner, damage, (center - at).normalize_or_zero() * 0.3, None);
                        self.cause = 0;
                    }
                }
                self.emit_flags(EVENT, E_FRAG, n.owner, n.owner, n.pos);
            }
            FLASH => {
                for j in 0..self.actors.len() {
                    let a = &self.actors[j];
                    let eye = a.body.pos + a.body.eye();
                    if a.hp <= 0 || a.shield || !self.sees(eye, at) { continue; }
                    let time = flash_time(eye.distance(at), look(a.yaw, a.pitch).dot((at - eye).normalize_or_zero()));
                    // un compagno distratto non deve rovinare il round
                    let time = if self.actors[j].id != n.owner && self.allies(self.actors[j].id, n.owner) { time * 0.4 } else { time };
                    self.actors[j].blind = self.actors[j].blind.max(time);
                }
                self.emit_flags(EVENT, E_FLASH, n.owner, n.owner, n.pos);
            }
            kind => {
                let mut pos = n.pos;
                if kind == FIRE {
                    // scoppiata in aria: brucia solo se il pavimento e' vicino
                    let down = pos - vec3(0.0, 140.0, 0.0);
                    let (f, _) = trace(pos, down, SIZE, &self.map);
                    self.emit_flags(EVENT, E_FIRE, n.owner, n.owner, pos);
                    if f >= 1.0 { return; }
                    pos = pos.lerp(down, f);
                } else if kind == SMOKE {
                    self.emit_flags(EVENT, E_SMOKE, n.owner, n.owner, pos);
                } else {
                    self.emit_flags(EVENT, E_DECOY_ON, n.owner, n.owner, pos);
                }
                if self.zones.len() >= MAX_ZONES { self.zones.remove(0); }
                self.next_zone += 1;
                self.zones.push(Zone::new(self.next_zone, kind, pos, n.owner, &self.map));
            }
        }
    }

    /// Linea di vista per occhi veri: ferma anche dal fumo.
    pub fn sees(&self, a: Vec3, b: Vec3) -> bool { self.visible(a, b) && !smoke_between(&self.zones, a, b) }

    /// Dove finisce una granata lanciata cosi', dopo `time` secondi.
    fn landing(&self, eye: Vec3, yaw: f32, pitch: f32, long: bool, time: f32) -> Vec3 {
        let mut n = Nade::new(FRAG, eye, throw_velocity(yaw, pitch, long), 0);
        while n.age < time { n.step(&self.map, &[]); }
        n.pos
    }

    /// Decide se un bot lancia qualcosa. Ritorna vero mentre sta lanciando (niente spari).
    pub fn bot_grenade(&mut self, i: usize) -> bool {
        let (id, me, hp) = { let a = &self.actors[i]; (a.id, a.body.pos, a.hp) };
        let a = &mut self.actors[i];
        if let Some((_, age)) = a.bot_aim.foe.as_mut() { *age += TICK; }
        if let Some((yaw, pitch)) = a.bot_aim.aim {
            // carica il braccio, poi lancia
            (a.yaw, a.pitch, a.fire) = (yaw, pitch, false);
            a.bot_aim.wind -= TICK;
            if a.bot_aim.wind <= 0.0 {
                let (kind, long) = (a.holding, a.bot_aim.long);
                a.bot_aim.aim = None;
                a.bot_aim.wait = gen_range(5.0, 11.0);
                self.throw_grenade(id, kind, long);
                self.actors[i].holding = 0;
            }
            return true;
        }
        a.bot_aim.wait -= TICK;
        if a.bot_aim.wait > 0.0 || a.blind > 0.0 || self.start > 0.0 { return false; }
        a.bot_aim.wait = 0.8;
        let Some((spot, age)) = a.bot_aim.foe.filter(|f| f.1 < 5.0) else { return false };
        let (d, has) = (me.distance(spot), a.nades);
        let seen = age < 0.1;
        let options: &[usize] = if seen && hp < 50 { &[SMOKE, FLASH] } else if seen { &[FLASH, FRAG] } else { &[FRAG, FIRE, FLASH, DECOY] };
        let keen = 0.25 + 0.12 * self.level as f32;
        for &kind in options {
            if has[kind - FRAG] == 0 || gen_range(0.0, 1.0) > keen { continue; }
            // il fumo serve a coprirsi, il resto va addosso all'avversario ma mai vicino a chi lancia
            let to = if kind == SMOKE { me + (spot - me).normalize_or_zero() * 130.0f32.min(d * 0.5) } else { spot };
            if kind != SMOKE && !(260.0..1100.0).contains(&d) { continue; }
            let long = kind != SMOKE;
            let eye = me + vec3(0.0, 46.0, 0.0);
            let yaw = (to.z - eye.z).atan2(to.x - eye.x);
            let found = [-0.35f32, -0.2, -0.08, 0.04, 0.16, 0.3, 0.45, 0.65].into_iter()
                .map(|p| (p, self.landing(eye, yaw, p, long, 1.7).distance(to)))
                .min_by(|a, b| a.1.total_cmp(&b.1)).filter(|f| f.1 < 150.0);
            if let Some((pitch, _)) = found {
                let a = &mut self.actors[i];
                a.holding = kind;
                (a.bot_aim.aim, a.bot_aim.wind, a.bot_aim.long) = (Some((yaw, pitch)), 0.45, long);
                return true;
            }
        }
        false
    }
}

/// Granata in mano al giocatore locale: si sceglie, si tiene premuto e parte al rilascio.
#[derive(Default)]
pub struct Hand { pub holding: usize, last: usize, armed: Option<(bool, f32)>, free: bool, wait: f32 }

impl Hand {
    /// Prende in mano l'ultima granata scelta; se ne ha gia' una passa alla prossima (`step` = 1) o alla precedente (-1),
    /// girando tra tutti i tipi rimasti.
    pub fn cycle(&mut self, nades: &[u8; 5], step: i32) {
        let from = if self.holding == 0 { self.last as i32 } else { (self.holding - FRAG) as i32 + step };
        if let Some(k) = (0..5).map(|i| (from + i * step).rem_euclid(5) as usize).find(|&k| nades[k] > 0) { self.pick(k, nades); }
    }
    /// Prende direttamente il tipo `k` (0 = frammentazione).
    pub fn pick(&mut self, k: usize, nades: &[u8; 5]) {
        if nades.get(k).is_none_or(|n| *n == 0) || self.holding == k + FRAG { return; }
        (self.holding, self.last, self.armed, self.free) = (k + FRAG, k, None, false);
    }
    pub fn put_away(&mut self) { (self.holding, self.armed) = (0, None); }
    /// 0..1: quanto e' pronto il braccio.
    pub fn pull(&self) -> f32 { self.armed.map_or(0.0, |(_, t)| (t / 0.15).min(1.0)) }
    /// Ritorna (id, lancio lungo) quando la granata parte. `can` = falso da morto o fuori dal gioco.
    pub fn update(&mut self, dt: f32, long: bool, short: bool, nades: &[u8; 5], can: bool) -> Option<(usize, bool)> {
        self.wait = (self.wait - dt).max(0.0);
        if self.holding == 0 { return None; }
        if !can || nades[self.holding - FRAG] == 0 { self.put_away(); return None; }
        if !long && !short { self.free = true; }
        match self.armed.as_mut() {
            None if self.free && self.wait <= 0.0 && (long || short) => self.armed = Some((long, 0.0)),
            Some((far, time)) => {
                *time += dt;
                if *time >= 0.15 && !(long || short) {
                    let shot = (self.holding, *far);
                    self.put_away();
                    self.wait = THROW_WAIT + 0.1;
                    return Some(shot);
                }
            }
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loadout::Kit;

    fn cqb() -> World {
        let mut w = World::new(Mode::Siege);
        w.load("z 30;s 0 0;s 20 20");
        w.actors.truncate(1);
        w.start_match(); // da soli: il round non finisce mai per eliminazione
        w.start = 0.0;
        w.actors[0].body.pos = Vec3::ZERO;
        w.set_kit(0, Kit { weapons: [10, 11, 9], grenades: [1, 1, 1, 1, 0] });
        w
    }
    fn run(w: &mut World, seconds: f32) { for _ in 0..(seconds / TICK) as usize { w.tick(&Default::default()); } }
    fn foe(w: &mut World, pos: Vec3) -> usize {
        let id = w.add(false);
        let i = w.actors.iter().position(|a| a.id == id).unwrap();
        (w.actors[i].body.pos, w.actors[i].shield, w.actors[i].yaw) = (pos, false, std::f32::consts::PI);
        i
    }

    #[test]
    fn la_fisica_e_ripetibile_e_rimbalza() {
        let map = crate::maps::parse("z 30;b 8 0 -5 1 6 10").0;
        let go = || {
            let mut n = Nade::new(SMOKE, vec3(0.0, 46.0, 0.0), throw_velocity(0.0, 0.0, true), 0);
            let mut hits = 0;
            for _ in 0..300 { hits += n.step(&map, &[]) as u32; }
            (n.pos, hits, n.calm)
        };
        let (pos, hits, calm) = go();
        assert_eq!((pos, hits, calm), go());
        assert!(pos.x < 256.0 && hits >= 1 && calm > 0.1 && (0.0..6.0).contains(&pos.y), "{pos} {hits} {calm}");
    }

    #[test]
    fn frammentazione_ferisce_solo_in_linea_di_vista() {
        let mut w = cqb();
        w.load("z 30;b 5 0 -5 1 6 10");
        w.start = 0.0;
        let near = foe(&mut w, vec3(80.0, 0.0, 0.0));
        let covered = foe(&mut w, vec3(230.0, 0.0, 0.0));
        w.detonate(Nade::new(FRAG, vec3(0.0, 3.0, 0.0), Vec3::ZERO, 0));
        assert!(w.actors[near].hp < 20 && w.actors[near].hp > -100);
        assert_eq!(w.actors[covered].hp, 100);
    }

    #[test]
    fn una_uccisione_con_granata_e_segnata_nel_killfeed() {
        let mut w = cqb();
        let i = foe(&mut w, vec3(60.0, 0.0, 0.0));
        w.actors[i].hp = 30;
        w.detonate(Nade::new(FRAG, vec3(0.0, 3.0, 0.0), Vec3::ZERO, 0));
        assert!(w.events.iter().any(|e| e.kind == 3 && e.flags & crate::game::BLASTED != 0));
        assert_eq!(w.actors[0].frags, 1);
    }

    #[test]
    fn il_flash_dipende_da_distanza_sguardo_muri_e_fumo() {
        assert!(flash_time(100.0, 1.0) > 2.5 && flash_time(600.0, 1.0) < flash_time(300.0, 1.0));
        assert!(flash_time(100.0, 0.0) == 0.0 && flash_time(100.0, -1.0) == 0.0 && flash_time(1000.0, 1.0) == 0.0);
        assert!(flash_time(200.0, 0.4) < flash_time(200.0, 1.0) * 0.6, "di lato molto meno");
        let mut w = cqb();
        let i = foe(&mut w, vec3(400.0, 0.0, 0.0)); // guarda verso l'origine
        w.detonate(Nade::new(FLASH, vec3(100.0, 3.0, 0.0), Vec3::ZERO, 0));
        assert!(w.actors[i].blind > 1.8);
        w.actors[i].blind = 0.0;
        w.zones.push(Zone::new(1, SMOKE, vec3(250.0, 3.0, 0.0), 0, &w.map));
        w.zones[0].age = 3.0;
        w.detonate(Nade::new(FLASH, vec3(100.0, 3.0, 0.0), Vec3::ZERO, 0));
        assert_eq!(w.actors[i].blind, 0.0);
    }

    #[test]
    fn il_fumo_copre_la_vista_non_passa_i_muri_e_svanisce() {
        let mut w = cqb();
        w.load("z 30;b 3 0 -30 1 12 60");
        w.start = 0.0;
        w.zones.push(Zone::new(1, SMOKE, vec3(0.0, 3.0, 0.0), 0, &w.map));
        assert!(w.zones[0].cells.len() > 60 && w.zones[0].cells.iter().all(|c| c.x < 96.0), "fumo oltre il muro");
        let (a, b) = (vec3(0.0, 46.0, -500.0), vec3(0.0, 46.0, 500.0));
        w.zones[0].age = 3.0;
        assert!(!w.sees(a, b) && w.sees(a, vec3(0.0, 46.0, -300.0)));
        run(&mut w, SMOKE_LIFE - 3.0);
        assert!(w.zones.is_empty() && w.sees(a, b));
    }

    #[test]
    fn il_fuoco_brucia_nel_tempo_e_il_fumo_lo_spegne() {
        let mut w = cqb();
        w.actors[0].shield = false;
        let i = foe(&mut w, vec3(300.0, 1.0, 0.0));
        w.detonate(Nade::new(FIRE, vec3(300.0, 3.0, 0.0), Vec3::ZERO, 0));
        run(&mut w, 1.0);
        let hp = w.actors[i].hp;
        assert!((50..80).contains(&hp), "danno in un secondo: {}", 100 - hp);
        w.detonate(Nade::new(SMOKE, vec3(300.0, 3.0, 0.0), Vec3::ZERO, 0));
        run(&mut w, 1.5);
        assert!(!w.zones.iter().any(|z| z.kind == FIRE), "il fumo deve spegnere il fuoco");
    }

    #[test]
    fn i_lanci_rispettano_inventario_cadenza_e_modalita() {
        let mut w = cqb();
        assert!(!w.throw_grenade(0, DECOY, true), "esca non in dotazione");
        assert!(!w.throw_grenade(0, 25, true) && !w.throw_grenade(0, 3, true) && !w.throw_grenade(9, FRAG, true));
        assert!(w.throw_grenade(0, FRAG, true));
        assert!(!w.throw_grenade(0, FLASH, true), "troppo presto");
        run(&mut w, 0.8);
        assert!(!w.throw_grenade(0, FRAG, true), "finita");
        assert!(w.throw_grenade(0, FLASH, false));
        run(&mut w, 3.0);
        assert!(w.nades.is_empty());
        w.next_round();
        assert_eq!(w.actors[0].nades, [1, 1, 1, 1, 0], "rifornite al round dopo");
        w.start = 0.0;
        w.mode = Mode::Host;
        assert!(!w.throw_grenade(0, FRAG, true));
    }

    #[test]
    fn l_esca_finge_spari_per_dieci_secondi() {
        let mut w = cqb();
        w.detonate(Nade::new(DECOY, vec3(300.0, 3.0, 0.0), Vec3::ZERO, 0));
        let (mut last, mut shots) = (0, 0);
        for _ in 0..(DECOY_LIFE / TICK) as usize + 5 {
            w.tick(&Default::default());
            for e in &w.events { if e.seq > last { last = e.seq; shots += (e.kind == EVENT && e.flags >= E_DECOY && e.flags < E_THROW) as u32; } }
        }
        assert!((10..60).contains(&shots), "{shots}");
        assert!(w.zones.is_empty());
    }

    #[test]
    fn i_bot_non_vedono_nel_fumo_e_lanciano_granate() {
        let mut w = World::new(Mode::Siege);
        w.load("z 30;s -20 0;s 20 0;s 0 20;s 0 -20;s 20 20;s -20 -20");
        w.level = 3;
        let (mut last, mut kinds) = (0, std::collections::BTreeSet::new());
        for _ in 0..(90.0 / TICK) as usize {
            w.limit = 9999;
            w.tick(&Default::default());
            for e in &w.events { if e.seq > last { last = e.seq; if e.kind == EVENT { kinds.insert(e.flags); } } }
            for a in &w.actors { assert!(a.nades.iter().sum::<u8>() <= MAX_CARRIED); }
        }
        assert!(kinds.contains(&E_THROW) && (kinds.contains(&E_FRAG) || kinds.contains(&E_FLASH)), "{kinds:?}");
    }

    #[test]
    fn la_mano_lancia_al_rilascio() {
        let bag = [1, 0, 1, 0, 0];
        let mut h = Hand::default();
        h.cycle(&bag, 1);
        assert_eq!(h.holding, FRAG);
        assert!(h.update(0.1, true, false, &bag, true).is_none(), "il tasto era gia' premuto");
        h.update(0.1, false, false, &bag, true);
        h.update(0.1, true, false, &bag, true);
        assert!(h.update(0.2, true, false, &bag, true).is_none());
        assert_eq!(h.update(0.1, false, false, &bag, true), Some((FRAG, true)));
        // gira tra tutti i tipi rimasti, nei due versi, e ricorda l'ultimo scelto
        h.cycle(&bag, 1); h.cycle(&bag, 1);
        assert_eq!(h.holding, SMOKE);
        h.cycle(&bag, 1);
        assert_eq!(h.holding, FRAG);
        h.cycle(&bag, -1);
        assert_eq!(h.holding, SMOKE);
        h.put_away();
        h.cycle(&bag, 1);
        assert_eq!(h.holding, SMOKE);
        h.pick(1, &bag);
        assert_eq!(h.holding, SMOKE, "tipo finito");
        h.pick(0, &bag);
        assert_eq!(h.holding, FRAG);
    }
}
