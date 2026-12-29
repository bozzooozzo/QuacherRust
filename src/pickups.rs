//! Booster e oggetti da raccogliere: modelli appoggiati a terra, con un alone leggero per vederli da lontano.
use crate::draw::frame;
use crate::fx::{self, Sprites};
use crate::game::Item;
use crate::gfx::Model;
use crate::physics::Brush;
use macroquad::prelude::*;

pub fn draw(pads: &[(Vec3, Vec3)], items: &[Item], map: &[Brush], eye: Vec3) {
    let t = get_time() as f32;
    let sun_at = |p: Vec3| crate::world::sun_at(p + vec3(0.0, 12.0, 0.0), map);
    let mut glow = Sprites::new(eye);
    for (p, vel) in pads {
        // Le frecce della pedana indicano dove lancia.
        let m = frame(*p, vel.z.atan2(vel.x), 0.0);
        let sun = sun_at(*p);
        if let Some(x) = Model::load("weapons/pedana.obj") { x.draw(m, sun); }
        let beat = (t * 1.6).fract();
        let lift = (1.0 - beat * 6.0).max(0.0) * 1.2;
        if let Some(x) = Model::load("weapons/pedana_mobile.obj") { x.draw(m * Mat4::from_translation(vec3(0.0, lift, 0.0)), sun); }
        if let Some(x) = Model::load("weapons/pedana_luce.obj") { x.draw_glow(m, sun, 1.2 + (1.0 - beat) * 1.8); }
        glow.quad(*p + vec3(0.0, 5.5, 0.0), Vec3::X * 52.0, Vec3::Z * 52.0, fx::GLOW, Color::new(0.35, 0.65, 1.0, 0.10 + 0.12 * (1.0 - beat)), 1.0);
    }
    for (i, item) in items.iter().enumerate().filter(|(_, i)| i.wait <= 0.0) {
        let (name, color, scale) = if item.shield { ("giubbotto", Color::new(0.45, 0.7, 1.0, 1.0), 1.0) }
            else if item.ammo { ("munizioni", Color::new(1.0, 0.8, 0.4, 1.0), 1.15) }
            else { ("medico", Color::new(1.0, 1.0, 1.0, 1.0), 1.2) };
        let m = frame(item.pos, i as f32 * 2.4, 0.0) * Mat4::from_scale(Vec3::splat(scale));
        if let Some(x) = Model::load(&format!("weapons/{name}.obj")) { x.draw(m, sun_at(item.pos)); }
        let pulse = 0.75 + 0.25 * (t * 2.2 + i as f32).sin();
        glow.quad(item.pos + vec3(0.0, 0.6, 0.0), Vec3::X * 15.0, Vec3::Z * 15.0, fx::GLOW, Color { a: 0.32 * pulse, ..color }, 1.0);
        glow.puff(item.pos + vec3(0.0, 5.0, 0.0), 13.0, 0.0, fx::GLOW, Color { a: 0.10 * pulse, ..color }, 1.0);
    }
    glow.draw();
}

const SIZE: f32 = 1.35;

/// La bomba a terra: innescata lampeggia, sempre piu' in fretta.
pub fn gate(z: &(Vec3, Vec3), last: bool) {
    // Prossimo punto di un percorso: tenda di luce che sfuma verso l'alto e anello a terra.
    let (a, b) = *z;
    let c = if last { Color::new(1.0, 0.78, 0.25, 1.0) } else { Color::new(0.45, 0.95, 0.6, 1.0) };
    let pulse = 0.75 + 0.25 * (get_time() as f32 * 3.0).sin();
    let corners = [vec3(a.x, a.y, a.z), vec3(b.x, a.y, a.z), vec3(b.x, a.y, b.z), vec3(a.x, a.y, b.z)];
    for i in 0..4 {
        let (p, q) = (corners[i], corners[(i + 1) % 4]);
        let long = q - p;
        let side = long.normalize_or_zero();
        draw_cube((p + q) * 0.5 + Vec3::Y * 1.5, vec3(long.x.abs().max(2.5), 3.0, long.z.abs().max(2.5)), None, Color { a: 0.9 * pulse, ..c });
        for k in 0..5 {
            let y = 3.0 + k as f32 * 9.0;
            draw_cube((p + q) * 0.5 + Vec3::Y * (y + 4.5), vec3((side.x * long.length()).abs().max(0.4), 9.0, (side.z * long.length()).abs().max(0.4)), None, Color { a: 0.26 * pulse * (1.0 - k as f32 / 5.0), ..c });
        }
    }
}

pub fn bomb(m: &crate::bomb::Match, map: &[Brush], eye: Vec3) {
    use crate::bomb::Bomb;
    if !matches!(m.bomb, Bomb::Dropped | Bomb::Planted) { return; }
    let sun = 0.45 + 0.55 * crate::world::sun_at(m.at + vec3(0.0, 12.0, 0.0), map);
    let on_time = m.bomb == Bomb::Planted;
    let tint = |c: [f32; 3], k: f32| Color::new(c[0] * sun * k, c[1] * sun * k, c[2] * sun * k, 1.0);
    let at = |x: f32, y: f32, z: f32| m.at + vec3(x, y, z) * SIZE;
    // Scatola con la faccia di sopra piu' chiara dei fianchi: basta a dare volume.
    let block = |x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: [f32; 3]| {
        draw_cube(at(x, y + h * 0.5, z), vec3(w, h, d) * SIZE, None, tint(c, 0.62));
        draw_cube(at(x, y + h, z), vec3(w, 0.12, d) * SIZE, None, tint(c, 1.15));
        draw_cube(at(x, y + h * 0.5, z), vec3(w * 0.995, h, d + 0.1) * SIZE, None, tint(c, 0.85));
    };
    block(0.0, 0.0, 0.0, 17.0, 6.0, 11.0, [0.30, 0.33, 0.22]);
    for k in [-1.0, 0.0, 1.0] { block(k * 5.4, 6.0, -2.5, 4.6, 2.8, 5.4, [0.72, 0.60, 0.36]); }
    block(0.0, 8.8, -2.5, 16.6, 0.4, 1.2, [0.10, 0.10, 0.10]);
    block(-2.8, 6.0, 3.0, 8.4, 2.2, 4.4, [0.13, 0.14, 0.15]);
    draw_cube(at(-2.8, 8.4, 2.6), vec3(6.8, 0.2, 2.4) * SIZE, None, if on_time { Color::new(0.75, 0.16, 0.10, 1.0) } else { Color::new(0.20, 0.32, 0.22, 1.0) });
    for (z, c) in [(1.6, [0.75, 0.12, 0.10]), (4.2, [0.15, 0.25, 0.7])] { block(3.6, 6.6, z, 4.6, 0.7, 0.7, c); }
    let on = m.bomb == Bomb::Planted && (get_time() as f32 / ((m.fuse / crate::bomb::FUSE).clamp(0.0, 1.0) * 0.95 + 0.09)).fract() < 0.35;
    draw_cube(at(6.6, 7.2, 3.0), vec3(1.9, 2.4, 1.9) * SIZE, None, if on { Color::new(1.0, 0.25, 0.15, 1.0) } else { tint([0.35, 0.05, 0.04], 1.0) });
    if on {
        let mut glow = Sprites::new(eye);
        glow.puff(at(6.6, 9.0, 3.0), 44.0, 0.0, fx::GLOW, Color::new(1.0, 0.2, 0.1, 0.55), 1.0);
        glow.draw();
    }
}
