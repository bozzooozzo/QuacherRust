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
/// Quanto dev'essere piatto un pavimento per camminarci (45 gradi circa).
pub const WALKABLE: f32 = 0.7;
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
    /// Mappa privata: tutte le sue collisioni in un solido solo (allora `planes` e' vuoto).
    pub soup: Option<std::sync::Arc<Soup>>,
}

impl Brush {
    pub fn block(min: Vec3, max: Vec3) -> Self {
        let planes = vec![(Vec3::X, max.x), (-Vec3::X, -min.x), (Vec3::Y, max.y),
            (-Vec3::Y, -min.y), (Vec3::Z, max.z), (-Vec3::Z, -min.z)];
        Brush { planes, min, max, ramp: false, ramp_axis: 0, material: 0, mesh: Vec::new(), hidden: false, off: false, piece: false, soup: None }
    }
    #[allow(dead_code)]
    pub fn soup(s: std::sync::Arc<Soup>) -> Self {
        let (min, max) = s.bounds();
        Brush { planes: vec![], hidden: true, material: 1, soup: Some(s), ..Self::block(min, max) }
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
        if let Some(s) = &brush.soup {
            if let Some((f, n)) = s.sweep(a, b, ext, best.0) { best = (f, n, index); }
            continue;
        }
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

/// Collisioni di una mappa privata: triangoli qualsiasi, cercati con un albero di scatole.
pub struct Soup {
    verts: Vec<Vec3>,
    tris: Vec<[u32; 3]>,
    /// Materiale e tipo (1 = ferma solo i giocatori).
    kind: Vec<[u8; 2]>,
    nodes: Vec<Cell>,
}
/// `count` > 0: foglia con i triangoli da `first`; altrimenti i figli sono il nodo dopo e `first`.
struct Cell { min: Vec3, max: Vec3, first: u32, count: u32 }

#[allow(dead_code)] // gli strumenti di sviluppo includono la fisica senza il gioco
impl Soup {
    pub fn new(verts: Vec<Vec3>, tris: Vec<[u32; 3]>, kind: Vec<[u8; 2]>) -> Self {
        let center: Vec<Vec3> = tris.iter().map(|t| t.iter().map(|i| verts[*i as usize]).sum::<Vec3>() / 3.0).collect();
        let mut order: Vec<u32> = (0..tris.len() as u32).collect();
        let mut nodes = vec![];
        fn split(o: &mut [u32], start: u32, verts: &[Vec3], tris: &[[u32; 3]], center: &[Vec3], nodes: &mut Vec<Cell>) {
            let (mut min, mut max, mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY, Vec3::INFINITY, Vec3::NEG_INFINITY);
            for &i in o.iter() {
                for k in tris[i as usize] { (min, max) = (min.min(verts[k as usize]), max.max(verts[k as usize])); }
                (lo, hi) = (lo.min(center[i as usize]), hi.max(center[i as usize]));
            }
            let me = nodes.len();
            nodes.push(Cell { min, max, first: start, count: o.len() as u32 });
            if o.len() <= 4 { return; }
            let s = hi - lo;
            let axis = if s.x >= s.y && s.x >= s.z { 0 } else if s.y >= s.z { 1 } else { 2 };
            let half = o.len() / 2;
            o.select_nth_unstable_by(half, |a, b| center[*a as usize][axis].total_cmp(&center[*b as usize][axis]));
            let (a, b) = o.split_at_mut(half);
            split(a, start, verts, tris, center, nodes);
            let right = nodes.len() as u32;
            split(b, start + half as u32, verts, tris, center, nodes);
            (nodes[me].first, nodes[me].count) = (right, 0);
        }
        if !order.is_empty() { split(&mut order, 0, &verts, &tris, &center, &mut nodes); }
        Soup { tris: order.iter().map(|i| tris[*i as usize]).collect(), kind: order.iter().map(|i| kind[*i as usize]).collect(), verts, nodes }
    }
    pub fn bounds(&self) -> (Vec3, Vec3) { self.nodes.first().map_or((Vec3::ZERO, Vec3::ZERO), |n| (n.min, n.max)) }
    pub fn len(&self) -> usize { self.tris.len() }
    pub fn triangle(&self, i: usize) -> [Vec3; 3] { self.tris[i].map(|k| self.verts[k as usize]) }
    /// Vero se il triangolo ferma i giocatori ma non i colpi.
    pub fn clip(&self, i: usize) -> bool { self.kind[i][1] != 0 }

    /// Visita i triangoli delle foglie toccate dalla scatola `ext` che va da `a` a `b`; `far` = frazione oltre la quale non serve cercare.
    fn walk(&self, a: Vec3, b: Vec3, ext: Vec3, far: f32, mut visit: impl FnMut(usize, &mut f32)) {
        let mut far = far;
        let d = b - a;
        let inv = Vec3::from_array(d.to_array().map(|v| if v.abs() < 1e-9 { 1e12 } else { 1.0 / v }));
        let e = ext + 2.0 * EPS;
        let mut stack = [0u32; 64];
        let mut top = usize::from(!self.nodes.is_empty());
        while top > 0 {
            top -= 1;
            let i = stack[top] as usize;
            let n = &self.nodes[i];
            let (p, q) = ((n.min - e - a) * inv, (n.max + e - a) * inv);
            if p.min(q).max_element().max(0.0) > p.max(q).min_element().min(far) { continue; }
            if n.count > 0 { for t in n.first..n.first + n.count { visit(t as usize, &mut far); } }
            else if top + 2 <= stack.len() { stack[top] = n.first; stack[top + 1] = i as u32 + 1; top += 2; }
        }
    }

    fn sweep(&self, a: Vec3, b: Vec3, ext: Vec3, far: f32) -> Option<(f32, Vec3)> {
        // chi cammina e' largo mezzo metro: colpi, granate e sguardi passano dove lui no
        let body = ext.x > 10.0;
        let (low, high) = (a.min(b) - ext - EPS, a.max(b) + ext + EPS);
        let mut found = None;
        self.walk(a, b, ext, far, |i, far| {
            if !body && self.clip(i) { return; }
            let t = self.triangle(i);
            if high.cmplt(t[0].min(t[1]).min(t[2])).any() || low.cmpgt(t[0].max(t[1]).max(t[2])).any() { return; }
            if let Some((f, n)) = sweep_triangle(a, b, ext, &t) { if f < *far { (*far, found) = (f, Some((f, n))); } }
        });
        found
    }

    /// Primo triangolo su un raggio: frazione, se e' visto davanti, quale.
    #[cfg(test)]
    pub fn first(&self, a: Vec3, b: Vec3) -> Option<(f32, bool, usize)> {
        let mut best = None;
        self.walk(a, b, Vec3::ZERO, 1.0, |i, far| {
            let t = self.triangle(i);
            if let Some((f, _)) = sweep_triangle(a, b, Vec3::ZERO, &t) { if f < *far { (*far, best) = (f, Some((f, (t[1] - t[0]).cross(t[2] - t[0]).dot(b - a) < 0.0, i))); } }
        });
        best
    }

    /// Materiale del triangolo piu' vicino a `p`.
    pub fn material(&self, p: Vec3) -> usize {
        let mut best = (4.0f32, 1usize);
        self.walk(p, p, Vec3::splat(2.0), 1.0, |i, _| {
            let t = self.triangle(i);
            if self.clip(i) || p.cmplt(t[0].min(t[1]).min(t[2]) - 2.0).any() || p.cmpgt(t[0].max(t[1]).max(t[2]) + 2.0).any() { return; }
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            let side = (0..3).map(|k| (t[(k + 1) % 3] - t[k]).cross(p - t[k]).dot(n)).fold(f32::INFINITY, f32::min);
            let d = n.dot(p - t[0]).abs() + if side < -1.0 { 1.5 } else { 0.0 };
            if d < best.0 { best = (d, self.kind[i][0] as usize); }
        });
        best.1
    }
}

/// I piani che separano una scatola da un triangolo: faccia, assi e spigoli per assi. Ritorna quanti sono.
pub fn triangle_planes(t: &[Vec3; 3], ext: Vec3, out: &mut [(Vec3, f32); 26]) -> usize {
    let e = [t[1] - t[0], t[2] - t[1], t[0] - t[2]];
    let face = e[0].cross(e[1]).normalize_or_zero();
    let mut n = 0;
    let mut add = |v: Vec3| {
        if v == Vec3::ZERO { return; }
        let r = v.abs().dot(ext);
        let d = t.map(|p| v.dot(p));
        out[n] = (v, d[0].max(d[1]).max(d[2]) + r);
        out[n + 1] = (-v, -d[0].min(d[1]).min(d[2]) + r);
        n += 2;
    };
    add(face);
    for a in [Vec3::X, Vec3::Y, Vec3::Z] {
        add(a);
        for s in e { let v = s.cross(a); if v.length_squared() > 1e-6 * s.length_squared() { add(v.normalize()); } }
    }
    n
}

fn sweep_triangle(a: Vec3, b: Vec3, ext: Vec3, t: &[Vec3; 3]) -> Option<(f32, Vec3)> {
    if ext == Vec3::ZERO {
        // raggio: piano del triangolo, poi se il punto cade dentro
        let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
        let (d1, d2) = (n.dot(a - t[0]), n.dot(b - t[0]));
        if n == Vec3::ZERO || d1 * d2 > 0.0 || d1 == d2 { return None; }
        let p = a.lerp(b, d1 / (d1 - d2));
        if (0..3).any(|k| (t[(k + 1) % 3] - t[k]).cross(p - t[k]).dot(n) < -1e-3) { return None; }
        let n = if d1 < 0.0 { -n } else { n };
        return Some((((d1.abs() - EPS) / (d1 - d2).abs()).max(0.0), n));
    }
    let mut planes = [(Vec3::ZERO, 0.0); 26];
    let count = triangle_planes(t, ext, &mut planes);
    let (mut enter, mut leave, mut normal) = (-1.0f32, 1.0f32, Vec3::ZERO);
    for &(n, d) in &planes[..count] {
        let (d1, d2) = (n.dot(a) - d, n.dot(b) - d);
        if d1 > 0.0 && (d2 >= EPS || d2 >= d1) { return None; }
        if d1 <= 0.0 && d2 <= 0.0 { continue; }
        if d1 > d2 { let f = (d1 - EPS) / (d1 - d2); if f > enter { (enter, normal) = (f, n); } } else { leave = leave.min((d1 + EPS) / (d1 - d2)); }
    }
    (enter > -1.0 && enter < leave).then(|| (enter.max(0.0), normal))
}

/// Materiale colpito in `p` sul solido `index` (vedi `trace_hit`).
#[allow(dead_code)]
pub fn surface(map: &[Brush], index: usize, p: Vec3) -> usize { map[index].soup.as_ref().map_or(map[index].material, |s| s.material(p)) }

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
    /// CQB con il bunnyhop: in aria valgono le regole dell'arena e l'atterraggio non frena.
    pub hop: bool,
    pub drag: f32,
    pub jump_rest: f32,
    /// Normale del pavimento sotto i piedi: in pendenza si va dritti lungo il piano.
    pub floor: Vec3,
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
        let heavy = self.tactical && !self.hop;
        let wants_jump = if heavy { self.jump_rest <= 0.0 && (input.wheel_jump || input.jump_held && !self.jump_used) }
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
            let (speed, cap) = if heavy { (TACTICAL_SPEED, TACTICAL_AIR_CAP) } else { (MAX_SPEED, if self.surfing { 115.0 } else { AIR_CAP }) };
            self.accelerate(wish, speed, cap, ACCELERATE);
            self.vel.y -= GRAVITY * TICK;
        }

        let grounded = self.on_ground;
        if grounded {
            // In salita e in discesa la velocita' in piano resta la stessa: senza, a ogni passo la rampa se ne mangia un pezzo.
            self.vel.y = if self.floor.y >= WALKABLE && self.floor.y < 0.999 { -(self.vel.x * self.floor.x + self.vel.z * self.floor.z) / self.floor.y } else { 0.0 };
        }
        self.surfing = false;
        let (start, vel) = (self.pos, self.vel);
        let blocked = self.slide(map);
        if blocked && self.on_ground {
            // Gradino: riprova partendo 18 unità più in alto e tieni il percorso migliore.
            let (low_pos, low_vel) = (self.pos, self.vel);
            self.pos = start;
            self.vel = vec3(vel.x, 0.0, vel.z);
            self.pos.y += STEP * self.cast(vec3(0.0, STEP, 0.0), map).0;
            self.slide(map);
            // giu' fino a dov'era (e un filo oltre): anche partendo da una rampa si ritrova il gradino
            let down = (self.pos.y - start.y).max(0.0) + 2.0;
            let (f, n) = self.cast(vec3(0.0, -down, 0.0), map);
            self.pos.y -= down * f;
            let dist = |p: Vec3| vec3(p.x - start.x, 0.0, p.z - start.z).length_squared();
            if n.y < WALKABLE || dist(self.pos) <= dist(low_pos) {
                self.pos = low_pos;
                self.vel = low_vel;
            }
        }

        let (f, n) = self.cast(vec3(0.0, -0.25, 0.0), map);
        let flying = !self.on_ground;
        self.on_ground = (grounded || self.vel.y <= 180.0) && f < 1.0 && n.y >= WALKABLE;
        if self.on_ground { self.floor = n; }
        // Scendendo scale e rampe si resta attaccati a terra; chi arriva piu' veloce della corsa vola via, come in Quake.
        if grounded && !self.on_ground && (self.tactical || self.stance == SLIDE || self.vel.x.hypot(self.vel.z) < MAX_SPEED + 10.0) {
            let (f, n) = self.cast(vec3(0.0, -STEP, 0.0), map);
            if f < 1.0 && n.y >= WALKABLE { self.pos.y -= STEP * f; (self.on_ground, self.floor) = (true, n); }
        }
        if grounded && self.on_ground { self.vel.y = 0.0; }
        if heavy && flying && self.on_ground {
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
            if self.on_ground && n.y >= WALKABLE && n.y < 0.999 && self.vel.dot(n) < 0.0 {
                // comincia una salita: si prosegue lungo il piano alla stessa velocita'
                self.vel.y = -(self.vel.x * n.x + self.vel.z * n.z) / n.y + 0.01;
            } else { self.vel -= n * self.vel.dot(n) * 1.001; } // OVERCLIP di Quake 3
            // Fermi contro una giuntura appena piu' alta (pavimenti fatti di triangoli): un soffio fuori e si prosegue.
            if self.on_ground && f * delta.length() < 0.01 { self.pos += n * 0.05 * self.cast(n * 0.05, map).0; }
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

    /// Un solido fatto di triangoli (mappe private) deve comportarsi come lo stesso solido fatto di piani.
    fn boxed(min: Vec3, max: Vec3, kind: u8) -> Brush {
        let v: Vec<Vec3> = (0..8).map(|i| vec3(if i & 1 == 0 { min.x } else { max.x }, if i & 2 == 0 { min.y } else { max.y }, if i & 4 == 0 { min.z } else { max.z })).collect();
        let t: Vec<[u32; 3]> = [[0, 1, 3], [0, 3, 2], [4, 6, 7], [4, 7, 5], [0, 4, 5], [0, 5, 1], [2, 3, 7], [2, 7, 6], [0, 2, 6], [0, 6, 4], [1, 5, 7], [1, 7, 3]].to_vec();
        let n = t.len();
        Brush::soup(std::sync::Arc::new(Soup::new(v, t, vec![[7, kind]; n])))
    }

    #[test]
    fn i_triangoli_fermano_come_i_solidi() {
        let (min, max) = (vec3(-60.0, 0.0, -90.0), vec3(80.0, 70.0, 40.0));
        let (plain, soup) = (vec![Brush::block(min, max)], vec![boxed(min, max, 0)]);
        let mut seed = 9u32;
        let mut random = || { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (seed >> 16) as f32 / 65535.0 * 2.0 - 1.0 };
        let mut hits = 0;
        for i in 0..20_000 {
            let ext = [Vec3::ZERO, vec3(16.0, 28.0, 16.0), Vec3::splat(3.0)][i % 3];
            let a = vec3(random(), random(), random()) * 260.0;
            let b = vec3(random(), random(), random()) * 260.0;
            // partendo da dentro i triangoli non sanno di essere un solido
            if (a - (min + max) * 0.5).abs().cmple((max - min) * 0.5 + ext + 0.5).all() { continue; }
            let (p, q) = (trace(a, b, ext, &plain), trace(a, b, ext, &soup));
            assert!((p.0 - q.0).abs() * a.distance(b) < 0.6, "{a} {b} {ext}: {p:?} {q:?}");
            if p.0 < 1.0 { hits += 1; assert!(p.1.dot(q.1) > 0.99 || p.0 == 0.0 || (p.0 - q.0).abs() * a.distance(b) < 0.1, "{p:?} {q:?}"); }
        }
        assert!(hits > 2000);
        // materiale, e muri invisibili che fermano solo chi cammina
        assert_eq!(surface(&soup, 0, vec3(0.0, 70.0, 0.0)), 7);
        let clip = vec![boxed(min, max, 1)];
        let (a, b) = (vec3(-200.0, 30.0, 0.0), vec3(200.0, 30.0, 0.0));
        assert!(trace(a, b, vec3(16.0, 28.0, 16.0), &clip).0 < 1.0 && trace(a, b, Vec3::ZERO, &clip).0 >= 1.0 && trace(a, b, Vec3::splat(3.0), &clip).0 >= 1.0);
    }

    #[test]
    fn sui_triangoli_si_corre_senza_inciampare() {
        // pavimento a quadretti: ogni giuntura potrebbe fermare chi ci passa sopra
        let mut v = vec![]; let mut t = vec![];
        for i in 0..40 { for j in 0..8 {
            let (x, z, k) = (i as f32 * 32.0, j as f32 * 32.0, v.len() as u32);
            v.extend([vec3(x, 0.0, z), vec3(x + 32.0, 0.0, z), vec3(x + 32.0, 0.0, z + 32.0), vec3(x, 0.0, z + 32.0)]);
            t.extend([[k, k + 2, k + 1], [k, k + 3, k + 2]]);
        } }
        let n = t.len();
        let map = vec![Brush::soup(std::sync::Arc::new(Soup::new(v, t, vec![[1, 0]; n])))];
        let mut p = Player { pos: vec3(40.0, 1.0, 120.0), ..Default::default() };
        for i in 0..200 { p.tick(&Input { forward: 1.0, yaw: 0.13, ..Default::default() }, &map); assert!(i < 40 || p.on_ground && p.vel.with_y(0.0).length() > 200.0, "{i} {} {}", p.pos, p.vel); }
        assert!(p.pos.x > 500.0 && p.pos.y.abs() < 1.0, "{}", p.pos);
    }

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
        // con la regola del bunnyhop gli stessi salti fanno guadagnare velocita'; a terra si corre come prima
        let (mut p, mut yaw) = (Player { hop: true, ..fresh() }, 0.0f32);
        for _ in 0..72 { p.tick(&Input { forward: 1.0, ..Default::default() }, &map); }
        assert!((speed(&p) - TACTICAL_SPEED).abs() < 4.0);
        for k in 0..720 {
            let side = if k / 36 % 2 == 0 { 1.0 } else { -1.0 };
            yaw += side * 0.03;
            p.tick(&Input { side, yaw, jump_held: true, ..Default::default() }, &map);
        }
        assert!(speed(&p) > 330.0, "bunnyhop {}", speed(&p));
        // mirando, accucciati e stesi ci si muove comunque
        for (posture, drag, low, high) in [(STAND, 0.45, 110.0, 130.0), (CROUCH, 0.0, 95.0, 110.0), (PRONE, 0.6, 12.0, 25.0)] {
            let mut p = Player { drag, ..fresh() };
            for _ in 0..200 { p.tick(&Input { forward: 1.0, posture, ..Default::default() }, &map); }
            assert!((low..high).contains(&speed(&p)), "posizione {posture}: {}", speed(&p));
        }
    }
}
