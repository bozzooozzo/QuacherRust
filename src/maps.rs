//! Mappe testuali, in blocchi da 32 unità: "b|r x y z largh alt prof", "s x z" (spawn).
use crate::physics::Brush;
use macroquad::prelude::*;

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
    let relative = std::path::Path::new(path);
    if relative.is_absolute()
        || relative.components().any(|part| !matches!(part, std::path::Component::Normal(_)))
        || relative.extension().is_none_or(|ext| ext != "obj")
        || relative.components().next().is_none_or(|part| part.as_os_str() != "assets")
        || relative.components().nth(1).is_none_or(|part| part.as_os_str() != "objects")
        || relative.components().count() != 3
    { return; }
    let root = std::path::Path::new("assets/objects");
    let Ok(root) = std::fs::canonicalize(root) else { return; };
    let Ok(file) = std::fs::canonicalize(relative) else { return; };
    if !file.starts_with(&root) || !file.is_file() { return; }
    let Ok(metadata) = std::fs::metadata(&file) else { return; };
    if metadata.len() > 2_000_000 { return; }
    let Ok(source) = std::fs::read_to_string(&file) else { return; };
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
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("custom ") { "Custom" }
    else if lower.contains("surf") { "Surf" }
    else if lower.contains("competitive") { "Competitive" }
    else if lower.contains("sandbox") { "Sandbox" }
    else { "Arena" }
}

/// Loads external map assets at runtime. Adding a .map file to assets/maps
/// makes it available without recompiling the game.
pub fn all() -> Vec<(String, String)> {
    let mut maps = Vec::<(String, String)>::new();
    if let Ok(entries) = std::fs::read_dir("assets/maps") {
        let mut paths: Vec<_> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "map"))
            .filter(|path| !path.file_stem().and_then(|value| value.to_str()).is_some_and(|stem| stem.starts_with("_")))
            .collect();
        paths.sort();
        for path in paths {
            let Some(stem) = path.file_stem().and_then(|value| value.to_str()) else { continue; };
            let Ok(metadata) = std::fs::metadata(&path) else { continue; };
            if !metadata.is_file() || metadata.len() > 15_000 { continue; }
            let Ok(contents) = std::fs::read_to_string(&path) else { continue; };
            if !validate(&contents) { continue; }
            let name = stem.split('_').map(|part| {
                let mut chars = part.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            }).collect::<Vec<_>>().join(" ");
            maps.push((name, contents));
        }
    }
    // Preserve the existing editor's local custom-map slots during migration.
    for slot in 1..=4 {
        let path = format!("maps/custom{slot}.map");
        if std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= 15_000) {
          if let Ok(contents) = std::fs::read_to_string(&path) {
            if validate(&contents) {
                maps.push((format!("Custom {slot}"), contents));
            }
          }
        }
    }
    maps
}

#[cfg(test)]
mod tests {
    #[test]
    fn tutte_le_mappe_integrate_vengono_caricate_da_assets() {
        let maps = super::all();
        let builtins: Vec<_> = maps.iter().filter(|(name, _)| !name.starts_with("Custom ")).collect();
        assert_eq!(builtins.len(), 20, "expected all 20 external map files to load");
        for (name, contents) in builtins {
            assert!(super::validate(contents), "invalid external map: {name}");
            assert!(!contents.is_empty(), "empty external map: {name}");
        }
        assert_eq!(super::category("District Competitive"), "Competitive");
        assert_eq!(super::category("Islands Sandbox"), "Sandbox");
        assert_eq!(super::category("Training Surf"), "Surf");
    }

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
        let all_maps = super::all();
        for (name, text) in all_maps.iter().filter(|(name, _)| name != "Training Surf") {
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
