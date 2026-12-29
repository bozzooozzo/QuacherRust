//! Armi e granate: modelli, prima persona, sagome. Misure in centimetri come in docs/ARMI.md e tools/weapons.
use crate::anim::{self, Playing};
use crate::draw::frame;
use crate::fx::{self, Sprites};
use crate::gfx::{self, Model};
use macroquad::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Unita' di gioco per centimetro (56 unita' = 1,80 m).
const CM: f32 = 0.31;

enum Left { None, Fist(Vec3), Under(Vec3), Side(Vec3) }

struct Spec {
    name: &'static str,
    muzzle: Vec3,
    /// Finestra d'espulsione (z = 0: niente bossoli).
    eject: Vec3,
    /// Impugnatura nella visuale: destra, alto, avanti.
    hold: Vec3,
    /// Mano sinistra; `true` se segue la parte mobile.
    left: (Left, bool),
    /// Rinculo: spinta indietro (cm), alzata (gradi).
    kick: (f32, f32),
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 { Vec3::new(x, y, z) }

const SPECS: [Spec; 12] = [
    Spec { name: "piccozza", muzzle: v(0.0, 0.0, 43.0), eject: Vec3::ZERO, hold: v(17.0, -17.0, 34.0), left: (Left::None, false), kick: (0.0, 0.0) },
    Spec { name: "schioppo", muzzle: v(0.0, 7.2, 58.0), eject: v(2.0, 6.9, 13.0), hold: v(10.5, -13.5, 23.0), left: (Left::Under(v(0.0, 5.0, 36.0)), true), kick: (7.0, 6.0) },
    Spec { name: "doppiacanna", muzzle: v(0.0, 5.6, 46.4), eject: Vec3::ZERO, hold: v(10.5, -13.0, 24.0), left: (Left::Under(v(0.0, 4.6, 24.0)), false), kick: (9.0, 9.0) },
    Spec { name: "sparachiodi", muzzle: v(0.0, 7.0, 36.0), eject: Vec3::ZERO, hold: v(13.0, -17.5, 34.0), left: (Left::None, false), kick: (1.2, 0.5) },
    Spec { name: "perforatore", muzzle: v(0.0, 7.4, 68.0), eject: Vec3::ZERO, hold: v(13.0, -18.0, 26.0), left: (Left::Side(v(-13.5, 7.4, 35.3)), false), kick: (1.2, 0.4) },
    Spec { name: "lanciagranate", muzzle: v(0.0, 9.2, 43.0), eject: Vec3::ZERO, hold: v(12.0, -18.0, 29.0), left: (Left::Fist(v(0.0, 0.5, 34.4)), false), kick: (7.0, 6.0) },
    Spec { name: "lanciarazzi", muzzle: v(0.0, 11.0, 54.0), eject: Vec3::ZERO, hold: v(16.0, -19.0, 20.0), left: (Left::Fist(v(0.0, 0.6, 18.0)), false), kick: (9.0, 4.0) },
    Spec { name: "folgoratore", muzzle: v(0.0, 8.4, 52.0), eject: Vec3::ZERO, hold: v(13.5, -19.5, 30.0), left: (Left::Fist(v(0.0, -2.5, 16.0)), false), kick: (0.5, 0.2) },
    Spec { name: "raygun", muzzle: v(0.0, 7.6, 42.0), eject: Vec3::ZERO, hold: v(13.0, -18.0, 31.0), left: (Left::Fist(v(0.0, -2.4, 20.4)), false), kick: (0.3, 0.1) },
    Spec { name: "cecchino", muzzle: v(0.0, 8.2, 76.4), eject: v(2.0, 8.8, 9.0), hold: v(10.5, -17.0, 23.0), left: (Left::Under(v(0.0, 6.2, 26.0)), false), kick: (10.0, 7.0) },
    Spec { name: "mp5k", muzzle: v(0.0, 8.4, 24.2), eject: v(2.0, 8.5, 6.0), hold: v(10.5, -16.0, 30.0), left: (Left::Fist(v(0.0, 1.2, 17.4)), false), kick: (2.2, 0.9) },
    Spec { name: "m4", muzzle: v(0.0, 9.4, 47.8), eject: v(2.0, 9.4, 8.0), hold: v(10.5, -16.0, 25.0), left: (Left::Under(v(0.0, 9.0, 27.0)), false), kick: (3.0, 1.3) },
];
const GRENADES: [&str; 5] = ["frammentazione", "flash", "fumogena", "incendiaria", "esca"];

/// Centro del mirino reflex di MP5K e M4 (y, z in cm) e distanza dell'occhio.
fn sight(w: usize) -> Option<(f32, f32, f32)> {
    match w { 10 => Some((14.2, 1.0, 17.0)), 11 => Some((15.9, 5.4, 17.0)), _ => None }
}

/// Bocca dell'arma rispetto all'impugnatura, in unita' di gioco.
pub fn muzzle(w: usize) -> Vec3 { SPECS.get(w).map_or(Vec3::ZERO, |s| s.muzzle * CM) }

thread_local! {
    static THROWN: Cell<f32> = const { Cell::new(0.0) };
    static RELOAD: Cell<f32> = const { Cell::new(-1.0) };
    static SUN: Cell<f32> = const { Cell::new(1.0) };
    static VIEW: RefCell<View> = RefCell::default();
    static IMAGES: RefCell<HashMap<String, Texture2D>> = RefCell::default();
}

/// Durata in secondi del gesto dopo il rilascio di una granata.
pub const THROW: f32 = 0.42;
/// Lancio di una granata in soggettiva: 0..1 il braccio carica, da 1 in poi i secondi dal rilascio.
pub fn set_throw(t: f32) { THROWN.set(t); }

/// Quanto sole prendono le armi disegnate da qui in poi (vedi `world::sun_at`).
pub fn set_sun(sun: f32) { SUN.set(sun); }

fn model(name: &str) -> Option<std::rc::Rc<Model>> { Model::load(&format!("weapons/{name}.obj")) }

/// Sali e scendi tra `a` e `b`, con il massimo a meta'.
fn pulse(t: f32, a: f32, b: f32) -> f32 { if t <= a || t >= b { 0.0 } else { ((t - a) / (b - a) * std::f32::consts::PI).sin() } }
fn smooth(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }

/// Movimento della parte mobile, `since` secondi dopo lo sparo.
fn action(w: usize, since: f32) -> Mat4 {
    let slide = |z: f32| Mat4::from_translation(vec3(0.0, 0.0, z));
    let turn = |y: f32, a: f32| Mat4::from_translation(vec3(0.0, y, 0.0)) * Mat4::from_rotation_z(a) * Mat4::from_translation(vec3(0.0, -y, 0.0));
    match w {
        1 => slide(-8.0 * pulse(since, 0.12, 0.44).powf(0.7)),
        3 => slide(-2.2 * pulse(since, 0.0, 0.07)),
        4 => turn(7.4, get_time() as f32 * if since < 0.15 { 34.0 } else { 0.0 }),
        5 => turn(4.6, -(1.0 - smooth((since - 0.08) / 0.22)) * TAU / 6.0),
        9 => {
            // Alza la manetta, tira, spinge, abbassa.
            let lift = smooth((since - 0.22) / 0.12) - smooth((since - 0.82) / 0.12);
            let pull = smooth((since - 0.36) / 0.16) - smooth((since - 0.62) / 0.18);
            slide(-8.5 * pull) * turn(8.2, lift * 1.0)
        }
        11 => slide(-5.0 * pulse(since, 0.0, 0.07)),
        _ => Mat4::IDENTITY,
    }
}

/// Ricarica in soggettiva: quanto manca, da 0 a 1 (None = non si ricarica).
pub fn set_reload(t: Option<f32>) { RELOAD.set(t.unwrap_or(-1.0)); }

/// Quanto dura la clip "spara" di un'arma, in secondi.
pub fn shot_time(w: usize) -> f32 { match w { 0 => 0.45, 1 => 0.5, 9 => 1.0, _ => 0.35 } }
/// Quanto dura "lancio" delle granate, nei tempi di `set_throw`.
pub const THROW_CLIP: f32 = 1.42;

/// Ricarica: arma inclinata, caricatore fuori, colpetto finale, mano sul caricatore (0..1).
fn reload_pose(r: f32) -> [f32; 4] {
    if r < 0.0 { return [0.0; 4]; }
    [smooth(r / 0.12) * (1.0 - smooth((r - 0.86) / 0.14)), smooth((r - 0.15) / 0.18) * (1.0 - smooth((r - 0.46) / 0.24)), pulse(r, 0.70, 0.78), smooth((r - 0.05) / 0.11) * (1.0 - smooth((r - 0.80) / 0.14))]
}
/// Lancio: braccio che carica, scatta in avanti, esce dal basso.
fn throw_pose(t: f32) -> [f32; 3] { [smooth(t) * (1.0 - smooth((t - 1.0) / 0.10)), smooth((t - 1.0) / 0.13), smooth((t - 1.14) / 0.26)] }
fn left_hand(w: usize) -> Vec3 { match SPECS.get(w).map(|s| &s.left.0) { Some(Left::Fist(p) | Left::Under(p) | Left::Side(p)) => *p, _ => vec3(-10.0, -20.0, 10.0) } }
/// Dove la mano sinistra prende il caricatore.
fn magazine_grip(w: usize) -> Vec3 { match w { 9 => vec3(-1.0, -3.0, 8.5), 10 => vec3(0.0, -9.0, 12.2), _ => vec3(0.0, -7.0, 12.6) } }
fn magazine_out(out: f32) -> Mat4 { Mat4::from_translation(vec3(-6.0 * out, -34.0 * out, -7.0 * out)) * Mat4::from_rotation_x(0.5 * out) }



/// Tutte le parti di un'arma; `m` porta dai centimetri alle unita' di gioco del mondo.
fn assemble(m: Mat4, w: usize, since: f32, magazine: Option<Mat4>, moving: Mat4, body: Mat4) {
    let (Some(spec), sun) = (SPECS.get(w), SUN.get()) else { return };
    // I modelli sono gia' in unita' di gioco: solo il movimento e' in centimetri.
    let small = Mat4::from_scale(Vec3::splat(1.0 / CM));
    if let Some(x) = model(spec.name) { x.draw(m * body * small, sun); }
    if let (Some(at), true) = (magazine, (9..12).contains(&w)) {
        if let Some(x) = model(&format!("{}_caricatore", spec.name)) { x.draw(m * at * small, sun); }
    }
    if let Some(x) = model(&format!("{}_mobile", spec.name)) { x.draw(m * action(w, since) * moving * small, sun); }
    if w == 7 || w == 8 {
        let t = get_time() as f32;
        let glow = if since < 0.1 { 5.0 } else { 1.5 + (t * 2.3).sin() * 0.25 };
        if let Some(x) = model(&format!("{}_luce", spec.name)) { x.draw_glow(m * body * small, sun, glow); }
    }
}

/// Arma con l'impugnatura nell'origine e la canna verso +Z.
pub fn gun(m: Mat4, w: usize, flash: f32) {
    if w >= 20 { return grenade(m, w); }
    let grip = if w == 0 { Mat4::from_rotation_x(-0.9) } else { Mat4::IDENTITY };
    assemble(m * grip * Mat4::from_scale(Vec3::splat(CM)), w, if flash > 0.0 { (0.08 - flash).max(0.0) } else { 9.0 }, Some(Mat4::IDENTITY), Mat4::IDENTITY, Mat4::IDENTITY);
}

/// Granata (id 20..=24) in mano, in volo o a terra: centro nell'origine, asse verticale.
pub fn grenade(m: Mat4, id: usize) {
    if let Some(x) = GRENADES.get(id.wrapping_sub(20)).and_then(|n| model(n)) { x.draw(m, SUN.get()); }
}

struct Casing { pos: Vec3, vel: Vec3, turn: Vec3, spin: Vec3, life: f32, shell: bool }

/// Memoria della prima persona: inerzia, rinculo, mira, bossoli.
#[derive(Default)]
struct View { ready: bool, yaw: f32, pitch: f32, lag: Vec2, weapon: usize, flash: f32, shot: f32, kick: f32, speed: f32, aim: f32, bob: f32, ejected: bool, casings: Vec<Casing> }

/// Telecamera dell'arma in soggettiva (piano vicino a 1,5 cm).
pub fn camera(eye: Vec3, yaw: f32, pitch: f32) -> Camera3D {
    Camera3D { position: eye, target: eye + crate::game::look(yaw, pitch), up: Vec3::Y, fovy: 54f32.to_radians(), z_near: 0.5, z_far: 400.0, ..Default::default() }
}

/// Dimentica inerzia e rinculo (cambio partita, foto).
#[cfg(feature = "workshop")]
pub fn settle() { VIEW.with(|v| *v.borrow_mut() = View::default()); }

/// Avambraccio dal polso verso il gomito, in centimetri nella visuale.
fn forearm(view: Mat4, wrist: Vec3, elbow: Vec3, sun: f32) {
    let z = (wrist - elbow).normalize_or_zero();
    let x = Vec3::Y.cross(z).normalize_or_zero();
    let m = Mat4::from_cols(x.extend(0.0), z.cross(x).extend(0.0), z.extend(0.0), wrist.extend(1.0));
    if let Some(a) = model("mani_braccio") { a.draw(view * m * Mat4::from_scale(Vec3::splat(1.0 / CM)), sun); }
}

/// Mano `pose` nella posizione `at` (cm nella visuale), con il suo avambraccio. Il polso si piega al massimo
/// di una trentina di gradi se la mano si muove molto (piccozza, granate): oltre, e' il gomito che si sposta.
/// `moved`: quanto l'animazione sposta il gomito da solo.
fn hand(view: Mat4, pose: &str, at: Mat4, wrist: Vec3, elbow: Vec3, moved: Vec3) {
    let sun = SUN.get();
    let joint = at.transform_point3(wrist);
    let (back, arm) = (at.transform_vector3(Vec3::NEG_Z).normalize_or_zero(), elbow - joint);
    let bend = back.angle_between(arm);
    let most = if matches!(pose, "mani_granata" | "mani_stretta") { 0.55 } else { 1.1 };
    let elbow = if bend > most { joint + Quat::from_axis_angle(back.cross(arm).normalize_or_zero(), most) * back * arm.length() } else { elbow } + moved;
    if let Some(h) = model(pose) { h.draw(view * at * Mat4::from_scale(Vec3::splat(1.0 / CM)), sun); }
    forearm(view, joint, elbow, sun);
}

/// Arma in prima persona: `walk`/`amp` dondolio, `raise` 0..1 dopo il cambio. Accetta anche le granate
/// 20..=24, con il gesto deciso da `set_throw`. Va disegnata con `weapon::camera`.
#[allow(clippy::too_many_arguments)]
pub fn viewmodel(eye: Vec3, yaw: f32, pitch: f32, w: usize, flash: f32, walk: f32, amp: f32, raise: f32, aiming: bool) {
    let dt = get_frame_time().min(0.05);
    let t = get_time() as f32;
    let view = frame(eye, yaw, pitch) * Mat4::from_scale(Vec3::splat(CM));
    let spec = SPECS.get(w);
    let sights = sight(w);
    let all = anim::library();
    VIEW.with(|state| {
        let s = &mut *state.borrow_mut();
        if !s.ready { *s = View { ready: true, yaw, pitch, weapon: w, shot: 9.0, aim: aiming as i32 as f32, ejected: true, bob: amp, ..Default::default() }; }
        if s.weapon != w { (s.weapon, s.shot, s.kick, s.speed, s.ejected) = (w, 9.0, 0.0, 0.0, true); }
        let continuous = w == 7 || w == 8;
        s.shot += dt;
        if flash > s.flash + 0.001 || (continuous && flash > 0.0) {
            (s.shot, s.ejected) = (0.0, false);
            s.speed += if continuous { 0.0 } else { 26.0 };
        }
        s.flash = flash;
        // Molla smorzata: `kick` va a circa 1 e torna a 0.
        for _ in 0..4 { let h = dt / 4.0; s.speed += (-s.kick * 260.0 - s.speed * 26.0) * h; s.kick += s.speed * h; }
        // Inerzia: l'arma resta indietro quando la visuale gira.
        let turn = vec2((yaw - s.yaw + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI, pitch - s.pitch);
        (s.yaw, s.pitch) = (yaw, pitch);
        s.lag = (s.lag + turn * 0.55).clamp(Vec2::splat(-0.09), Vec2::splat(0.09)) * (-dt * 11.0).exp();
        s.aim += ((aiming && sights.is_some()) as i32 as f32 - s.aim) * (dt * 16.0).min(1.0);
        if (s.aim - aiming as i32 as f32).abs() < 0.01 { s.aim = s.aim.round(); }
        s.bob += (amp - s.bob) * (dt * 8.0).min(1.0);
        // Fotogrammi dell'editor, se ci sono: si sommano al movimento o lo sostituiscono.
        let calm = 1.0 - 0.7 * s.aim.clamp(0.0, 1.0);
        let r = RELOAD.get();
        let thrown = THROWN.get();
        let idle = t / 7.0;
        let on = |x: bool| x as u8 as f32;
        let play = |name, t, weight, looped| Playing { name, t, weight, looped };
        let layers = anim::Layers::new(&all, file_name(w).unwrap_or(""), &[play("fermo", idle, calm, true), play("corsa", walk / (2.0 * TAU), s.bob * calm, true), play("mira", s.aim, on(sights.is_some()), false),
            play("spara", s.shot / shot_time(w), on(s.shot < shot_time(w)) * calm, false), play("cambio", raise, on(raise < 1.0), false), play("ricarica", r, on(r >= 0.0), false), play("lancio", thrown / THROW_CLIP, on(w >= 20 && thrown > 0.0), false)]);
        let kick = spec.filter(|_| !layers.replaces("spara")).map_or((0.0, 0.0), |x| x.kick);
        let since = if layers.replaces("spara") { 9.0 } else { s.shot };
        let (extra, extra_turn) = layers.offset("arma");
        let (aim, k) = (smooth(s.aim), s.kick);
        let free = 1.0 - aim;

        let bob = if layers.replaces("corsa") { 0.0 } else { s.bob };
        // Camminata: un otto coricato, piu' il respiro da fermo.
        let step = vec3((walk * 0.5).cos() * 1.1, -(walk.sin().abs()) * 0.9, 0.0) * bob + vec3((t * 0.9).sin() * 0.10, (t * 1.7).sin() * 0.14, 0.0) * on(!layers.replaces("fermo"));
        let low = if layers.replaces("cambio") { 0.0 } else { 1.0 - smooth(raise) };
        // Un po' piu' avanti e in basso delle misure in tabella: l'arma non deve coprire la scena.
        let hold = spec.map_or(vec3(15.0, -15.5, 36.0), |x| x.hold + match w { 0 => Vec3::ZERO, 6 => vec3(4.0, -6.5, 21.0), 5 => vec3(1.5, -2.0, 11.0), _ => vec3(1.5, -1.5, 9.0) });
        let shake = if matches!(w, 3 | 4 | 7) && s.shot < 0.12 { vec3((t * 91.0).sin(), (t * 73.0).cos(), 0.0) * 0.14 } else { Vec3::ZERO };
        let hip = hold + step + shake + vec3(-s.lag.x * 34.0, -s.lag.y * 26.0, -k * kick.0) + vec3(0.0, k * kick.1 * 0.10, 0.0);
        let ads = sights.map_or(hip, |(y, z, eye_z)| vec3(0.0, -y, eye_z - z - k * kick.0 * 0.55));
        let at = hip.lerp(ads, aim) + vec3(2.0, -22.0, -6.0) * low + extra;
        // Fuori mira la canna guarda appena verso il centro; in mira resta perfettamente in asse.
        let turned = Mat4::from_rotation_y(-0.045 * free - s.lag.x * 0.9 * free + low * 0.35) * Mat4::from_rotation_x(-(k * kick.1.to_radians()) * free + 0.02 * free + s.lag.y * 0.8 * free + low * 0.75)
            * Mat4::from_rotation_z((0.035 + s.lag.x * 0.8 + (walk * 0.5).cos() * bob * 0.02) * free + low * 0.3) * Mat4::from_quat(extra_turn);
        let elbow_r = vec3(at.x + 13.0, at.y - 22.0, at.z - 27.0);
        // pezzi che un'animazione puo' muovere da soli: l'arma senza mani, i gomiti
        let (body, bend_r, bend_l) = (layers.matrix("corpo"), layers.offset("gomito_dx").0, layers.offset("gomito_sx").0);
        let fist = |right: bool| if right { vec3(2.6, -1.6, -7.95) } else { vec3(-2.6, -1.6, -7.6) };

        if w >= 20 {
            // Il braccio carica in alto a destra, scatta in avanti e la mano vuota esce dal basso.
            let t = thrown;
            let [load, go, away] = if layers.replaces("lancio") { [0.0; 3] } else { throw_pose(t) };
            let m = Mat4::from_translation(at + vec3(-1.0, 4.5, 0.0) + vec3(5.0, 6.0, -7.0) * load + vec3(-7.0, 7.0, 15.0) * go + vec3(-2.0, -34.0, -12.0) * away)
                * Mat4::from_rotation_x(0.20 - load * 0.75 + go * 0.20 - away * 0.3) * Mat4::from_quat(extra_turn) * Mat4::from_rotation_z(0.12) * Mat4::from_rotation_y(-0.35);
            if t < 1.06 { grenade(view * m * body * Mat4::from_scale(Vec3::splat(1.0 / CM)), w); }
            hand(view, "mani_granata", m * layers.matrix("mano_dx"), vec3(3.75, -1.6, -8.35), elbow_r + vec3(4.0, -4.0, -4.0), bend_r);
            return;
        }
        if w == 0 {
            // Colpo: carica breve, fendente verso il centro, rientro.
            let hit = smooth(since / 0.11) * (1.0 - smooth((since - 0.17) / 0.28));
            let m = Mat4::from_translation(at + vec3(-13.0, 7.0, 9.0) * hit) * turned * Mat4::from_rotation_y(-0.25 - hit * 0.25) * Mat4::from_rotation_z(0.35 * (1.0 - hit)) * Mat4::from_rotation_x(-0.95 + hit * 1.35);
            assemble(view * m, 0, s.shot, None, Mat4::IDENTITY, body);
            hand(view, "mani_stretta", m * layers.matrix("mano_dx") * Mat4::from_rotation_z(std::f32::consts::PI) * Mat4::from_rotation_x(FRAC_PI_2), vec3(2.3, -1.6, -7.35), elbow_r + vec3(3.0, -6.0, -2.0), bend_r);
            return;
        }
        let Some(spec) = spec else { return };
        // Cambio del caricatore: l'arma si alza e si inclina, la mano sinistra lo sfila, ne prende uno e lo infila.
        let keyed = layers.replaces("ricarica");
        let [busy, out, tap, grab] = if keyed { [0.0; 4] } else { reload_pose(r) };
        let gun = Mat4::from_translation(at + vec3(1.5, 5.0, 3.0) * busy + vec3(0.0, 1.4, 0.0) * tap) * turned
            * Mat4::from_rotation_y(-0.30 * busy) * Mat4::from_rotation_x(-0.38 * busy) * Mat4::from_rotation_z(-0.55 * busy);
        let magazine = magazine_out(out) * layers.matrix("caricatore");
        assemble(view * gun, w, if r > 0.80 && r < 0.95 && w != 9 && !keyed { (r - 0.80) * 0.45 } else { since }, Some(magazine), layers.matrix("mobile"), body);
        // Mano destra sull'impugnatura; i calci a pistola in legno sono piu' inclinati.
        let tilt = match w { 1 => 0.45, 2 => 0.85, _ => 0.0 };
        hand(view, "mani_presa", gun * Mat4::from_translation(vec3(0.0, -0.6, if w == 2 { -1.6 } else { 0.0 })) * Mat4::from_rotation_x(tilt) * layers.matrix("mano_dx"), fist(true), elbow_r, bend_r);
        let elbow_l = vec3(at.x - 30.0, at.y - 24.0, at.z + 1.0);
        let hold_l = gun * if spec.left.1 { action(w, since) * layers.matrix("mobile") } else { Mat4::IDENTITY };
        let (move_l, turn_l) = layers.offset("mano_sx");
        let left = Mat4::from_quat(turn_l);
        // La mano passa dall'astina al caricatore e ritorno.
        if grab > 0.0 || keyed && move_l.length() > 1.0 {
            let place = left_hand(w).lerp(magazine.transform_point3(magazine_grip(w)), grab) + move_l;
            let grab = if keyed { (move_l.length() / 12.0).min(1.0) } else { grab };
            hand(view, "mani_pugno", gun * Mat4::from_translation(place) * Mat4::from_rotation_x(if keyed { 0.0 } else { 0.35 * grab }) * left, fist(false), elbow_l + vec3(0.0, -6.0, -4.0) * grab, bend_l);
        } else { match spec.left.0 {
            Left::Fist(p) => hand(view, "mani_pugno", hold_l * Mat4::from_translation(p + move_l) * left, fist(false), elbow_l, bend_l),
            Left::Under(p) => hand(view, "mani_sotto", hold_l * Mat4::from_translation(p + move_l) * left * Mat4::from_rotation_y(0.12), vec3(-1.6, -5.4, -7.2), elbow_l, bend_l),
            Left::Side(p) => hand(view, "mani_pugno", hold_l * Mat4::from_translation(p + move_l) * left * Mat4::from_rotation_z(FRAC_PI_2), fist(false), elbow_l, bend_l),
            Left::None => {}
        } }
        if sights.is_some() {
            if let Some(x) = model(&format!("{}_vetro", spec.name)) { x.draw_glass(view * gun * body * Mat4::from_scale(Vec3::splat(1.0 / CM)), SUN.get(), vec4(0.35, 0.5, 0.62, 0.07)); }
        }

        // Bossoli espulsi a destra; pompa e otturatore li buttano fuori quando si aprono.
        let world = frame(eye, yaw, pitch) * Mat4::from_scale(Vec3::splat(CM)) * gun;
        let delay = match w { 1 => 0.24, 9 => 0.46, _ => 0.0 };
        if !s.ejected && s.shot >= delay && spec.eject.z > 0.0 {
            s.ejected = true;
            let r = |a: f32, b: f32| crate::chance::gen_range(a, b);
            let dir = world.transform_vector3(vec3(r(170.0, 230.0), r(90.0, 150.0), r(-60.0, -10.0)));
            s.casings.push(Casing { pos: world.transform_point3(spec.eject), vel: dir, turn: vec3(r(0.0, 0.4), 0.0, 0.0), spin: vec3(r(-9.0, 9.0), r(8.0, 22.0), 0.0), life: 0.7, shell: w == 1 });
        } else { s.ejected |= s.shot >= delay; }
        let base = frame(Vec3::ZERO, yaw, 0.0);
        s.casings.retain_mut(|c| {
            c.life -= dt;
            c.vel.y -= 300.0 * dt;
            c.pos += c.vel * dt;
            c.turn += c.spin * dt;
            let k = if c.shell { 1.0 } else if w == 10 { 0.75 } else { 1.0 };
            if let Some(x) = model(if c.shell { "cartuccia" } else { "bossolo" }) {
                x.draw(Mat4::from_translation(c.pos) * base * Mat4::from_rotation_y(c.turn.y) * Mat4::from_rotation_x(c.turn.x) * Mat4::from_scale(Vec3::splat(k)), SUN.get());
            }
            c.life > 0.0
        });

        // Vampa: di fronte e di lato, un attimo appena, piu' un filo di fumo.
        let mut sprites = Sprites::new(eye);
        let tip = world.transform_point3(spec.muzzle + vec3(0.0, 0.0, 1.5));
        let ahead = world.transform_vector3(Vec3::Z).normalize_or_zero();
        let size = match w { 1 | 2 => 5.4, 5 => 3.2, 6 => 6.0, 9 => 6.0, 3 => 1.3, 4 => 0.0, 10 => 2.7, 11 => 3.4, _ => 0.0 } * (1.0 - 0.45 * aim);
        if s.shot < 0.045 && size > 0.0 {
            let turn = (t * 977.0).sin() * 9.0;
            let day = fx::daylight();
            sprites.puff(tip + ahead * 0.4, size, turn, fx::MUZZLE, WHITE, 0.75);
            sprites.puff(tip, size * 2.3, 0.0, fx::GLOW, Color::new(1.0, 0.62, 0.28, 0.5), 1.0);
            let (up, side) = (world.transform_vector3(Vec3::Y).normalize_or_zero(), world.transform_vector3(Vec3::X).normalize_or_zero());
            for (a, long) in [(0.5, 0.85), (1.57, 1.0), (2.6, 0.85)] {
                let d = (side * f32::cos(a) + up * f32::sin(a) + ahead * 0.75).normalize_or_zero();
                let across = d.cross(eye - tip).normalize_or_zero();
                sprites.quad(tip + d * size * long, d * size * long, across * size * 0.42, fx::PLUME, WHITE, 0.75);
            }
            sprites.puff(tip + ahead * 1.5, size * 1.2, turn, fx::SMOKE, Color { a: 0.18, ..day }, 0.0);
        } else if s.shot < 0.5 && size > 0.0 && w != 3 {
            let f = s.shot / 0.5;
            sprites.puff(tip + Vec3::Y * f * 4.0 + ahead * f * 5.0, size * (0.6 + f * 1.4), f * 1.2, fx::SMOKE + 1, Color { a: 0.16 * (1.0 - f) * free, ..fx::daylight() }, 0.0);
        }
        sprites.draw();
    });
}

fn image(path: &str) -> Texture2D {
    IMAGES.with(|c| c.borrow_mut().entry(path.into()).or_insert_with(|| {
        let bytes = gfx::asset(path).unwrap_or_default();
        let t = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).map_or_else(|_| Texture2D::empty(), |i| Texture2D::from_image(&i));
        t.set_filter(FilterMode::Linear);
        t
    }).clone())
}

pub fn file_name(id: usize) -> Option<&'static str> {
    SPECS.get(id).map(|s| s.name).or_else(|| GRENADES.get(id.wrapping_sub(20)).copied())
}

/// Sagoma di arma o granata in un riquadro largo `w` e alto 0,4 w.
pub fn icon(id: usize, x: f32, y: f32, w: f32, color: Color) {
    let Some(name) = file_name(id) else { return };
    draw_texture_ex(&image(&format!("icons/{name}.png")), x, y, color, DrawTextureParams { dest_size: Some(vec2(w, w * 0.4)), ..Default::default() });
}

/// Ritratto a colori per l'arsenale: immagine 2:1 centrata in `r` senza deformarla.
pub fn portrait(id: usize, r: Rect) {
    let Some(name) = file_name(id) else { return };
    let w = r.w.min(r.h * 2.0);
    draw_texture_ex(&image(&format!("icons/ritratto_{name}.png")), r.x + (r.w - w) * 0.5, r.y + (r.h - w * 0.5) * 0.5, WHITE, DrawTextureParams { dest_size: Some(vec2(w, w * 0.5)), ..Default::default() });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ogni_arma_e_granata_ha_modello_texture_e_sagoma() {
        for id in (0..12).chain(20..25) {
            let n = file_name(id).unwrap();
            for f in [format!("weapons/{n}.obj"), format!("weapons/{n}_a.jpg"), format!("weapons/{n}_n.jpg"), format!("weapons/{n}_orm.jpg"), format!("icons/{n}.png"), format!("icons/ritratto_{n}.png")] {
                assert!(gfx::asset(&f).is_some() || gfx::asset(&f.replace(".jpg", ".png")).is_some() || f.contains("_n.") || f.contains("_orm."), "manca {f}");
            }
        }
    }

    #[test]
    fn i_modelli_hanno_scala_e_verso_giusti() {
        for s in &SPECS {
            let text = String::from_utf8(gfx::asset(&format!("weapons/{}.obj", s.name)).unwrap().into_owned()).unwrap();
            let parts = gfx::parse_obj(&text);
            let z = parts.iter().flat_map(|p| &p.1.vertices).map(|v| v.pos.z / CM);
            let (lo, hi) = z.fold((f32::MAX, f32::MIN), |(a, b), z| (a.min(z), b.max(z)));
            assert!((5.0..300.0).contains(&(hi - lo)), "{}: {lo}..{hi}", s.name);
        }
    }
}
