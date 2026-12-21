//! Mappe testuali, in blocchi da 32 unità: "b|r x y z largh alt prof", "s x z" (spawn).
use crate::physics::Brush;
use macroquad::prelude::*;

pub const BUILTIN: [(&str, &str); 20] = [
    ("Palestra (surf)", "v;b -52 -14 -40 104 1 80;b -53 -14 -40 1 32 80;b 52 -14 -40 1 32 80;b -52 -14 -41 104 32 1;b -52 -14 40 104 32 1;r -48 0 -30 96 14 8;r -48 0 -10 96 14 8;r -48 0 10 96 14 8;r -48 0 30 96 14 8;s -42 15 -29;s 42 15 -9;s -42 15 11;s 42 15 31"),
    ("Bastione", "z 22;b -5 0 -5 10 3 10;b -5 0 -9 10 1 2;b -5 0 -7 10 2 2;b -16 0 -14 3 2 2;b 10 0 -16 4 2 2;b -20 0 -6 2 3 8;b 14 0 -8 2 2 6;b -5 0 -5 10 3 10;b -5 0 7 10 1 2;b -5 0 5 10 2 2;b 13 0 12 3 2 2;b -14 0 14 4 2 2;b 18 0 -2 2 3 8;b -16 0 2 2 2 6;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Anello", "z 22;b -4 0 -4 8 6 8;b -12 0 -14 10 4 2;b 2 0 -14 10 4 2;b -16 0 -8 2 4 6;b 8 0 -9 3 2 2;b -4 0 -4 8 6 8;b 2 0 12 10 4 2;b -12 0 12 10 4 2;b 14 0 2 2 4 6;b -11 0 7 3 2 2;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Quattro Torri", "z 22;b 10 0 -20 6 5 6;b 2 0 -20 2 1 6;b 4 0 -20 2 2 6;b 6 0 -20 2 3 6;b 8 0 -20 2 4 6;b -20 0 -10 4 4 4;b -4 0 -12 8 2 2;b -8 0 -18 3 2 2;b -16 0 14 6 5 6;b -4 0 14 2 1 6;b -6 0 14 2 2 6;b -8 0 14 2 3 6;b -10 0 14 2 4 6;b 16 0 6 4 4 4;b -4 0 10 8 2 2;b 5 0 16 3 2 2;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Trincee", "z 22;b -20 0 -16 16 3 2;b 2 0 -12 18 3 2;b -10 0 -6 12 2 2;b -18 0 -4 3 2 3;b 10 0 -18 3 2 3;b 4 0 14 16 3 2;b -20 0 10 18 3 2;b -2 0 4 12 2 2;b 15 0 1 3 2 3;b -13 0 15 3 2 3;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Fonderia", "z 22;b -14 0 -14 2 5 12;b -4 0 -8 8 3 2;b 8 0 -18 4 4 4;b 12 0 -6 6 3 2;b -18 0 -4 6 3 4;b -10 0 -4 2 1 4;b -12 0 -4 2 2 4;b 12 0 2 2 5 12;b -4 0 6 8 3 2;b -12 0 14 4 4 4;b -18 0 4 6 3 2;b 12 0 0 6 3 4;b 8 0 0 2 1 4;b 10 0 0 2 2 4;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Acquedotto", "z 22;b -12 0 -18 2 5 14;b 6 0 -12 2 5 12;b -6 0 -4 12 2 2;b 14 0 -18 4 3 3;b -20 0 -8 3 2 3;b 10 0 4 2 5 14;b -8 0 0 2 5 12;b -6 0 2 12 2 2;b -18 0 15 4 3 3;b 17 0 5 3 2 3;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Bazar", "z 22;b -18 0 -16 6 3 4;b -8 0 -18 4 3 6;b 2 0 -14 6 3 4;b 12 0 -18 6 3 4;b -14 0 -8 4 2 4;b 8 0 -6 6 2 3;b 12 0 12 6 3 4;b 4 0 12 4 3 6;b -8 0 10 6 3 4;b -18 0 14 6 3 4;b 10 0 4 4 2 4;b -14 0 3 6 2 3;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Cantiere", "z 22;b -14 0 -16 1 6 10;b -14 0 -16 10 6 1;b 8 0 -14 8 4 6;b 2 0 -14 2 1 6;b 4 0 -14 2 2 6;b 6 0 -14 2 3 6;b -4 0 -8 3 3 3;b 12 0 -4 6 2 2;b 13 0 6 1 6 10;b 4 0 15 10 6 1;b -16 0 8 8 4 6;b -4 0 8 2 1 6;b -6 0 8 2 2 6;b -8 0 8 2 3 6;b 1 0 5 3 3 3;b -18 0 2 6 2 2;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Ghiacciaia", "z 22;b -10 0 -16 6 6 6;b 8 0 -8 4 5 4;b -20 0 -4 10 3 2;b -2 0 -4 4 2 2;b 14 0 -18 3 2 3;b 4 0 10 6 6 6;b -12 0 4 4 5 4;b 10 0 2 10 3 2;b -2 0 2 4 2 2;b -17 0 15 3 2 3;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Dogana", "z 22;b -12 0 -22 2 4 12;b 10 0 -22 2 4 12;b -6 0 -12 4 3 2;b 2 0 -12 4 3 2;b -18 0 -8 4 3 3;b 14 0 -8 4 3 3;b 10 0 10 2 4 12;b -12 0 10 2 4 12;b 2 0 10 4 3 2;b -6 0 10 4 3 2;b 14 0 5 4 3 3;b -18 0 5 4 3 3;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Osservatorio", "z 22;b -5 0 -5 10 5 6;b -5 0 -13 10 1 2;b -5 0 -11 10 2 2;b -5 0 -9 10 3 2;b -5 0 -7 10 4 2;b -16 0 -14 4 5 5;b 12 0 -14 4 5 5;b -18 0 -4 3 2 3;b 8 0 -10 6 2 2;b -5 0 -1 10 5 6;b -5 0 11 10 1 2;b -5 0 9 10 2 2;b -5 0 7 10 3 2;b -5 0 5 10 4 2;b 12 0 9 4 5 5;b -16 0 9 4 5 5;b 15 0 1 3 2 3;b -14 0 8 6 2 2;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Cisterna", "z 22;b -14 0 -14 10 4 2;b 4 0 -14 10 4 2;b -14 0 -12 2 4 8;b 12 0 -12 2 4 8;b -5 0 -8 10 2 2;b -2 0 -18 4 3 3;b 4 0 12 10 4 2;b -14 0 12 10 4 2;b 12 0 4 2 4 8;b -14 0 4 2 4 8;b -5 0 6 10 2 2;b -2 0 15 4 3 3;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Scalo Merci", "z 22;b -18 0 -18 3 3 10;b -10 0 -16 3 2 8;b -2 0 -18 3 3 10;b 6 0 -14 3 2 8;b 14 0 -18 3 3 10;b -14 0 -4 10 2 2;b 15 0 8 3 3 10;b 7 0 8 3 2 8;b -1 0 8 3 3 10;b -9 0 6 3 2 8;b -17 0 8 3 3 10;b 4 0 2 10 2 2;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Monastero", "z 22;b -14 0 -14 10 5 2;b 4 0 -14 10 5 2;b -14 0 -12 2 5 6;b 12 0 -12 2 5 6;b -3 0 -19 6 2 2;b -3 0 -4 6 2 3;b -3 0 -6 6 1 2;b 4 0 12 10 5 2;b -14 0 12 10 5 2;b 12 0 6 2 5 6;b -14 0 6 2 5 6;b -3 0 17 6 2 2;b -3 0 1 6 2 3;b -3 0 4 6 1 2;s -19 -19;s 19 19;s -19 19;s 19 -19;s 0 -20;s 0 20"),
    ("Isole (vuoto)", "v;b -8 -1 -8 16 1 16;b -34 -1 -34 12 1 12;b 22 -1 -34 12 1 12;b -34 -1 22 12 1 12;b 22 -1 22 12 1 12;j -24 0 -24 -3 0 -3;j -7 0 -7 -28 0 -28;s -30 -30;j -24 0 24 -3 0 3;j -7 0 7 -28 0 28;s -30 30;j 24 0 -24 3 0 -3;j 7 0 -7 28 0 -28;s 30 -30;j 24 0 24 3 0 3;j 7 0 7 28 0 28;s 30 30"),
    ("Ponte Rotto (vuoto)", "v;b -38 -1 -10 16 1 20;b 22 -1 -10 16 1 20;b -6 -1 -2 12 1 4;b -6 -1 -24 12 1 10;b -6 -1 14 12 1 10;j -24 0 -6 -2 0 -22;j -24 0 6 -2 0 22;j -4 0 -16 -28 0 -4;j -4 0 16 -28 0 4;s -32 -6;s -32 6;s -28 0;j 24 0 -6 2 0 -22;j 24 0 6 2 0 22;j 4 0 -16 28 0 -4;j 4 0 16 28 0 4;s 32 -6;s 32 6;s 28 0"),
    ("Scivolo (surf)", "v;b -48 -14 -30 96 1 60;b -49 -14 -30 1 30 60;b 48 -14 -30 1 30 60;b -48 -14 -31 96 30 1;b -48 -14 30 96 30 1;r -40 0 -20 80 14 8;r -40 0 4 80 14 8;s -34 15 -19;s 34 15 5"),
    ("Distretto (competitiva)", "v;b -54 -1 -54 108 1 108;b -55 0 -54 1 16 108;b 54 0 -54 1 16 108;b -54 0 -55 108 16 1;b -54 0 54 108 16 1;b -42 0 -42 18 4 2;b 24 0 -42 18 4 2;b -42 0 40 18 4 2;b 24 0 40 18 4 2;b -26 0 -28 2 6 18;b 24 0 -28 2 6 18;b -26 0 10 2 6 18;b 24 0 10 2 6 18;b -16 0 -12 10 5 3;b 6 0 9 10 5 3;b -8 0 -34 16 3 2;b -8 0 32 16 3 2;b -40 0 -8 8 3 4;b 32 0 4 8 3 4;b -44 0 -44 12 2 12;b 32 0 32 12 2 12;b -2 0 -2 4 2 4;s -46 0 0;s -46 0 8;s -46 0 -8;s 46 0 0;s 46 0 8;s 46 0 -8"),
    ("Terminale (competitiva)", "v;b -54 -1 -54 108 1 108;b -55 0 -54 1 16 108;b 54 0 -54 1 16 108;b -54 0 -55 108 16 1;b -54 0 54 108 16 1;b -38 0 -38 28 5 3;b 10 0 -38 28 5 3;b -38 0 35 28 5 3;b 10 0 35 28 5 3;b -30 0 -30 3 7 22;b 27 0 -30 3 7 22;b -30 0 8 3 7 22;b 27 0 8 3 7 22;b -12 0 -18 24 4 4;b -12 0 14 24 4 4;b -4 0 -6 8 8 12;b -44 0 -12 10 3 8;b 34 0 4 10 3 8;b -42 0 28 8 3 5;b 34 0 -30 8 3 5;s -46 0 0;s -46 0 10;s -46 0 -10;s 46 0 0;s 46 0 10;s 46 0 -10"),
];

/// Valida una mappa ricevuta dalla rete prima di passarla al parser.
/// Rifiuta input enormi, token sconosciuti, numeri non finiti e record malformati.
pub fn validate(text: &str) -> bool {
    if text.is_empty() || text.len() > 15_000 || !text.is_ascii() { return false; }
    let mut count = 0usize;
    for item in text.split(';') {
        if item.trim().is_empty() { continue; }
        count += 1;
        if count > 300 { return false; }
        let mut parts = item.split_whitespace();
        let Some(kind) = parts.next() else { return false; };
        if kind == "o" {
            let Some(path) = parts.next() else { return false; };
            let values: Vec<f32> = match parts.map(|part| part.parse::<f32>()).collect::<Result<Vec<_>, _>>() { Ok(v) => v, Err(_) => return false };
            if values.len() != 6 || !path.starts_with("assets/objects/") || !path.ends_with(".obj") || path.contains("..") || !values.iter().all(|v| v.is_finite() && v.abs() <= 112.0) { return false; }
            continue;
        }
        let values: Vec<f32> = match parts.map(|part| part.parse::<f32>()).collect::<Result<Vec<_>, _>>() {
            Ok(v) => v,
            Err(_) => return false,
        };
        if !values.iter().all(|v| v.is_finite() && v.abs() <= 112.0) { return false; }
        let valid_count = match kind {
            "v" => values.is_empty(),
            "z" => values.len() == 1,
            "b" | "r" | "q" => values.len() == 6 || values.len() == 7,
            "s" => values.len() == 2 || values.len() == 3,
            "j" => values.len() == 6,
            _ => false,
        };
        if !valid_count { return false; }
    }
    count > 0
}

/// Mezza larghezza dell'arena in unità da 32 (token "z N", altrimenti 56).
pub fn half(text: &str) -> f32 {
    text.split(';').find_map(|i| i.trim().strip_prefix("z ").and_then(|v| v.trim().parse::<f32>().ok())).map_or(56.0, |v| v.clamp(12.0, 56.0))
}

fn add_obj(path: &str, origin: Vec3, scale: Vec3, map: &mut Vec<Brush>) {
    if !path.starts_with("assets/objects/") || !path.ends_with(".obj") || path.contains("..") { return; }
    let Ok(source) = std::fs::read_to_string(path) else { return; };
    if source.len() > 2_000_000 { return; }
    let mut vertices = Vec::<Vec3>::new();
    let mut faces = Vec::<Vec<usize>>::new();
    for line in source.lines().take(100_000) {
        let mut fields = line.split_whitespace();
        match fields.next() {
            Some("v") => {
                let v: Vec<f32> = fields.take(3).filter_map(|x| x.parse().ok()).collect();
                if v.len() == 3 && v.iter().all(|x| x.is_finite() && x.abs() < 100_000.0) && vertices.len() < 50_000 {
                    vertices.push(origin + vec3(v[0] * scale.x, v[1] * scale.y, v[2] * scale.z) * 32.0);
                }
            }
            Some("f") => {
                let ids: Vec<usize> = fields.filter_map(|x| x.split('/').next()?.parse::<usize>().ok()).filter(|x| *x > 0 && *x <= vertices.len()).map(|x| x - 1).collect();
                if ids.len() >= 3 && faces.len() < 20_000 { faces.push(ids); }
            }
            _ => {}
        }
    }
    let mut mesh = Vec::<Vec3>::new();
    for face in faces {
        for j in 1..face.len()-1 {
            if mesh.len() + 3 > 30_000 { break; }
            mesh.extend([vertices[face[0]], vertices[face[j]], vertices[face[j+1]]]);
        }
        if mesh.len() + 3 > 30_000 { break; }
    }
    if mesh.is_empty() { return; }
    let min = vec3(mesh.iter().map(|v| v.x).fold(f32::INFINITY, f32::min), mesh.iter().map(|v| v.y).fold(f32::INFINITY, f32::min), mesh.iter().map(|v| v.z).fold(f32::INFINITY, f32::min)) - vec3(0.5, 0.5, 0.5);
    let max = vec3(mesh.iter().map(|v| v.x).fold(f32::NEG_INFINITY, f32::max), mesh.iter().map(|v| v.y).fold(f32::NEG_INFINITY, f32::max), mesh.iter().map(|v| v.z).fold(f32::NEG_INFINITY, f32::max)) + vec3(0.5, 0.5, 0.5);
    let mut brush = Brush::block(min, max);
    brush.mesh = mesh;
    map.push(brush);
}

pub fn parse(text: &str) -> (Vec<Brush>, Vec<Vec3>, Vec<(Vec3, Vec3)>) {
    let mut pads = vec![];
    let block = |x: f32, y: f32, z: f32, w: f32, h: f32, d: f32| Brush::block(vec3(x, y, z) * 32.0, vec3(x + w, y + h, z + d) * 32.0);
    let e = half(text);
    let mut map = vec![block(-e, -1.0, -e, 2.0 * e, 1.0, 2.0 * e), block(-e - 1.0, 0.0, -e, 1.0, 16.0, 2.0 * e),
        block(e, 0.0, -e, 1.0, 16.0, 2.0 * e), block(-e, 0.0, -e - 1.0, 2.0 * e, 16.0, 1.0), block(-e, 0.0, e, 2.0 * e, 16.0, 1.0)];
    let mut spawns = vec![];
    if text.starts_with("v;") {
        map.clear(); // mappa sospesa: niente pavimento né muri
    }
    for item in text.split(';').take(300) {
        let mut it = item.split_whitespace();
        let kind = it.next();
        let n: Vec<f32> = it.filter_map(|v| v.parse::<f32>().ok()).collect();
        match (kind, n.as_slice()) {
            // Le coordinate hanno un limite, ma larghezza/altezza/profondità
            // sono dimensioni: non vanno troncate allo stesso limite delle coordinate.
            (Some("b"), &[x, y, z, w, h, d]) => map.push(block(
                x.clamp(-56.0, 56.0), y.clamp(-56.0, 56.0), z.clamp(-56.0, 56.0),
                w.clamp(0.0, 112.0), h.clamp(0.0, 112.0), d.clamp(0.0, 112.0))),
            (Some("b"), &[x, y, z, w, h, d, material]) => {
                let mut b = block(x.clamp(-56.0, 56.0), y.clamp(-56.0, 56.0), z.clamp(-56.0, 56.0),
                    w.clamp(0.0, 112.0), h.clamp(0.0, 112.0), d.clamp(0.0, 112.0));
                b.material = material.clamp(0.0, 8.0) as usize;
                map.push(b);
            },
            (Some("r"), &[x, y, z, w, h, d]) | (Some("r"), &[x, y, z, w, h, d, _]) => {
                let b = block(x.clamp(-56.0, 56.0), y.clamp(-56.0, 56.0), z.clamp(-56.0, 56.0),
                    w.clamp(0.0, 112.0), h.clamp(0.0, 112.0), d.clamp(0.0, 112.0));
                let mut ramp = Brush::ramp(b.min, b.max);
                if let Some(material) = n.get(6) { ramp.material = material.clamp(0.0, 8.0) as usize; }
                map.push(ramp);
            }
            (Some("q"), &[x, y, z, w, h, d]) | (Some("q"), &[x, y, z, w, h, d, _]) => {
                let b = block(x.clamp(-56.0, 56.0), y.clamp(-56.0, 56.0), z.clamp(-56.0, 56.0),
                    w.clamp(0.0, 112.0), h.clamp(0.0, 112.0), d.clamp(0.0, 112.0));
                let mut ramp = Brush::ramp_x(b.min, b.max);
                if let Some(material) = n.get(6) { ramp.material = material.clamp(0.0, 8.0) as usize; }
                map.push(ramp);
            }
            (Some("s"), &[x, z]) => spawns.push(vec3(x.clamp(-56.0, 56.0) * 32.0, 1.0, z.clamp(-56.0, 56.0) * 32.0)),
            (Some("s"), &[x, y, z]) => spawns.push(vec3(x.clamp(-56.0, 56.0) * 32.0, y.clamp(-56.0, 56.0) * 32.0 + 1.0, z.clamp(-56.0, 56.0) * 32.0)),
            // booster: x y z del punto di partenza, x y z di arrivo
            (Some("o"), _) => {
                let mut fields = item.split_whitespace(); let _ = fields.next();
                if let (Some(path), Some(x), Some(y), Some(z), Some(sx), Some(sy), Some(sz)) = (fields.next(), fields.next(), fields.next(), fields.next(), fields.next(), fields.next(), fields.next()) {
                    if let (Ok(x), Ok(y), Ok(z), Ok(sx), Ok(sy), Ok(sz)) = (x.parse::<f32>(), y.parse::<f32>(), z.parse::<f32>(), sx.parse::<f32>(), sy.parse::<f32>(), sz.parse::<f32>()) {
                        add_obj(path, vec3(x, y, z) * 32.0, vec3(sx, sy, sz), &mut map);
                    }
                }
            }
            (Some("j"), &[x, y, z, tx, ty, tz]) => {
                let (from, to) = (
                    vec3(x.clamp(-56.0, 56.0), y.clamp(-56.0, 56.0), z.clamp(-56.0, 56.0)) * 32.0,
                    vec3(tx.clamp(-56.0, 56.0), ty.clamp(-56.0, 56.0), tz.clamp(-56.0, 56.0)) * 32.0
                );
                let time = (600.0 + (360000.0 - 1600.0 * (to.y - from.y)).max(0.0).sqrt()) / 800.0;
                let flat = (to - from) / time;
                pads.push((from, vec3(flat.x, 600.0, flat.z)));
            }
            _ => {}
        }
    }
    // Nessuno spawn esplicito: il gameplay sceglie i punti standard distribuiti,
    // invece di sovrapporre tutti gli attori al fallback centrale.
    (map, spawns, pads)
}

/// Categoria usata nei menu e nei sottomenu di selezione.
pub fn category(name: &str) -> &'static str {
    if name.starts_with("Custom ") { "Personalizzate" }
    else if name.contains("surf") || name.contains("Surf") { "Surf" }
    else if name.contains("competitiva") { "Competitiva" }
    else if name.contains("vuoto") { "Sandbox" }
    else { "Arena" }
}

/// Mappe integrate più quelle salvate dall'editor.
pub fn all() -> Vec<(String, String)> {
    let mut v: Vec<_> = BUILTIN.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect();
    for i in 1..=4 {
        if let Ok(t) = std::fs::read_to_string(format!("maps/custom{i}.map")) {
            v.push((format!("Custom {i}"), t));
        }
    }
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn validazione_mappa_rifiuta_input_malformati() {
        assert!(super::validate("v;b -54 0 -54 108 1 108;s 0 0"));
        assert!(!super::validate("b NaN 0 0 1 1 1"));
        assert!(!super::validate("b 0 0 0 1 1"));
        assert!(!super::validate("x 0 0 0"));
        assert!(!super::validate(&"a".repeat(15_001)));
    }

    #[test]
    fn obj_records_require_safe_relative_assets_and_six_transforms() {
        assert!(super::validate("v;o assets/objects/crate.obj 0 0 0 1 1 1"));
        assert!(!super::validate("v;o ../crate.obj 0 0 0 1 1 1"));
        assert!(!super::validate("v;o assets/objects/crate.obj 0 0 0 1 1"));
    }

    #[test]
    fn dimensioni_grandi_non_vengono_troncate() {
        let (map, _, _) = super::parse("v;b -54 0 -54 108 1 108");
        assert_eq!(map[0].max.x - map[0].min.x, 108.0 * 32.0);
        assert_eq!(map[0].max.z - map[0].min.z, 108.0 * 32.0);
    }

    #[test]
    fn rampe_x_e_materiali_sono_caricati() {
        let (map, _, _) = super::parse("v;q -4 0 -3 8 4 6 5;b 2 0 2 4 2 4 3");
        assert!(map[0].ramp);
        assert_eq!(map[0].ramp_axis, 1);
        assert_eq!(map[0].material, 5);
        assert_eq!(map[1].material, 3);
    }

    #[test]
    fn spawn_liberi() {
        for (name, text) in &super::BUILTIN[1..] {
            let (map, spawns, _) = super::parse(text);
            for p in spawns {
                let c = p + macroquad::math::vec3(0.0, 28.0, 0.0);
                let (f, _) = crate::physics::trace(c, c - macroquad::math::Vec3::Y, macroquad::math::vec3(16.0, 28.0, 16.0), &map);
                let inside = map.iter().any(|b| b.planes.iter().all(|(n, d)| n.dot(c) < d + n.abs().dot(macroquad::math::vec3(16.0, 27.0, 16.0))));
                assert!(!inside, "{name}: spawn bloccato {p} {f}");
            }
        }
    }
}
