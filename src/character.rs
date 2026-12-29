//! Personaggi: posa calcolata ogni fotogramma (passo, mira, salto, cadute) su uno scheletro di 23 ossa.
//! Spazio locale: X destra, Y alto, Z avanti, unita' di gioco. Le misure del corpo sono in metri per `M`.
use crate::anim::{self, Playing};
use crate::draw::frame;
use crate::game::Actor;
use crate::gfx::Material;
use crate::skin::{self, SkinMesh, BONES};
use crate::weapon::gun;
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Unita' di gioco per metro.
const M: f32 = 31.111;
const OPERATORS: usize = 8;
/// Statura rispetto a 1,80 m (vedi docs/PERSONAGGI.md).
const TALL: [f32; OPERATORS] = [1.0, 1.02, 0.99, 0.97, 1.0, 0.995, 1.01, 0.985];

// Indici delle ossa. Per lato: SIDE + 9 * lato (0 destra, 1 sinistra) + una delle successive.
const HIPS: usize = 0;
const SPINE: usize = 1;
const CHEST: usize = 2;
const NECK: usize = 3;
const HEAD: usize = 4;
const SIDE: usize = 5;
const CLAVICLE: usize = 0;
const ARM: usize = 1;
const FOREARM: usize = 2;
const WRIST: usize = 3;
const HAND: usize = 4;
const FINGERS: usize = 5;
const THIGH: usize = 6;
const SHIN: usize = 7;
const FOOT: usize = 8;

/// Stato grafico in piu' rispetto ai campi storici di `Actor`; tutto a zero = fermo, al sole.
#[derive(Clone, Default)]
pub struct Anim {
    /// Direzione del movimento rispetto allo sguardo: x destra, y avanti.
    dir: Vec2,
    /// Ombra sull'attore: 0 al sole, 1 all'ombra.
    pub shade: f32,
    /// Lancio di una granata: chi lancia mette 1, poi scende da solo a 0.
    pub throw: f32,
    aim: f32,
    swap: f32,
    weapon: usize,
    fall: f32,
    /// Quanto e' accucciato, disteso, in scivolata (0..1): seguono `Player::stance` in modo morbido.
    low: f32,
    prone: f32,
    slide: f32,
    /// Avanzamento della ricarica, 0..1, e quanto dura.
    reload: f32,
    reload_long: f32,
}
impl Actor { fn reload_seen(&self) -> f32 { self.anim.reload } }

/// Aggiorna lo stato dell'animazione dalla posizione disegnata.
pub fn animate(a: &mut Actor, p: Vec3, dt: f32) {
    let d = p - a.seen;
    let dt = dt.max(0.001);
    let flat = vec2(d.x, d.z);
    let step = flat.length().min(20.0);
    let k = (dt * 10.0).min(1.0);
    let (sin, cos) = a.yaw.sin_cos();
    let side = flat.dot(vec2(-sin, cos));
    if step > 0.3 * dt * 72.0 {
        let to = vec2(side, flat.dot(vec2(cos, sin))).normalize_or_zero();
        a.anim.dir += (to - a.anim.dir) * k;
    }
    a.walk += step * 0.055;
    a.amp += ((step / dt / 250.0).min(1.0) - a.amp) * k;
    a.lean += ((side / dt / 320.0).clamp(-1.0, 1.0) - a.lean) * k;
    let airborne = (d.y / dt).abs() > 60.0;
    if a.jumping && !airborne {
        a.land = 1.0;
    }
    a.jumping = airborne;
    a.air += (airborne as i32 as f32 - a.air) * k;
    a.land = (a.land - dt * 4.0).max(0.0);
    if a.hp < a.last_hp {
        a.hurt = 1.0;
    }
    a.last_hp = a.hp;
    a.hurt = (a.hurt - dt * 5.0).max(0.0);
    a.dead = if a.hp <= 0 { a.dead + dt } else { 0.0 };
    a.seen = p;
    let s = &mut a.anim;
    s.fall += ((d.y / dt / 270.0).clamp(-1.0, 1.0) - s.fall) * k;
    s.aim += ((a.alt as i32 as f32) - s.aim) * (dt * 14.0).min(1.0);
    let item = if a.holding > 0 { a.holding } else { a.weapon };
    if s.weapon != item {
        if s.weapon >= 20 && item < 20 { s.throw = 1.0; } // granata lanciata
        (s.weapon, s.swap) = (item, 1.0);
    }
    use crate::physics::{CROUCH, PRONE, SLIDE};
    for (v, stance) in [(&mut s.low, CROUCH), (&mut s.prone, PRONE), (&mut s.slide, SLIDE)] {
        *v += ((a.body.stance == stance) as i32 as f32 - *v) * (dt * if stance == PRONE { 9.0 } else { 14.0 }).min(1.0);
    }
    // la durata si capisce dal primo istante della ricarica
    if a.reload <= 0.0 { s.reload_long = 0.0; } else { s.reload_long = s.reload_long.max(a.reload); s.reload = 1.0 - a.reload / s.reload_long; }
    s.swap = (s.swap - dt * 3.0).max(0.0);
    s.throw = (s.throw - dt * 1.8).max(0.0);
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn rx(a: f32) -> Quat { Quat::from_rotation_x(a) }
fn ry(a: f32) -> Quat { Quat::from_rotation_y(a) }
fn rz(a: f32) -> Quat { Quat::from_rotation_z(a) }

type Rig = Vec<(i32, Vec3)>;

/// Rotazioni relative al genitore, e posizione del bacino.
struct Pose { local: [Quat; BONES], hips: Vec3, /** Spostamento di ogni osso dal suo posto, deciso dalle animazioni. */ shift: [Vec3; BONES] }
/// Posizione e rotazione assolute (spazio locale del personaggio).
type Globals = [(Vec3, Quat); BONES];

fn forward(rig: &Rig, pose: &Pose) -> Globals {
    let mut g = [(pose.hips, pose.local[HIPS]); BONES];
    for i in 1..BONES {
        let p = rig[i].0 as usize;
        g[i] = (g[p].0 + g[p].1 * (rig[i].1 - rig[p].1 + pose.shift[i]), g[p].1 * pose.local[i]);
    }
    g
}

/// Rotazione che porta (direzione, normale) `from` su `to`.
fn align(from: (Vec3, Vec3), to: (Vec3, Vec3)) -> Quat {
    let basis = |(d, n): (Vec3, Vec3)| {
        let d = d.normalize_or(Vec3::Z);
        let n = (n - d * n.dot(d)).try_normalize().unwrap_or_else(|| d.any_orthonormal_vector());
        Mat3::from_cols(d, n, d.cross(n))
    };
    Quat::from_mat3(&(basis(to) * basis(from).transpose()))
}

/// Due ossa (anca-ginocchio-caviglia o spalla-gomito-polso) che raggiungono `target`; `pole` = dove punta l'articolazione.
fn reach(root: Vec3, target: Vec3, rest: [Vec3; 3], pole: Vec3) -> (Quat, Quat) {
    let (d1, d2) = (rest[1] - rest[0], rest[2] - rest[1]);
    let (l1, l2) = (d1.length(), d2.length());
    let to = target - root;
    let dist = to.length().clamp((l1 - l2).abs() + 0.5, (l1 + l2) * 0.998);
    let dir = to.normalize_or(Vec3::NEG_Y);
    let along = (l1 * l1 - l2 * l2 + dist * dist) / (2.0 * dist);
    let side = (pole - dir * pole.dot(dir)).normalize_or(dir.any_orthonormal_vector());
    let mid = root + dir * along + side * (l1 * l1 - along * along).max(0.0).sqrt();
    let end = root + dir * dist;
    let (n, m) = (d1.cross(d2), (mid - root).cross(end - mid));
    (align((d1, n), (mid - root, m)), align((d2, n), (end - mid, m)))
}

/// Presa di una mano: centro del pugno, verso delle nocche, verso del pollice.
#[derive(Clone, Copy)]
pub struct Grip { pub center: Vec3, pub knuckles: Vec3, pub thumb: Vec3 }

impl Grip {
    fn transform(self, m: Mat4) -> Self {
        Grip { center: m.transform_point3(self.center), knuckles: m.transform_vector3(self.knuckles).normalize_or(Vec3::Z), thumb: m.transform_vector3(self.thumb).normalize_or(Vec3::Y) }
    }
}

/// Mette la mano `side` (0 destra, 1 sinistra) sulla presa e piega il braccio di conseguenza.
fn hold(rig: &Rig, g: &Globals, local: &mut [Quat; BONES], side: usize, grip: Grip, pole: Vec3) {
    let b = SIDE + 9 * side;
    let mirror = if side == 0 { 1.0 } else { -1.0 };
    let rest = |i: usize| rig[b + i].1;
    let d2 = (rest(HAND) - rest(FOREARM)).normalize();
    let up = (Vec3::Z - d2 * d2.z).normalize();
    let hand = align((d2, up), (grip.knuckles, grip.thumb));
    let palm = grip.knuckles.cross(grip.thumb).normalize_or(Vec3::X) * mirror;
    let wrist = grip.center - (grip.knuckles * 0.074 + palm * 0.026) * M;
    let shoulder = g[b + CLAVICLE].0 + g[b + CLAVICLE].1 * (rest(ARM) - rest(CLAVICLE));
    let (upper, fore) = reach(shoulder, wrist, [rest(ARM), rest(FOREARM), rest(HAND)], pole);
    // la torsione del polso si distribuisce sull'avambraccio
    let rel = fore.inverse() * hand;
    let twist = 2.0 * (rel.xyz().dot(d2)).atan2(rel.w);
    let twist = if twist > std::f32::consts::PI { twist - std::f32::consts::TAU } else if twist < -std::f32::consts::PI { twist + std::f32::consts::TAU } else { twist };
    let half = Quat::from_axis_angle(d2, twist * 0.75);
    local[b + ARM] = g[b + CLAVICLE].1.inverse() * upper;
    local[b + FOREARM] = upper.inverse() * fore;
    local[b + WRIST] = half;
    local[b + HAND] = (fore * half).inverse() * hand;
}

/// Presa sinistra: centro in cm dall'impugnatura (come in docs/ARMI.md) e se e' una maniglia verticale.
const SUPPORT: [(f32, f32, bool); 12] = [(0.0, 0.0, true), (5.0, 36.0, false), (4.6, 24.0, false), (3.0, 15.0, false), (3.5, 24.0, false), (0.5, 34.4, true),
    (0.6, 18.0, true), (-2.5, 16.0, true), (-2.4, 20.4, true), (6.2, 26.0, false), (1.2, 17.4, true), (9.0, 27.0, false)];

const PISTOL: Grip = Grip { center: Vec3::ZERO, knuckles: vec3(0.0, -0.22, 0.97), thumb: vec3(0.0, 0.97, 0.22) };

/// Nomi delle ossa nelle animazioni, nell'ordine dello scheletro.
pub const NAMES: [&str; BONES] = ["bacino", "schiena", "torace", "collo", "testa",
    "clavicola_dx", "braccio_dx", "avambraccio_dx", "polso_dx", "mano_dx", "dita_dx", "coscia_dx", "stinco_dx", "piede_dx",
    "clavicola_sx", "braccio_sx", "avambraccio_sx", "polso_sx", "mano_sx", "dita_sx", "coscia_sx", "stinco_sx", "piede_sx"];
pub const SUBJECT: &str = "personaggi";
/// Durata in secondi delle clip delle cadute.
pub const FALL_TIME: f32 = 1.0;

/// Clip in corso per un attore. I nomi sono quelli mostrati dall'editor.
fn playing(a: &Actor, t: f32) -> Vec<Playing<'static>> {
    let s = &a.anim;
    let play = |name, t, weight, looped| Playing { name, t, weight, looped };
    if a.dead > 0.0 { return vec![play(["morte_1", "morte_2", "morte_3"][((a.deaths + a.id) % 3) as usize], a.dead / FALL_TIME, 1.0, false)]; }
    let stand = (1.0 - s.low) * (1.0 - s.prone) * (1.0 - s.slide) * (1.0 - a.air);
    let step = a.walk / std::f32::consts::TAU;
    vec![play("fermo", t * 1.9 / std::f32::consts::TAU, (1.0 - a.amp.min(1.0)) * stand, true), play("corsa", step, a.amp.min(1.0) * stand * (s.dir.y * 2.0).clamp(0.0, 1.0), true),
        play("corsa_indietro", step, a.amp.min(1.0) * stand * (-s.dir.y * 2.0).clamp(0.0, 1.0), true), play("accucciato", step, s.low * (1.0 - s.prone), true), play("a_terra", step, s.prone, true),
        play("scivolata", s.slide, s.slide, false), play("salto", 0.5 - s.fall * 0.5, a.air * (1.0 - s.slide), false), play("mira", s.aim, s.aim, false), play("sparo", 1.0 - (a.flash / 0.08).clamp(0.0, 1.0), (a.flash > 0.0) as u8 as f32, false),
        play("lancio", 1.0 - s.throw, (s.throw > 0.0) as u8 as f32, false), play("ricarica", a.reload_seen(), (a.reload > 0.0) as u8 as f32, false)]
}

/// Applica le clip alle ossa di `range`.
fn animated(layers: &anim::Layers, pose: &mut Pose, range: std::ops::Range<usize>, pitch: f32) {
    if layers.is_empty() { return; }
    for i in range {
        let before = pose.local[i];
        let (p, q) = layers.apply(NAMES[i], (if i == HIPS { pose.hips } else { Vec3::ZERO }, before));
        if i == HIPS { pose.hips = p; } else { pose.shift[i] = p; }
        // Una posa fissa non deve togliere la mira in alto e in basso.
        pose.local[i] = if matches!(i, CHEST | HEAD) { q * rx(-pitch * 0.42 * layers.taken(NAMES[i])) } else { q };
    }
}

/// Posa da vivo e matrice dell'arma.
fn alive(rig: &Rig, a: &Actor, t: f32) -> (Pose, Mat4) {
    let s = &a.anim;
    let mut local = [Quat::IDENTITY; BONES];
    let (run, dir) = (a.amp * (1.0 - a.air), s.dir);
    let breath = (t * 1.9).sin() * (1.0 - 0.6 * a.amp);
    let kick = (a.flash / 0.08).clamp(0.0, 1.0);
    // il bacino gira verso la corsa laterale, il torace resta sulla mira
    let turn = dir.x.atan2(dir.y.abs() + 0.35) * if dir.y < -0.3 { -1.0 } else { 1.0 };
    let hip_yaw = 0.30 * (1.0 - run) + (0.12 + turn * 0.62) * run;
    let bob = (a.walk * 2.0).cos() * 0.022 * run;
    let hips = vec3(dir.x * 0.02 * run, 0.930 - 0.060 * run + bob - a.land * 0.17 + breath * 0.002, dir.y * 0.03 * run);
    // posizioni basse: bacino vicino ai talloni, seduto all'indietro in scivolata, sdraiato sulla pancia
    let hips = hips.lerp(vec3(0.0, 0.385 + bob * 0.5 + breath * 0.002, -0.10), s.low).lerp(vec3(0.02, 0.21, -0.12), s.slide).lerp(vec3(0.0, 0.15, -0.12), s.prone) * M;
    let upright = ry(hip_yaw + a.walk.sin() * 0.10 * run) * rx(0.05 + 0.10 * run * dir.y + a.land * 0.15) * rz(-dir.x * 0.07 * run);
    local[HIPS] = upright.slerp(ry(0.35) * rx(0.22), s.low).slerp(ry(0.15) * rx(-0.62), s.slide).slerp(rx(1.46) * rz((a.walk).sin() * 0.10 * run), s.prone);
    let base = Pose { local, hips, shift: [Vec3::ZERO; BONES] };
    // gambe
    let mut feet = [(Vec3::ZERO, Quat::IDENTITY); 2];
    for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
        let phase = a.walk + if i == 0 { 0.0 } else { std::f32::consts::PI };
        let (sin, cos) = phase.sin_cos();
        let stance = (vec3(side * 0.135, 0.095, -side * 0.15 - 0.01), if i == 0 { 0.52 } else { 0.02 }, 0.0);
        // passo: a terra scorre all'indietro, in volo si solleva e torna avanti
        let long = 0.40 - 0.12 * dir.x.abs();
        let lift = (-sin).max(0.0);
        let toe = if sin > 0.0 { ease(-0.2, -1.0, cos) * 0.75 } else { ease(0.7, -0.9, cos) * 0.95 - ease(0.5, 1.0, cos) * 0.30 };
        let backwards = if dir.y < -0.3 { 0.35 } else { 1.0 };
        let across = vec3(side * (0.075 + 0.035 * dir.x.abs()), 0.0, 0.0);
        let step = (across + vec3(dir.x, 0.0, dir.y) * cos * long + vec3(0.0, 0.095 + lift * (0.20 - 0.10 * cos) * (0.5 + 0.5 * backwards) + toe.max(0.0) * 0.10 * backwards, 0.0),
            hip_yaw * 0.9 + side * 0.10, toe * backwards);
        // in aria: una gamba raccolta, l'altra allungata verso terra quando si scende
        let down = (0.5 - s.fall * 0.5).clamp(0.0, 1.0);
        let tuck = (vec3(side * 0.12, 0.905 - if i == 0 { 0.56 + 0.12 * down } else { 0.42 + 0.22 * down }, if i == 0 { -0.20 + 0.10 * down } else { 0.14 }), hip_yaw, if i == 0 { 0.75 } else { 0.35 - 0.3 * down });
        let mix = |a: (Vec3, f32, f32), b: (Vec3, f32, f32), k: f32| (a.0.lerp(b.0, k), a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k);
        // accucciato: un piede avanti e uno indietro sulla punta; camminando il passo si accorcia
        let squat = (vec3(side * 0.17, if i == 0 { 0.145 } else { 0.095 }, if i == 0 { -0.30 } else { 0.20 }), if i == 0 { 0.45 } else { 0.0 }, if i == 0 { 0.75 } else { 0.0 });
        let sneak = (vec3(side * 0.13, step.0.y, step.0.z * 0.6), step.1, step.2 * 0.7);
        let squat = mix(squat, sneak, (a.amp * 1.8).min(1.0));
        let sliding = (vec3(side * 0.12, if i == 0 { 0.10 } else { 0.13 }, if i == 0 { 0.68 } else { 0.36 }), side * 0.15, -0.45);
        let crawl = (vec3(side * 0.20, 0.075, -0.92 + (phase.sin() * 0.16 + 0.10) * run), side * 0.35, 1.35);
        let f = mix(mix(stance, step, a.amp.min(1.0)), squat, s.low);
        let f = mix(mix(mix(f, tuck, a.air * (1.0 - s.slide)), sliding, s.slide), crawl, s.prone);
        feet[i] = (f.0 * M, ry(f.1) * rx(f.2));
    }
    let mut pose = base;
    let g = forward(rig, &pose);
    for (i, (at, turn)) in feet.into_iter().enumerate() {
        let b = SIDE + 9 * i;
        let side = 1.0 - 2.0 * i as f32;
        let rest = [THIGH, SHIN, FOOT].map(|k| rig[b + k].1);
        let pole = (turn * vec3(side * 0.12, 0.25, 1.0)).lerp(vec3(side * 0.35, 0.5, 1.0), s.low.max(s.slide)).lerp(vec3(side * 0.9, -0.4, 0.4), s.prone);
        let (thigh, shin) = reach(g[b + THIGH].0, at, rest, pole);
        pose.local[b + THIGH] = g[HIPS].1.inverse() * thigh;
        pose.local[b + SHIN] = thigh.inverse() * shin;
        pose.local[b + FOOT] = shin.inverse() * turn;
    }
    // busto: di tre quarti, mezza inclinazione della mira, sussulti
    let melee = a.weapon == 0 || a.holding > 0;
    let blade = if melee { 0.20 } else { 0.52 };
    let lean = 0.17 + 0.13 * run * dir.y.max(-0.3) + a.land * 0.28 - a.pitch * 0.42 - kick * 0.05 - a.hurt * 0.22;
    let chest = ry(blade - a.walk.sin() * 0.07 * run + a.hurt * 0.25) * rz(-dir.x * 0.05 * run + a.hurt * 0.08);
    let lean = lean + (0.42 - lean * 0.35) * s.low;
    let chest = (rx(lean) * chest).slerp(rx(-0.30 - a.pitch * 0.3) * ry(blade), s.slide).slerp(rx(1.16 - a.pitch * 0.25) * ry(0.12), s.prone);
    let spine = pose.local[HIPS].slerp(chest, 0.45);
    pose.local[SPINE] = pose.local[HIPS].inverse() * spine;
    pose.local[CHEST] = spine.inverse() * chest * rx(breath * 0.008);
    let glance = ((t * 0.7).sin() * (t * 0.31).sin()) * 0.22 * (1.0 - a.amp) * (1.0 - s.aim);
    let head = ry(glance + 0.04) * rx(0.06 - a.pitch * 0.85 + a.hurt * 0.2) * rz(-0.05 - 0.13 * s.aim * (!melee) as i32 as f32);
    pose.local[NECK] = chest.inverse() * chest.slerp(head, 0.5);
    pose.local[HEAD] = (chest.slerp(head, 0.5)).inverse() * head;
    let all = anim::library();
    let list = if all.is_empty() { vec![] } else { playing(a, t) };
    let layers = anim::Layers::new(&all, SUBJECT, if a.dead > 0.0 { &[] } else { &list });
    animated(&layers, &mut pose, HIPS..HEAD + 1, a.pitch);
    for i in 0..2 { animated(&layers, &mut pose, SIDE + 9 * i + THIGH..SIDE + 9 * i + FOOT + 1, 0.0); }
    // spalle avanti attorno all'arma
    pose.local[SIDE + CLAVICLE] = ry(-0.10) * rz(0.06 + breath * 0.012 + s.aim * 0.08);
    pose.local[SIDE + 9 + CLAVICLE] = ry(0.20) * rz(-0.05 - breath * 0.012);
    let g = forward(rig, &pose);
    // arma: segue lo sguardo attorno al centro delle spalle
    let anchor = g[CHEST].0 + g[CHEST].1 * (vec3(0.0, 0.185, 0.0) * M);
    let sway = vec3((a.walk).sin() * 0.012, (a.walk * 2.0).sin() * 0.010, 0.0) * run + vec3(0.0, breath * 0.003, 0.0);
    let swap = ease(0.0, 1.0, s.swap);
    let shoulder = a.weapon == 6 && !melee;
    let ready = if melee { vec3(0.22, 0.02, 0.26) } else if shoulder { vec3(0.17, -0.03, 0.24) } else { vec3(0.115, -0.115, 0.27) };
    let sights = if melee || shoulder { ready } else { vec3(0.065, -0.005, 0.27) };
    let at = ready.lerp(sights, s.aim) + sway - Vec3::Z * kick * 0.030 - Vec3::Y * (swap * 0.18 + a.land * 0.03);
    let swing = if melee { kick } else { 0.0 };
    let low = (1.0 - s.aim) * (1.0 - kick) * if melee { 0.0 } else { 0.05 + 0.05 * run };
    let aim = rx(-a.pitch) * rx(low + swap * 0.7 - kick * 0.06) * ry((1.0 - s.aim) * -0.05) * if melee { rx(-0.95 + swing * 1.7) } else { Quat::IDENTITY };
    let held = Mat4::from_rotation_translation(aim, anchor + rx(-a.pitch) * (at * M)) * layers.matrix("arma");
    let elbow = |side: f32| vec3(side * if side > 0.0 { 0.75 } else { 0.45 } * (1.0 + s.prone), -1.0 + 0.5 * s.prone, -0.25);
    let grip = if melee { Grip { center: Vec3::ZERO, knuckles: vec3(0.0, -0.9, 0.44), thumb: vec3(0.0, 0.44, 0.9) } } else { PISTOL };
    hold(rig, &g, &mut pose.local, 0, grip.transform(held), elbow(1.0));
    let left = if s.throw > 0.0 {
        // granata: carica dietro la testa, frustata in avanti, ritorno sull'arma
        let u = 1.0 - s.throw;
        let keys = [(0.0, vec3(-0.10, -0.08, 0.42)), (0.32, vec3(-0.34, 0.22, -0.16)), (0.55, vec3(-0.16, 0.26, 0.46)), (0.72, vec3(-0.02, -0.12, 0.44)), (1.0, vec3(-0.10, -0.08, 0.42))];
        let k = keys.windows(2).find(|k| u <= k[1].0).unwrap_or(&keys[3..]);
        let p = k[0].1.lerp(k[1].1, ease(k[0].0, k[1].0, u));
        Grip { center: anchor + rx(-a.pitch * 0.6) * (p * M), knuckles: vec3(0.1, 0.8, 0.5).normalize(), thumb: vec3(0.6, 0.4, -0.6).normalize() }
    } else if melee {
        Grip { center: anchor + vec3(-0.17, -0.16, 0.30 + a.walk.sin() * 0.06 * run) * M, knuckles: vec3(0.35, 0.65, 0.65).normalize(), thumb: vec3(0.2, 0.7, -0.68).normalize() }
    } else {
        let (y, z, handle) = SUPPORT[a.weapon.min(11)];
        let grip = if handle { PISTOL } else { Grip { center: Vec3::ZERO, knuckles: vec3(0.72, 0.62, 0.30).normalize(), thumb: vec3(-0.22, -0.20, 0.95).normalize() } };
        Grip { center: vec3(0.0, y - if handle { 0.0 } else { 0.8 }, z) * 0.01 * M, ..grip }.transform(held)
    };
    hold(rig, &g, &mut pose.local, 1, left, elbow(-1.0));
    pose.local[SIDE + 9 + FINGERS] = spread(rig, 1, if s.throw > 0.0 && s.throw < 0.45 { 0.9 } else if melee { 0.0 } else { 0.25 });
    for i in 0..2 { animated(&layers, &mut pose, SIDE + 9 * i + CLAVICLE..SIDE + 9 * i + FINGERS + 1, 0.0); }
    (pose, held * layers.matrix("arma_sola"))
}

/// Tre cadute: all'indietro, in ginocchio e poi in avanti, accasciato di lato.
fn dying(rig: &Rig, a: &Actor, live: Pose, held: Mat4) -> (Pose, Mat4) {
    let t = a.dead;
    let kind = (a.deaths + a.id) % 3;
    let mut end = [Quat::IDENTITY; BONES];
    let (r, l) = (SIDE, SIDE + 9);
    let limp = ease(0.0, if kind == 1 { 0.75 } else { 0.55 }, t);
    let (root, height, slide);
    match kind {
        0 => {
            root = rx(-1.50 * ease(0.08, 0.72, t).powf(1.4)) * ry(0.25);
            (height, slide) = (0.13, vec3(0.02, 0.0, -0.42) * ease(0.0, 0.8, t));
            end[SPINE] = rx(-0.10); end[CHEST] = rx(-0.08) * ry(-0.15); end[NECK] = rx(-0.12); end[HEAD] = rx(-0.10) * ry(0.55);
            end[r + ARM] = rz(0.55) * rx(0.12); end[r + FOREARM] = rx(-0.10) * rz(0.5); end[l + ARM] = rz(-0.10) * rx(0.10); end[l + FOREARM] = rx(-0.35) * rz(0.5);
            end[r + THIGH] = rx(-0.75) * rz(0.12); end[r + SHIN] = rx(1.25); end[l + THIGH] = rx(-0.08) * rz(-0.22); end[l + SHIN] = rx(0.22);
            end[r + FOOT] = rx(0.35); end[l + FOOT] = rx(0.55) * rz(0.3);
        }
        1 => {
            let k = ease(0.0, 0.34, t);
            let f = ease(0.36, 0.85, t).powf(1.5);
            root = rx(0.12 * k + 1.42 * f) * ry(0.18);
            (height, slide) = (0.47 * (1.0 - f) + 0.13 * f, vec3(0.0, 0.0, 0.10 * k + 0.30 * f));
            end[SPINE] = rx(0.20 * (1.0 - f)); end[CHEST] = rx(0.22 * (1.0 - f)); end[NECK] = rx(0.25 * (1.0 - f) - 0.05 * f); end[HEAD] = rx(0.3 * (1.0 - f) - 0.05 * f) * ry(-0.9 * f);
            end[r + ARM] = rx(-0.3 * (1.0 - f)) * rz(1.5 * f); end[r + FOREARM] = rx(-0.3 * (1.0 - f)) * rz(0.9 * f); end[l + ARM] = rx(-0.1 + 0.2 * f) * rz(-0.1); end[l + FOREARM] = rx(-0.35 + 0.15 * f);
            end[r + THIGH] = rx(-0.15 * (1.0 - f)) * rz(0.10); end[r + SHIN] = rx(1.62 * (1.0 - f) + 0.12 * f); end[l + THIGH] = rx(-0.35 * (1.0 - f)) * rz(-0.16); end[l + SHIN] = rx(1.75 * (1.0 - f) + 0.75 * f);
            end[r + FOOT] = rx(0.9); end[l + FOOT] = rx(0.8);
        }
        _ => {
            let f = ease(0.05, 0.70, t).powf(1.3);
            root = ry(0.7 * f) * rz(-1.42 * f) * rx(0.10);
            (height, slide) = (0.17, vec3(0.30, 0.0, -0.05) * ease(0.0, 0.7, t));
            end[SPINE] = rx(0.28) * rz(0.10); end[CHEST] = rx(0.22); end[NECK] = rx(0.15) * rz(-0.15); end[HEAD] = rx(0.12) * rz(-0.15);
            end[r + ARM] = rx(-1.3) * rz(0.2); end[r + FOREARM] = rx(-0.5); end[l + ARM] = ry(1.9) * rz(0.2); end[l + FOREARM] = rx(-0.5);
            end[r + THIGH] = rx(-0.55); end[r + SHIN] = rx(1.0); end[l + THIGH] = rx(-0.95) * rz(0.1); end[l + SHIN] = rx(1.35);
            end[r + FOOT] = rx(0.4); end[l + FOOT] = rx(0.5);
        }
    }
    let mut pose = live;
    for i in 1..BONES { pose.local[i] = pose.local[i].slerp(end[i], limp); }
    pose.local[HIPS] = pose.local[HIPS].slerp(root, ease(0.0, 0.2, t));
    let drop = ease(0.04, if kind == 1 { 0.34 } else { 0.66 }, t);
    pose.hips = vec3(0.0, pose.hips.y + (height * M - pose.hips.y) * drop, 0.0) + slide * M;
    let all = anim::library();
    let list = playing(a, 0.0);
    let layers = anim::Layers::new(&all, SUBJECT, &list);
    animated(&layers, &mut pose, 0..BONES, 0.0);
    // niente parti sotto il pavimento
    let low = forward(rig, &pose).iter().enumerate().map(|(i, g)| g.0.y - M * match i { HEAD => 0.09, CHEST | SPINE | HIPS => 0.12, _ => 0.055 }).fold(f32::MAX, f32::min);
    pose.hips.y -= low.min(0.0);
    // l'arma scivola a terra di piatto
    let (_, turn, at) = held.to_scale_rotation_translation();
    let floor = 0.05 * M;
    let y = (at.y - 0.5 * 800.0 * t * t).max(floor);
    let lie = Quat::from_rotation_y(0.7) * rz(1.5);
    let gun = Mat4::from_rotation_translation(turn.slerp(lie, ease(0.0, 0.32, t)), vec3(at.x + 5.0 * ease(0.0, 0.5, t), y, at.z + 7.0 * ease(0.0, 0.5, t)));
    (pose, gun * layers.matrix("arma") * layers.matrix("arma_sola"))
}



struct Look { mesh: SkinMesh, skin: Material, band: Material }

// ManuallyDrop: vedi gfx::Model::load
thread_local!(static CACHE: std::mem::ManuallyDrop<RefCell<HashMap<String, Option<Rc<Look>>>>> = Default::default());

fn look_of(name: &str) -> Option<Rc<Look>> {
    if let Some(l) = CACHE.with(|c| c.borrow().get(name).cloned()) { return l; }
    let path = format!("characters/{name}");
    let look = SkinMesh::load(&path).map(|mesh| { let skin = Material::load(&path); Rc::new(Look { mesh, band: skin.clone(), skin }) });
    CACHE.with(|c| c.borrow_mut().insert(name.into(), look.clone()));
    look
}

fn skinning(rig: &Rig, pose: &Pose) -> [Mat4; BONES] {
    let g = forward(rig, pose);
    std::array::from_fn(|i| Mat4::from_rotation_translation(g[i].1, g[i].0) * Mat4::from_translation(-rig[i].1))
}

/// Colore della fascia al braccio (lineare, sobrio ma riconoscibile).
fn band_color(id: u32) -> Vec4 {
    [vec3(0.10, 0.25, 0.75), vec3(0.70, 0.07, 0.05), vec3(0.08, 0.45, 0.12), vec3(0.38, 0.10, 0.60), vec3(0.85, 0.60, 0.05), vec3(0.85, 0.25, 0.42), vec3(0.85, 0.28, 0.03)][id as usize % 7].extend(1.0)
}

/// Divise del CQB: chi attacca e' in mimetica o abiti civili con la fascia arancione, chi difende in blu e nero con quella azzurra.
const SQUADS: [([usize; 4], Vec3); 2] = [([7, 2, 3, 0], vec3(0.85, 0.28, 0.03)), ([4, 1, 6, 1], vec3(0.08, 0.35, 0.85))];

/// Disegna un giocatore con la sua arma. Operatore = `id % 8`, oppure la divisa di chi attacca (0) o difende (1).
pub fn soldier(pos: Vec3, a: &Actor, side: Option<u8>) {
    let op = side.map_or(a.id as usize % OPERATORS, |s| SQUADS[s as usize & 1].0[a.id as usize % 4]);
    draw_soldier(pos, a, side, op, get_time() as f32 + a.id as f32 * 1.7);
}

fn draw_soldier(pos: Vec3, a: &Actor, side: Option<u8>, op: usize, t: f32) {
    let root = frame(pos, a.yaw, 0.0) * Mat4::from_scale(Vec3::splat(TALL[op]));
    let Some(look) = look_of(&format!("op{op}")) else { return };
    let rig = &look.mesh.rig;
    let (mut pose, mut held) = alive(rig, a, t);
    if a.dead > 0.0 { (pose, held) = dying(rig, a, pose, held); }
    let band = Material { tint: side.map_or(band_color(a.id), |s| SQUADS[s as usize & 1].1.extend(1.0)), ..look.band.clone() };
    skin::draw(&look.mesh, [&look.skin, &band], root, &skinning(rig, &pose), 1.0 - a.anim.shade);
    gun(root * held, if a.holding > 0 { a.holding } else { a.weapon }, a.flash);
}

/// Braccia guantate per la vista in soggettiva (`characters/braccia.bin`, stesso scheletro dei personaggi).
/// - `model`: dallo spazio scelto dal chiamante (X destra, Y alto, Z avanti; 1 m = 31 unita') al mondo,
///   per esempio `frame(occhio, yaw, pitch) * scala`;
/// - `shoulders`: centro fra le spalle in quello spazio, di solito circa (0, -7, -4);
/// - `hands`: presa destra e sinistra: centro del pugno, verso delle nocche, verso del pollice. Per un'impugnatura
///   a pistola: nocche verso la volata, pollice in alto; per la mano di sostegno: nocche a destra, pollice avanti;
/// - `open`: quanto si aprono le dita di ciascuna mano (0 pugno, 1 aperta); `sun` come in `gfx::draw`.
#[allow(dead_code)] // la usa la vista in soggettiva quando sostituisce le proprie braccia
pub fn arms(model: Mat4, shoulders: Vec3, hands: [Grip; 2], open: [f32; 2], sun: f32) {
    let Some(look) = look_of("braccia") else { return };
    let rig = &look.mesh.rig;
    let mut pose = Pose { local: [Quat::IDENTITY; BONES], hips: shoulders - (rig[SIDE + ARM].1 * vec3(0.0, 1.0, 1.0) - rig[HIPS].1), shift: [Vec3::ZERO; BONES] };
    let g = forward(rig, &pose);
    for i in 0..2 {
        let side = 1.0 - 2.0 * i as f32;
        hold(rig, &g, &mut pose.local, i, hands[i], vec3(side * 0.6, -1.0, -0.2));
        pose.local[SIDE + 9 * i + FINGERS] = spread(rig, i, open[i]);
    }
    skin::draw(&look.mesh, [&look.skin, &look.band], model, &skinning(rig, &pose), sun);
}

/// Apre le dita ruotandole attorno alle nocche.
fn spread(rig: &Rig, side: usize, open: f32) -> Quat {
    let b = SIDE + 9 * side;
    let d = (rig[b + HAND].1 - rig[b + FOREARM].1).normalize();
    let thumb = (Vec3::Z - d * d.z).normalize();
    Quat::from_axis_angle(thumb, if side == 0 { -0.8 } else { 0.8 } * open)
}
