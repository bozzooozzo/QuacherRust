//! Mondo: geometria della mappa raggruppata per materiale, ambienti, cielo e luce precalcolata.
//! Si costruisce una volta sola per mappa, su un altro thread (`load`); a ogni fotogramma restano poche chiamate di disegno.
use crate::bake::{pack, parallel, Baker, Bvh, Chart, Lamp, Prim, Shape, Volume};
use crate::gfx::{self, Light, Material, MeshData, Sky, Vtx};
use crate::maps;
use crate::physics::Brush;
use crate::walls::{self, without, Panel, Walls};
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// Texture in assets/gfx/textures, nell'ordine dei numeri usati dalle mappe (docs/GRAFICA.md).
pub const MATERIALS: [&str; 36] = ["cemento", "cemento_sporco", "intonaco_beige", "intonaco_bianco", "intonaco_azzurro", "intonaco_verde",
    "mattoni_rossi", "blocchi_arenaria", "pietra", "asfalto", "lastricato", "piastrelle", "marmo", "assi_legno", "cassa_legno",
    "container_blu", "container_rosso", "metallo_ruggine", "lamiera_grecata", "grigliato", "acciaio_scuro", "segnaletica_gialla",
    "terra", "sabbia", "ghiaia", "erba", "neve", "ghiaccio", "roccia", "tegole", "moquette", "cartongesso", "controsoffitto",
    "vetro", "legno_scuro", "gomma"];
/// Quanta luce riflette ogni materiale (per i rimbalzi).
const ALBEDO: [f32; 36] = [0.30, 0.24, 0.42, 0.60, 0.26, 0.26, 0.14, 0.36, 0.20, 0.08, 0.22, 0.48, 0.55, 0.20, 0.24, 0.09, 0.10,
    0.09, 0.34, 0.12, 0.09, 0.34, 0.12, 0.40, 0.20, 0.10, 0.78, 0.40, 0.17, 0.16, 0.12, 0.58, 0.54, 0.0, 0.07, 0.04];
const CRATE: usize = 15;
const CARPET: usize = 31;
const PLASTER: usize = 32;
const CEILING: usize = 33;
const GLASS: usize = 34;
/// Lato di una texture in unita' di gioco (4 unita' mappa).
const TILE: f32 = 128.0;
const LIGHTMAP_WIDTH: usize = 2048;
/// Limiti per le mappe ricevute in rete: rettangoli delle facce, triangoli degli arredi, tempo di calcolo della luce.
const MAX_RECTS: usize = 150_000;
const MAX_PROP_TRIANGLES: usize = 2_000_000;
const BUILD_TIME: Duration = Duration::from_secs(25);

struct Environment { light: Light, sky: Sky, ambient: f32, /** Pavimento e muri automatici delle arene. */ floor: usize, wall: usize, trim: usize, street_lamps: bool }

fn environment(name: &str) -> Environment {
    let base = Light::default();
    let light = |dir: Vec3, sun: Vec3, sky: Vec3, ground: Vec3, fog: Vec3, fog_density: f32, exposure: f32| Light { sun_dir: dir.normalize(), sun, sky, ground, fog, fog_density, exposure, ..base };
    let sky = |zenith, horizon, cloud, cover, stars| Sky { zenith, horizon, cloud, cover, stars };
    match name {
        "tramonto" => Environment {
            light: light(vec3(0.78, 0.34, 0.42), vec3(3.5, 2.0, 0.95), vec3(0.36, 0.36, 0.48), vec3(0.27, 0.20, 0.15), vec3(0.86, 0.60, 0.40), 0.00007, 0.56),
            sky: sky(vec3(0.20, 0.28, 0.50), vec3(1.10, 0.70, 0.42), vec3(0.62, 0.48, 0.50), 0.42, 0.0), ambient: 0.30, floor: 24, wall: 8, trim: 9, street_lamps: true },
        "nuvoloso" => Environment {
            light: light(vec3(0.35, 0.85, -0.30), vec3(0.75, 0.75, 0.74), vec3(0.74, 0.80, 0.88), vec3(0.30, 0.29, 0.27), vec3(0.62, 0.66, 0.71), 0.00009, 0.70),
            sky: sky(vec3(0.50, 0.57, 0.66), vec3(0.78, 0.82, 0.86), vec3(0.80, 0.83, 0.88), 0.92, 0.0), ambient: 0.32, floor: 10, wall: 2, trim: 1, street_lamps: false },
        "neve" => Environment {
            light: light(vec3(-0.50, 0.48, 0.45), vec3(1.75, 1.62, 1.42), vec3(0.44, 0.52, 0.64), vec3(0.40, 0.45, 0.52), vec3(0.78, 0.84, 0.92), 0.00014, 0.54),
            sky: sky(vec3(0.34, 0.50, 0.74), vec3(0.88, 0.93, 1.0), vec3(0.86, 0.90, 0.96), 0.62, 0.0), ambient: 0.28, floor: 27, wall: 29, trim: 9, street_lamps: false },
        "notte" => Environment {
            light: light(vec3(-0.45, 0.70, -0.40), vec3(0.42, 0.52, 0.74), vec3(0.12, 0.15, 0.23), vec3(0.07, 0.07, 0.085), vec3(0.040, 0.055, 0.085), 0.00010, 1.05),
            sky: sky(vec3(0.018, 0.028, 0.060), vec3(0.085, 0.10, 0.145), vec3(0.075, 0.085, 0.115), 0.38, 0.9), ambient: 0.45, floor: 10, wall: 1, trim: 2, street_lamps: true },
        "interno" => Environment {
            light: Light { lamp: vec3(1.35, 1.22, 1.02), ..light(vec3(0.50, 0.62, 0.45), vec3(2.4, 2.2, 1.85), vec3(0.62, 0.65, 0.68), vec3(0.60, 0.56, 0.50), vec3(0.62, 0.68, 0.74), 0.00005, 0.56) },
            sky: sky(vec3(0.24, 0.42, 0.72), vec3(0.78, 0.87, 0.96), vec3(0.95, 0.96, 0.98), 0.45, 0.0), ambient: 0.70, floor: 1, wall: 1, trim: 2, street_lamps: true },
        _ => Environment {
            light: light(vec3(0.48, 0.72, 0.36), vec3(2.75, 2.45, 1.98), vec3(0.50, 0.58, 0.70), vec3(0.35, 0.32, 0.26), vec3(0.62, 0.72, 0.82), 0.00006, 0.54),
            sky: sky(vec3(0.19, 0.36, 0.68), vec3(0.72, 0.84, 0.96), vec3(0.95, 0.96, 0.98), 0.34, 0.0), ambient: 0.32, floor: 11, wall: 8, trim: 9, street_lamps: false },
    }
}

/// Un solido visibile con il suo materiale definitivo (1-36).
struct Solid<'a> { b: &'a Brush, material: usize }

/// Materiale scelto da solo per chi non lo indica: 0 nelle mappe.
fn automatic(b: &Brush, env: &Environment) -> usize {
    let s = b.max - b.min;
    if !b.mesh.is_empty() || b.ramp { 1 }
    else if s.y <= 40.0 && s.x.min(s.z) > 96.0 { 1 }
    else if s.y <= 100.0 && s.x.max(s.z) <= 128.0 { CRATE }
    else if s.y <= 100.0 { 2 }
    else if env.floor == 27 { 9 }
    else { 3 }
}

struct Polygon { points: Vec<Vec3>, normals: Vec<Vec3>, normal: Vec3, solid: usize, chart: usize }

/// Assi della faccia: (u, v) con u x v = normale verso l'esterno.
fn axes(n: Vec3) -> (Vec3, Vec3) {
    if n.y.abs() > 0.7 { let u = (Vec3::X - n * n.x).normalize(); (u, n.cross(u)) }
    else { let u = Vec3::Y.cross(n).normalize(); (u, n.cross(u)) }
}

/// Coordinate della texture: planari in spazio mondo, il basso della texture verso terra.
fn texture_uv(p: Vec3, n: Vec3, s: &Solid) -> Vec2 {
    if s.material == CRATE && s.b.mesh.is_empty() {
        // Una cassa intera per faccia, ripetuta solo se il blocco e' grande.
        let (size, q) = (s.b.max - s.b.min, p - s.b.min);
        let (d, e) = if n.y.abs() > 0.7 { (vec2(q.x, q.z), vec2(size.x, size.z)) } else if n.x.abs() > n.z.abs() { (vec2(q.z, -q.y), vec2(size.z, size.y)) } else { (vec2(q.x, -q.y), vec2(size.x, size.y)) };
        return d / e.max(Vec2::ONE) * (e / 46.0).round().max(Vec2::ONE);
    }
    if n.y.abs() > 0.7 { vec2(p.x, p.z) / TILE }
    else if n.x.abs() > n.z.abs() { vec2(-p.z * n.x.signum(), -p.y) / TILE }
    else { vec2(p.x * n.z.signum(), -p.y) / TILE }
}

/// Faccia intera e piatta di un solido con normale `n` sul piano `k` (n·p = k)?
fn full_face(b: &Brush, n: Vec3, k: f32) -> bool {
    if !b.mesh.is_empty() { return false; }
    let side = if n.element_sum() > 0.0 { b.max } else { b.min }.dot(n);
    let high = match b.ramp_axis { 1 => -Vec3::X, 2 => -Vec3::Z, 3 => Vec3::X, _ => Vec3::Z };
    (side - k).abs() < 0.1 && (!b.ramp || n == -Vec3::Y || n == high)
}

/// Facce visibili di tutti i solidi, con i rettangoli della lightmap.
fn faces(solids: &[Solid], volumes: &Bvh, bottom: f32, luxel: f32, until: Instant) -> (Vec<Polygon>, Vec<Chart>) {
    // Rettangoli ancora disponibili: una griglia di muri ne farebbe nascere milioni.
    let budget = AtomicUsize::new(0);
    let per_solid = parallel(solids.len(), |i| {
        let s = &solids[i];
        let mut out: Vec<(Vec<Polygon>, Vec3)> = vec![];
        let single = |points: Vec<Vec3>, n: Vec3| (vec![Polygon { normals: vec![n; points.len()], points, normal: n, solid: i, chart: 0 }], n);
        if !s.b.mesh.is_empty() {
            for t in s.b.mesh.chunks_exact(3) {
                // Il verso dei triangoli importati non e' affidabile: si disegnano da entrambi i lati.
                let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
                if n == Vec3::ZERO { continue; }
                out.push(single(t.to_vec(), n));
                out.push(single(vec![t[0], t[2], t[1]], -n));
            }
            return out;
        }
        if s.b.ramp {
            for &(n, k) in &s.b.planes {
                let (u, v) = axes(n);
                let c = n * k + ((s.b.min + s.b.max) * 0.5 - n * n.dot((s.b.min + s.b.max) * 0.5));
                let mut poly: Vec<Vec3> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|(a, b)| c + (u * *a + v * *b) * 20000.0).collect();
                for &(m, d) in s.b.planes.iter().filter(|p| p.0 != n) { poly = clip(&poly, m, d); }
                if poly.len() < 3 || area(&poly) < 1.0 { continue; }
                let middle = poly.iter().sum::<Vec3>() / poly.len() as f32;
                let covered = poly.iter().all(|p| volumes.inside(p.lerp(middle, 0.02) + n * 0.5)) && volumes.inside(middle + n * 0.5);
                if !covered { out.push(single(poly, n)); }
            }
            return out;
        }
        for n in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z] {
            let k = if n.element_sum() > 0.0 { s.b.max } else { s.b.min }.dot(n);
            if n == -Vec3::Y && s.b.min.y <= bottom + 0.1 { continue; }
            let (u, v) = axes(n);
            let flat = |b: &Brush| { let (p, q) = (vec2(b.min.dot(u), b.min.dot(v)), vec2(b.max.dot(u), b.max.dot(v))); (p.min(q), p.max(q)) };
            let r = flat(s.b);
            if (r.1 - r.0).min_element() < 0.05 { continue; }
            let holes: Vec<(Vec2, Vec2)> = solids.iter().enumerate().filter(|&(j, o)| {
                if j == i || o.material == GLASS && s.material != GLASS { return false; }
                if o.b.min.x > s.b.max.x + 0.1 || o.b.max.x < s.b.min.x - 0.1 || o.b.min.y > s.b.max.y + 0.1 || o.b.max.y < s.b.min.y - 0.1 || o.b.min.z > s.b.max.z + 0.1 || o.b.max.z < s.b.min.z - 0.1 { return false; }
                if full_face(o.b, -n, -k) { return true; } // appoggiata
                if j > i && full_face(o.b, n, k) { return true; } // complanare: vince l'ultima
                let (lo, hi) = if n.element_sum() > 0.0 { (o.b.min.dot(n), o.b.max.dot(n)) } else { (o.b.max.dot(n), o.b.min.dot(n)) };
                !o.b.ramp && o.b.mesh.is_empty() && lo <= k + 0.05 && hi > k + 0.05
            }).map(|(_, o)| flat(o.b)).filter(|h| h.0.cmplt(r.1 - 0.02).all() && h.1.cmpgt(r.0 + 0.02).all()).collect();
            let mut polys = vec![];
            // Finiti tempo o rettangoli la faccia resta intera: le parti coperte non si vedono comunque.
            let mut cut = if Instant::now() < until && budget.load(Relaxed) < MAX_RECTS { without(r, &holes) } else { vec![r] };
            if cut.len() > 1 && budget.fetch_add(cut.len(), Relaxed) + cut.len() > MAX_RECTS { cut = vec![r]; }
            for (a, b) in cut {
                // Spigoli vivi verso l'esterno: una striscia sottile con la normale piegata.
                let at = |p: Vec2| u * p.x + v * p.y + n * k;
                let open = |p: Vec2, out: Vec2| !volumes.inside(at(p + out) - n) && !volumes.inside(at(p + out) + n);
                let free = |p: Vec2, q: Vec2, out: Vec2| [0.05, 0.5, 0.95].iter().all(|t| open(p.lerp(q, *t), out));
                let w = ((b - a) * 0.2).min(Vec2::splat(if s.material == GLASS { 0.0 } else { 1.3 }));
                let (x0, x1) = (a.x <= r.0.x + 0.02 && free(a, vec2(a.x, b.y), -Vec2::X), b.x >= r.1.x - 0.02 && free(vec2(b.x, a.y), b, Vec2::X));
                let (y0, y1) = (a.y <= r.0.y + 0.02 && free(a, vec2(b.x, a.y), -Vec2::Y), b.y >= r.1.y - 0.02 && free(vec2(a.x, b.y), b, Vec2::Y));
                let line = |lo: f32, hi: f32, w: f32, l: bool, h: bool| {
                    let mut out = vec![(lo, if l { -1.0 } else { 0.0 })];
                    if l { out.push((lo + w, 0.0)); }
                    if h { out.push((hi - w, 0.0)); }
                    out.push((hi, if h { 1.0 } else { 0.0 }));
                    out
                };
                let (xs, ys) = (line(a.x, b.x, w.x, x0, x1), line(a.y, b.y, w.y, y0, y1));
                for y in ys.windows(2) {
                    for x in xs.windows(2) {
                        let corners = [(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])];
                        polys.push(Polygon { points: corners.map(|(x, y)| at(vec2(x.0, y.0))).to_vec(), normals: corners.map(|(x, y)| (n + (u * x.1 + v * y.1) * 0.8).normalize()).to_vec(), normal: n, solid: i, chart: 0 });
                    }
                }
            }
            if !polys.is_empty() { out.push((polys, n)); }
        }
        out
    });
    let (mut polygons, mut charts) = (vec![], vec![]);
    for (mut group, n) in per_solid.into_iter().flatten() {
        let (u, v) = axes(n);
        let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
        for p in group.iter().flat_map(|p| &p.points) { let q = vec2(p.dot(u), p.dot(v)); (lo, hi) = (lo.min(q), hi.max(q)); }
        let size = (hi - lo).max(Vec2::splat(0.01));
        let origin = u * lo.x + v * lo.y + n * group[0].points[0].dot(n);
        let texels = |x: f32| ((x / luxel).ceil() as usize + 1).clamp(2, LIGHTMAP_WIDTH);
        for p in &mut group { p.chart = charts.len(); }
        charts.push(Chart { origin, u, v, size, normal: n, w: texels(size.x), h: texels(size.y), x: 0, y: 0 });
        polygons.extend(group);
    }
    (polygons, charts)
}

/// Parte di un poligono convesso con n·p <= k.
fn clip(poly: &[Vec3], n: Vec3, k: f32) -> Vec<Vec3> {
    let mut out = vec![];
    for (i, &a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        let (da, db) = (n.dot(a) - k, n.dot(b) - k);
        if da <= 0.001 { out.push(a); }
        if (da < -0.001 && db > 0.001) || (da > 0.001 && db < -0.001) { out.push(a.lerp(b, da / (da - db))); }
    }
    out
}

fn area(p: &[Vec3]) -> f32 { (2..p.len()).map(|i| (p[i - 1] - p[0]).cross(p[i] - p[0]).length() * 0.5).sum() }

/// Zoccolo, lesene e coronamento sui muri di bordo automatici: solo visivi.
fn arena_trim(map: &[Brush], env: &Environment) -> Vec<(Brush, usize)> {
    let mut out = vec![];
    for (i, b) in map[1..5].iter().enumerate() {
        // Direzione verso l'interno dell'arena e lungo il muro.
        let inward = [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z][i];
        let along = if inward.x != 0.0 { Vec3::Z } else { Vec3::X };
        let face = if inward.element_sum() > 0.0 { b.max } else { b.min } * inward.abs();
        let (from, to) = (b.min.dot(along), b.max.dot(along));
        let mut add = |a: f32, c: f32, y0: f32, y1: f32, depth: f32, material: usize| {
            let (p, q) = (face + along * a + Vec3::Y * y0, face + along * c + Vec3::Y * y1 + inward * depth);
            out.push((Brush::block(p.min(q), p.max(q)), material));
        };
        add(from, to, 0.0, 34.0, 6.0, env.trim);
        add(from, to, 300.0, 312.0, 8.0, env.trim);
        add(from, to, 500.0, 512.0, 14.0, env.trim);
        let bays = ((to - from) / 320.0).round().max(1.0);
        for k in 0..=bays as usize {
            let x = from + (to - from) * k as f32 / bays;
            add((x - 22.0).max(from), (x + 22.0).min(to), 34.0, 500.0, 5.0, env.trim);
        }
    }
    out
}

/// Mesh con il suo ingombro, per saltarla quando e' fuori dalla vista.
struct Part { mesh: gfx::Mesh, material: Material, min: Vec3, max: Vec3, /** Arredi bassi: da lontano non si disegnano. */ small: bool }

struct World {
    text: String,
    parts: Vec<Part>,
    glass: Vec<Part>,
    /// Vetri e tramezzi che si rompono: facce di ognuno e le due mesh da rifare quando cambia qualcosa.
    faces: Vec<Vec<Face>>,
    breakable: [Option<gfx::Mesh>; 2],
    skins: [Material; 2],
    signature: u64,
    lightmap: macroquad::miniquad::TextureId,
    light: Light,
    sky: Sky,
    fine: Bvh,
    volume: Volume,
}

impl Drop for World { fn drop(&mut self) { gfx::delete(self.lightmap); } }

// ManuallyDrop: alla chiusura il contesto grafico non esiste piu' (vedi gfx::Model::load).
thread_local!(static WORLD: ManuallyDrop<RefCell<Option<World>>> = const { ManuallyDrop::new(RefCell::new(None)) });

/// Aggiunge ai gruppi un poligono convesso con uv, tangenti e lightmap.
fn emit(mesh: &mut MeshData, p: &Polygon, s: &Solid, chart: &Chart, atlas: Vec2) {
    let first = mesh.vertices.len() as u32;
    let uv = |q: Vec3| texture_uv(q, p.normal, s);
    // Tangente dalle uv planari: derivata lungo gli assi della faccia.
    let (u, v) = axes(p.normal);
    let o = p.points[0];
    let (du, dv) = ((uv(o + u) - uv(o)).x, (uv(o + v) - uv(o)).x);
    let tangent = (u * du + v * dv).normalize_or_zero();
    let bitangent = u * (uv(o + u) - uv(o)).y + v * (uv(o + v) - uv(o)).y;
    // La normal map e' OpenGL (verde verso l'alto), le uv crescono verso il basso.
    let w = if p.normal.cross(tangent).dot(-bitangent) < 0.0 { -1.0 } else { 1.0 };
    for (q, n) in p.points.iter().zip(&p.normals) {
        mesh.vertices.push(Vtx { pos: *q, uv: uv(*q), normal: *n, tangent: tangent.extend(w), color: [255; 4], uv2: chart.texel(*q) / atlas });
    }
    for k in 2..p.points.len() as u32 { mesh.indices.extend([first, first + k - 1, first + k]); }
}

/// Modello di un arredo con le parti gia' lette.
type Parts = Vec<(String, MeshData)>;

fn prop_parts(name: &str) -> Parts {
    let text = gfx::asset(&format!("props/{name}.obj")).and_then(|b| String::from_utf8(b.into_owned()).ok());
    text.map_or(vec![], |t| gfx::parse_obj(&t).into_iter().map(|(m, d)| (if m.contains('/') { m } else { format!("props/{m}") }, d)).collect())
}

/// Mappa calcolata dal processore, pronta da mandare alla scheda video.
/// Rettangolo di un pannello che si rompe: angoli e normale.
type Face = ([Vtx; 4], Vec3);

struct Baked { /** Mappa privata: pezzi (texture, trasparente, luce nei vertici, ritagliato, piccolo) e quanto vale 1 nella luce. */ extra: Vec<(usize, [bool; 4], MeshData)>, raw: f32, width: usize, panels: Vec<Panel>, faces: Vec<Vec<Face>>, images: Vec<(String, gfx::Picture)>, names: Vec<String>, meshes: Vec<(String, MeshData, bool, bool)>, lightmap: Vec<u8>, height: usize, light: Light, sky: Sky, fine: Bvh, volume: Volume }

/// Avanzamento del calcolo in corso, 0..1000.
static PROGRESS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn progress(k: usize) { PROGRESS.store(k, std::sync::atomic::Ordering::Relaxed); }

/// Tutto il lavoro lungo, senza toccare la scheda video. `ready`: trasparenza dei materiali gia' caricati.
fn bake(map: &[Brush], text: &str, ready: HashMap<String, f32>) -> Baked {
    let started = Instant::now();
    let until = started + BUILD_TIME;
    progress(0);
    if let Some(name) = crate::privata::record(text) { return bake_private(map, name); }
    let scene = maps::scene(text);
    let env = environment(scene.environment);
    let arena = !text.starts_with("v;") && map.len() >= 5;
    // La luce si calcola sulla mappa intera, anche se nel frattempo qualcosa si e' rotto.
    let map = &map[..map.iter().take_while(|b| !b.piece).count()];
    let panels = walls::find(map);

    let mut models: HashMap<&str, Parts> = HashMap::new();
    for p in &scene.props { models.entry(&p.name).or_insert_with(|| prop_parts(&p.name)); }
    let mut triangles = 0;
    let props = &scene.props[..scene.props.iter().take_while(|p| {
        triangles += models[p.name.as_str()].iter().map(|m| m.1.indices.len() / 3).sum::<usize>();
        triangles <= MAX_PROP_TRIANGLES
    }).count()];

    // Solidi visibili: mappa, dettagli, finiture dei muri d'arena.
    let trim = if arena { arena_trim(map, &env) } else { vec![] };
    let mut solids: Vec<Solid> = trim.iter().map(|(b, m)| Solid { b, material: *m }).collect();
    solids.extend(map.iter().enumerate().filter(|(_, b)| !b.hidden).map(|(i, b)| Solid { b, material: match b.material {
        0 if arena && i == 0 => env.floor,
        0 if arena && i < 5 => env.wall,
        0 => automatic(b, &env),
        m => m.min(36),
    } }));
    solids.extend(scene.details.iter().map(|b| Solid { b, material: if b.material == 0 { 1 } else { b.material } }));

    let prim = |b: &Brush, material: usize| Prim { min: b.min, max: b.max, shape: if b.ramp { Shape::Convex(b.planes.clone()) } else { Shape::Box },
        albedo: ALBEDO[material - 1], glow: if material == CEILING { 0.55 } else { 0.0 }, opacity: if material == GLASS { 0.15 } else { 1.0 } };
    let solid_prims = |skip_small: bool| -> Vec<Prim> {
        solids.iter().filter(|s| !(skip_small && ((s.b.max - s.b.min).min_element() < 3.0 || s.material == GLASS))).flat_map(|s| {
            if s.b.mesh.is_empty() { vec![prim(s.b, s.material)] } else { s.b.mesh.chunks_exact(3).map(|t| Prim::triangle([t[0], t[1], t[2]], 1.0)).collect() }
        }).collect()
    };
    let volumes = Bvh::new(solids.iter().filter(|s| s.material != GLASS && s.b.mesh.is_empty()).map(|s| prim(s.b, s.material)).collect());

    // Arredi: scatole per la luce diffusa, triangoli veri per le ombre.
    let (mut coarse, mut fine) = (solid_prims(true), solid_prims(false));
    let mut names: Vec<String> = solids.iter().map(|s| format!("textures/{}", MATERIALS[s.material - 1])).chain(models.values().flatten().map(|m| m.0.clone())).collect();
    if !panels.is_empty() { names.push("textures/vetro".into()); }
    if !panels.is_empty() || solids.iter().any(|s| s.material == CEILING || s.material == CARPET) { names.push("textures/cartongesso".into()); }
    names.sort();
    names.dedup();
    let images = gfx::decode_all(&names, &ready);
    let coverage: HashMap<&str, f32> = names.iter().map(|n| (n.as_str(), images.iter().find(|i| i.0.strip_suffix("_a") == Some(n)).map_or_else(|| ready.get(n).copied().unwrap_or(1.0), |i| i.1.opaque))).collect();
    progress(150);
    for p in props {
        let m = p.matrix();
        let boxes = crate::props::boxes(&p.name).into_iter().map(|(a, b)| {
            let corners = [a, b, vec3(a.x, a.y, b.z), vec3(b.x, b.y, a.z)].map(|c| m.transform_point3(vec3(-c.x, c.y, c.z)));
            let (lo, hi) = corners.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), c| (l.min(*c), h.max(*c)));
            Prim { min: lo, max: hi, shape: Shape::Box, albedo: 0.2, glow: 0.0, opacity: 1.0 }
        });
        coarse.extend(boxes);
        for (name, data) in &models[p.name.as_str()] {
            let opacity = if name.ends_with("vetro") { 0.15 } else { coverage[name.as_str()] };
            fine.extend(data.indices.chunks_exact(3).map(|t| Prim::triangle([t[0], t[1], t[2]].map(|i| m.transform_point3(data.vertices[i as usize].pos)), opacity)));
        }
        if models[p.name.as_str()].is_empty() { fine.extend(crate::props::boxes(&p.name).into_iter().map(|_| coarse.pop().unwrap()).collect::<Vec<_>>()); }
    }
    let lamps = props.iter().filter_map(|p| {
        // Il punto luce si ricava dall'ingombro del modello, che ha la X gia' specchiata.
        let (lo, hi) = models[p.name.as_str()].iter().flat_map(|m| &m.1.vertices).fold((vec3(-9.0, 0.0, -9.0), vec3(9.0, 20.0, 9.0)), |(a, b), v| (a.min(v.pos), b.max(v.pos)));
        let at = |x: Vec3| p.matrix().transform_point3(x);
        match p.name.as_str() {
            "lampada_muro" => Some(Lamp { pos: at(vec3(0.0, (lo.y + hi.y) * 0.5, hi.z + 10.0)), radius: 520.0, power: 1.1 }),
            "lampione" if env.street_lamps => Some(Lamp { pos: at(vec3(0.0, hi.y - 16.0, hi.z * 0.7)), radius: 760.0, power: 2.0 }),
            _ => None,
        }
    }).collect();
    let (coarse, fine) = (Bvh::new(coarse), Bvh::new(fine));
    let prepared = started.elapsed();

    let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    for s in &solids { (lo, hi) = (lo.min(s.b.min), hi.max(s.b.max)); }
    if solids.is_empty() { (lo, hi) = (Vec3::ZERO, Vec3::ONE); }

    // Luxel di 8 unita' (25 cm); piu' larghi se la mappa e' enorme.
    let mut luxel = 8.0;
    let (polygons, mut charts) = loop {
        let (p, c) = faces(&solids, &volumes, lo.y, luxel, until);
        let texels: usize = c.iter().map(|c| c.w * c.h).sum();
        if texels < 900_000 || luxel > 5000.0 { break (p, c); }
        luxel *= (texels as f32 / 850_000.0).sqrt().clamp(1.1, 4.0);
    };
    let height = pack(&mut charts, LIGHTMAP_WIDTH).max(1);
    let shaped = started.elapsed();
    let baker = Baker { fine: &fine, coarse: &coarse, light: env.light, lamps, ambient: env.ambient, until };
    let pixels = baker.lightmap(&charts, LIGHTMAP_WIDTH, height, luxel, |k| progress(200 + (k * 700.0) as usize));
    let volume = Volume::new(&baker, lo, hi + vec3(0.0, 40.0, 0.0));
    let baked = started.elapsed();

    let mut groups: Vec<MeshData> = (0..36).map(|_| MeshData::default()).collect();
    // Un controsoffitto e' tale solo da sotto: i bordi e il dorso sono cartongesso, senza lampade accese. Sotto un solaio di moquette, invece, c'e' l'intonaco.
    let shown = |p: &Polygon| match solids[p.solid].material { CEILING if p.normal.y > -0.7 => PLASTER, CARPET if p.normal.y < -0.7 => PLASTER, m => m };
    let owner: HashMap<*const Brush, usize> = panels.iter().enumerate().map(|(i, p)| (&map[p.brush] as *const Brush, i)).collect();
    let mut faces: Vec<Vec<Face>> = panels.iter().map(|_| vec![]).collect();
    let atlas = vec2(LIGHTMAP_WIDTH as f32, height as f32);
    let (loose, polygons): (Vec<&Polygon>, Vec<&Polygon>) = polygons.iter().partition(|p| p.points.len() == 4 && owner.contains_key(&(solids[p.solid].b as *const Brush)));
    for p in loose {
        let mut one = MeshData::default();
        emit(&mut one, p, &solids[p.solid], &charts[p.chart], atlas);
        faces[owner[&(solids[p.solid].b as *const Brush)]].push(([0, 1, 2, 3].map(|i| one.vertices[i]), p.normal));
    }
    for p in &polygons { emit(&mut groups[shown(p) - 1], p, &solids[p.solid], &charts[p.chart], atlas); }
    let mut meshes: Vec<(String, MeshData, bool, bool)> = groups.into_iter().zip(MATERIALS).filter(|g| !g.0.indices.is_empty()).map(|(data, name)| (format!("textures/{name}"), data, false, false)).collect();
    // Arredi fusi per materiale, con la luce nei vertici.
    let lit = parallel(props.len(), |i| {
        let p = &props[i];
        let m = p.matrix();
        let turn = |v: Vec3| m.transform_vector3(v).normalize_or_zero();
        models[p.name.as_str()].iter().map(|(name, data)| {
            let vertices: Vec<Vtx> = data.vertices.iter().enumerate().map(|(k, v)| {
                let (pos, normal) = (m.transform_point3(v.pos), turn(v.normal));
                let sun = if normal.dot(env.light.sun_dir) <= 0.0 { 0.0 } else if baker.late() { 1.0 } else { baker.sun(pos + normal * 1.5, Vec3::ZERO, Vec3::ZERO, 0.0, 2, k) };
                let a = volume.at(pos + normal * 26.0);
                let c = [sun, a.x, a.y, a.z].map(|x| (x.clamp(0.0, 1.0).sqrt() * 255.0) as u8);
                Vtx { pos, normal, tangent: turn(v.tangent.truncate()).extend(v.tangent.w), color: c, uv2: Vec2::ZERO, uv: v.uv }
            }).collect();
            // La matrice specchia: si inverte il verso dei triangoli (quello della normal map torna giusto cosi').
            (name.as_str(), MeshData { vertices, indices: data.indices.chunks_exact(3).flat_map(|t| [t[0], t[2], t[1]]).collect() })
        }).collect::<Vec<_>>()
    });
    // Divisi anche per zona della mappa: si disegnano solo quelle in vista.
    let mut merged: std::collections::BTreeMap<(&str, [i32; 2], bool), MeshData> = Default::default();
    for (prop, (name, data)) in lit.into_iter().enumerate().flat_map(|(i, l)| l.into_iter().map(move |x| (i, x))) {
        let zone = (props[prop].pos / 1100.0).round().as_ivec3();
        let tall = models[props[prop].name.as_str()].iter().flat_map(|m| &m.1.vertices).fold(0.0f32, |a, v| a.max(v.pos.y).max(v.pos.x.abs() * 2.0));
        let group = merged.entry((name, [zone.x, zone.z], tall < 50.0)).or_default();
        let first = group.vertices.len() as u32;
        group.vertices.extend(data.vertices);
        group.indices.extend(data.indices.iter().map(|i| i + first));
    }
    meshes.extend(merged.into_iter().map(|((name, _, small), data)| (name.to_string(), data, true, small)));
    drop(baker);
    if std::env::args().any(|a| a == "--foto") {
        println!("mondo: {} solidi, {} arredi, {} triangoli, {} disegni, lightmap {}x{height} a {luxel:.1} unita'", solids.len(), props.len(), meshes.iter().map(|m| m.1.indices.len() / 3).sum::<usize>(), meshes.len() + 1, LIGHTMAP_WIDTH);
        println!("tempi: preparazione {:?}, facce {:?}, luce {:?}, totale {:?}", prepared, shaped - prepared, baked - shaped, started.elapsed());
    }
    progress(1000);
    Baked { extra: vec![], raw: 0.0, width: LIGHTMAP_WIDTH, panels, faces, images, names, meshes, lightmap: pixels, height, light: env.light, sky: env.sky, fine, volume }
}

/// Mappa privata: forme e luce sono gia' nel suo file.
fn bake_private(map: &[Brush], name: &str) -> Baked {
    let env = environment("giorno");
    let Some(mut s) = crate::privata::scenery(name) else {
        // file mancante o rovinato: il menu lo dice prima, qui basta non fermarsi
        return Baked { extra: vec![], raw: 0.0, width: 1, panels: vec![], faces: vec![], images: vec![], names: vec![], meshes: vec![], lightmap: vec![255; 4], height: 1, light: env.light, sky: env.sky,
            fine: Bvh::new(vec![]), volume: Volume::ready(Vec3::ZERO, 1.0, IVec3::ONE, vec![Vec3::X]) };
    };
    progress(300);
    let stem = name.split(':').next().unwrap_or(name);
    let names: Vec<String> = (0..s.images.len()).map(|i| format!("textures/{stem}/{i}")).collect();
    let images = parallel(s.images.len(), |i| gfx::picture(&s.images[i], true)).into_iter().enumerate().filter_map(|(i, p)| Some((format!("{}_a", names[i]), p?))).collect();
    progress(700);
    let extra = std::mem::take(&mut s.pieces).into_iter().map(|p| {
        let vertices = p.points.iter().map(|v| Vtx { pos: v.pos, uv: v.uv, normal: v.normal, tangent: v.normal.any_orthonormal_vector().extend(1.0), color: v.color, uv2: v.light }).collect();
        (p.image, [p.blend, p.loose, p.cut, p.small], MeshData { vertices, indices: p.index })
    }).collect();
    progress(850);
    let fine = Bvh::new(map.iter().filter_map(|b| b.soup.as_ref()).flat_map(|s| (0..s.len()).filter(|&i| !s.clip(i)).map(|i| Prim::triangle(s.triangle(i), 1.0))).collect());
    // Il colore del sole del file va da 0 a 1 in sRGB; la forza e' portata a quella delle mappe del gioco.
    let sun = s.sun.clamp(Vec3::ZERO, Vec3::ONE);
    // Ogni mappa e' fatta per un'esposizione diversa: si regola l'ambiente perche' le zone in ombra siano sempre leggibili.
    let mut seen: Vec<f32> = s.lightmap.2.chunks_exact(4).step_by(41).map(|c| [c[1], c[2], c[3]].map(|x| (x as f32 / 255.0).powi(2))).map(|c| c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15).filter(|v| *v > 0.002).collect();
    seen.sort_by(f32::total_cmp);
    let level = if seen.is_empty() { 0.15 } else { (seen[seen.len() / 4] * seen[seen.len() / 2]).sqrt() };
    let ambient = (SHADE / level).clamp(0.6, 9.0);
    let light = Light { sun_dir: s.to_sun, sun: Vec3::new(sun.x.powf(1.6), sun.y.powf(1.6), sun.z.powf(1.6)) * SUN * (s.power > 0.0) as u8 as f32, sky: Vec3::splat(ambient), ground: Vec3::splat(ambient * 0.8), ..env.light };
    // Attori e armi: la luce ambiente si riduce a quanta ce n'e'.
    let cells = s.cells.iter().map(|c| vec3((c.dot(vec3(0.3, 0.55, 0.15)) * 1.15).min(1.0), 0.0, 0.0)).collect();
    progress(1000);
    Baked { extra, raw: ambient, width: s.lightmap.0, height: s.lightmap.1, lightmap: s.lightmap.2, panels: vec![], faces: vec![], images, names, meshes: vec![], light, sky: env.sky, fine, volume: Volume::ready(s.origin, s.cell, s.n, cells) }
}
/// Mappe private: forza del sole e luce media delle zone in ombra.
const SUN: f32 = 2.9;
const SHADE: f32 = 0.27;

fn part(data: &MeshData, material: Material, small: bool) -> Part {
    let (min, max) = data.vertices.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), v| (a.min(v.pos), b.max(v.pos)));
    Part { mesh: gfx::Mesh::new(data), material, min, max, small }
}

/// Manda alla scheda video quello che `bake` ha preparato.
fn upload(b: Baked, text: String) -> World {
    gfx::release("textures/", &b.names);
    for (name, picture) in &b.images { gfx::keep(name, picture); }
    let lightmap = gfx::upload_lightmap(b.width, b.height, &b.lightmap);
    let (mut parts, mut glass) = (vec![], vec![]);
    let mut skins = ["textures/vetro", "textures/cartongesso"].map(Material::load);
    for m in &mut skins { m.lightmap = lightmap; }
    skins[0].tint.w = 0.34;
    skins[1].tint = vec4(1.0, 0.90, 0.74, 1.0); // i tramezzi che si bucano sono color sabbia: si riconoscono
    for (name, data, prop, small) in &b.meshes {
        let mut material = Material::load(name);
        if *prop { material.baked = true; } else { material.lightmap = lightmap; }
        if name.ends_with("controsoffitto") { (material.glow, material.tint) = (-3.2, vec4(1.7, 1.7, 1.65, 1.0)); } // pannelli chiari anche visti da sotto
        material.vary = !*prop && ["terra", "sabbia", "ghiaia", "erba", "neve", "ghiaccio", "roccia", "asfalto", "moquette", "segnaletica_gialla"].iter().any(|n| name.ends_with(n));
        if name.ends_with("/roccia") { material.tint = vec4(1.4, 1.4, 1.4, 1.0); }
        if name.ends_with("vetro") { material.tint.w = 0.34; glass.push(part(data, material, false)); continue; }
        parts.push(part(data, material, *small));
    }
    for (image, [blend, loose, cut, small], data) in &b.extra {
        let Some(name) = b.names.get(*image) else { continue };
        let material = Material { albedo: gfx::texture(&format!("{name}_a"), [170, 160, 145, 255]), rough: 0.86, metal: 0.0, cutoff: if *cut { 0.45 } else { 0.0 },
            baked: *loose, lightmap, raw: b.raw, ..Material::plain(Vec4::ONE) };
        if *blend { glass.push(part(data, material, false)) } else { parts.push(part(data, material, *small)) }
    }
    World { breakable: breakable(&b.panels, &b.faces), signature: walls::signature(&b.panels), faces: b.faces, skins, text, parts, glass, lightmap, light: b.light, sky: b.sky, fine: b.fine, volume: b.volume }
}

/// Numero fisso per ogni punto: i bordi dei buchi sono irregolari ma sempre uguali.
fn rough(p: Vec3) -> f32 { let q = p.dot(vec3(12.9898, 78.233, 37.719)).sin() * 43758.547; q - q.floor() }

/// Punto di una faccia, anche poco fuori, con le sue uv e la sua luce.
fn on_face(q: &[Vtx; 4], p: Vec3) -> Vtx {
    let (e, f, d) = (q[1].pos - q[0].pos, q[3].pos - q[0].pos, p - q[0].pos);
    let (s, t) = (d.dot(e) / e.length_squared().max(1e-6), d.dot(f) / f.length_squared().max(1e-6));
    let mix = |a: Vec2, b: Vec2, c: Vec2| a + (b - a) * s + (c - a) * t;
    let (cs, ct) = (s.clamp(0.0, 1.0), t.clamp(0.0, 1.0));
    let normal = q[0].normal.lerp(q[1].normal, cs).lerp(q[3].normal.lerp(q[2].normal, cs), ct).normalize_or_zero();
    Vtx { pos: p, uv: mix(q[0].uv, q[1].uv, q[3].uv), uv2: mix(q[0].uv2, q[1].uv2, q[3].uv2), normal, ..q[0] }
}

fn quad(out: &mut MeshData, mut v: [Vtx; 4], n: Vec3) {
    if (v[1].pos - v[0].pos).cross(v[2].pos - v[0].pos).dot(n) + (v[2].pos - v[0].pos).cross(v[3].pos - v[0].pos).dot(n) < 0.0 { v.reverse(); }
    let first = out.vertices.len() as u32;
    out.vertices.extend(v);
    out.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
}

/// Geometria di un pannello con i buchi e i bordi spezzati.
fn panel_mesh(p: &Panel, faces: &[Face], out: &mut MeshData) {
    let holes = p.holes();
    if holes.is_empty() { for (v, n) in faces { quad(out, *v, *n); } return; }
    let [thick, wide, tall] = p.axis;
    let point = |a: Vec2, depth: f32| { let mut q = Vec3::ZERO; (q[wide], q[tall], q[thick]) = (a.x, a.y, depth); q };
    let flat = |v: &[Vtx; 4], a: usize, b: usize| v.iter().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(l, h), q| { let q = vec2(q.pos[a], q.pos[b]); (l.min(q), h.max(q)) });
    for (v, n) in faces {
        if n[thick].abs() > 0.5 {
            for (a, b) in without(flat(v, wide, tall), &holes) {
                quad(out, [a, vec2(b.x, a.y), b, vec2(a.x, b.y)].map(|c| on_face(v, point(c, v[0].pos[thick]))), *n);
            }
        } else {
            // Costa del pannello: manca dove il buco arriva fino al bordo.
            let (edge, along) = if n[wide].abs() > 0.5 { (0, tall) } else { (1, wide) };
            let k = v[0].pos[[wide, tall][edge]];
            let cut: Vec<(Vec2, Vec2)> = holes.iter().filter(|h| h.0[edge] < k + 0.3 && h.1[edge] > k - 0.3).map(|h| (vec2(h.0[1 - edge], -1e6), vec2(h.1[1 - edge], 1e6))).collect();
            for (a, b) in without(flat(v, along, thick), &cut) {
                let at = |x: f32, y: f32| { let mut q = v[0].pos; (q[along], q[thick]) = (x, y); q };
                quad(out, [at(a.x, a.y), at(b.x, a.y), at(b.x, b.y), at(a.x, b.y)].map(|q| on_face(v, q)), *n);
            }
        }
    }
    let steps = if p.glass { 4 } else { 5 };
    for (a, b, inside) in p.edges() {
        let line: Vec<(Vec2, Vec2)> = (0..=steps).map(|i| {
            let base = a.lerp(b, i as f32 / steps as f32);
            let r = rough(point(base, 1.0));
            let depth = if p.glass { 0.4 + 7.5 * r * r * if i % 2 == 0 { 0.35 } else { 1.0 } } else { 0.3 + 3.6 * r };
            (base, base + inside * depth)
        }).collect();
        let n = point(inside, 0.0);
        let middle = a.lerp(b, 0.5) - inside * 0.4;
        // La faccia che continua oltre il bordo del buco, davanti e dietro: da li' vengono uv e luce.
        let side = |s: f32| faces.iter().filter(|(_, n)| n[thick] * s > 0.5).min_by(|(x, _), (y, _)| {
            let far = |v: &[Vtx; 4]| { let (l, h) = flat(v, wide, tall); middle.distance(middle.clamp(l, h)) };
            far(x).total_cmp(&far(y))
        });
        let both = [side(-1.0), side(1.0)];
        for (v, n) in both.into_iter().flatten() {
            let depth = v[0].pos[thick];
            for w in line.windows(2) { quad(out, [w[0].0, w[1].0, w[1].1, w[0].1].map(|c| on_face(v, point(c, depth))), *n); }
        }
        let Some((lit, _)) = both.into_iter().flatten().next() else { continue };
        let along = point(b - a, 0.0).normalize_or_zero();
        for w in line.windows(2) {
            let core = |c: Vec2, depth: f32| {
                let v = on_face(lit, point(c, lit[0].pos[thick]));
                Vtx { pos: point(c, depth), normal: n, tangent: along.extend(1.0), uv: vec2(c.dot(b - a) / a.distance(b), depth) / 48.0, color: if p.glass { [255; 4] } else { [150, 138, 122, 255] }, ..v }
            };
            let (l, h) = (p.min[thick], p.max[thick]);
            quad(out, [core(w[0].1, l), core(w[1].1, l), core(w[1].1, h), core(w[0].1, h)], n);
        }
    }
}

/// Vetri e tramezzi in due mesh.
fn breakable(panels: &[Panel], faces: &[Vec<Face>]) -> [Option<gfx::Mesh>; 2] {
    [true, false].map(|glass| {
        let mut data = MeshData::default();
        for (p, f) in panels.iter().zip(faces).filter(|(p, _)| p.glass == glass) { panel_mesh(p, f, &mut data); }
        (!data.indices.is_empty()).then(|| gfx::Mesh::new(&data))
    })
}

/// Aggiorna i buchi, se qualcosa si e' rotto o e' tornato intero. Da chiamare prima di `draw`.
pub fn refresh(walls: &Walls) {
    WORLD.with(|w| if let Some(w) = w.borrow_mut().as_mut() {
        let now = walls.signature();
        if now == w.signature || walls.panels.len() != w.faces.len() { return; }
        w.breakable = breakable(&walls.panels, &w.faces);
        w.signature = now;
    });
}



/// Mappa in preparazione su un altro thread.
struct Job { text: String, result: std::sync::mpsc::Receiver<Baked> }
thread_local!(static JOB: RefCell<Option<Job>> = const { RefCell::new(None) });

/// Prepara il mondo senza bloccare la finestra. Vero quando si puo' disegnare; con `wait` aspetta.
pub fn load(map: &[Brush], text: &str, wait: bool) -> bool {
    if WORLD.with(|w| w.borrow().as_ref().is_some_and(|w| w.text == text)) { return true; }
    JOB.with(|job| {
        let mut job = job.borrow_mut();
        if job.as_ref().is_none_or(|j| j.text != text) {
            let (send, result) = std::sync::mpsc::channel();
            let (map, text, ready) = (map.to_vec(), text.to_string(), gfx::loaded());
            *job = Some(Job { text: text.clone(), result });
            std::thread::spawn(move || { let _ = send.send(bake(&map, &text, ready)); });
        }
        let result = &job.as_ref().unwrap().result;
        let done = if wait { result.recv().ok() } else {
            match result.try_recv() { Ok(b) => Some(b), Err(std::sync::mpsc::TryRecvError::Empty) => return false, Err(_) => None }
        };
        *job = None;
        // Le texture liberate nel frattempo da un'altra mappa si ricaricano da sole in `Material::load`.
        let baked = done.expect("preparazione della mappa");
        WORLD.with(|w| { let mut w = w.borrow_mut(); *w = None; *w = Some(upload(baked, text.into())); });
        true
    })
}

/// Quanto manca alla fine di `load`, 0..1.
pub fn loading() -> f32 { PROGRESS.load(std::sync::atomic::Ordering::Relaxed) as f32 / 1000.0 }

/// Disegna il mondo. `text` identifica la mappa e fa da chiave per la geometria in memoria.
pub fn draw(map: &[Brush], text: &str, eye: Vec3) {
    load(map, text, true);
    let near = [900.0, 1700.0, 3000.0][gfx::quality()];
    WORLD.with(|cell| {
        let slot = cell.borrow();
        let w = slot.as_ref().unwrap();
        let old = gfx::light();
        gfx::set_light(Light { flash: old.flash, flash_color: old.flash_color, local: w.volume.at(eye), ..w.light });
        gfx::submit(w.parts.iter().filter(|p| (!p.small || eye.distance(eye.clamp(p.min, p.max)) < near) && gfx::visible(p.min, p.max)).map(|p| (&p.mesh, &p.material)).chain(w.breakable[1].as_ref().map(|m| (m, &w.skins[1]))), Mat4::IDENTITY, 1.0, false);
        gfx::sky(&w.sky, get_time() as f32);
    });
}

/// Vetri: da chiamare dopo attori e oggetti, che cosi' si vedono attraverso.
pub fn draw_glass() {
    WORLD.with(|w| if let Some(w) = w.borrow().as_ref().filter(|w| !w.glass.is_empty() || w.breakable[0].is_some()) { gfx::submit(w.glass.iter().filter(|p| gfx::visible(p.min, p.max)).map(|p| (&p.mesh, &p.material)).chain(w.breakable[0].as_ref().map(|m| (m, &w.skins[0]))), Mat4::IDENTITY, 1.0, true); });
}

/// Quanto sole arriva in un punto (0 ombra, 1 sole, valori intermedi sul confine): per attori, armi e
/// oggetti. Imposta anche la luce ambiente di quel punto per i `gfx::draw` che seguono, quindi va
/// chiamata subito prima di disegnare l'oggetto.
pub fn sun_at(p: Vec3, _map: &[Brush]) -> f32 {
    WORLD.with(|w| {
        let w = w.borrow();
        let Some(w) = w.as_ref() else { return 1.0 };
        let mut light = gfx::light();
        light.local = w.volume.at(p);
        gfx::set_light(light);
        let (a, b) = light.sun_dir.any_orthonormal_pair();
        [(0.0, 0.0), (9.0, 4.0), (-4.0, 9.0), (-9.0, -4.0), (4.0, -9.0), (14.0, -10.0), (-14.0, 10.0), (10.0, 14.0), (-10.0, -14.0)].iter()
            .map(|(x, y)| w.fine.light(p + a * *x + b * *y, light.sun_dir, 16000.0)).sum::<f32>() / 9.0
    })
}

/// Ombra a terra di un personaggio: macchia di contatto sotto i piedi e, al sole, una sagoma allungata.
/// `floor` e' il punto del pavimento sotto i piedi, `height` quanto i piedi ne sono staccati.
pub fn shadow(floor: Vec3, height: f32) {
    thread_local!(static BLOB: ManuallyDrop<RefCell<Option<Texture2D>>> = const { ManuallyDrop::new(RefCell::new(None)) });
    let blob = BLOB.with(|b| b.borrow_mut().get_or_insert_with(|| {
        let n = 64;
        let mut img = Image::gen_image_color(n, n, BLACK);
        for y in 0..n as u32 { for x in 0..n as u32 {
            let d = (vec2(x as f32 + 0.5, y as f32 + 0.5) / 32.0 - 1.0).length();
            let a = (1.0 - d).clamp(0.0, 1.0);
            img.set_pixel(x, y, Color::new(0.0, 0.0, 0.0, a * a * (3.0 - 2.0 * a)));
        } }
        Texture2D::from_image(&img)
    }).clone());
    let near = 1.0 / (1.0 + height / 60.0);
    let quad = |center: Vec3, along: Vec3, side: Vec3, alpha: f32| {
        let vertices = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| Vertex::new2(center + along * x + side * y, vec2(x, y) * 0.5 + 0.5, Color::new(0.03, 0.03, 0.04, alpha))).to_vec();
        draw_mesh(&Mesh { vertices, indices: vec![0, 1, 2, 0, 2, 3], texture: Some(blob.clone()) });
    };
    quad(floor + Vec3::Y * 0.35, Vec3::X * (24.0 + height * 0.1), Vec3::Z * (24.0 + height * 0.1), 0.62 * near);
    let sun = sun_at(floor + Vec3::Y * 24.0, &[]);
    let l = gfx::light();
    let strength = (l.sun.x / (l.sun.x + l.sky.x * 3.0)) * sun * near;
    if strength < 0.05 { return; }
    let flat = vec3(-l.sun_dir.x, 0.0, -l.sun_dir.z);
    let mut reach = (56.0 * flat.length() / l.sun_dir.y).min(80.0);
    let dir = flat.normalize_or_zero();
    let base = floor + dir * (height * flat.length() / l.sun_dir.y).min(200.0);
    // Oltre il bordo di una piattaforma o contro un muro l'ombra si accorcia.
    WORLD.with(|w| if let Some(w) = w.borrow().as_ref() {
        for _ in 0..3 {
            let tip = base + dir * reach;
            if w.fine.light(tip + Vec3::Y * 6.0, vec3(0.001, -1.0, 0.001), 12.0) < 0.5 && w.fine.light(base + Vec3::Y * 6.0, (dir + vec3(0.0, 1e-3, 0.0)).normalize(), reach) > 0.5 { return; }
            reach *= 0.55;
        }
    });
    quad(base + dir * reach * 0.5 + Vec3::Y * 0.6, dir * (reach * 0.5 + 16.0), dir.cross(Vec3::Y) * 19.0, 0.75 * strength);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 330 solai attraversati da una griglia di muri: senza limiti nascono decine di milioni di rettangoli.
    #[test]
    fn una_mappa_malevola_non_esaurisce_memoria_e_tempo() {
        let text = "v;s 0 0;b -200 0 -200 400 .1 400 1;x 329 0 1 0;b -200 -1 -199 400 400 .5 1;x 299 0 0 1.3;b -199 -1 -200 .5 400 400 1;x 299 1.3 0 0";
        assert!(maps::validate(text));
        let (map, ..) = maps::parse(text);
        let started = Instant::now();
        let solids: Vec<Solid> = map.iter().map(|b| Solid { b, material: 1 }).collect();
        let volumes = Bvh::new(map.iter().map(|b| Prim { min: b.min, max: b.max, shape: Shape::Box, albedo: 0.3, glow: 0.0, opacity: 1.0 }).collect());
        let (polygons, mut charts) = faces(&solids, &volumes, -100.0, 5000.0, started + Duration::from_secs(5));
        assert!(polygons.len() < MAX_RECTS * 9 + 60_000, "{}", polygons.len());
        assert!(pack(&mut charts, LIGHTMAP_WIDTH) < 8192);
        assert!(started.elapsed().as_secs() < 60);
    }
}
