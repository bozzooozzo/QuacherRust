//! Mappe testuali, in blocchi da 32 unità: "b|r x y z largh alt prof", "s x z" (spawn).
use crate::physics::Brush;
use macroquad::prelude::*;

// Copia di assets/maps (.map e .obj) dentro l'eseguibile, generata da build.rs: l'aggiornamento
// automatico scarica solo quacher.exe, quindi le mappe devono stare li' dentro.
include!(concat!(env!("OUT_DIR"), "/maps_embedded.rs"));
pub const PRACTICE: &str = include_str!("../assets/maps/_default_practice.map");
/// Ordine nei menu; i file nuovi seguono in ordine alfabetico.
const ORDER: [&str; 25] = [
    "palestra-surf",
    "bastione",
    "anello",
    "quattro-torri",
    "trincee",
    "fonderia",
    "acquedotto",
    "bazar",
    "cantiere",
    "ghiacciaia",
    "dogana",
    "osservatorio",
    "cisterna",
    "scalo-merci",
    "monastero",
    "isole-vuoto",
    "ponte-rotto-vuoto",
    "scivolo-surf",
    "distretto-competitiva",
    "terminale-competitiva",
    "casa-cqb",
    "magazzino-cqb",
    "stazione-cqb",
    "uffici-cqb",
    "deposito-cqb",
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
        if !values.iter().all(|v| v.is_finite() && v.abs() <= 448.0) { return false; }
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
                x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0),
                w.clamp(0.0, 448.0), h.clamp(0.0, 448.0), d.clamp(0.0, 448.0))),
            (Some("b"), &[x, y, z, w, h, d, material]) => {
                let mut b = block(x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0),
                    w.clamp(0.0, 448.0), h.clamp(0.0, 448.0), d.clamp(0.0, 448.0));
                b.material = material.clamp(0.0, 9.0) as usize;
                map.push(b);
            },
            (Some("r"), &[x, y, z, w, h, d]) | (Some("r"), &[x, y, z, w, h, d, _]) => {
                let b = block(x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0),
                    w.clamp(0.0, 448.0), h.clamp(0.0, 448.0), d.clamp(0.0, 448.0));
                let mut ramp = Brush::ramp(b.min, b.max);
                if let Some(material) = n.get(6) { ramp.material = material.clamp(0.0, 9.0) as usize; }
                map.push(ramp);
            }
            (Some("q"), &[x, y, z, w, h, d]) | (Some("q"), &[x, y, z, w, h, d, _]) => {
                let b = block(x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0),
                    w.clamp(0.0, 448.0), h.clamp(0.0, 448.0), d.clamp(0.0, 448.0));
                let mut ramp = Brush::ramp_x(b.min, b.max);
                if let Some(material) = n.get(6) { ramp.material = material.clamp(0.0, 9.0) as usize; }
                map.push(ramp);
            }
            (Some("s"), &[x, z]) => spawns.push(vec3(x.clamp(-224.0, 224.0) * 32.0, 1.0, z.clamp(-224.0, 224.0) * 32.0)),
            (Some("s"), &[x, y, z]) => spawns.push(vec3(x.clamp(-224.0, 224.0) * 32.0, y.clamp(-224.0, 224.0) * 32.0 + 1.0, z.clamp(-224.0, 224.0) * 32.0)),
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
                    vec3(x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0)) * 32.0,
                    vec3(tx.clamp(-224.0, 224.0), ty.clamp(-224.0, 224.0), tz.clamp(-224.0, 224.0)) * 32.0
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
    if name.contains("(CQB)") { "CQB" }
    else if name.contains("surf") || name.contains("Surf") { "Surf" }
    else if name.contains("competitiva") { "Competitiva" }
    else if name.contains("vuoto") { "Sandbox" }
    else { "Arena" }
}

/// Inverso di `display_name`: il nome di una mappa torna il nome del suo file.
#[cfg(test)]
fn map_slug(name: &str) -> String {
    let mut slug = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() { slug.push(c.to_ascii_lowercase()); }
        else if !slug.ends_with('-') { slug.push('-'); }
    }
    slug.trim_matches('-').to_string()
}

/// "quattro-torri" -> "Quattro Torri", "casa-cqb" -> "Casa (CQB)".
pub fn display_name(stem: &str) -> String {
    let mut words: Vec<&str> = stem.split(['-', '_']).filter(|w| !w.is_empty()).collect();
    let tag = match words.last() {
        Some(&"cqb") => Some("(CQB)"),
        Some(&"surf") => Some("(surf)"),
        Some(&"vuoto") => Some("(vuoto)"),
        Some(&"competitiva") => Some("(competitiva)"),
        _ => None,
    };
    if tag.is_some() { words.pop(); }
    let mut name = words.iter().map(|word| {
        let mut chars = word.chars();
        chars.next().map_or_else(String::new, |c| c.to_uppercase().collect::<String>() + chars.as_str())
    }).collect::<Vec<_>>().join(" ");
    if let Some(tag) = tag { name = format!("{name} {tag}"); }
    name
}

fn read_map(path: &std::path::Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > 15_000 { return None; }
    std::fs::read_to_string(path).ok().map(|t| t.trim().to_string()).filter(|t| validate(t))
}

const MAPS_DIR: &str = "assets/maps";

fn read_obj(path: &std::path::Path) -> Option<String> {
    if std::fs::metadata(path).ok()?.len() > 2_000_000 { return None; }
    let result = std::fs::read_to_string(path).map_err(|e| e.to_string()).and_then(|s| crate::objmap::obj_to_map(&s));
    let log = path.with_extension("errore.txt");
    match result {
        Ok(text) => { let _ = std::fs::remove_file(log); Some(text) }
        Err(e) => { let _ = std::fs::write(log, e); None } // il motivo resta accanto al file
    }
}

/// Testo di una mappa. Precedenza: assets/maps (l'OBJ vince sul .map), poi la copia interna.
pub fn load(stem: &str) -> Option<String> {
    read_obj(format!("{MAPS_DIR}/{stem}.obj").as_ref())
        .or_else(|| read_map(format!("{MAPS_DIR}/{stem}.map").as_ref()))
        .or_else(|| EMBEDDED_OBJ.iter().find(|(s, _)| *s == stem).and_then(|(_, t)| crate::objmap::obj_to_map(t).ok()))
        .or_else(|| EMBEDDED.iter().find(|(s, _)| *s == stem).map(|(_, t)| t.trim().to_string()))
}

/// Nomi dei file di tutte le mappe del gioco (interni e su disco).
pub fn stems() -> Vec<String> {
    let mut stems: Vec<String> = EMBEDDED.iter().chain(EMBEDDED_OBJ).map(|(s, _)| s.to_string()).collect();
    if let Ok(entries) = std::fs::read_dir(MAPS_DIR) {
        for path in entries.filter_map(Result::ok).map(|e| e.path()) {
            if !path.extension().is_some_and(|x| x == "map" || x == "obj") { continue; }
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()).filter(|s| !s.starts_with('_')) { stems.push(stem.to_string()); }
        }
    }
    let rank = |s: &str| ORDER.iter().position(|o| *o == s).unwrap_or(ORDER.len());
    stems.sort_by(|a, b| rank(a).cmp(&rank(b)).then(a.cmp(b)));
    stems.dedup();
    stems
}

/// Tutte le mappe: quelle del gioco e i file aggiunti in assets/maps.
pub fn all() -> Vec<(String, String)> {
    stems().iter().filter_map(|s| Some((display_name(s), load(s)?))).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn nomi_dai_file_e_tutte_le_mappe_caricate() {
        for stem in super::ORDER {
            assert_eq!(super::map_slug(&super::display_name(stem)), stem);
        }
        let maps = super::all();
        assert_eq!(maps.iter().filter(|(n, _)| !n.starts_with("Custom ")).count(), 25);
        assert_eq!(maps.iter().filter(|(n, _)| super::category(n) == "CQB").count(), 5);
        assert!(maps.iter().all(|(_, t)| super::validate(t)));
        assert!(super::validate(super::PRACTICE.trim()));
    }

    #[test]
    fn ogni_spawn_ha_un_pavimento() {
        for (name, text) in super::all().iter().filter(|(name, _)| matches!(super::category(name), "Arena" | "Sandbox" | "CQB")) {
            let (map, spawns, _) = super::parse(text);
            assert!(!spawns.is_empty(), "{name}: nessuno spawn");
            for spawn in spawns {
                let from = spawn + macroquad::math::vec3(0.0, 40.0, 0.0);
                let to = spawn - macroquad::math::vec3(0.0, 300.0, 0.0);
                let (fraction, _) = crate::physics::trace(from, to, macroquad::math::vec3(16.0, 0.0, 16.0), &map);
                assert!(fraction < 1.0, "{name}: spawn senza pavimento sotto {spawn}");
            }
        }
    }

    #[test]
    fn il_nono_materiale_dell_editor_viene_conservato() {
        let (map, _, _) = super::parse("v;b 0 0 0 4 2 4 9;r 4 0 0 4 2 4 9;q 8 0 0 4 2 4 9");
        assert_eq!(map.len(), 3);
        assert!(map.iter().all(|brush| brush.material == 9));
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
    fn le_arene_hanno_un_solo_pavimento_e_sono_grandi() {
        for (name, text) in super::all().iter().filter(|(name, _)| super::category(name) == "Arena") {
            let (map, _, _) = super::parse(text);
            let floors = map.iter().filter(|b| b.max.y == 0.0 && b.max.x - b.min.x > 1000.0).count();
            assert_eq!(floors, 1, "{name}: pavimenti sovrapposti");
            assert!(super::half(text) >= 50.0, "{name}: troppo piccola");
        }
    }
}
