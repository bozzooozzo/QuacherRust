//! Movimento in stile Quake. Unità di Quake, asse Y verso l'alto.
use macroquad::math::{vec3, Vec3};

pub const TICK: f32 = 1.0 / 72.0;
const GRAVITY: f32 = 800.0;
const MAX_SPEED: f32 = 320.0;
const ACCELERATE: f32 = 10.0;
const AIR_CAP: f32 = 45.0; // il "segreto" del bunnyhop
const FRICTION: f32 = 4.0;
const STOP_SPEED: f32 = 100.0;
const JUMP_SPEED: f32 = 270.0;
const STEP: f32 = 18.0;
const HALF: f32 = 16.0;
const HEIGHT: f32 = 56.0;

const EPS: f32 = 0.03125;
const EXT: Vec3 = vec3(HALF, HEIGHT / 2.0, HALF);
const CENTER: Vec3 = vec3(0.0, HEIGHT / 2.0, 0.0);

/// Solido convesso: un punto è dentro se n·p <= d per tutti i piani.
pub struct Brush {
    pub planes: Vec<(Vec3, f32)>,
    pub min: Vec3,
    pub max: Vec3,
    pub ramp: bool,
    pub ramp_axis: u8,
    pub material: usize,
    /// Optional OBJ triangle used by imported map geometry.
    pub mesh: Vec<Vec3>,
}

impl Brush {
    pub fn block(min: Vec3, max: Vec3) -> Self {
        let planes = vec![(Vec3::X, max.x), (-Vec3::X, -min.x), (Vec3::Y, max.y),
            (-Vec3::Y, -min.y), (Vec3::Z, max.z), (-Vec3::Z, -min.z)];
        Brush { planes, min, max, ramp: false, ramp_axis: 0, material: 0, mesh: Vec::new() }
    }
    /// Rampa da surf: prisma triangolare lungo X.
    pub fn ramp(min: Vec3, max: Vec3) -> Self {
        let mut b = Self::block(min, max);
        // La faccia superiore orizzontale del box è ridondante nel solido,
        // ma la sua espansione AABB creerebbe una piattaforma invisibile sopra il surf.
        b.planes.retain(|(normal, _)| *normal != Vec3::Y);
        // Un'unica faccia inclinata: alta a z=min, bassa a z=max.
        // Il volume risultante è un prisma triangolare, non una cresta a due falde.
        let n = vec3(0.0, max.z - min.z, max.y - min.y).normalize();
        let top = vec3(min.x, max.y, min.z);
        b.planes.push((n, n.dot(top)));
        b.ramp = true;
        b.ramp_axis = 2;
        b
    }
    /// Rampa inclinata lungo X, utile per rampe di accesso e salti normali.
    pub fn ramp_x(min: Vec3, max: Vec3) -> Self {
        let mut b = Self::block(min, max);
        b.planes.retain(|(normal, _)| *normal != Vec3::Y);
        let n = vec3(max.y - min.y, max.x - min.x, 0.0).normalize();
        let top = vec3(min.x, max.y, min.z);
        b.planes.push((n, n.dot(top)));
        b.ramp = true;
        b.ramp_axis = 1;
        b
    }
}

/// Sposta un box di semilati `ext` da a verso b: (frazione percorsa, normale).
/// Vero se sotto i piedi non c'e' niente di vicino (salto, caduta, spinta).
#[allow(dead_code)] // gli strumenti di sviluppo includono la fisica senza il gioco
pub fn airborne(feet: Vec3, map: &[Brush]) -> bool {
    // parto un filo sopra il pavimento: un punto a contatto non conta come urto
    let from = feet + CENTER + vec3(0.0, 1.0, 0.0);
    trace(from, from - vec3(0.0, 25.0, 0.0), EXT, map).0 >= 1.0
}

pub fn trace(a: Vec3, b: Vec3, ext: Vec3, map: &[Brush]) -> (f32, Vec3) {
    let mut best = (1.0, Vec3::ZERO);
    'brush: for brush in map {
        let (mut enter, mut leave, mut normal) = (-1.0f32, 1.0f32, Vec3::ZERO);
        for &(n, d) in &brush.planes {
            let d = d + n.abs().dot(ext);
            let (d1, d2) = (n.dot(a) - d, n.dot(b) - d);
            if d1 > 0.0 && (d2 >= EPS || d2 >= d1) {
                continue 'brush;
            }
            if d1 <= 0.0 && d2 <= 0.0 {
                continue;
            }
            if d1 > d2 {
                let f = (d1 - EPS) / (d1 - d2);
                if f > enter {
                    enter = f;
                    normal = n;
                }
            } else {
                leave = leave.min((d1 + EPS) / (d1 - d2));
            }
        }
        if enter > -1.0 && enter < leave && enter < best.0 {
            best = (enter.max(0.0), normal);
        }
    }
    best
}

#[derive(Default)]
pub struct Input {
    pub forward: f32,
    pub side: f32,
    pub jump_held: bool,
    pub wheel_jump: bool,
    pub yaw: f32,
}

#[derive(Default)]
pub struct Player {
    pub pos: Vec3, // posizione dei piedi
    pub vel: Vec3,
    pub on_ground: bool,
    pub auto_hop: bool,
    pub jump_used: bool,
    pub surfing: bool,
}

impl Player {
    pub fn tick(&mut self, input: &Input, map: &[Brush]) {
        let (sin, cos) = input.yaw.sin_cos();
        let forward = vec3(cos, 0.0, sin);
        let right = vec3(-sin, 0.0, cos);
        let wish = (forward * input.forward + right * input.side).normalize_or_zero();

        if !input.jump_held {
            self.jump_used = false;
        }
        let wants_jump = input.wheel_jump || (input.jump_held && (self.auto_hop || !self.jump_used));
        // Saltando nel tick di atterraggio l'attrito non viene applicato.
        if self.on_ground && wants_jump {
            self.vel.y = JUMP_SPEED;
            self.on_ground = false;
            self.jump_used = true;
        }

        if self.on_ground {
            self.friction();
            self.accelerate(wish, MAX_SPEED, MAX_SPEED);
        } else {
            self.accelerate(wish, MAX_SPEED, if self.surfing { 115.0 } else { AIR_CAP });
            self.vel.y -= GRAVITY * TICK;
        }

        if self.on_ground {
            self.vel.y = 0.0;
        }
        self.surfing = false;
        let (start, vel) = (self.pos, self.vel);
        let blocked = self.slide(map);
        if blocked && self.on_ground {
            // Gradino: riprova partendo 18 unità più in alto e tieni il percorso migliore.
            let (low_pos, low_vel) = (self.pos, self.vel);
            self.pos = start;
            self.vel = vel;
            self.pos.y += STEP * self.cast(vec3(0.0, STEP, 0.0), map).0;
            self.slide(map);
            let (f, n) = self.cast(vec3(0.0, -STEP, 0.0), map);
            self.pos.y -= STEP * f;
            let dist = |p: Vec3| vec3(p.x - start.x, 0.0, p.z - start.z).length_squared();
            if n.y < 0.7 || dist(self.pos) <= dist(low_pos) {
                self.pos = low_pos;
                self.vel = low_vel;
            }
        }

        let (f, n) = self.cast(vec3(0.0, -0.25, 0.0), map);
        self.on_ground = self.vel.y <= 180.0 && f < 1.0 && n.y >= 0.75;
    }

    fn cast(&self, delta: Vec3, map: &[Brush]) -> (f32, Vec3) {
        let a = self.pos + CENTER;
        trace(a, a + delta, EXT, map)
    }

    /// Scivola sulle superfici (è questo che permette il surf).
    fn slide(&mut self, map: &[Brush]) -> bool {
        let mut time = TICK;
        let mut planes: Vec<Vec3> = Vec::new();
        let mut blocked = false;
        for _ in 0..4 {
            let delta = self.vel * time;
            let (f, n) = self.cast(delta, map);
            self.pos += delta * f;
            if f >= 1.0 {
                break;
            }
            blocked |= n.y < 0.7;
            self.surfing |= n.y > 0.05 && n.y < 0.85;
            time *= 1.0 - f;
            self.vel -= n * self.vel.dot(n) * 1.001; // OVERCLIP di Quake 3
            // Spigolo tra due piani: muoviti lungo l'intersezione.
            if let Some(&old) = planes.iter().find(|&&o| self.vel.dot(o) < -0.01) {
                let crease = old.cross(n).normalize_or_zero();
                self.vel = crease * crease.dot(self.vel);
            }
            planes.push(n);
        }
        blocked
    }

    fn friction(&mut self) {
        let speed = self.vel.x.hypot(self.vel.z);
        if speed < 1.0 {
            self.vel.x = 0.0;
            self.vel.z = 0.0;
            return;
        }
        let drop = speed.max(STOP_SPEED) * FRICTION * TICK;
        let scale = (speed - drop).max(0.0) / speed;
        self.vel.x *= scale;
        self.vel.z *= scale;
    }

    /// SV_Accelerate / SV_AirAccelerate: il limite vale solo sulla
    /// proiezione della velocità lungo la direzione desiderata.
    fn accelerate(&mut self, dir: Vec3, wish_speed: f32, cap: f32) {
        if dir == Vec3::ZERO {
            return;
        }
        let add = wish_speed.min(cap) - self.vel.dot(dir);
        if add > 0.0 {
            self.vel += dir * (ACCELERATE * wish_speed * TICK).min(add);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strafe_jumping_guadagna_velocita() {
        let floor = [Brush::block(vec3(-1e6, -100.0, -1e6), vec3(1e6, 0.0, 1e6))];
        let mut p = Player { auto_hop: true, ..Default::default() };
        let mut i = Input { forward: 1.0, ..Default::default() };
        for _ in 0..144 {
            p.tick(&i, &floor);
        }
        i.forward = 0.0;
        i.side = 1.0;
        i.jump_held = true;
        for _ in 0..720 {
            // in aria, tieni il mouse in linea con la velocità
            i.yaw = p.vel.z.atan2(p.vel.x);
            p.tick(&i, &floor);
        }
        let speed = p.vel.x.hypot(p.vel.z);
        println!("velocità: {speed}");
        assert!(speed > 500.0);
    }
}
