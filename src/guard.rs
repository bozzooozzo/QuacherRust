//! Controllo dei movimenti: ogni giocatore calcola il proprio, chi ospita verifica che sia possibile.
//! Limiti larghi di proposito (rocket jump, booster, surf, bunnyhop, pacchetti persi): fermano
//! teletrasporto, volo e passaggio nei muri, non chi bara di poco.
use crate::game::Actor;
use crate::physics::{airborne, trace, Brush};
use macroquad::math::{vec3, Vec3};

/// Velocita' concessa a chi parte da fermo, crescita al secondo (gravita' e surf) e tetto assoluto.
const BASE: f32 = 500.0;
const GAIN: f32 = 1600.0;
const TOP: f32 = 6000.0;
/// Ritardo massimo di rete che si perdona nel calcolo dei salti.
const LATE: f32 = 0.4;

#[derive(PartialEq, Debug)]
pub enum Verdict {
    Ok,
    /// Mossa non accettata: resta l'ultima posizione buona.
    Hold,
    /// Mosse impossibili da mezzo secondo: il giocatore va riportato qui.
    Back(Vec3),
}

pub struct Guard {
    spawn: u32,
    pos: Vec3,
    kick: Vec3,
    allowed: f32, // velocita' concessa ora
    hold: f32,    // secondi in cui una spinta tiene alta la velocita' concessa
    credit: f32,  // distanza che si puo' ancora percorrere
    mark: (Vec3, f32), // inizio e durata della misura di velocita'
    speed: f32,
    air: Option<(f32, f32, f32)>, // quota e velocita' di partenza, secondi in aria
    bad: f32,
}

/// Il centro del giocatore e' dentro un solido (chi gioca pulito ne dista sempre almeno 10 unita').
fn buried(p: Vec3, chest: Vec3, map: &[Brush]) -> bool {
    let c = p + chest;
    map.iter().any(|b| !b.off && !b.planes.is_empty() && b.planes.iter().all(|(n, d)| n.dot(c) < *d - 2.0))
}

/// Un muro separa i due punti? Se si perdono pacchetti la linea retta puo' tagliare uno spigolo: si provano anche i giri vicini.
fn walled(from: Vec3, to: Vec3, chest: Vec3, map: &[Brush]) -> bool {
    let (a, b) = (from + chest, to + chest);
    let free = |p: Vec3, q: Vec3| trace(p, q, Vec3::ZERO, map).0 >= 1.0;
    let around = [vec3(b.x, a.y, a.z), vec3(a.x, a.y, b.z), vec3(b.x, a.y, b.z), vec3(a.x, b.y, a.z), (a + b) * 0.5 + vec3(0.0, 56.0, 0.0)];
    !free(a, b) && !around.into_iter().any(|m| free(a, m) && free(m, b))
}

impl Guard {
    pub fn new(a: &Actor) -> Self {
        Guard { spawn: a.spawn, pos: a.body.pos, kick: a.kick, allowed: BASE, hold: 0.0, credit: 0.0, mark: (a.body.pos, 0.0), speed: 0.0, air: None, bad: 0.0 }
    }

    /// Spinta o booster: per un secondo la velocita' concessa resta alta e il salto riparte da capo.
    fn launch(&mut self, speed: f32) { (self.allowed, self.hold, self.air) = (speed.min(TOP), 1.0, None); }

    /// `to`: posizione dichiarata, `dt`: secondi dall'ultimo pacchetto.
    pub fn check(&mut self, a: &Actor, to: Vec3, dt: f32, map: &[Brush], pads: &[(Vec3, Vec3)]) -> Verdict {
        if a.spawn != self.spawn { *self = Guard::new(a); }
        let dt = dt.clamp(0.0, 2.0);
        let push = (a.kick - self.kick).length();
        self.kick = a.kick;
        self.hold -= dt;
        if push > 0.0 { self.launch(self.allowed + push); }
        let reach = 64.0 + self.allowed * dt;
        for (at, vel) in pads {
            if [self.pos, to].iter().any(|p| (*p - *at).abs().max_element() < reach) { self.launch(self.allowed.max(vel.length() + BASE)); }
        }
        let target = (self.speed * 1.25 + BASE).min(TOP);
        if self.allowed < target { self.allowed = (self.allowed + GAIN * dt).min(target); }
        else if self.hold <= 0.0 { self.allowed = (self.allowed - 1000.0 * dt).max(target); }
        self.credit = self.credit.min(self.allowed * 0.25 + 48.0) + self.allowed * dt;

        // In aria si sale e si scende come vuole la gravita'.
        let mut flying = false;
        if airborne(to, map) {
            let (y, up, time) = self.air.get_or_insert((self.pos.y.max(to.y), self.allowed, 0.0));
            *time += dt;
            let t = (*time - LATE).max(*up / 800.0);
            flying = to.y > *y + *up * t - 400.0 * t * t + 24.0;
        } else { self.air = None; }

        let chest = a.body.part(28.0);
        let step = to.distance(self.pos);
        if flying || step > self.credit || step > 0.5 && !buried(self.pos, chest, map) && (buried(to, chest, map) || walled(self.pos, to, chest, map)) {
            self.bad += dt;
            if self.bad < 0.5 { return Verdict::Hold; }
            if !flying { return Verdict::Back(self.pos); }
            let down = vec3(0.0, 20_000.0, 0.0);
            return Verdict::Back(self.pos - down * trace(self.pos + chest, self.pos + chest - down, vec3(16.0, chest.y, 16.0), map).0);
        }
        (self.credit, self.pos, self.bad) = (self.credit - step, to, 0.0);
        self.mark.1 += dt;
        if self.mark.1 >= 0.2 {
            self.speed = to.distance(self.mark.0) / self.mark.1;
            self.mark = (to, 0.0);
        }
        Verdict::Ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{Input, Player, TICK};
    use macroquad::rand::RandGenerator;

    fn floor() -> Vec<Brush> { vec![Brush::block(vec3(-9000.0, -32.0, -9000.0), vec3(9000.0, 0.0, 9000.0)), Brush::block(vec3(200.0, 0.0, -9000.0), vec3(232.0, 500.0, 9000.0))] }
    fn actor(pos: Vec3) -> Actor { Actor { hp: 100, spawn: 1, body: Player { pos, ..Default::default() }, ..Default::default() } }

    /// Applica `path` a 72 pacchetti al secondo; ritorna la posizione finale vista da chi ospita.
    fn cheat(start: Vec3, ticks: usize, path: impl Fn(f32) -> Vec3) -> (Vec3, bool) {
        let (map, mut a) = (floor(), actor(start));
        let mut guard = Guard::new(&a);
        let mut back = false;
        for i in 1..=ticks {
            match guard.check(&a, path(i as f32 * TICK), TICK, &map, &[]) {
                Verdict::Ok => a.body.pos = path(i as f32 * TICK),
                Verdict::Hold => {}
                Verdict::Back(p) => { (a.body.pos, back) = (p, true); a.spawn += 1; break; }
            }
        }
        (a.body.pos, back)
    }

    #[test]
    fn teletrasporto_volo_e_muri_sono_fermati() {
        let start = vec3(0.0, 0.1, 0.0);
        assert_eq!(cheat(start, 60, |_| vec3(-3000.0, 0.1, 2000.0)), (start, true));
        // sospeso a mezz'aria: finisce a terra
        let (p, back) = cheat(start, 72 * 6, |t| vec3(0.0, (t * 300.0).min(200.0), 0.0));
        assert!(back && p.y < 1.0, "{p}");
        // attraverso il muro a x = 200, e fermo dentro il muro
        let (p, back) = cheat(vec3(150.0, 0.1, 0.0), 72, |t| vec3(150.0 + t * 300.0, 0.1, 0.0));
        assert!(back && p.x < 200.0, "{p}");
        // velocita' costante assurda
        let (p, _) = cheat(start, 36, |t| vec3(-t * 5000.0, 0.1, 0.0));
        assert!(p.x > -700.0, "{p}");
    }

    /// Giocatori veri su tutte le mappe: salti continui, razzi, booster, surf, un pacchetto su cinque perso e buchi di rete.
    #[test]
    fn nessun_falso_allarme_sulle_mappe_vere() {
        for (n, (name, text)) in crate::maps::all().iter().enumerate() {
            let (map, spawns, pads) = crate::maps::parse(text);
            for run in 0..3 {
                let rng = RandGenerator::new();
                rng.srand((n * 10 + run) as u64 + 1);
                let mut p = Player { pos: spawns[run * 5 % spawns.len()], auto_hop: true, ..Default::default() };
                let mut a = actor(p.pos);
                let mut guard = Guard::new(&a);
                let (mut yaw, mut turn, mut waited, mut hole) = (0.0f32, 0.0f32, 0.0f32, 0);
                let mut late = std::collections::VecDeque::new(); // spinte che il giocatore riceve in ritardo
                for i in 0..72 * 40 {
                    if i % 40 == 0 { turn = rng.gen_range(-3.0, 3.0); if rng.gen_range(0, 5) == 0 { yaw = rng.gen_range(-3.0, 3.0); } }
                    yaw += turn * TICK;
                    if rng.gen_range(0, 150) == 0 {
                        let push = vec3(rng.gen_range(-300.0, 300.0), rng.gen_range(100.0, 620.0), rng.gen_range(-300.0, 300.0));
                        a.kick += push;
                        late.push_back((i + 15, push));
                    }
                    while late.front().is_some_and(|l| l.0 <= i) { p.vel += late.pop_front().unwrap().1; p.on_ground = false; }
                    p.tick(&Input { forward: 1.0, side: if turn > 0.0 { 1.0 } else { -1.0 }, jump_held: run > 0 && i / 90 % 3 != 1, yaw, duck: i / 90 % 3 == 1, posture: if run == 2 && i / 300 % 4 == 3 { 2 } else { 0 }, ..Default::default() }, &map);
                    crate::game::apply_pads(&pads, &mut p);
                    if p.pos.y < -500.0 { break; }
                    waited += TICK;
                    if rng.gen_range(0, 400) == 0 { hole = rng.gen_range(5, 40); }
                    if hole > 0 { hole -= 1; continue; }
                    if rng.gen_range(0, 5) == 0 { continue; }
                    a.body.stance = p.stance;
                    let verdict = guard.check(&a, p.pos, waited, &map, &pads);
                    assert!(!matches!(verdict, Verdict::Back(_)), "{name}: giro {run}, tick {i}, {} {}", p.pos, p.vel);
                    if verdict == Verdict::Ok { a.body.pos = p.pos; }
                    waited = 0.0;
                }
            }
        }
    }
}
