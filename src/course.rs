//! Percorsi bhop e surf in stile KZ: partenza, punti di controllo da toccare in ordine, arrivo e cronometro.
//! Una mappa e' un percorso quando ha almeno tre zone `S` (in CQB sono due, i siti): la prima e' la partenza, l'ultima l'arrivo.
use crate::physics::{trace_hit, Brush, Player};
use macroquad::math::{vec3, Vec3};

pub type Zone = (Vec3, Vec3);
/// I blocchi di questo materiale non reggono: ci si passa solo saltando.
pub const HOT: usize = 17;
const HOT_TIME: f32 = 0.3;
/// Quanto si puo' scendere sotto i due punti piu' vicini prima di essere riportati indietro.
const DROP: f32 = 256.0;

pub fn read(text: &str) -> Vec<Zone> {
    let zones: Vec<Zone> = crate::maps::records(text).unwrap_or_default().into_iter().filter(|r| r.kind == "S")
        .map(|r| { let a = vec3(r.n[0], r.n[1], r.n[2]) * 32.0; (a, a + vec3(r.n[3], r.n[4], r.n[5]).max(Vec3::ONE) * 32.0) }).take(64).collect();
    if zones.len() >= 3 { zones } else { vec![] }
}
/// Dove si riparte da un punto di controllo.
pub fn point(z: &Zone) -> Vec3 { vec3((z.0.x + z.1.x) * 0.5, z.0.y + 1.0, (z.0.z + z.1.z) * 0.5) }

#[derive(Clone, Default, Debug)]
pub struct Run {
    /// Ultimo punto toccato (0 = partenza).
    pub stage: usize,
    /// Secondi da quando si e' lasciata la partenza; fermo dopo l'arrivo.
    pub time: f32,
    pub running: bool,
    pub finished: bool,
    hot: f32,
    held: bool,
}

#[derive(PartialEq, Debug)]
pub enum Step { Going, Point(usize), Finish(f32), Back }

impl Run {
    pub fn step(&mut self, p: &Player, zones: &[Zone], map: &[Brush], dt: f32) -> Step {
        let on = |z: &Zone| { let (a, b) = (p.pos - vec3(16.0, 0.0, 16.0), p.pos + vec3(16.0, 56.0, 16.0)); a.cmplt(z.1).all() && b.cmpgt(z.0).all() };
        if on(&zones[0]) { *self = Run { held: self.held, ..Default::default() }; return Step::Going; }
        if !self.finished { self.running = true; self.time += dt; }
        let next = (self.stage + 1).min(zones.len() - 1);
        if !self.finished && on(&zones[next]) {
            self.stage = next;
            if next + 1 < zones.len() { return Step::Point(next); }
            (self.finished, self.running) = (true, false);
            return Step::Finish(self.time);
        }
        // Il blocco sotto i piedi: basta uno spigolo.
        let below = |x: f32, z: f32| { let a = p.pos + vec3(x, 1.0, z); trace_hit(a, a - vec3(0.0, 3.0, 0.0), map).map(|h| map[h.2].material) };
        let feet = [(0.0, 0.0), (15.0, 15.0), (-15.0, 15.0), (15.0, -15.0), (-15.0, -15.0)].map(|(x, z)| if p.on_ground { below(x, z) } else { None });
        let hot = feet.contains(&Some(HOT)) && feet.iter().flatten().all(|m| *m == HOT);
        self.hot = if hot { self.hot + dt } else { 0.0 };
        if self.hot > HOT_TIME || p.pos.y < zones[self.stage].0.y.min(zones[next].0.y) - DROP { self.hot = 0.0; return Step::Back; }
        Step::Going
    }
    /// Vero solo quando il tasto si abbassa.
    pub fn pressed(&mut self, down: bool) -> bool { let new = down && !self.held; self.held = down; new }
}

/// 83.4 -> "1:23.40".
pub fn clock(t: f32) -> String { let c = (t * 100.0).round() as u32; format!("{}:{:02}.{:02}", c / 6000, c / 100 % 60, c % 100) }

/// Migliori tempi su questo PC, una riga per mappa.
const FILE: &str = "quacher.percorsi";
fn key(text: &str) -> String { crate::online::sha(text)[..16].to_string() }
pub fn best(text: &str) -> Option<f32> {
    let k = key(text);
    std::fs::read_to_string(FILE).ok()?.lines().find_map(|l| l.split_once(' ').filter(|x| x.0 == k)?.1.parse().ok()).filter(|t: &f32| t.is_finite() && *t > 0.0)
}
/// Salva il tempo se e' un record.
pub fn record(text: &str, time: f32) -> bool {
    if best(text).is_some_and(|b| b <= time + 0.0005) { return false; }
    let k = key(text);
    let old = std::fs::read_to_string(FILE).unwrap_or_default();
    let rest: String = old.lines().filter(|l| l.split(' ').next() != Some(&k)).take(500).map(|l| format!("{l}\n")).collect();
    let _ = std::fs::write(FILE, format!("{rest}{k} {time:.3}\n"));
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Mode, World};

    const MAP: &str = "v;b 0 -1 0 60 1 10 1;b 20 0 2 4 .5 4 17;S 1 0 1 6 3 8;S 30 0 0 4 3 10;S 50 0 0 4 3 10;s 4 5";

    #[test]
    fn partenza_punti_arrivo_e_cadute() {
        let mut w = World::new(Mode::Practice);
        w.load(MAP);
        assert!(w.actors.len() == 1 && w.course.len() == 3, "niente bot sui percorsi");
        let go = |w: &mut World, x: f32| { w.actors[0].body.pos = vec3(x, 0.02, 5.0) * vec3(32.0, 1.0, 32.0); w.actors[0].body.vel = Vec3::ZERO; for _ in 0..3 { w.tick(&Default::default()); } };
        go(&mut w, 4.0);
        assert_eq!((w.actors[0].course.time, w.actors[0].course.stage), (0.0, 0));
        go(&mut w, 52.0);
        assert!(!w.actors[0].course.finished && w.actors[0].course.running, "l'arrivo senza i punti non vale");
        go(&mut w, 32.0);
        assert_eq!(w.actors[0].course.stage, 1);
        // una caduta riporta all'ultimo punto, senza morire
        let (spawn, deaths) = (w.actors[0].spawn, w.actors[0].deaths);
        w.actors[0].body.pos.y = -400.0;
        w.tick(&Default::default());
        let a = &w.actors[0];
        assert!(a.spawn == spawn + 1 && a.deaths == deaths && a.hp > 0 && (a.body.pos.x - 32.0 * 32.0).abs() < 1.0, "{}", a.body.pos);
        // sul blocco rosso non si sta fermi
        w.actors[0].body.pos = vec3(22.0 * 32.0, 16.05, 4.0 * 32.0);
        for _ in 0..30 { w.tick(&Default::default()); }
        assert_eq!(w.actors[0].spawn, spawn + 2);
        go(&mut w, 52.0);
        let r = w.actors[0].course.clone();
        assert!(r.finished && r.time > 0.4);
        go(&mut w, 45.0);
        assert_eq!(w.actors[0].course.time, r.time, "il tempo si ferma all'arrivo");
        // tasto: all'ultimo punto; tenerlo premuto conta una volta
        let spawn = w.actors[0].spawn;
        for _ in 0..5 { w.actors[0].want_reload = true; w.tick(&Default::default()); }
        assert_eq!(w.actors[0].spawn, spawn + 1);
        w.tick(&Default::default());
        w.actors[0].using = true;
        w.tick(&Default::default());
        assert!(w.actors[0].course.stage == 0 && w.actors[0].body.pos.x < 200.0);
        // tornando a una mappa normale tornano anche i bot
        w.load(&crate::maps::load("bazar").unwrap());
        assert_eq!(w.actors.iter().filter(|a| a.bot).count(), 4);
    }

    /// Tappe scritte da tools/maps/mappe_6_percorsi.py.
    #[derive(Clone, Debug)]
    enum Leg { Land { at: Vec3, half: Vec3 }, Pad(Vec3), Surf { a: Vec3, b: Vec3, wide: f32, high: f32, side: f32 }, Check }

    fn legs(text: &str) -> Vec<Leg> {
        text.lines().map(|l| {
            let w: Vec<&str> = l.split(' ').collect();
            let n: Vec<f32> = w[1..].iter().map(|x| x.parse().unwrap()).collect();
            match w[0] {
                "g" => Leg::Land { at: vec3(n[0], n[1], n[2]) * 32.0, half: vec3(n[3], 0.0, n[4]) * 32.0 },
                "j" => Leg::Pad(vec3(n[0], n[1], n[2]) * 32.0),
                "s" => Leg::Surf { a: vec3(n[0], n[4], n[1]) * 32.0, b: vec3(n[2], n[4], n[3]) * 32.0, wide: n[5] * 32.0, high: n[6] * 32.0, side: n[7] },
                _ => Leg::Check,
            }
        }).collect()
    }

    /// Corre un percorso: non guadagna velocita' in volo come un giocatore bravo, sterza soltanto. Ritorna (secondi, cadute per tappa).
    fn runner(stem: &str) -> Result<(f32, usize), String> {
        use crate::physics::{Input, TICK};
        let text = crate::maps::load(stem).unwrap();
        let (map, _, pads) = crate::maps::parse(&text);
        let zones = read(&text);
        let legs = legs(&std::fs::read_to_string(format!("tools/maps/percorsi/{stem}.txt")).unwrap());
        let checks: Vec<usize> = legs.iter().enumerate().filter(|l| matches!(l.1, Leg::Check)).map(|l| l.0).collect();
        assert_eq!(checks.len(), zones.len(), "{stem}: un punto per zona");
        let mut run = Run::default();
        let mut p = Player { pos: point(&zones[0]), auto_hop: true, ..Default::default() };
        let (mut leg, mut falls, mut from) = (checks[0] + 1, vec![0usize; legs.len()], p.pos);
        let (mut total, mut wait, mut back) = (0.0f32, 0.0f32, false);
        // chi ospita non deve scambiare un buon corridore per un baro
        let mut seen = crate::game::Actor { hp: 100, spawn: 1, body: Player { pos: p.pos, ..Default::default() }, ..Default::default() };
        let mut guard = crate::guard::Guard::new(&seen);
        let flat = |v: Vec3| vec3(v.x, 0.0, v.z);
        while total < 400.0 {
            total += TICK;
            if let Leg::Check = legs[leg.min(legs.len() - 1)] { if leg + 1 < legs.len() { leg += 1; } }
            let here = leg.min(legs.len() - 1);
            let mut input = Input::default();
            let mut go = |want: Vec3, p: &Player| if want.length() > 1.0 { input.forward = 1.0; input.yaw = want.z.atan2(want.x); let _ = p; };
            match &legs[here] {
                Leg::Pad(at) => {
                    let d = flat(*at - p.pos);
                    if p.on_ground { go(d.normalize_or_zero() * 320.0 - flat(p.vel) * 0.3, &p); }
                    // la pedana da' una velocita' verticale di 600
                    if p.vel.y > 400.0 { leg += 1; from = p.pos; }
                }
                Leg::Land { at, half } => {
                    let landed = p.on_ground && (p.pos.y - at.y).abs() < 3.0 && (p.pos.x - at.x).abs() < half.x + 16.0 && (p.pos.z - at.z).abs() < half.z + 16.0;
                    if landed { leg += 1; from = p.pos; wait = 0.0; continue; }
                    let d = flat(*at - p.pos);
                    if p.on_ground {
                        go(d.normalize_or_zero() * 400.0 - flat(p.vel) * 0.4, &p);
                        // si salta quando sotto, un passo piu' avanti, finisce il pavimento
                        let ahead = p.pos + flat(p.vel) * TICK * 2.0 + d.normalize_or_zero() * 4.0;
                        let floor = crate::physics::trace(ahead + Vec3::Y * 4.0, ahead - Vec3::Y * 12.0, Vec3::ZERO, &map).0 < 1.0;
                        let hot = trace_hit(p.pos + Vec3::Y, p.pos - Vec3::Y * 4.0, &map).is_some_and(|h| map[h.2].material == HOT);
                        // con poca velocita' un giocatore torna indietro e prende la rincorsa
                        let (dir, speed) = (d.normalize_or_zero(), flat(p.vel).dot(d.normalize_or_zero()));
                        let need = ((d.length() - half.x.min(half.z)) / 0.66).min(300.0);
                        // sui container caldi c'e' appena il tempo di riprendere velocita'
                        input.jump_held = !floor || hot && (speed >= need || run.hot > 0.2);
                        if !hot && !floor && speed < need * 0.9 { back = true; }
                        if back {
                            let behind = p.pos - dir * 14.0;
                            back = crate::physics::trace(behind + Vec3::Y * 4.0, behind - Vec3::Y * 12.0, Vec3::ZERO, &map).0 < 1.0 && !hot;
                            if back { input.jump_held = false; go(-dir * 200.0 - flat(p.vel) * 0.4, &p); }
                        }
                    } else {
                        // secondi prima di arrivare alla quota della pedana
                        let h = p.pos.y - at.y;
                        let root = (p.vel.y * p.vel.y + 1600.0 * h).max(0.0).sqrt();
                        let t = ((p.vel.y + root) / 800.0).max(0.05);
                        // se si arriva gia' sulla pedana non si tocca niente: la velocita' serve al salto dopo
                        let fall = flat(p.pos + p.vel * t);
                        let safe = (*half - vec3(6.0, 0.0, 6.0)).max(Vec3::ZERO);
                        let to = fall.clamp(flat(*at) - safe, flat(*at) + safe);
                        // ogni tocco in volo vale 44 unita' al secondo: sotto la meta' e' peggio correggere
                        let fix = (to - fall) / t;
                        if fix.length() > 24.0 { go(fix, &p); }
                        input.jump_held = true;
                    }
                }
                Leg::Surf { a, b, wide, high, side } => {
                    let along = flat(*b - *a).normalize();
                    let right = vec3(-along.z, 0.0, along.x);
                    let (s, off) = (flat(p.pos - *a).dot(along), flat(p.pos - *a).dot(right) * side);
                    if s > flat(*b - *a).length() - 4.0 { leg += 1; from = p.pos; continue; }
                    if p.on_ground {
                        go(along * 320.0, &p);
                        let ahead = p.pos + flat(p.vel) * TICK * 2.0 + along * 15.0;
                        input.jump_held = crate::physics::trace(ahead + Vec3::Y * 4.0, ahead - Vec3::Y * 12.0, Vec3::ZERO, &map).0 >= 1.0;
                    } else if p.surfing || s > 0.0 && off < wide * 0.75 && p.pos.y < a.y {
                        // premere contro la falda tiene la quota; lasciando si scende
                        let height = p.pos.y - (a.y - high);
                        // nell'ultimo tratto si risale, per uscire alti
                        go(if height < high * if s > flat(*b - *a).length() * 0.6 { 0.75 } else { 0.5 } { -right * *side * 320.0 } else if flat(p.vel).dot(along) < 320.0 { along * 320.0 } else { Vec3::ZERO }, &p);
                    } else { go((-right * *side * (off - wide * 0.5) * 6.0 + along * flat(p.vel).dot(along).max(320.0)) - flat(p.vel), &p); }
                }
                Leg::Check => {}
            }
            p.tick(&input, &map);
            crate::game::apply_pads(&pads, &mut p);
            let verdict = guard.check(&seen, p.pos, TICK, &map, &pads);
            if let crate::guard::Verdict::Back(_) = verdict { return Err(format!("{stem}: fermato da guard.rs alla tappa {here}, {:?} {:?}", p.pos / 32.0, p.vel)); }
            if verdict == crate::guard::Verdict::Ok { (seen.body.pos, seen.body.vel, seen.body.on_ground) = (p.pos, p.vel, p.on_ground); }
            wait += TICK;
            let step = run.step(&p, &zones, &map, TICK);
            if let Step::Finish(t) = step { return Ok((t, falls.iter().sum())); }
            if step == Step::Back || wait > 14.0 {
                falls[here] += 1;
                if falls[here] > 2 { return Err(format!("{stem}: bloccato alla tappa {here} {:?} partendo da {:?}, ora {:?} velocita' {:?}", legs[here], from / 32.0, p.pos / 32.0, p.vel)); }
                p = Player { pos: point(&zones[run.stage]), auto_hop: true, ..Default::default() };
                (leg, wait) = (checks[run.stage] + 1, 0.0);
                seen.body.pos = p.pos;
                guard = crate::guard::Guard::new(&seen);
            }
        }
        Err(format!("{stem}: tempo scaduto alla tappa {leg}"))
    }

    /// Un corridore automatico, che sterza ma non accelera in volo, finisce tutti i percorsi con la fisica del gioco.
    #[test]
    fn i_percorsi_si_finiscono() {
        for f in std::fs::read_dir("tools/maps/percorsi").unwrap().flatten() {
            let name = f.file_name().to_string_lossy().trim_end_matches(".txt").to_string();
            let r = runner(&name).unwrap_or_else(|e| panic!("{e}"));
            println!("{name}: {} con {} cadute", clock(r.0), r.1);
        }
    }

    #[test]
    fn orologio_e_zone() {
        assert_eq!((clock(83.4).as_str(), clock(5.0).as_str(), clock(59.999).as_str()), ("1:23.40", "0:05.00", "1:00.00"));
        assert!(read("v;S 0 0 0 1 1 1;S 0 0 0 1 1 1;b 0 0 0 1 1 1").is_empty());
        for n in ["canyon-surf", "torre-surf"] { assert!(read(&crate::maps::load(n).unwrap()).len() >= 9, "{n}"); }
    }
}
