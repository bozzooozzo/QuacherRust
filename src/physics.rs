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
pub const HEIGHT: f32 = 56.0;

/// Posizione del corpo: in piedi, accucciato, a terra, in scivolata.
pub const STAND: u8 = 0;
pub const CROUCH: u8 = 1;
pub const PRONE: u8 = 2;
pub const SLIDE: u8 = 3;
/// Altezza del corpo, degli occhi e velocita' massima per ogni posizione.
const HEIGHTS: [f32; 4] = [HEIGHT, 36.0, 20.0, 36.0];
#[allow(dead_code)]
const EYES: [f32; 4] = [46.0, 32.0, 15.0, 28.0];
const SPEEDS: [f32; 4] = [MAX_SPEED, 150.0, 65.0, 60.0];
/// Scivolata: velocita' minima per farla, spinta (chi va gia' piu' forte non guadagna niente), durata, attrito.
const SLIDING: (f32, f32, f32, f32) = (150.0, 480.0, 1.35, 0.45);
const SLIDE_REST: f32 = 0.35; // dalla fine di una scivolata alla successiva
const SLIDE_AIR: f32 = 0.25; // gradini e dossi non la interrompono

/// Movimento tattico (solo CQB): piu' lento e pesante, si ferma subito, niente velocita' guadagnata saltando.
pub const TACTICAL_SPEED: f32 = 225.0;
const TACTICAL_SPEEDS: [f32; 4] = [TACTICAL_SPEED, 105.0, 50.0, 50.0];
const TACTICAL_ACCELERATE: f32 = 7.0;
const TACTICAL_FRICTION: f32 = 6.0;
const TACTICAL_AIR_CAP: f32 = 18.0;
const TACTICAL_SLIDE: (f32, f32, f32, f32) = (105.0, 350.0, 1.1, 0.5);
const TACTICAL_JUMP_REST: f32 = 0.3; // dopo l'atterraggio non si risalta subito

const EPS: f32 = 0.03125;
const EXT: Vec3 = vec3(HALF, HEIGHT / 2.0, HALF);
const CENTER: Vec3 = vec3(0.0, HEIGHT / 2.0, 0.0);

/// Solido convesso: un punto è dentro se n·p <= d per tutti i piani.
#[derive(Clone)]
pub struct Brush {
    /// Solo collisione: non si disegna (record `c` e scatole degli arredi).
    pub hidden: bool,
    /// Pannello rotto: al suo posto ci sono i pezzi rimasti (`piece`), in fondo alla mappa. Vedi walls.rs.
    pub off: bool,
    pub piece: bool,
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
        Brush { planes, min, max, ramp: false, ramp_axis: 0, material: 0, mesh: Vec::new(), hidden: false, off: false, piece: false }
    }
    /// Rampa da surf: prisma triangolare lungo X.
    pub fn ramp(min: Vec3, max: Vec3) -> Self {
        let mut b = Self::block(min, max);
        // La faccia superiore orizzontale del box è ridondante nel solido,
        // ma la sua espansione AABB creerebbe una piattaforma invisibile sopra il surf.
        b.planes.retain(|(normal, _)| *normal != Vec3::Y);
        // Un'unica faccia inclinata: alta a z=min, bassa a z=max.
        // Il volume risultante è un prisma triangolare, non una cresta a due falde.
        let n = vec3(0.0, max.z - min.z, max.y - min.y).normalize_or_zero();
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
        let n = vec3(max.y - min.y, max.x - min.x, 0.0).normalize_or_zero();
        let top = vec3(min.x, max.y, min.z);
        b.planes.push((n, n.dot(top)));
        b.ramp = true;
        b.ramp_axis = 1;
        b
    }
    /// Rampe rovesciate: alte a x massimo (`along_x`, asse 3) oppure a z massimo (asse 4).
    pub fn ramp_up(min: Vec3, max: Vec3, along_x: bool) -> Self {
        let mut b = Self::block(min, max);
        b.planes.retain(|(normal, _)| *normal != Vec3::Y);
        let n = if along_x { vec3(min.y - max.y, max.x - min.x, 0.0) } else { vec3(0.0, max.z - min.z, min.y - max.y) }.normalize_or_zero();
        b.planes.push((n, n.dot(max)));
        b.ramp = true;
        b.ramp_axis = if along_x { 3 } else { 4 };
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
    let (f, n, _) = sweep(a, b, ext, map, false);
    (f, n)
}
/// Come `trace` per un punto, ma dice anche quale solido ha toccato.
#[allow(dead_code)]
pub fn trace_hit(a: Vec3, b: Vec3, map: &[Brush]) -> Option<(f32, Vec3, usize)> { let h = sweep(a, b, Vec3::ZERO, map, false); (h.0 < 1.0).then_some(h) }
/// Lo sguardo passa attraverso i vetri.
#[allow(dead_code)]
pub fn sight(a: Vec3, b: Vec3, map: &[Brush]) -> bool { sweep(a, b, Vec3::ZERO, map, true).0 >= 1.0 }

fn sweep(a: Vec3, b: Vec3, ext: Vec3, map: &[Brush], through_glass: bool) -> (f32, Vec3, usize) {
    let mut best = (1.0, Vec3::ZERO, 0);
    let (low, high) = (a.min(b) - ext - EPS, a.max(b) + ext + EPS);
    'brush: for (index, brush) in map.iter().enumerate() {
        if brush.off || through_glass && brush.material == 34 { continue; }
        // Scarto rapido di chi e' lontano. Le rampe superano la loro scatola solo verso l'alto.
        if high.cmplt(brush.min).any() || low.x > brush.max.x || low.z > brush.max.z || (low.y > brush.max.y && !brush.ramp) { continue; }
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
            best = (enter.max(0.0), normal, index);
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
    /// Tasto "abbassati": accucciato finche' si tiene, scivolata se si corre.
    pub duck: bool,
    /// Posizione scelta con l'altro tasto: STAND, CROUCH o PRONE.
    pub posture: u8,
    /// Passo lento e silenzioso (solo CQB).
    #[allow(dead_code)] // lo legge il gioco, non gli strumenti
    pub walk: bool,
}

#[derive(Default)]
pub struct Player {
    pub pos: Vec3, // posizione dei piedi
    pub vel: Vec3,
    pub on_ground: bool,
    pub auto_hop: bool,
    pub jump_used: bool,
    pub surfing: bool,
    pub stance: u8,
    /// Secondi di scivolata rimasti, attesa per la prossima, tasto gia' usato.
    pub sliding: f32,
    pub slide_rest: f32,
    /// Da quanto non tocca terra, e tasto premuto in attesa di poter scivolare.
    pub slide_air: f32,
    pub ducked: bool,
    pub want_slide: bool,
    /// Regole di movimento del CQB; `drag` = quota di velocita' tolta da arma, mira e passo lento (0..1).
    pub tactical: bool,
    pub drag: f32,
    pub jump_rest: f32,
}

#[allow(dead_code)] // gli strumenti di sviluppo includono la fisica senza il gioco
impl Player {
    pub fn height(&self) -> f32 { HEIGHTS[self.stance as usize % 4] }
    /// Occhi, da cui partono anche i colpi.
    pub fn eye(&self) -> Vec3 { vec3(0.0, EYES[self.stance as usize % 4], 0.0) }
    /// Un punto del corpo dato per chi sta in piedi, abbassato in proporzione.
    pub fn part(&self, y: f32) -> Vec3 { vec3(0.0, y * self.height() / HEIGHT, 0.0) }

    /// Decide la posizione del corpo; ci si rialza solo se sopra c'e' posto.
    fn posture(&mut self, input: &Input, map: &[Brush]) {
        self.slide_rest = (self.slide_rest - TICK).max(0.0);
        self.sliding = (self.sliding - TICK).max(0.0);
        let flat = vec3(self.vel.x, 0.0, self.vel.z);
        let speed = flat.length();
        // Basta premere il tasto correndo: la scivolata va fino in fondo anche se lo si lascia.
        // Premuto in volo vale all'atterraggio.
        let (need, push, time, _) = if self.tactical { TACTICAL_SLIDE } else { SLIDING };
        let was = self.stance == SLIDE;
        if !input.duck && !self.want_slide { self.ducked = false; }
        if input.duck && !self.ducked { (self.ducked, self.want_slide) = (true, true); }
        if self.want_slide && self.on_ground && self.sliding <= 0.0 {
            if speed > need && self.slide_rest <= 0.0 && self.stance != PRONE {
                self.sliding = time;
                self.vel += flat * ((push / speed).max(1.0) - 1.0);
                self.want_slide = false;
            } else if speed <= need || self.stance == PRONE { self.want_slide = false; }
        }
        self.slide_air = if self.on_ground { 0.0 } else { self.slide_air + TICK };
        if self.slide_air > SLIDE_AIR || self.vel.y > 150.0 || (was && speed < need * 0.8) { self.sliding = 0.0; }
        if was && self.sliding <= 0.0 { self.slide_rest = SLIDE_REST; }
        let low = input.posture.min(PRONE).max(input.duck as u8);
        let wanted = if self.sliding > 0.0 { SLIDE } else if low == PRONE && !self.on_ground { CROUCH } else { low };
        for stance in [wanted, CROUCH, PRONE] {
            let rise = HEIGHTS[stance as usize] - self.height();
            if rise <= 0.0 || self.cast(vec3(0.0, rise, 0.0), map).0 >= 1.0 {
                self.stance = stance;
                return;
            }
        }
    }

    pub fn tick(&mut self, input: &Input, map: &[Brush]) {
        let (sin, cos) = input.yaw.sin_cos();
        let forward = vec3(cos, 0.0, sin);
        let right = vec3(-sin, 0.0, cos);
        let wish = (forward * input.forward + right * input.side).normalize_or_zero();

        self.posture(input, map);
        if !input.jump_held {
            self.jump_used = false;
        }
        self.jump_rest = (self.jump_rest - TICK).max(0.0);
        let wants_jump = if self.tactical { self.jump_rest <= 0.0 && (input.wheel_jump || input.jump_held && !self.jump_used) }
            else { input.wheel_jump || (input.jump_held && (self.auto_hop || !self.jump_used)) };
        // Saltando nel tick di atterraggio l'attrito non viene applicato.
        if self.on_ground && wants_jump && self.stance != PRONE {
            self.vel.y = JUMP_SPEED;
            self.on_ground = false;
            self.jump_used = true;
        }

        if self.on_ground {
            let top = if self.tactical { TACTICAL_SPEEDS[self.stance as usize % 4] * (1.0 - self.drag.clamp(0.0, 0.9)) } else { SPEEDS[self.stance as usize] };
            // Chi va piano (steso, mirando) deve poter vincere l'attrito.
            self.friction(if self.stance == SLIDE { if self.tactical { TACTICAL_SLIDE.3 } else { SLIDING.3 } } else if self.tactical { TACTICAL_FRICTION } else { FRICTION }, if self.tactical { STOP_SPEED.min(top * 0.6) } else { STOP_SPEED });
            self.accelerate(wish, top, top, if self.tactical { TACTICAL_ACCELERATE } else { ACCELERATE });
        } else {
            let (speed, cap) = if self.tactical { (TACTICAL_SPEED, TACTICAL_AIR_CAP) } else { (MAX_SPEED, if self.surfing { 115.0 } else { AIR_CAP }) };
            self.accelerate(wish, speed, cap, ACCELERATE);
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
        let flying = !self.on_ground;
        self.on_ground = self.vel.y <= 180.0 && f < 1.0 && n.y >= 0.75;
        if self.stance == SLIDE && !flying && !self.on_ground && self.vel.y <= 0.0 {
            // scendendo le scale si resta attaccati ai gradini
            let (f, n) = self.cast(vec3(0.0, -STEP, 0.0), map);
            if f < 1.0 && n.y >= 0.75 { self.pos.y -= STEP * f; self.on_ground = true; }
        }
        if self.tactical && flying && self.on_ground {
            // L'atterraggio pesa: si riparte dalla velocita' di corsa e per un attimo non si salta.
            self.jump_rest = TACTICAL_JUMP_REST;
            let speed = self.vel.x.hypot(self.vel.z);
            if speed > TACTICAL_SPEED * 0.75 { let k = TACTICAL_SPEED * 0.75 / speed; self.vel.x *= k; self.vel.z *= k; }
        }
    }

    fn cast(&self, delta: Vec3, map: &[Brush]) -> (f32, Vec3) {
        let half = self.height() * 0.5;
        let a = self.pos + vec3(0.0, half, 0.0);
        trace(a, a + delta, vec3(HALF, half, HALF), map)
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

    fn friction(&mut self, amount: f32, stop: f32) {
        let speed = self.vel.x.hypot(self.vel.z);
        if speed < 1.0 {
            self.vel.x = 0.0;
            self.vel.z = 0.0;
            return;
        }
        let drop = speed.max(stop) * amount * TICK;
        let scale = (speed - drop).max(0.0) / speed;
        self.vel.x *= scale;
        self.vel.z *= scale;
    }

    /// SV_Accelerate / SV_AirAccelerate: il limite vale solo sulla
    /// proiezione della velocità lungo la direzione desiderata.
    fn accelerate(&mut self, dir: Vec3, wish_speed: f32, cap: f32, rate: f32) {
        if dir == Vec3::ZERO {
            return;
        }
        let add = wish_speed.min(cap) - self.vel.dot(dir);
        if add > 0.0 {
            self.vel += dir * (rate * wish_speed * TICK).min(add);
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

#[cfg(test)]
mod posture_tests {
    use super::*;

    fn floor() -> Vec<Brush> { vec![Brush::block(vec3(-9000.0, -32.0, -9000.0), vec3(9000.0, 0.0, 9000.0))] }
    fn run(p: &mut Player, i: &Input, map: &[Brush], n: usize) { for _ in 0..n { p.tick(i, map); } }
    fn speed(p: &Player) -> f32 { p.vel.x.hypot(p.vel.z) }

    #[test]
    fn correndo_un_tocco_basta_sempre_per_scivolare() {
        let (mut map, go, tap) = (floor(), Input { forward: 1.0, ..Default::default() }, Input { forward: 1.0, duck: true, ..Default::default() });
        for tactical in [false, true] {
            let (run_speed, low, high) = if tactical { (TACTICAL_SPEED, 0.9, 1.2) } else { (MAX_SPEED, 1.1, 1.5) };
            let mut p = Player { pos: vec3(0.0, 0.1, 0.0), tactical, ..Default::default() };
            run(&mut p, &go, &map, 72);
            assert!((speed(&p) - run_speed).abs() < 5.0);
            // un tocco di tre passi: la scivolata va avanti da sola, lunga e veloce
            for round in 0..5 {
                run(&mut p, &tap, &map, 3);
                assert!(p.stance == SLIDE && speed(&p) > run_speed * 1.3, "tocco {round}: {} {}", p.stance, speed(&p));
                let (from, mut ticks) = (p.pos.x, 0);
                while p.stance == SLIDE { p.tick(&go, &map); ticks += 1; assert!(ticks < 200); }
                let (time, length) = (ticks as f32 * TICK, p.pos.x - from);
                assert!((low..high).contains(&time) && length > run_speed * time, "{time} s, {length}");
                assert_eq!(p.stance, STAND);
                run(&mut p, &go, &map, 30); // mezzo secondo dopo si rifa'
            }
            // da fermi o piano ci si accuccia e basta
            let mut p = Player { pos: vec3(0.0, 0.1, 0.0), tactical, ..Default::default() };
            run(&mut p, &tap, &map, 40);
            assert_eq!(p.stance, CROUCH);
            // premuto in volo vale all'atterraggio
            let mut p = Player { pos: vec3(0.0, 0.1, 0.0), tactical, ..Default::default() };
            run(&mut p, &go, &map, 72);
            run(&mut p, &Input { forward: 1.0, wheel_jump: true, ..Default::default() }, &map, 1);
            run(&mut p, &go, &map, 20);
            run(&mut p, &tap, &map, 4);
            assert_ne!(p.stance, SLIDE);
            let mut slid = false;
            for _ in 0..60 { p.tick(&go, &map); slid |= p.stance == SLIDE; }
            assert!(slid, "tattico {tactical}");
        }
        // i gradini in discesa non la interrompono
        map = vec![];
        for k in 0..60 { map.push(Brush::block(vec3(k as f32 * 34.0 + 500.0, -2000.0, -500.0), vec3(k as f32 * 34.0 + 534.0, -14.0 * k as f32, 500.0))); }
        map.push(Brush::block(vec3(-500.0, -2000.0, -500.0), vec3(500.0, 0.0, 500.0)));
        let mut p = Player { pos: vec3(0.0, 0.1, 0.0), ..Default::default() };
        while p.pos.x < 440.0 { p.tick(&go, &map); }
        run(&mut p, &tap, &map, 3);
        let mut ticks = 0;
        while p.stance == SLIDE { p.tick(&go, &map); ticks += 1; }
        assert!(ticks > 60, "interrotta dopo {ticks} passi");
    }

    #[test]
    fn la_scivolata_non_regala_velocita() {
        let map = floor();
        for (tactical, most) in [(false, 490.0), (true, 360.0)] {
            let mut p = Player { pos: vec3(0.0, 0.1, 0.0), tactical, ..Default::default() };
            let mut top = 0.0f32;
            for k in 0..1440 { p.tick(&Input { forward: 1.0, duck: k % 4 < 2, ..Default::default() }, &map); top = top.max(speed(&p)); }
            assert!(top < most, "{top}");
            // tenuto premuto: finita la scivolata si resta accucciati
            let mut p = Player { pos: vec3(0.0, 0.1, 0.0), tactical, ..Default::default() };
            run(&mut p, &Input { forward: 1.0, ..Default::default() }, &map, 72);
            run(&mut p, &Input { forward: 1.0, duck: true, ..Default::default() }, &map, 200);
            assert!(p.stance == CROUCH && speed(&p) < 155.0);
        }
    }

    #[test]
    fn da_fermi_ci_si_accuccia_e_si_salta_fuori_dalla_scivolata() {
        let map = floor();
        let mut p = Player { pos: vec3(0.0, 0.1, 0.0), auto_hop: true, ..Default::default() };
        run(&mut p, &Input { duck: true, ..Default::default() }, &map, 5);
        assert_eq!((p.stance, p.height()), (CROUCH, 36.0));
        run(&mut p, &Input { forward: 1.0, ..Default::default() }, &map, 100);
        run(&mut p, &Input { forward: 1.0, duck: true, ..Default::default() }, &map, 3);
        run(&mut p, &Input { duck: true, jump_held: true, ..Default::default() }, &map, 2);
        assert!(p.vel.y > 200.0 && speed(&p) > 420.0 && p.stance == CROUCH);
    }

    #[test]
    fn sotto_un_ostacolo_non_ci_si_rialza() {
        let mut map = floor();
        map.push(Brush::block(vec3(60.0, 24.0, -100.0), vec3(200.0, 80.0, 100.0)));
        let mut p = Player { pos: vec3(0.0, 0.1, 0.0), ..Default::default() };
        run(&mut p, &Input { forward: 1.0, posture: CROUCH, ..Default::default() }, &map, 72);
        assert!(p.pos.x < 45.0, "accucciati non si passa sotto 24 unita': {}", p.pos.x);
        run(&mut p, &Input { forward: 1.0, posture: PRONE, ..Default::default() }, &map, 120);
        assert!(p.pos.x > 80.0 && p.stance == PRONE, "{}", p.pos.x);
        run(&mut p, &Input { jump_held: true, ..Default::default() }, &map, 20);
        assert!(p.stance == PRONE && p.pos.y < 1.0, "niente testa nel soffitto");
        run(&mut p, &Input { forward: 1.0, posture: PRONE, ..Default::default() }, &map, 250);
        run(&mut p, &Input::default(), &map, 5);
        assert!(p.pos.x > 216.0 && p.stance == STAND, "{}", p.pos.x);
    }

    #[test]
    fn in_cqb_si_corre_piano_ci_si_ferma_subito_e_saltando_non_si_accelera() {
        let map = [Brush::block(vec3(-1e6, -100.0, -1e6), vec3(1e6, 0.0, 1e6))];
        let speed = |p: &Player| p.vel.x.hypot(p.vel.z);
        let fresh = || Player { pos: vec3(0.0, 0.1, 0.0), auto_hop: true, tactical: true, ..Default::default() };
        let mut p = fresh();
        for _ in 0..72 { p.tick(&Input { forward: 1.0, ..Default::default() }, &map); }
        assert!((speed(&p) - TACTICAL_SPEED).abs() < 4.0, "corsa {}", speed(&p));
        for _ in 0..18 { p.tick(&Input::default(), &map); }
        assert!(speed(&p) < 40.0, "dopo un quarto di secondo {}", speed(&p));
        // bunnyhop con strafe perfetto: mai oltre la corsa
        let (mut p, mut top, mut yaw) = (fresh(), 0.0f32, 0.0f32);
        for k in 0..1440 {
            let side = if k / 36 % 2 == 0 { 1.0 } else { -1.0 };
            yaw += side * 0.03;
            p.tick(&Input { side, forward: 1.0, jump_held: true, wheel_jump: true, yaw, ..Default::default() }, &map);
            if k > 72 { top = top.max(speed(&p)); }
        }
        assert!(top < TACTICAL_SPEED * 1.1, "saltando {top}");
        // mirando, accucciati e stesi ci si muove comunque
        for (posture, drag, low, high) in [(STAND, 0.45, 110.0, 130.0), (CROUCH, 0.0, 95.0, 110.0), (PRONE, 0.6, 12.0, 25.0)] {
            let mut p = Player { drag, ..fresh() };
            for _ in 0..200 { p.tick(&Input { forward: 1.0, posture, ..Default::default() }, &map); }
            assert!((low..high).contains(&speed(&p)), "posizione {posture}: {}", speed(&p));
        }
    }
}
