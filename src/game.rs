use crate::physics::{trace, Brush, Input, Player, TICK};
use macroquad::math::{vec3, Vec3};
use macroquad::rand::gen_range;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode { Practice, Deathmatch, Host }

#[derive(Default)]
pub struct Actor {
    pub id: u32,
    pub body: Player,
    pub yaw: f32,
    pub pitch: f32,
    pub hp: i32,
    pub frags: i32,
    pub spawn: u32, // cambia a ogni rinascita
    pub cooldown: f32,
    pub fire: bool,
    pub bot: bool,
    pub timer: f32,
    pub goal: Vec3,
    pub weapon: usize,
    pub flash: f32,
    pub kick: Vec3, // somma delle spinte ricevute (per la rete)
    pub walk: f32,
    pub amp: f32,
    pub air: f32,
    pub dead: f32,
    pub lean: f32,
    pub land: f32,
    pub hurt: f32,
    pub last_hp: i32,
    pub jumping: bool,
    pub alt: bool,
    pub shield: bool, // invincibile finché non si muove o spara
    pub home: Vec3,
    pub seen: Vec3,
}

const SPAWNS: [(f32, f32); 6] = [(-900.0, -900.0), (900.0, 700.0), (-900.0, 700.0), (900.0, -900.0), (0.0, -950.0), (-1000.0, 0.0)];
const COVERS: [(f32, f32); 6] = [(-500.0, -400.0), (500.0, -400.0), (0.0, 0.0), (-500.0, 400.0), (500.0, 400.0), (0.0, -700.0)];

pub fn map() -> Vec<Brush> {
    let b = |x: f32, y: f32, z: f32, w: f32, h: f32, d: f32| Brush::block(vec3(x, y, z), vec3(x + w, y + h, z + d));
    let mut m = vec![
        b(-1200.0, -32.0, -1200.0, 2400.0, 32.0, 2800.0),
        b(-1232.0, 0.0, -1200.0, 32.0, 600.0, 2800.0),
        b(1200.0, 0.0, -1200.0, 32.0, 600.0, 2800.0),
        b(-1200.0, 0.0, -1232.0, 2400.0, 600.0, 32.0),
        b(-1200.0, 0.0, 1600.0, 2400.0, 600.0, 32.0),
        b(-1200.0, 0.0, 900.0, 200.0, 192.0, 600.0), // piattaforma di lancio
    ];
    for (x, z) in COVERS {
        m.push(b(x - 80.0, 0.0, z - 24.0, 160.0, 96.0, 48.0));
    }
    for i in 0..12 {
        let n = i as f32;
        m.push(b(-1200.0 + n * 8.0, 0.0, 516.0 + n * 32.0, 200.0 - n * 8.0, 16.0 * (n + 1.0), 32.0));
    }
    for z in [1000.0, 1300.0] {
        m.push(Brush::ramp(vec3(-900.0, 0.0, z - 110.0), vec3(900.0, 220.0, z + 110.0)));
    }
    m
}

pub fn look(yaw: f32, pitch: f32) -> Vec3 {
    vec3(yaw.cos() * pitch.cos(), pitch.sin(), yaw.sin() * pitch.cos())
}

/// (nome, ricarica, danno, proiettili, dispersione, velocità; 0 = istantaneo)
pub const WEAPONS: [(&str, f32, i32, u32, f32, f32); 8] = [
    ("Piccozza", 0.5, 30, 1, 0.0, 0.0),
    ("Schioppo", 0.5, 4, 6, 0.04, 0.0),
    ("Doppia canna", 0.7, 4, 14, 0.09, 0.0),
    ("Sparachiodi", 0.1, 9, 1, 0.0, 1000.0),
    ("Perforatore", 0.1, 18, 1, 0.0, 1000.0),
    ("Lanciagranate", 0.6, 120, 1, 0.0, 600.0),
    ("Lanciarazzi", 0.8, 110, 1, 0.0, 1000.0),
    ("Folgoratore", 0.1, 30, 1, 0.0, 0.0),
];
pub const BOOST: usize = 8;
pub const FRAG_LIMIT: i32 = 20;

pub struct Shot {
    pub pos: Vec3,
    pub vel: Vec3,
    pub kind: usize,
    pub owner: u32,
    pub life: f32,
}

/// kind: 0 esplosione, 1 colpo a segno, 2 alla testa, 3 uccisione, 4 uccisione alla testa
#[derive(Clone, Copy)]
pub struct Event {
    pub seq: u32,
    pub kind: u8,
    pub by: u32,
    pub on: u32,
    pub pos: Vec3,
    pub life: f32,
}

pub struct World {
    pub start: f32, // conto alla rovescia
    pub events: Vec<Event>,
    seq: u32,
    over: f32,
    pub text: String,
    spawns: Vec<Vec3>,
    pub shots: Vec<Shot>,
    pub mode: Mode,
    pub map: Vec<Brush>,
    pub actors: Vec<Actor>,
    next_id: u32,
}

impl World {
    pub fn new(mode: Mode) -> Self {
        let mut w = World { mode, map: map(), start: if mode == Mode::Practice { 0.0 } else { 3.0 }, events: vec![], seq: 0, over: 0.0, actors: vec![], next_id: 0, shots: vec![], text: String::new(), spawns: vec![] };
        w.add(false);
        let bots = match mode { Mode::Practice => 4, Mode::Deathmatch => 5, Mode::Host => 0 };
        for _ in 0..bots {
            w.add(true);
        }
        w
    }

    pub fn load(&mut self, text: &str) {
        self.text = text.into();
        (self.map, self.spawns) = if text.is_empty() { (map(), vec![]) } else { crate::maps::parse(text) };
        self.shots.clear();
        self.start = if self.mode == Mode::Practice { 0.0 } else { 3.0 };
        for i in 0..self.actors.len() {
            let mut a = std::mem::take(&mut self.actors[i]);
            self.respawn(&mut a);
            self.actors[i] = a;
        }
    }

    pub fn add(&mut self, bot: bool) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let mut a = Actor { id, bot, ..Default::default() };
        self.respawn(&mut a);
        self.actors.push(a);
        id
    }

    fn respawn(&self, a: &mut Actor) {
        let target = a.bot && self.mode == Mode::Practice;
        let (x, z) = if !self.spawns.is_empty() {
            let p = self.spawns[gen_range(0, self.spawns.len())];
            (p.x, p.z)
        } else if target {
            let (x, z) = COVERS[gen_range(0, COVERS.len())];
            (x, z + 64.0) // nascosto dietro il riparo
        } else if self.mode == Mode::Practice {
            SPAWNS[4]
        } else {
            SPAWNS[gen_range(0, SPAWNS.len())]
        };
        a.body = Player { pos: vec3(x, 1.0, z), auto_hop: a.body.auto_hop, ..Default::default() };
        a.hp = 100;
        a.weapon = if a.bot { [1, 2, 3, 6][gen_range(0, 4)] } else { 6 };
        a.spawn += 1;
        a.shield = !target;
        a.home = a.body.pos;
        a.timer = if target { gen_range(2.0, 4.0) } else { 0.0 };
        a.goal = vec3(if gen_range(0, 2) == 0 { 1.0 } else { -1.0 }, 0.0, 0.0);
    }

    fn visible(&self, a: Vec3, b: Vec3) -> bool {
        trace(a, b, Vec3::ZERO, &self.map).0 >= 1.0
    }

    fn think(&mut self, i: usize) -> Input {
        let eye = |a: &Actor| a.body.pos + vec3(0.0, 40.0, 0.0);
        let me = eye(&self.actors[i]);
        if self.mode == Mode::Practice {
            let a = &mut self.actors[i];
            a.timer -= TICK;
            // girati verso Z, così il passo laterale corre lungo X
            a.yaw = std::f32::consts::FRAC_PI_2;
            let out = a.timer < 1.8 && a.timer > 1.35; // esce dal riparo e si ferma
            return Input { side: if out { a.goal.x } else { 0.0 }, yaw: a.yaw, ..Default::default() };
        }
        let target = self.actors.iter().enumerate()
            .filter(|(j, o)| *j != i && o.hp > 0 && self.visible(me, eye(o)))
            .map(|(_, o)| eye(o))
            .min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
        let a = &mut self.actors[i];
        a.timer -= TICK;
        if a.timer <= 0.0 {
            a.timer = gen_range(1.0, 3.0);
            a.goal = vec3(gen_range(-1100.0, 1100.0), 0.0, gen_range(-1100.0, 1100.0));
        }
        let to = a.goal - a.body.pos;
        let move_yaw = to.z.atan2(to.x);
        a.fire = false;
        a.pitch = 0.0;
        if let Some(t) = target {
            let d = t - me;
            let diff = d.z.atan2(d.x) - a.yaw;
            let diff = diff.sin().atan2(diff.cos());
            a.yaw += diff.clamp(-3.0 * TICK, 3.0 * TICK); // riflessi limitati
            a.pitch = (d.y / d.length()).asin();
            a.fire = diff.abs() < 0.1 && gen_range(0.0, 1.0) < 0.1;
        } else {
            a.yaw = move_yaw;
        }
        // Bloccato contro un muro: salta e cambia meta.
        let stuck = a.body.on_ground && a.body.vel.x.hypot(a.body.vel.z) < 40.0 && gen_range(0.0, 1.0) < 0.05;
        if stuck {
            a.timer = a.timer.min(0.3);
        }
        let rel = move_yaw - a.yaw;
        Input { forward: rel.cos(), side: rel.sin(), yaw: a.yaw, jump_held: gen_range(0.0, 1.0) < 0.02 || stuck, ..Default::default() }
    }

    /// Primo ostacolo lungo il segmento: (frazione, actor colpito, normale del muro).
    fn ray(&self, from: Vec3, to: Vec3, owner: u32) -> (f32, Option<usize>, Vec3) {
        let (f, n) = trace(from, to, Vec3::ZERO, &self.map);
        let mut best = (f, None, n);
        for (j, o) in self.actors.iter().enumerate() {
            if o.id == owner || o.hp <= 0 {
                continue;
            }
            let body = [Brush::block(o.body.pos - vec3(16.0, 0.0, 16.0), o.body.pos + vec3(16.0, 56.0, 16.0))];
            let f = trace(from, to, Vec3::ZERO, &body).0;
            if f < best.0 {
                best = (f, Some(j), Vec3::ZERO);
            }
        }
        best
    }

    fn emit(&mut self, kind: u8, by: u32, on: u32, pos: Vec3) {
        self.seq += 1;
        self.events.push(Event { seq: self.seq, kind, by, on, pos, life: 0.5 });
    }

    /// `at`: punto d'impatto (None per le esplosioni).
    fn hurt(&mut self, j: usize, owner: u32, mut damage: f32, dir: Vec3, at: Option<Vec3>) {
        if self.actors[j].shield {
            return;
        }
        let head = at.is_some_and(|p| p.y - self.actors[j].body.pos.y >= 44.0);
        if head {
            damage *= 1.5;
        }
        let me = self.actors[j].id == owner;
        if me {
            damage *= 0.5;
        }
        let practice = self.mode == Mode::Practice;
        let bot_attack = self.actors.iter().any(|a| a.id == owner && a.bot);
        let a = &mut self.actors[j];
        // Spinta come in Quake: danno * 8. È ciò che permette il rocket jump.
        let push = dir * damage * 8.0;
        a.kick += push;
        a.body.vel += push;
        if push.y > 0.0 {
            a.body.on_ground = false;
        }
        if practice && !a.bot {
            return;
        }
        if practice {
            damage = 1000.0;
        } else if bot_attack {
            damage *= 0.4;
        }
        a.hp -= damage as i32;
        let (dead, on, pos) = (a.hp <= 0, a.id, at.unwrap_or(a.body.pos + vec3(0.0, 30.0, 0.0)));
        if !me {
            self.emit(if dead { 3 } else { 1 } + head as u8, owner, on, pos);
        }
        let a = &mut self.actors[j];
        if dead {
            a.timer = 1.5;
            if let Some(k) = self.actors.iter_mut().find(|a| a.id == owner) {
                k.frags += if me { -1 } else { 1 };
            }
        }
    }

    fn shoot(&mut self, i: usize) {
        let s = &self.actors[i];
        let (w, owner, yaw, pitch) = (s.weapon, s.id, s.yaw, s.pitch);
        let (_, cooldown, damage, count, spread, speed) = WEAPONS[w];
        let from = s.body.pos + vec3(0.0, 46.0, 0.0);
        self.actors[i].cooldown = cooldown;
        self.actors[i].flash = 0.08;
        if speed > 0.0 {
            let mut vel = look(yaw, pitch) * speed;
            if w == 5 {
                vel.y += 200.0;
            }
            self.shots.push(Shot { pos: from, vel, kind: w, owner, life: if w == 5 { 2.5 } else { 5.0 } });
            return;
        }
        let range = match w { 0 => 72.0, 7 => 600.0, _ => 4000.0 };
        for _ in 0..count {
            let dir = look(yaw + gen_range(-spread, spread), pitch + gen_range(-spread, spread) * 0.6);
            if let (f, Some(j), _) = self.ray(from, from + dir * range, owner) {
                if self.actors[j].hp > 0 {
                    self.hurt(j, owner, damage as f32, Vec3::ZERO, Some(from + dir * range * f));
                }
            }
        }
    }

    fn explode(&mut self, pos: Vec3, owner: u32, damage: f32) {
        for j in 0..self.actors.len() {
            let center = self.actors[j].body.pos + vec3(0.0, 28.0, 0.0);
            let points = damage - 0.5 * center.distance(pos);
            if self.actors[j].hp > 0 && points > 0.0 && self.visible(pos, center) {
                self.hurt(j, owner, points, (center - pos).normalize_or_zero(), None);
            }
        }
        self.emit(0, owner, owner, pos);
    }

    fn boost(&mut self, pos: Vec3, owner: u32) {
        for j in 0..self.actors.len() {
            let center = self.actors[j].body.pos + vec3(0.0, 28.0, 0.0);
            let points = 120.0 - 0.5 * center.distance(pos);
            if self.actors[j].hp > 0 && !self.actors[j].shield && points > 0.0 && self.visible(pos, center) {
                let push = (center - pos).normalize_or_zero() * points * 4.0;
                let a = &mut self.actors[j];
                a.kick += push;
                a.body.vel += push;
                if push.y > 0.0 {
                    a.body.on_ground = false;
                }
            }
        }
        self.emit(0, owner, owner, pos);
    }

    fn fly(&mut self) {
        for mut s in std::mem::take(&mut self.shots) {
            s.life -= TICK;
            if s.kind == 5 {
                s.vel.y -= 800.0 * TICK;
            }
            let to = s.pos + s.vel * TICK;
            let (f, hit, n) = self.ray(s.pos, to, s.owner);
            s.pos = s.pos.lerp(to, f);
            let damage = if s.kind == BOOST { 120.0 } else { WEAPONS[s.kind].2 as f32 };
            if s.kind >= 5 && (hit.is_some() || s.life <= 0.0 || ((s.kind == 6 || s.kind == BOOST) && f < 1.0)) {
                if s.kind == BOOST {
                    self.boost(s.pos, s.owner);
                } else {
                    self.explode(s.pos, s.owner, damage);
                }
                continue;
            }
            if let Some(j) = hit {
                self.hurt(j, s.owner, damage, Vec3::ZERO, Some(s.pos));
                continue;
            }
            if f < 1.0 {
                if s.kind != 5 {
                    continue;
                }
                s.vel -= n * s.vel.dot(n) * 1.5; // rimbalzo
            }
            if s.life > 0.0 {
                self.shots.push(s);
            }
        }
    }

    /// `local` è l'input dell'actor 0; gli altri umani arrivano dalla rete.
    pub fn tick(&mut self, local: &Input) {
        // Fine partita: 5 secondi di pausa, poi si ricomincia.
        if self.mode != Mode::Practice && self.actors.iter().any(|a| a.frags >= FRAG_LIMIT) {
            self.over += TICK;
            self.shots.clear();
            self.actors.iter_mut().for_each(|a| (a.flash, a.fire, a.alt) = (0.0, false, false));
            if self.over > 5.0 {
                self.over = 0.0;
                self.actors.iter_mut().for_each(|a| a.frags = 0);
                let text = self.text.clone();
                self.load(&text);
            }
            return;
        }
        if self.start > 0.0 {
            self.start -= TICK;
            return;
        }
        self.events.retain_mut(|e| {
            e.life -= TICK;
            e.life > 0.0
        });
        self.fly();
        for i in 0..self.actors.len() {
            self.actors[i].cooldown -= TICK;
            self.actors[i].flash -= TICK;
            if self.actors[i].hp <= 0 {
                self.actors[i].timer -= TICK;
                if self.actors[i].timer <= 0.0 {
                    let mut a = std::mem::take(&mut self.actors[i]);
                    self.respawn(&mut a);
                    self.actors[i] = a;
                }
                continue;
            }
            if self.actors[i].bot {
                let input = self.think(i);
                self.actors[i].body.tick(&input, &self.map);
                if self.mode == Mode::Practice && self.actors[i].timer <= 0.0 {
                    let mut a = std::mem::take(&mut self.actors[i]);
                    self.respawn(&mut a);
                    self.actors[i] = a;
                }
            } else if i == 0 {
                self.actors[0].body.tick(local, &self.map);
            }
            let a = &mut self.actors[i];
            if a.shield && (a.fire || a.alt || a.body.pos.distance(a.home) > 8.0) {
                a.shield = false;
            }
            if a.alt && a.weapon == 6 && a.cooldown <= 0.0 {
                // boost: razzo che spinge ma non ferisce
                let vel = look(a.yaw, a.pitch) * 1000.0;
                (a.cooldown, a.flash) = (1.0, 0.08);
                let (pos, owner) = (a.body.pos + vec3(0.0, 46.0, 0.0), a.id);
                self.shots.push(Shot { pos, vel, kind: BOOST, owner, life: 5.0 });
            }
            if self.actors[i].fire && self.actors[i].cooldown <= 0.0 {
                self.shoot(i);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_e_surf() {
        let map = map();
        // sale le scale fino alla piattaforma
        let mut p = Player { pos: vec3(-1050.0, 1.0, 450.0), ..Default::default() };
        let i = Input { forward: 1.0, yaw: std::f32::consts::FRAC_PI_2, ..Default::default() };
        for _ in 0..110 {
            p.tick(&i, &map);
        }
        assert!(p.pos.y > 180.0, "scale: {}", p.pos);
        // surf: velocità lungo la rampa, premendo contro il pendio
        let mut p = Player { pos: vec3(-800.0, 200.0, 930.0), vel: vec3(500.0, 0.0, 0.0), ..Default::default() };
        let i = Input { side: 1.0, yaw: 0.0, ..Default::default() };
        for _ in 0..144 {
            p.tick(&i, &map);
        }
        assert!(p.pos.x > 0.0 && p.pos.y > 40.0 && !p.on_ground, "surf: {} {}", p.pos, p.vel);
    }
}

#[cfg(test)]
mod weapon_tests {
    use super::*;

    #[test]
    fn rocket_jump() {
        let mut w = World::new(Mode::Host);
        w.start = 0.0;
        let still = Input::default();
        for _ in 0..30 {
            w.tick(&still);
        }
        let ground = w.actors[0].body.pos.y;
        (w.actors[0].pitch, w.actors[0].fire) = (-1.55, true);
        let mut top = ground;
        for _ in 0..72 {
            w.tick(&still);
            w.actors[0].fire = false;
            top = top.max(w.actors[0].body.pos.y);
        }
        assert!(top - ground > 80.0, "salita {}", top - ground);
    }
}
