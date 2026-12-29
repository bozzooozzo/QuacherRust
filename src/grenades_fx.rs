//! Granate: disegni (fumo, fuoco, accecamento, icone, HUD) e suoni degli eventi.
use crate::audio::Audio;
use crate::fx::Particles;
use crate::game::{Event, World};
use crate::grenades::*;
use macroquad::prelude::*;

fn hash(x: i32, y: i32, s: i32) -> f32 {
    let h = (x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263) ^ s.wrapping_mul(1442695041)) as u32;
    let h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

/// Rumore morbido a piu' ottave, periodico ogni `period` celle.
fn noise(x: f32, y: f32, period: i32, seed: i32) -> f32 {
    let (mut total, mut gain, mut scale) = (0.0, 0.5, 1);
    for octave in 0..4 {
        let (fx, fy, p) = (x * scale as f32, y * scale as f32, period * scale);
        let (x0, y0) = (fx.floor(), fy.floor());
        let s = |t: f32| t * t * (3.0 - 2.0 * t);
        let (tx, ty) = (s(fx - x0), s(fy - y0));
        let at = |i: i32, j: i32| hash((x0 as i32 + i).rem_euclid(p), (y0 as i32 + j).rem_euclid(p), seed + octave);
        let (top, low) = (at(0, 0) + (at(1, 0) - at(0, 0)) * tx, at(0, 1) + (at(1, 1) - at(0, 1)) * tx);
        total += (top + (low - top) * ty) * gain;
        gain *= 0.5;
        scale *= 2;
    }
    total / 0.9375
}

#[derive(Clone)]
struct Sprites { puff: Texture2D, flame: Texture2D, cover: Material, glow: Material }

/// Sbuffi di fumo (2x2 varianti) e fiamme (4x2 fotogrammi), calcolati una volta sola.
fn sprites() -> Sprites {
    // ManuallyDrop: alla chiusura il contesto grafico non c'e' gia' piu'
    thread_local!(static CACHE: std::mem::ManuallyDrop<std::cell::OnceCell<Sprites>> = Default::default());
    CACHE.with(|c| c.get_or_init(paint_sprites).clone())
}

/// Da chiamare al caricamento: evita uno scatto al primo fumo.
pub fn load() { sprites(); }

fn paint_sprites() -> Sprites {
    let mut puff = Image::gen_image_color(256, 256, BLANK);
    let mut flame = Image::gen_image_color(256, 256, BLANK);
    for y in 0..256u32 {
        for x in 0..256u32 {
            let variant = (x / 128 + y / 128 * 2) as i32;
            let (u, v) = ((x % 128) as f32 / 63.5 - 1.0, (y % 128) as f32 / 63.5 - 1.0);
            let n = noise(u * 2.0 + 4.0, v * 2.0 + 4.0, 16, variant * 11);
            let edge = (1.0 - u.hypot(v) + (n - 0.5) * 0.7).clamp(0.0, 1.0) * ((1.0 - u.hypot(v)) * 5.0).clamp(0.0, 1.0);
            let a = edge * edge * (3.0 - 2.0 * edge);
            let l = 0.80 + (n - 0.5) * 0.45;
            puff.set_pixel(x, y, Color::new(l, l, l, a));

            let frame = (x / 64 + y / 128 * 4) as f32;
            let (u, v) = ((x % 64) as f32 / 31.5 - 1.0, (y % 128) as f32 / 127.0); // v: 0 in cima
            let up = 1.0 - v;
            let bend = noise(u * 1.2 + 2.0, v * 1.5 + frame * 0.5 + 2.0, 4, 31);
            let n = noise((u + (bend - 0.5) * 0.9 * up) * 2.6 + 4.0, v * 1.7 + frame * 0.5, 8, 77);
            // piu' lingue di fuoco che si assottigliano verso l'alto
            let body = (1.15 - (u.abs() / (0.98 - 0.45 * up)).powf(2.2)).clamp(0.0, 1.0) * (v * 4.0).min(1.0) * (up * 9.0).min(1.0);
            let heat = ((n - 0.30 - up * 0.42) * 2.6 + 0.35).clamp(0.0, 1.0) * body;
            let a = (heat * 2.2).min(1.0);
            let c = Color::new((0.62 + heat * 1.2).min(1.0), (0.10 + heat * 0.78).min(0.86), 0.02 + heat.powi(3) * 0.45, a * a * (3.0 - 2.0 * a));
            flame.set_pixel(x, y, c);
        }
    }
    let load = |i: &Image| { let t = Texture2D::from_image(i); t.set_filter(FilterMode::Linear); t };
    Sprites { puff: load(&puff), flame: load(&flame), cover: blend(1.0), glow: blend(0.7) }
}

/// Quanta luce prende il fumo, 1 = giorno.
fn daylight() -> f32 {
    let l = crate::gfx::light();
    let lum = |v: Vec3| v.dot(vec3(0.3, 0.6, 0.1));
    ((lum(l.sun) * 0.2 + lum(l.sky) * 0.6) * l.exposure / 0.8).powf(0.62).clamp(0.25, 1.1)
}

/// Senza scrittura di profondita'. Il colore si somma in proporzione a quanto `cover` e' sotto 1:
/// il fumo copre, le fiamme lasciano passare e si accendono dove si sovrappongono.
fn blend(cover: f32) -> Material {
    use macroquad::miniquad::{BlendFactor::*, BlendState, BlendValue, Comparison, Equation, PipelineParams};
    let vertex = "#version 100\nattribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; varying mediump vec2 uv; varying lowp vec4 color; uniform mat4 Model; uniform mat4 Projection; void main() { gl_Position = Projection * Model * vec4(position, 1); color = color0 / 255.0; uv = texcoord; }";
    let fragment = format!("#version 100\nprecision mediump float; varying vec2 uv; varying lowp vec4 color; uniform sampler2D Texture; void main() {{ vec4 c = texture2D(Texture, uv) * color; gl_FragColor = vec4(c.rgb * c.a, c.a * {cover:.2}); }}");
    load_material(ShaderSource::Glsl { vertex, fragment: &fragment }, MaterialParams { pipeline_params: PipelineParams {
        depth_test: Comparison::LessOrEqual, depth_write: true,
        color_blend: Some(BlendState::new(Equation::Add, One, OneMinusValue(BlendValue::SourceAlpha))), ..Default::default() }, ..Default::default() }).expect("shader fumo e fuoco")
}

struct Sprite { far: f32, corners: [Vec3; 4], uv: Rect, color: Color, flame: bool }

/// Fumo, fuoco, esche e granate in volo. Dopo gli oggetti opachi e le particelle.
pub fn draw(w: &World, eye: Vec3, yaw: f32, pitch: f32) {
    let t = get_time() as f32;
    for (i, n) in w.nades.iter().enumerate() {
        let spin = if n.vel.length() > 25.0 { t * 11.0 + i as f32 } else { 1.4 };
        crate::weapon::grenade(Mat4::from_translation(n.pos) * Mat4::from_rotation_y(i as f32) * Mat4::from_rotation_x(spin), n.kind);
    }
    if w.zones.is_empty() { return; }
    let ahead = crate::game::look(yaw, pitch);
    let right = vec3(-yaw.sin(), 0.0, yaw.cos());
    let up = right.cross(ahead);
    let (sun, day) = (crate::gfx::light().sun_dir, daylight());
    let mut list: Vec<Sprite> = vec![];
    for z in &w.zones {
        match z.kind {
            DECOY => crate::weapon::grenade(Mat4::from_translation(z.pos) * Mat4::from_rotation_x(1.4), DECOY),
            SMOKE => for (i, c) in z.cells.iter().enumerate() {
                let r = |k: i32| hash(i as i32, z.id as i32, k) - 0.5;
                let c = *c + vec3(r(1), r(2) * 0.6, r(3)) * SMOKE_STEP * 0.6 + vec3((t * 0.35 + r(4) * 9.0).sin(), (t * 0.28 + r(5) * 9.0).sin() * 0.6, (t * 0.31 + r(6) * 9.0).cos()) * 5.0;
                let (d, far) = (z.density(i), (c - eye).dot(ahead));
                // quelli addosso alla telecamera li sostituisce il velo a tutto schermo
                let near = ((eye.distance(c) - 30.0) / 50.0).clamp(0.0, 1.0);
                if d <= 0.0 || near <= 0.0 || far < -60.0 { continue; }
                let size = (58.0 + r(7) * 22.0) * (0.45 + 0.55 * d);
                let (sin, cos) = (r(8) * 6.28 + t * 0.12 * r(9)).sin_cos();
                let (a, b) = ((right * cos + up * sin) * size, (up * cos - right * sin) * size);
                // il lato verso il sole e la cima sono piu' chiari: da' volume
                let side = (c - z.pos - vec3(0.0, 50.0, 0.0)) / 130.0;
                let l = (0.66 + 0.20 * side.dot(sun).clamp(-1.0, 1.0) + 0.05 * r(10)) * day;
                let k = (hash(i as i32, 5, 5) * 3.99) as i32;
                list.push(Sprite { far, corners: [c - a - b, c + a - b, c + a + b, c - a + b], uv: Rect::new((k % 2) as f32 * 0.5, (k / 2) as f32 * 0.5, 0.5, 0.5),
                    color: Color::new(l, l * 0.985, l * 0.96, d * near * 0.92), flame: false });
            },
            _ => for (i, c) in z.cells.iter().enumerate() {
                let d = z.density(i);
                if d <= 0.0 || in_smoke(&w.zones, *c + vec3(0.0, 10.0, 0.0)) { continue; }
                // braci sul pavimento
                let s = FIRE_STEP * 0.85;
                let floor = *c + vec3(0.0, 0.6 + i as f32 * 0.02, 0.0);
                list.push(Sprite { far: (floor - eye).dot(ahead) + 30.0, corners: [floor + vec3(-s, 0.0, -s), floor + vec3(s, 0.0, -s), floor + vec3(s, 0.0, s), floor + vec3(-s, 0.0, s)],
                    uv: Rect::new(0.0, 0.0, 0.5, 0.5), color: Color::new(0.95, 0.36, 0.08, 0.55 * d), flame: false });
                for k in 0..2 {
                    let r = |s: i32| hash(i as i32 * 3 + k, z.id as i32, s);
                    let at = *c + vec3(r(1) - 0.5, 0.0, r(2) - 0.5) * FIRE_STEP * 1.1 - vec3(0.0, 2.0, 0.0);
                    let (wide, tall) = ((22.0 + 9.0 * r(3)) * d, (34.0 + 34.0 * r(4)) * d * (0.85 + 0.15 * (t * 9.0 + r(5) * 6.0).sin()));
                    let frame = (t * 13.0 + r(6) * 8.0) as i32 % 8;
                    let flip = if r(7) > 0.5 { -1.0 } else { 1.0 };
                    let a = right * wide * flip;
                    let top = vec3(0.0, tall, 0.0);
                    list.push(Sprite { far: (at - eye).dot(ahead), corners: [at - a + top, at + a + top, at + a, at - a],
                        uv: Rect::new((frame % 4) as f32 * 0.25, (frame / 4) as f32 * 0.5, 0.25, 0.5), color: Color::new(1.0, 1.0, 1.0, 0.85), flame: true });
                }
            },
        }
    }
    // Dal piu' lontano: ogni gruppo con la stessa texture e' una sola mesh.
    list.sort_by(|a, b| b.far.total_cmp(&a.far));
    let art = sprites();
    crate::gfx::see_through(|| { for group in list.chunk_by(|a, b| a.flame == b.flame).flat_map(|g| g.chunks(400)) {
        let (mut vertices, mut indices) = (Vec::with_capacity(group.len() * 4), Vec::with_capacity(group.len() * 6));
        for s in group {
            let start = vertices.len() as u16;
            let (u, v) = (s.uv.x + 0.004, s.uv.y + 0.004);
            let (uw, vh) = (s.uv.w - 0.008, s.uv.h - 0.008);
            for (p, uv) in s.corners.iter().zip([vec2(u, v), vec2(u + uw, v), vec2(u + uw, v + vh), vec2(u, v + vh)]) { vertices.push(Vertex::new2(*p, uv, s.color)); }
            indices.extend([0, 1, 2, 0, 2, 3].map(|k| start + k));
        }
        let (texture, material) = if group[0].flame { (&art.flame, &art.glow) } else { (&art.puff, &art.cover) };
        gl_use_material(material);
        draw_mesh(&Mesh { vertices, indices, texture: Some(texture.clone()) });
    }
    gl_use_default_material(); });
}

/// Velo grigio quando la telecamera e' dentro il fumo. In coordinate schermo.
pub fn smoke_veil(zones: &[Zone], eye: Vec3) {
    let inside: f32 = zones.iter().filter(|z| z.kind == SMOKE).flat_map(|z| z.cells.iter().enumerate().map(move |(i, c)| (1.0 - c.distance(eye) / 62.0).max(0.0) * z.density(i))).sum();
    if inside <= 0.0 { return; }
    let l = 0.62 * daylight();
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(l, l * 0.985, l * 0.96, (inside * 1.5).min(0.96)));
}

/// Accecamento: bianco pieno, poi l'ultima immagine vista che svanisce.
#[derive(Default)]
pub struct Blindness { last: f32, left: f32, image: Option<Texture2D> }

impl Blindness {
    /// Ritorna vero nel fotogramma in cui si viene accecati (per il fischio).
    pub fn draw(&mut self, blind: f32) -> bool {
        // in rete il valore arriva a scatti: tra un pacchetto e l'altro scorre da solo
        self.left = if (blind - self.last).abs() > 0.0001 || blind <= 0.0 { blind } else { (self.left - get_frame_time()).max(0.0) };
        let hit = blind > self.last + 0.1;
        self.last = blind;
        if hit {
            unsafe { get_internal_gl() }.flush();
            let (w, h) = (screen_width() * screen_dpi_scale(), screen_height() * screen_dpi_scale());
            let t = Texture2D::from_rgba8(w as u16, h as u16, &vec![0; w as usize * h as usize * 4]);
            t.grab_screen();
            self.image = Some(t);
        }
        if self.left <= 0.0 { self.image = None; return false; }
        let (w, h) = (screen_width(), screen_height());
        let white = (self.left / 1.7).min(1.0).powf(0.8);
        draw_rectangle(0.0, 0.0, w, h, Color::new(1.0, 1.0, 1.0, white));
        if let Some(t) = &self.image {
            let ghost = 0.30 * (self.left / 1.2).min(1.0);
            draw_texture_ex(t, 0.0, 0.0, Color::new(1.0, 1.0, 1.0, ghost), DrawTextureParams { dest_size: Some(vec2(w, h)), flip_y: true, ..Default::default() });
        }
        hit
    }
    /// Quanto l'udito e' ovattato, 0..1.
    pub fn deaf(&self) -> f32 { (self.left / 2.5).min(1.0) }
}

/// Suoni e particelle di un evento `grenades::EVENT`.
pub fn event(e: &Event, w: &World, parts: &mut Particles, sound: &mut Audio, ear: Vec3, yaw: f32) {
    let (name, gain, range) = match e.flags {
        E_BOUNCE => ("granata_rimbalzo", 0.8, 1300.0),
        E_FRAG => { parts.explosion(e.pos, &w.map); ("granata_esplosione", 1.0, 5000.0) }
        E_FLASH => { parts.light(e.pos, 900.0, Vec3::splat(9.0), 0.25); parts.smoke(e.pos, 5, 60.0, 1.2, 14.0, Color::new(0.8, 0.8, 0.8, 0.5), Vec3::Y); ("flash", 1.0, 4500.0) }
        E_SMOKE => ("fumo", 0.9, 2200.0),
        E_FIRE => { parts.light(e.pos, 420.0, vec3(6.0, 3.0, 1.0), 0.5); parts.smoke(e.pos, 6, 90.0, 1.0, 18.0, Color::new(0.25, 0.22, 0.2, 0.6), Vec3::Y); ("fuoco", 1.0, 2400.0) }
        E_DECOY_ON => ("esca", 0.7, 1000.0),
        E_THROW => ("spoletta", 0.6, 900.0),
        // gli spari finti usano i suoni veri
        k => (if k == E_DECOY { "sparo_mp5k" } else { "sparo_m4" }, 1.0, 4500.0),
    };
    let blocked = crate::physics::trace(ear, e.pos + vec3(0.0, 8.0, 0.0), Vec3::ZERO, &w.map).0 < 1.0;
    sound.play_at(name, gain, ear, yaw, e.pos, range, blocked);
}
