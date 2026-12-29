//! Effetti: particelle, traccianti, fori di proiettile, lampi, proiettili. Tutto passa da un solo
//! atlante (tools/weapons/effetti.py) e da un solo tipo di draw, con alfa premoltiplicata.
use crate::draw::frame;
use crate::game::{look, Actor};
use crate::physics::{trace, trace_hit, Brush};
use crate::walls;
use crate::{gfx, weapon};
use macroquad::prelude::*;
use crate::chance::gen_range;
use std::collections::HashMap;

/// Celle dell'atlante.
pub const SMOKE: usize = 0; // 0..=3
pub const FIRE: usize = 4; // 4..=7
pub const MUZZLE: usize = 8;
pub const PLUME: usize = 9;
pub const GLOW: usize = 10;
pub const STREAK: usize = 11;
const HOLE: usize = 12;
const SCORCH: usize = 13;
const BLOOD: usize = 14;
const CHIP: usize = 15;

const VERT: &str = "#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0;
varying lowp vec2 uv; varying lowp vec4 color;
uniform mat4 Model; uniform mat4 Projection;
void main() { gl_Position = Projection * Model * vec4(position, 1.0); color = color0 / 255.0; uv = texcoord; }";
const FRAG: &str = "#version 100
varying lowp vec2 uv; varying lowp vec4 color; uniform sampler2D Texture;
void main() { gl_FragColor = texture2D(Texture, uv) * color; }";

/// Quadretti da disegnare insieme. `add` = 1 somma luce (fuoco), 0 copre (fumo).
#[derive(Default)]
pub struct Sprites { quads: Vec<(f32, [Vertex; 4])>, eye: Vec3 }

impl Sprites {
    pub fn new(eye: Vec3) -> Self { Sprites { quads: vec![], eye } }

    /// Quadretto con centro e semiassi.
    pub fn quad(&mut self, c: Vec3, x: Vec3, y: Vec3, cell: usize, color: Color, add: f32) {
        let a = color.a.clamp(0.0, 1.0);
        let col = Color::new(color.r * a, color.g * a, color.b * a, a * (1.0 - add));
        let (u, v) = ((cell % 4) as f32 * 0.25, (cell / 4) as f32 * 0.25);
        let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(i, j): (f32, f32)|
            Vertex::new2(c + x * i + y * j, vec2(u + 0.125 + i * 0.123, v + 0.125 - j * 0.123), col));
        self.quads.push((c.distance_squared(self.eye), q));
    }
    /// Quadretto rivolto verso l'occhio.
    pub fn puff(&mut self, c: Vec3, size: f32, turn: f32, cell: usize, color: Color, add: f32) {
        let n = (self.eye - c).normalize_or_zero();
        let r = n.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        let (s, k) = turn.sin_cos();
        let u = r.cross(n);
        self.quad(c, (r * k + u * s) * size, (u * k - r * s) * size, cell, color, add);
    }
    /// Striscia tra due punti, girata verso l'occhio.
    pub fn beam(&mut self, a: Vec3, b: Vec3, half: f32, cell: usize, color: Color, add: f32) {
        let side = (b - a).cross(self.eye - (a + b) * 0.5).normalize_or_zero();
        self.quad((a + b) * 0.5, side * half, (b - a) * 0.5, cell, color, add);
    }
    pub fn draw(mut self) {
        thread_local!(static GPU: (Material, Texture2D) = {
            use macroquad::miniquad::*;
            let material = load_material(ShaderSource::Glsl { vertex: VERT, fragment: FRAG }, MaterialParams {
                pipeline_params: PipelineParams { depth_test: Comparison::LessOrEqual, depth_write: true,
                    color_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha))), ..Default::default() },
                ..Default::default() }).expect("effetti");
            let mut img = Image::from_file_with_format(&gfx::asset("weapons/fx.png").unwrap_or_default(), Some(ImageFormat::Png)).unwrap_or_else(|_| Image::gen_image_color(4, 4, BLANK));
            for p in img.bytes.chunks_exact_mut(4) { for k in 0..3 { p[k] = (p[k] as u32 * p[3] as u32 / 255) as u8; } }
            let t = Texture2D::from_image(&img);
            t.set_filter(FilterMode::Linear);
            (material, t)
        });
        if self.quads.is_empty() { return; }
        self.quads.sort_by(|a, b| b.0.total_cmp(&a.0));
        GPU.with(|(material, texture)| gfx::see_through(|| {
            gl_use_material(material);
            for chunk in self.quads.chunks(800) {
                let vertices = chunk.iter().flat_map(|q| q.1).collect();
                let indices = (0..chunk.len() as u16).flat_map(|i| [0, 1, 2, 0, 2, 3].map(|k| i * 4 + k)).collect();
                draw_mesh(&Mesh { vertices, indices, texture: Some(texture.clone()) });
            }
            gl_use_default_material();
        }));
    }
}

/// Quanto e' chiaro il fumo con la luce della mappa.
pub fn daylight() -> Color {
    let l = gfx::light();
    let c = (l.sun * 0.22 + l.sky * 0.8) * l.exposure;
    let c = c / (c + Vec3::splat(0.35));
    Color::new(c.x, c.y, c.z, 1.0)
}
fn shade(c: Color, k: f32, a: f32) -> Color { Color::new(c.r * k, c.g * k, c.b * k, a) }

#[derive(Clone, Copy)]
struct Bit { pos: Vec3, vel: Vec3, life: f32, max: f32, size: f32, grow: f32, turn: f32, spin: f32, cell: usize, color: Color, add: f32, gravity: f32, drag: f32 }
struct Decal { pos: Vec3, normal: Vec3, size: f32, turn: f32, cell: usize, life: f32 }
struct Tracer { a: Vec3, b: Vec3, life: f32, max: f32, width: f32, color: Color }
struct Flash { pos: Vec3, radius: f32, color: Vec3, life: f32, max: f32 }

const MAX_BITS: usize = 700;
const MAX_DECALS: usize = 90;
const DECAL_LIFE: f32 = 25.0;

#[derive(Default)]
pub struct Particles { bits: Vec<Bit>, decals: Vec<Decal>, tracers: Vec<Tracer>, flashes: Vec<Flash>, seen: HashMap<u32, f32>, clock: f32,
    /// Colpi piantati in questo fotogramma e materiale colpito: main.rs li svuota e li fa sentire.
    pub struck: Vec<(Vec3, usize)> }

fn ball() -> Vec3 { vec3(gen_range(-1.0, 1.0), gen_range(-1.0, 1.0), gen_range(-1.0, 1.0)).normalize_or_zero() }

impl Particles {
    fn add(&mut self, b: Bit) { if self.bits.len() < [MAX_BITS / 4, MAX_BITS, MAX_BITS][gfx::quality()] { self.bits.push(b); } }

    /// Fumo o polvere: `n` sbuffi che si allargano e svaniscono.
    #[allow(clippy::too_many_arguments)]
    pub fn smoke(&mut self, pos: Vec3, n: usize, speed: f32, life: f32, size: f32, color: Color, dir: Vec3) {
        for _ in 0..if gfx::quality() == 0 { n.div_ceil(2) } else { n } {
            let life = life * gen_range(0.6, 1.0);
            self.add(Bit { pos: pos + ball() * size * 0.4, vel: dir + ball() * speed * gen_range(0.3, 1.0), life, max: life, size: size * gen_range(0.7, 1.1), grow: 1.5, turn: gen_range(0.0, 6.3), spin: gen_range(-0.7, 0.7),
                cell: SMOKE + gen_range(0, 4), color, add: 0.0, gravity: -14.0, drag: 2.2 });
        }
    }
    fn sparks(&mut self, pos: Vec3, n: usize, speed: f32, dir: Vec3) {
        for _ in 0..n {
            let life = gen_range(0.12, 0.35);
            self.add(Bit { pos, vel: (dir + ball() * 0.75) * speed * gen_range(0.3, 1.0), life, max: life, size: 0.28, grow: 0.0, turn: 0.0, spin: 0.0, cell: STREAK, color: Color::new(1.0, 0.72, 0.32, 1.0), add: 1.0, gravity: 620.0, drag: 0.8 });
        }
    }
    fn chips(&mut self, pos: Vec3, n: usize, speed: f32, size: f32, color: Color, dir: Vec3) {
        for _ in 0..n {
            let life = gen_range(0.35, 0.9);
            self.add(Bit { pos, vel: (dir + ball() * 0.8) * speed * gen_range(0.25, 1.0), life, max: life, size: size * gen_range(0.4, 1.0), grow: 0.0, turn: gen_range(0.0, 6.3), spin: gen_range(-14.0, 14.0), cell: CHIP, color, add: 0.0, gravity: 720.0, drag: 0.5 });
        }
    }
    /// Sangue discreto: una nuvoletta scura e poche gocce.
    pub fn blood(&mut self, pos: Vec3, head: bool) {
        let col = Color::new(0.36, 0.03, 0.025, 0.75);
        self.smoke(pos, if head { 4 } else { 2 }, 26.0, 0.3, 3.2, col, Vec3::ZERO);
        for _ in 0..if head { 8 } else { 4 } {
            let life = gen_range(0.25, 0.5);
            self.add(Bit { pos, vel: ball() * gen_range(40.0, 120.0), life, max: life, size: gen_range(0.6, 1.5), grow: 0.3, turn: gen_range(0.0, 6.3), spin: 0.0, cell: BLOOD, color: WHITE, add: 0.0, gravity: 520.0, drag: 1.0 });
        }
    }
    pub fn light(&mut self, pos: Vec3, radius: f32, color: Vec3, life: f32) {
        self.flashes.push(Flash { pos, radius, color, life, max: life });
    }
    /// Segno su una parete: foro o bruciatura.
    fn decal(&mut self, pos: Vec3, normal: Vec3, size: f32, cell: usize) {
        if self.decals.len() >= MAX_DECALS { self.decals.remove(0); }
        self.decals.push(Decal { pos: pos + normal * gen_range(0.25, 0.4), normal, size, turn: gen_range(0.0, 6.3), cell, life: DECAL_LIFE });
    }
    /// Colpo su una superficie: foro, polvere, schegge e qualche scintilla.
    pub fn impact(&mut self, pos: Vec3, normal: Vec3, power: f32) {
        self.decal(pos, normal, 1.5 + power * 0.7, HOLE);
        let day = daylight();
        self.smoke(pos + normal * 1.5, 2, 16.0, 0.5 + power * 0.25, 2.6 + power * 1.6, Color::new(day.r * 0.78, day.g * 0.73, day.b * 0.66, 0.5), normal * 34.0);
        self.chips(pos + normal, 2 + power as usize * 2, 110.0, 0.55, shade(day, 0.6, 1.0), normal);
        self.sparks(pos + normal, 2 + power as usize, 170.0, normal);
    }
    /// Pezzi di vetro o di muro che cadono.
    pub fn crumble(&mut self, fallen: &[crate::walls::Fall]) {
        self.decals.retain(|d| !fallen.iter().any(|f| (d.pos - f.at).dot(f.normal).abs() < 14.0 && d.pos.distance(f.at) < f.size + 8.0));
        let day = daylight();
        let step = fallen.len().div_ceil(40).max(1);
        for f in fallen.iter().step_by(step) {
            let spot = || f.at + ball() * f.size * 0.45;
            let (a, b) = (spot(), spot());
            if f.glass {
                let shine = shade(day, 1.05, 0.75);
                for p in [a, b] { self.chips(p, 3, 70.0, 1.5, Color::new(shine.r * 0.82, shine.g * 0.95, shine.b, 0.75), Vec3::ZERO); }
                self.chips(a, 3, 90.0, 0.6, Color::new(1.0, 1.0, 1.0, 0.9), Vec3::ZERO);
            } else {
                self.chips(a, 3, 95.0, 2.4, shade(day, 0.78, 1.0), Vec3::ZERO);
                self.chips(b, 2, 60.0, 1.2, shade(day, 0.5, 1.0), Vec3::ZERO);
                self.smoke(b, 1, 24.0, 1.1, 9.0, Color::new(day.r * 0.80, day.g * 0.76, day.b * 0.68, 0.42), Vec3::ZERO);
            }
        }
    }
    /// Il colpo esce dall'altra parte: foro piu' largo e polvere in avanti.
    fn exit(&mut self, pos: Vec3, dir: Vec3, map: &[Brush]) {
        // la faccia d'uscita si trova guardando indietro
        let Some((f, normal, _)) = trace_hit(pos + dir, pos - dir * 2.0, map) else { return };
        let at = (pos + dir).lerp(pos - dir * 2.0, f);
        self.decal(at, normal, 2.4, HOLE);
        let day = daylight();
        self.smoke(at + normal * 2.0, 2, 18.0, 0.6, 3.6, Color::new(day.r * 0.78, day.g * 0.73, day.b * 0.66, 0.5), dir * 60.0);
        self.chips(at + normal, 4, 150.0, 0.7, shade(day, 0.6, 1.0), dir);
    }
    pub fn explosion(&mut self, p: Vec3, map: &[Brush]) {
        let day = daylight();
        self.light(p + vec3(0.0, 12.0, 0.0), 420.0, vec3(9.0, 5.2, 2.2), 0.35);
        let mut one = |pos: Vec3, vel: Vec3, life: f32, size: f32, grow: f32, cell: usize, color: Color, add: f32| self.add(Bit { pos, vel, life, max: life, size, grow, turn: gen_range(0.0, 6.3), spin: gen_range(-1.2, 1.2), cell, color, add, gravity: -20.0, drag: 3.5 });
        one(p, Vec3::ZERO, 0.10, 95.0, 0.2, GLOW, Color::new(1.0, 0.86, 0.62, 1.0), 1.0);
        for k in 0..11 {
            let d = ball();
            one(p + d * 9.0, vec3(d.x, d.y.abs(), d.z) * 130.0, gen_range(0.2, 0.42), gen_range(24.0, 38.0), 0.8, FIRE + k % 4, WHITE, 0.8);
        }
        for k in 0..12 {
            let (d, dark) = (ball(), gen_range(0.16, 0.42));
            one(p + d * 30.0, vec3(d.x * 110.0, d.y.abs() * 120.0 + 18.0, d.z * 110.0), gen_range(1.0, 2.0), gen_range(22.0, 34.0), 1.3, SMOKE + k % 4, shade(day, dark, 0.72), 0.0);
        }
        self.sparks(p, 26, 520.0, vec3(0.0, 0.35, 0.0));
        self.chips(p, 16, 330.0, 1.5, shade(day, 0.35, 1.0), vec3(0.0, 0.7, 0.0));
        // Bruciatura sulla superficie piu' vicina.
        let near = [Vec3::NEG_Y, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z, Vec3::Y].iter().map(|d| (trace(p - *d * 2.0, p + *d * 40.0, Vec3::ZERO, map), *d)).filter(|((f, _), _)| *f < 1.0).min_by(|a, b| a.0.0.total_cmp(&b.0.0));
        if let Some(((f, n), d)) = near {
            let at = p - d * 2.0 + d * 42.0 * f;
            // Non deve sporgere oltre lo spigolo: si restringe finche' i bordi poggiano tutti sulla superficie.
            let x = n.any_orthonormal_vector();
            let y = n.cross(x);
            let rests = |size: f32| (0..8).all(|k| {
                let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let edge = at + (x * c + y * s) * size * 0.9;
                trace(at + n * 2.0, edge + n * 2.0, Vec3::ZERO, map).0 >= 1.0 && trace(edge + n * 2.0, edge - n * 2.0, Vec3::ZERO, map).0 < 1.0
            });
            if let Some(size) = [44.0, 32.0, 22.0, 14.0, 8.0].into_iter().find(|s| rests(*s)) { self.decal(at, n, size, SCORCH); }
            self.smoke(at, 6, 120.0, 1.6, 11.0, Color::new(day.r * 0.62, day.g * 0.57, day.b * 0.5, 0.4), Vec3::ZERO);
        }
    }

    /// Spari di questo fotogramma: traccianti, impatti, lampi. `me` = giocatore locale, che spara dalla sua arma in soggettiva.
    pub fn shots(&mut self, actors: &[Actor], me: u32, eye: Vec3, map: &[Brush]) {
        for a in actors {
            let last = self.seen.insert(a.id, a.flash).unwrap_or(0.0);
            if a.hp <= 0 || a.flash <= 0.0 { continue; }
            let fresh = a.flash > last + 0.001;
            let continuous = a.weapon == 7 || a.weapon == 8;
            if !fresh && !continuous { continue; }
            let from = if a.id == me { eye } else { a.seen + a.body.eye() };
            let (yaw, pitch) = (a.yaw, a.pitch);
            let hand = frame(from, yaw, pitch);
            // Bocca dell'arma: in soggettiva a destra e in basso, in mano agli altri piu' bassa.
            let sighted = a.id == me && a.alt && (9..=11).contains(&a.weapon);
            let muzzle = hand.transform_point3(if sighted { vec3(0.0, -2.5, 26.0) } else if a.id == me { vec3(4.5, -3.8, 24.0) } else { vec3(5.0, -9.0, 14.0) + weapon::muzzle(a.weapon) });
            if fresh && !matches!(a.weapon, 0 | 7 | 8) {
                self.light(muzzle, 130.0, vec3(4.2, 2.7, 1.3) * if a.weapon == 3 { 0.35 } else { 1.0 }, 0.05);
                if a.id != me { self.muzzle_flash(muzzle, look(yaw, pitch), a.weapon); }
            }
            let (count, spread, range, power) = match a.weapon { 0 => (1, 0.0, 72.0, 0.0), 1 => (6, 0.04, 4000.0, 0.5), 2 => (10, 0.09, 4000.0, 0.5), 3 => (1, 0.0, 4000.0, 0.0), 7 => (1, 0.0, 600.0, 0.0), 8 => (1, 0.0, 5000.0, 0.0),
                9 => (1, 0.0, 4000.0, 2.0), 10 => (1, if a.alt { 0.012 } else { 0.035 }, 4000.0, 0.6), 11 => (1, if a.alt { 0.005 } else { 0.014 }, 4000.0, 1.0), _ => continue };
            for _ in 0..count {
                let dir = look(yaw + gen_range(-spread, spread), pitch + gen_range(-spread, spread) * 0.6);
                // Muri attraversati, poi quello che ferma il colpo.
                let path = if a.weapon == 0 { vec![] } else { walls::pierce(map, from, from + dir * range, walls::power(a.weapon)) };
                let stop = path.last().filter(|p| p.exit.is_none());
                let (f, normal) = match (a.weapon, stop) { (0, _) => trace(from, from + dir * range, Vec3::ZERO, map), (_, Some(p)) => (p.entry.distance(from) / range, p.normal), _ => (1.0, Vec3::ZERO) };
                let mut end = f * range;
                // Un corpo ferma il colpo prima della parete.
                let mut body = false;
                for b in actors.iter().filter(|b| b.id != a.id && b.hp > 0) {
                    let to = b.seen + b.body.part(28.0) - from;
                    let along = to.dot(dir);
                    let off = (to - dir * along).abs();
                    if along > 0.0 && along < end && off.y < b.body.height() * 0.5 && off.x.max(off.z) < 13.0 { (end, body) = (along, true); }
                }
                let hit = from + dir * end;
                for p in path.iter().filter(|p| p.entry.distance(from) < end && map[p.index].material != walls::GLASS) {
                    if let Some(out) = p.exit {
                        self.impact(p.entry, p.normal, power);
                        self.struck.push((p.entry, crate::physics::surface(map, p.index, p.entry)));
                        if out.distance(from) < end { self.exit(out, dir, map); }
                    }
                }
                match a.weapon {
                    7 => { self.arc(muzzle, hit); if f < 1.0 || body { self.sparks(hit, 1, 120.0, normal); } continue; }
                    8 => { self.laser(muzzle, hit); if f < 1.0 && !body { self.sparks(hit, 1, 140.0, normal); if gen_range(0.0, 1.0) < 0.1 { self.decal(hit, normal, 2.2, SCORCH); } } continue; }
                    0 => {}
                    _ => {
                        let length = hit.distance(muzzle);
                        let life = (length / 9000.0).clamp(0.045, 0.22);
                        self.tracers.push(Tracer { a: muzzle, b: hit, life, max: life, width: if a.weapon == 9 { 0.55 } else { 0.32 }, color: if a.weapon == 3 { Color::new(0.8, 0.82, 0.85, 0.35) } else { Color::new(1.0, 0.82, 0.5, 0.75) } });
                    }
                }
                if f < 1.0 && !body {
                    self.impact(hit, normal, power);
                    self.struck.push((hit, stop.map_or(1, |p| crate::physics::surface(map, p.index, p.entry))));
                }
            }
        }
    }
    fn muzzle_flash(&mut self, pos: Vec3, dir: Vec3, w: usize) {
        let k = if w == 3 { 0.4 } else if matches!(w, 1 | 2 | 6 | 9) { 1.4 } else { 1.0 };
        let mut one = |pos: Vec3, vel: Vec3, life: f32, size: f32, cell: usize, color: Color, add: f32| self.add(Bit { pos, vel, life, max: life, size, grow: 0.5, turn: gen_range(0.0, 6.3), spin: 0.0, cell, color, add, gravity: -10.0, drag: 2.0 });
        one(pos + dir * 3.0, Vec3::ZERO, 0.045, 6.5 * k, MUZZLE, WHITE, 0.8);
        one(pos + dir * 3.0, Vec3::ZERO, 0.05, 13.0 * k, GLOW, Color::new(1.0, 0.65, 0.3, 0.55), 1.0);
        one(pos + dir * 5.0, dir * 40.0, 0.4, 3.5 * k, SMOKE, shade(daylight(), 0.8, 0.28), 0.0);
    }
    /// Arco elettrico: linea spezzata con due rami, diversa a ogni fotogramma.
    fn arc(&mut self, a: Vec3, b: Vec3) {
        self.light(b, 110.0, vec3(0.8, 1.8, 4.0), 0.05);
        let len = a.distance(b);
        let steps = (len / 22.0).clamp(4.0, 22.0) as usize;
        for branch in 0..3 {
            let mut p = a;
            let amp = [2.6, 5.5, 8.0][branch];
            for i in 1..=steps {
                let t = i as f32 / steps as f32;
                if branch == 2 && t > 0.45 { break; }
                let q = a.lerp(b, t) + ball() * amp * (t * (1.0 - t) * 4.0).sqrt();
                self.tracers.push(Tracer { a: p, b: q, life: 0.02, max: 0.02, width: [1.0, 0.5, 0.35][branch], color: Color::new(0.5, 0.75, 1.0, [1.0, 0.7, 0.5][branch]) });
                p = q;
            }
        }
    }
    fn laser(&mut self, a: Vec3, b: Vec3) {
        self.light(b, 90.0, vec3(2.2, 0.7, 3.2), 0.05);
        for (width, color) in [(1.5, Color::new(0.55, 0.16, 0.9, 0.5)), (0.42, Color::new(0.96, 0.85, 1.0, 1.0))] {
            self.tracers.push(Tracer { a, b, life: 0.02, max: 0.02, width, color });
        }
    }

    /// Mette nella scena il lampo piu' forte tra quelli accesi (da chiamare prima di `world::draw`).
    pub fn set_light(&self, eye: Vec3) {
        let mut l = gfx::light();
        let best = self.flashes.iter().max_by(|a, b| { let v = |f: &Flash| f.color.max_element() * f.life / f.max * f.radius / (f.radius + f.pos.distance(eye)); v(a).total_cmp(&v(b)) });
        (l.flash, l.flash_color) = best.map_or((Vec4::ZERO, Vec3::ZERO), |f| (f.pos.extend(f.radius), f.color * (f.life / f.max)));
        gfx::set_light(l);
    }

    /// Avanza e disegna tutto. Dopo il mondo e i personaggi, con la telecamera del mondo.
    pub fn draw(&mut self, dt: f32, eye: Vec3) {
        self.clock += dt;
        self.flashes.retain_mut(|f| { f.life -= dt; f.life > 0.0 });
        let mut s = Sprites::new(eye);
        for d in &mut self.decals {
            d.life -= dt;
            let x = d.normal.any_orthonormal_vector();
            let y = d.normal.cross(x);
            let (sin, cos) = d.turn.sin_cos();
            s.quad(d.pos, (x * cos + y * sin) * d.size, (y * cos - x * sin) * d.size, d.cell, Color { a: (d.life / 4.0).min(1.0), ..shade(daylight(), 1.0, 1.0) }, 0.0);
        }
        self.decals.retain(|d| d.life > 0.0);
        for t in &mut self.tracers {
            // Il tracciante corre: si vede solo un tratto che va verso il bersaglio.
            let k = 1.0 - t.life / t.max;
            let len = t.a.distance(t.b);
            let (from, to) = if t.max <= 0.02 { (t.a, t.b) } else { (t.a.lerp(t.b, k), t.a.lerp(t.b, (k + (420.0 / len.max(1.0)).max(0.25)).min(1.0))) };
            s.beam(from, to, t.width * (1.0 + from.distance(eye).min(1500.0) * 0.0012), STREAK, t.color, 1.0);
            t.life -= dt;
        }
        self.tracers.retain(|t| t.life > 0.0);
        self.bits.retain_mut(|b| {
            let f = (b.life / b.max).max(0.0);
            let size = b.size * (1.0 + b.grow * (1.0 - f));
            let alpha = if b.cell < 4 { b.color.a * f.min(1.0) * ((1.0 - f) * 7.0 + if b.max > 0.9 { 0.0 } else { 0.35 }).min(1.0) } else { b.color.a * (f * 2.2).min(1.0) };
            let color = Color { a: alpha, ..b.color };
            if b.cell == STREAK { s.beam(b.pos, b.pos + b.vel * 0.022, b.size, STREAK, color, b.add); } else { s.puff(b.pos, size, b.turn, b.cell, color, b.add); }
            b.life -= dt;
            b.vel *= 1.0 - (b.drag * dt).min(0.9);
            b.vel.y -= b.gravity * dt;
            b.pos += b.vel * dt;
            b.turn += b.spin * dt;
            b.life > 0.0
        });
        s.draw();
    }
}

/// Proiettile in volo (razzo, colpo da 40 mm, punta, chiodo o granata a mano), orientato lungo la velocita'.
pub fn projectile(parts: &mut Particles, kind: usize, pos: Vec3, vel: Vec3, sun: f32) {
    let dir = vel.normalize_or_zero();
    let t = get_time() as f32;
    let m = frame(pos, dir.z.atan2(dir.x), dir.y.clamp(-1.0, 1.0).asin());
    let model = |name: &str, m: Mat4| if let Some(x) = gfx::Model::load(&format!("weapons/{name}.obj")) { x.draw(m, sun); };
    let day = daylight();
    match kind {
        20..=24 => weapon::grenade(m * Mat4::from_rotation_x(t * 9.0), kind),
        5 => {
            model("colpo40", m * Mat4::from_rotation_z(t * 15.0) * Mat4::from_scale(Vec3::splat(1.6)));
            if gen_range(0.0, 1.0) < 0.5 { parts.smoke(pos, 1, 4.0, 0.5, 2.2, shade(day, 0.85, 0.3), Vec3::ZERO); }
        }
        6 | 12 => {
            model("razzo", m * Mat4::from_rotation_z(t * 6.0));
            let tail = pos - dir * 8.0;
            parts.smoke(tail, 1, 10.0, 0.9, 4.5, shade(day, 0.8, 0.5), -dir * 30.0);
            parts.light(pos, 150.0, if kind == 12 { vec3(1.0, 1.6, 3.0) } else { vec3(3.2, 1.8, 0.7) }, 0.05);
            let col = if kind == 12 { Color::new(0.5, 0.75, 1.0, 1.0) } else { Color::new(1.0, 0.72, 0.4, 1.0) };
            let long = 11.0 + (t * 70.0).sin() * 2.5;
            parts.tracers.push(Tracer { a: tail - dir * long, b: tail + dir * 1.5, life: 0.001, max: 0.02, width: 2.4, color: col });
            parts.add(Bit { pos: tail, vel: Vec3::ZERO, life: 0.001, max: 0.001, size: 9.0, grow: 0.0, turn: 0.0, spin: 0.0, cell: GLOW, color: Color { a: 0.6, ..col }, add: 1.0, gravity: 0.0, drag: 0.0 });
        }
        _ => model("chiodo", m * Mat4::from_rotation_z(t * 20.0) * Mat4::from_scale(Vec3::splat(if kind == 4 { 3.0 } else { 1.8 }))),
    }
}
