//! Proiettili, particelle e suoni.
use crate::draw::cuboid;
use macroquad::audio::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

struct Bit { pos: Vec3, vel: Vec3, life: f32, max: f32, size: f32, color: Color, gravity: f32 }

#[derive(Default)]
pub struct Particles(Vec<Bit>);

impl Particles {
    pub fn burst(&mut self, pos: Vec3, n: usize, speed: f32, life: f32, size: f32, color: Color, gravity: f32) {
        for _ in 0..n {
            if self.0.len() > 700 {
                return;
            }
            let dir = vec3(gen_range(-1.0, 1.0), gen_range(-1.0, 1.0), gen_range(-1.0, 1.0)).normalize_or_zero();
            let life = life * gen_range(0.6, 1.0);
            self.0.push(Bit { pos, vel: dir * speed * gen_range(0.3, 1.0), life, max: life, size, color, gravity });
        }
    }
    pub fn explosion(&mut self, p: Vec3) {
        self.burst(p, 6, 30.0, 0.12, 40.0, WHITE, 0.0);
        self.burst(p, 40, 260.0, 0.45, 11.0, ORANGE, 0.0);
        self.burst(p, 25, 180.0, 0.35, 9.0, YELLOW, 0.0);
        self.burst(p, 20, 420.0, 0.8, 4.0, DARKGRAY, 800.0);
        self.burst(p, 18, 70.0, 1.1, 16.0, Color::new(0.25, 0.25, 0.28, 0.6), -60.0);
    }
    pub fn draw(&mut self, dt: f32) {
        self.0.retain_mut(|b| {
            b.life -= dt;
            b.vel.y -= b.gravity * dt;
            b.pos += b.vel * dt;
            let f = (b.life / b.max).max(0.0);
            draw_cube(b.pos, Vec3::splat(b.size * (0.3 + 0.7 * f)), None, Color { a: b.color.a * f.sqrt(), ..b.color });
            b.life > 0.0
        });
    }
}

/// Granata, razzo o chiodo, orientato lungo la velocità.
pub fn projectile(parts: &mut Particles, kind: usize, pos: Vec3, vel: Vec3) {
    let dir = vel.normalize_or_zero();
    let t = get_time() as f32;
    let mut m = crate::draw::frame(pos, dir.z.atan2(dir.x), dir.y.clamp(-1.0, 1.0).asin());
    if kind == 5 {
        m *= Mat4::from_rotation_x(t * 12.0); // la granata ruota
    }
    let b = |c: [f32; 3], s: [f32; 3], col: Color| cuboid(m, c.into(), s.into(), col);
    match kind {
        5 => {
            b([0.0, 0.0, 0.0], [8.0, 8.0, 10.0], DARKGREEN);
            b([0.0, 0.0, 0.0], [9.0, 9.0, 2.0], DARKGRAY);
            b([0.0, 0.0, 6.0], [4.0, 4.0, 3.0], GRAY);
            b([0.0, 3.0, 6.0], [1.5, 5.0, 1.5], LIGHTGRAY);
            b([0.0, 5.5, 6.0], [2.0, 2.0, 2.0], if (t * 10.0).sin() > 0.0 { RED } else { MAROON });
            parts.burst(pos, 1, 8.0, 0.35, 3.0, Color::new(0.6, 0.6, 0.6, 0.5), -20.0);
        }
        6 | 12 => {
            b([0.0, 0.0, 0.0], [5.0, 5.0, 18.0], LIGHTGRAY);
            b([0.0, 0.0, 11.0], [3.5, 3.5, 4.0], if kind == 12 { SKYBLUE } else { RED });
            b([0.0, 0.0, 14.0], [1.8, 1.8, 3.0], RED);
            b([0.0, 0.0, -7.0], [12.0, 1.0, 5.0], MAROON);
            b([0.0, 0.0, -7.0], [1.0, 12.0, 5.0], MAROON);
            b([0.0, 0.0, -12.0], [3.5, 3.5, 5.0 + (t * 50.0).sin() * 2.0], YELLOW);
            parts.burst(pos - dir * 14.0, 2, 15.0, 0.45, 7.0, Color::new(0.8, 0.5, 0.3, 0.6), -30.0);
        }
        _ => {
            let col = if kind == 4 { GOLD } else { LIGHTGRAY };
            b([0.0, 0.0, 0.0], [1.2, 1.2, 14.0], col);
            b([0.0, 0.0, 8.0], [0.6, 0.6, 3.0], WHITE);
            b([0.0, 0.0, -7.0], [2.8, 2.8, 1.0], DARKGRAY);
        }
    }
}

/// (durata, frequenza iniziale, finale, rumore, filtro del rumore 0..1)
fn synth(secs: f32, f0: f32, f1: f32, noise: f32, cut: f32, notes: &[f32]) -> Vec<u8> {
    let n = (secs * 44100.0) as u32;
    let mut w = b"RIFF".to_vec();
    w.extend((36 + n * 2).to_le_bytes());
    w.extend(b"WAVEfmt ");
    for (v, len) in [(16u32, 4), (1, 2), (1, 2), (44100, 4), (88200, 4), (2, 2), (16, 2)] {
        w.extend(&v.to_le_bytes()[..len]);
    }
    w.extend(b"data");
    w.extend((n * 2).to_le_bytes());
    let (mut phase, mut low) = (0.0f32, 0.0f32);
    for i in 0..n {
        let x = i as f32 / n as f32;
        let (freq, local) = if notes.is_empty() {
            (f0 * (f1 / f0).powf(x), x)
        } else {
            let k = x * notes.len() as f32;
            (notes[(k as usize).min(notes.len() - 1)], k.fract())
        };
        phase = (phase + freq / 44100.0).fract();
        let tone = (phase * std::f32::consts::TAU).sin() + 0.3 * (phase * std::f32::consts::TAU * 2.0).sin();
        low += (gen_range(-1.0, 1.0) - low) * cut;
        let attack = (i as f32 / 90.0).min(1.0);
        let env = attack * (-4.0 * local).exp() * (1.0 - x).min(0.1) * 10.0;
        let s = ((tone * (1.0 - noise) + low * noise * 2.5) * 1.6).tanh() * env;
        w.extend(((s * 14000.0) as i16).to_le_bytes());
    }
    w
}

// indici dei suoni (0..9 = armi)
pub const BOOM_S: usize = 12;
pub const JUMP: usize = 13;
pub const HIT: usize = 14;
pub const HEAD: usize = 15;
pub const KILL: usize = 16;
pub const HURT: usize = 17;
pub const FOOTSTEP: usize = 18;

/// File in assets/sounds: creati se mancano, sostituibili.
pub async fn sounds() -> Vec<Sound> {
    let _ = std::fs::create_dir_all("assets/sounds");
    let list: [(&str, f32, f32, f32, f32, f32, &[f32]); 19] = [
        ("arma1", 0.16, 500.0, 120.0, 0.7, 0.25, &[]),
        ("arma2", 0.35, 160.0, 50.0, 0.75, 0.35, &[]),
        ("arma3", 0.55, 120.0, 35.0, 0.75, 0.25, &[]),
        ("arma4", 0.08, 900.0, 250.0, 0.5, 0.5, &[]),
        ("arma5", 0.09, 650.0, 150.0, 0.55, 0.6, &[]),
        ("arma6", 0.28, 220.0, 70.0, 0.25, 0.1, &[]),
        ("arma7", 0.6, 140.0, 45.0, 0.65, 0.12, &[]),
        ("arma8", 0.11, 1400.0, 900.0, 0.35, 0.8, &[]),
        ("arma9", 0.24, 620.0, 1600.0, 0.2, 0.9, &[]),
        ("arma10", 0.85, 100.0, 35.0, 0.6, 0.08, &[]),
        ("arma11", 0.10, 800.0, 260.0, 0.45, 0.3, &[]),
        ("arma12", 0.14, 320.0, 110.0, 0.4, 0.28, &[]),
        ("esplosione", 1.1, 90.0, 25.0, 0.8, 0.07, &[]),
        ("salto", 0.13, 180.0, 320.0, 0.15, 0.1, &[]),
        ("hit", 0.06, 1800.0, 1700.0, 0.1, 0.9, &[]),
        ("headshot", 0.35, 0.0, 0.0, 0.0, 0.0, &[2349.0, 3136.0]),
        ("kill", 0.32, 0.0, 0.0, 0.0, 0.0, &[784.0, 1175.0, 1568.0]),
        ("danno", 0.18, 170.0, 80.0, 0.3, 0.1, &[]),
        ("passo", 0.11, 105.0, 62.0, 0.82, 0.32, &[]),
    ];
    let mut out = vec![];
    for (name, secs, f0, f1, noise, cut, notes) in list {
        let path = format!("assets/sounds/{name}.wav");
        let bytes = std::fs::read(&path).unwrap_or_else(|_| {
            let b = synth(secs, f0, f1, noise, cut, notes);
            let _ = std::fs::write(&path, &b);
            b
        });
        if let Ok(s) = load_sound_from_bytes(&bytes).await {
            out.push(s);
        }
    }
    out
}

pub fn play(s: &[Sound], i: usize, volume: f32) {
    if let Some(s) = s.get(i) {
        play_sound(s, PlaySoundParams { looped: false, volume: volume * 0.5 });
    }
}
