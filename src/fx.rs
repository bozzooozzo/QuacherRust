//! Proiettili, particelle e suoni.
use crate::draw::cuboid;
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
