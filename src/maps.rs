//! Mappe testuali, in blocchi da 32 unità: "b|r x y z largh alt prof", "s x z" (spawn).
use crate::physics::Brush;
use macroquad::prelude::*;

// Copia di assets/maps (.map e .obj) dentro l'eseguibile, generata da build.rs: l'aggiornamento
// automatico scarica solo quacher.exe, quindi le mappe devono stare li' dentro.
include!(concat!(env!("OUT_DIR"), "/maps_embedded.rs"));
pub const PRACTICE: &str = include_str!("../assets/maps/_default_practice.map");
/// Ordine nei menu; i file nuovi seguono in ordine alfabetico.
pub const ORDER: [&str; 25] = [
    "canyon-surf",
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
    "torre-surf",
    "distretto-competitiva",
    "terminale-competitiva",
    "casa-cqb",
    "magazzino-cqb",
    "stazione-cqb",
    "uffici-cqb",
    "deposito-cqb",
];

/// La mappa viaggia compressa in un solo pacchetto (`packed`): non superare questi limiti.
pub const MAX_BYTES: usize = 40_000;
pub const MAX_RECORDS: usize = 1_500;
/// Elementi dopo aver svolto le ripetizioni (`x`): protegge da mappe malevole ricevute in rete.
pub const MAX_ELEMENTS: usize = 1_500;
/// Quanto puo' pesare la mappa compressa.
pub const MAX_PACKED: usize = 15_000;

/// Mappa compressa per la rete.
pub fn packed(text: &str) -> Vec<u8> { miniz_oxide::deflate::compress_to_vec(text.as_bytes(), 9) }
/// Inverso di `packed`, senza mai espandere oltre il massimo.
pub fn unpacked(bytes: &[u8]) -> Option<String> {
    if bytes.len() > MAX_PACKED { return None; }
    String::from_utf8(miniz_oxide::inflate::decompress_to_vec_with_limit(bytes, MAX_BYTES).ok()?).ok()
}
/// Modelli OBJ esterni per mappa: ognuno va letto dal disco e puo' avere migliaia di triangoli.
pub const MAX_OBJECTS: usize = 16;
pub const ENVIRONMENTS: [&str; 6] = ["giorno", "tramonto", "nuvoloso", "neve", "notte", "interno"];
/// Nomi dei materiali (docs/GRAFICA.md): la posizione e' il numero usato nelle mappe.
pub const MATERIALS: [&str; 37] = ["auto", "cemento", "cemento_sporco", "intonaco_beige", "intonaco_bianco", "intonaco_azzurro",
    "intonaco_verde", "mattoni_rossi", "blocchi_arenaria", "pietra", "asfalto", "lastricato", "piastrelle", "marmo", "assi_legno",
    "cassa_legno", "container_blu", "container_rosso", "metallo_ruggine", "lamiera_grecata", "grigliato", "acciaio_scuro",
    "segnaletica_gialla", "terra", "sabbia", "ghiaia", "erba", "neve", "ghiaccio", "roccia", "tegole", "moquette", "cartongesso",
    "controsoffitto", "vetro", "legno_scuro", "gomma"];
/// Numero piu' alto nella tabella dei materiali.
pub const MAX_MATERIAL: f32 = 36.0;

/// Un elemento della mappa: tipo, nome (arredo, ambiente o file) e numeri.
#[derive(Clone, Debug, PartialEq)]
pub struct Record<'a> { pub kind: &'a str, pub name: &'a str, pub n: Vec<f32> }

/// Legge la mappa e svolge le ripetizioni; None se un solo elemento non e' valido.
/// `x volte dx dy dz [quanti]` ripete gli ultimi `quanti` elementi (di norma 1), spostandoli ogni volta.
pub fn records(text: &str) -> Option<Vec<Record<'_>>> {
    if text.is_empty() || text.len() > MAX_BYTES || !text.is_ascii() { return None; }
    let mut out: Vec<Record> = Vec::new();
    for (count, item) in text.split(';').filter(|i| !i.trim().is_empty()).enumerate() {
        if count >= MAX_RECORDS { return None; }
        let mut parts = item.split_whitespace();
        let kind = parts.next()?;
        let name = if matches!(kind, "o" | "e" | "p" | "M") { parts.next()? } else { "" };
        let n = parts.map(|part| part.parse::<f32>().ok()).collect::<Option<Vec<f32>>>()?;
        if !n.iter().all(|v| v.is_finite() && v.abs() <= 448.0) { return None; }
        if kind == "x" {
            let (times, step, group) = match *n.as_slice() {
                [t, x, y, z] => (t, [x, y, z], 1.0),
                [t, x, y, z, g] => (t, [x, y, z], g),
                _ => return None,
            };
            if times < 1.0 || group < 1.0 || group > out.len() as f32 || times.fract() + group.fract() != 0.0
                || times * group + out.len() as f32 > MAX_ELEMENTS as f32 { return None; }
            let first = out.len() - group as usize;
            for i in 1..=times as usize {
                for k in first..first + group as usize {
                    let mut copy = out[k].clone();
                    if !copy.shift(step.map(|v| v * i as f32)) { return None; }
                    out.push(copy);
                }
            }
            continue;
        }
        let valid = match kind {
            "v" => n.is_empty(),
            "z" => n.len() == 1,
            "M" => n.is_empty() && crate::privata::valid(name) && !out.iter().any(|r| r.kind == "M"),
            "b" | "r" | "q" | "R" | "Q" => n.len() == 6 || n.len() == 7,
            "s" | "T" | "D" => n.len() == 2 || n.len() == 3,
            "j" | "c" | "S" => n.len() == 6,
            "d" => n.len() == 7,
            "h" | "a" | "m" => n.len() == 3,
            "e" => n.is_empty() && ENVIRONMENTS.contains(&name),
            "p" => n.len() == 4 && name.len() <= 24 && name.bytes().all(|c| c.is_ascii_lowercase() || c == b'_'),
            "o" => n.len() == 6 && name.starts_with("assets/objects/") && name.ends_with(".obj") && !name.contains("..") && n.iter().all(|v| v.abs() <= 112.0),
            _ => false,
        };
        if !valid || out.len() >= MAX_ELEMENTS || kind == "o" && out.iter().filter(|r| r.kind == "o").count() >= MAX_OBJECTS { return None; }
        out.push(Record { kind, name, n });
    }
    (!out.is_empty()).then_some(out)
}

impl Record<'_> {
    /// Sposta l'elemento; falso se non si puo' o se finisce fuori dai limiti.
    pub fn shift(&mut self, by: [f32; 3]) -> bool {
        match self.kind {
            "v" | "z" | "e" | "o" => return false,
            "s" | "T" | "D" if self.n.len() == 2 => { self.n[0] += by[0]; self.n[1] += by[2]; }
            "j" => for i in 0..6 { self.n[i] += by[i % 3]; },
            _ => for i in 0..3 { self.n[i] += by[i]; },
        }
        // centesimi esatti: le ripetizioni non devono accumulare errori
        for v in &mut self.n { *v = (*v * 100.0).round() / 100.0; }
        self.n.iter().all(|v| v.abs() <= 448.0)
    }
}

/// Valida una mappa ricevuta dalla rete prima di passarla al parser.
pub fn validate(text: &str) -> bool { records(text).is_some() }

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
    for Record { kind, name, n } in records(text).unwrap_or_default() {
        match (kind, n.as_slice()) {
            // Le coordinate hanno un limite, ma larghezza/altezza/profondità
            // sono dimensioni: non vanno troncate allo stesso limite delle coordinate.
            ("b" | "r" | "q" | "R" | "Q" | "c", &[x, y, z, w, h, d, ..]) => {
                let b = block(x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0),
                    w.clamp(0.0, 448.0), h.clamp(0.0, 448.0), d.clamp(0.0, 448.0));
                let mut b = match kind {
                    "r" => Brush::ramp(b.min, b.max),
                    "q" => Brush::ramp_x(b.min, b.max),
                    "R" | "Q" => Brush::ramp_up(b.min, b.max, kind == "Q"),
                    _ => b,
                };
                b.hidden = kind == "c";
                b.material = n.get(6).map_or(0, |m| m.clamp(0.0, MAX_MATERIAL) as usize);
                map.push(b);
            }
            ("M", _) => map.extend(crate::privata::solid(name)),
            ("s", &[x, z]) => spawns.push(vec3(x.clamp(-224.0, 224.0) * 32.0, 1.0, z.clamp(-224.0, 224.0) * 32.0)),
            ("s", &[x, y, z]) => spawns.push(vec3(x.clamp(-224.0, 224.0) * 32.0, y.clamp(-224.0, 224.0) * 32.0 + 1.0, z.clamp(-224.0, 224.0) * 32.0)),
            ("p", &[x, y, z, angle]) => {
                let turn = Mat4::from_rotation_y(-angle.to_radians());
                let at = vec3(x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0)) * 32.0;
                for (a, c) in crate::props::boxes(name) {
                    // Ingombro della scatola ruotata: esatto per 0, 90, 180 e 270 gradi.
                    let corners = [a.x, c.x].into_iter().flat_map(|x| [a.z, c.z].map(|z| turn.transform_vector3(vec3(x, 0.0, z))));
                    let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
                    for k in corners { (lo, hi) = (lo.min(k), hi.max(k)); }
                    let mut b = Brush::block(at + vec3(lo.x, a.y, lo.z), at + vec3(hi.x, c.y, hi.z));
                    b.hidden = true;
                    map.push(b);
                }
            }
            // booster: x y z del punto di partenza, x y z di arrivo
            ("o", &[x, y, z, sx, sy, sz]) => add_obj(name, vec3(x, y, z) * 32.0, vec3(sx, sy, sz), &mut map),
            ("j", &[x, y, z, tx, ty, tz]) => {
                let (from, to) = (
                    vec3(x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0)) * 32.0,
                    vec3(tx.clamp(-224.0, 224.0), ty.clamp(-224.0, 224.0), tz.clamp(-224.0, 224.0)) * 32.0
                );
                // spinta di 600, di piu' solo per i bersagli piu' alti di sei metri
                let rise = to.y - from.y;
                let up = if rise > 190.0 { (1600.0 * (rise + 80.0)).sqrt() } else { 600.0f32 };
                let time = (up + (up * up - 1600.0 * rise).max(0.0).sqrt()) / 800.0;
                let flat = (to - from) / time;
                pads.push((from, vec3(flat.x, up, flat.z)));
            }
            _ => {}
        }
    }
    if spawns.is_empty() { let t = teams(text); spawns.extend(t.attack.into_iter().chain(t.defend)); }
    // Nessuno spawn esplicito: il gameplay sceglie i punti standard distribuiti,
    // invece di sovrapporre tutti gli attori al fallback centrale.
    (map, spawns, pads)
}

pub struct Prop { pub name: String, pub pos: Vec3, pub yaw: f32 }

/// Parte di una mappa che non e' solida: ambiente, arredi, dettagli senza collisione, oggetti da raccogliere.
pub struct Scene { pub environment: &'static str, pub props: Vec<Prop>, pub details: Vec<Brush>, pub items: Vec<(Pickup, Vec3)> }

/// Oggetti con posizione scelta dalla mappa: record `h`, `a`, `m`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pickup { Health, Shield, Ammo }

impl Prop {
    pub fn matrix(&self) -> Mat4 { Mat4::from_translation(self.pos) * Mat4::from_rotation_y(-self.yaw) * Mat4::from_scale(vec3(-1.0, 1.0, 1.0)) }
}

pub fn scene(text: &str) -> Scene {
    let mut out = Scene { environment: "giorno", props: vec![], details: vec![], items: vec![] };
    let at = |x: f32, y: f32, z: f32| vec3(x, y, z).clamp(Vec3::splat(-224.0), Vec3::splat(224.0)) * 32.0;
    for Record { kind, name, n } in records(text).unwrap_or_default() {
        match (kind, n.as_slice()) {
            ("e", _) => if let Some(e) = ENVIRONMENTS.iter().find(|e| **e == name) { out.environment = e; },
            ("p", &[x, y, z, angle]) => out.props.push(Prop { name: name.into(), pos: at(x, y, z), yaw: angle.to_radians() }),
            ("d", &[x, y, z, w, h, d, material]) => {
                let a = at(x, y, z);
                let mut b = Brush::block(a, a + vec3(w, h, d).clamp(Vec3::ZERO, Vec3::splat(448.0)) * 32.0);
                b.material = material.clamp(0.0, MAX_MATERIAL) as usize;
                out.details.push(b);
            }
            ("h", &[x, y, z]) => out.items.push((Pickup::Health, at(x, y, z))),
            ("a", &[x, y, z]) => out.items.push((Pickup::Shield, at(x, y, z))),
            ("m", &[x, y, z]) => out.items.push((Pickup::Ammo, at(x, y, z))),
            _ => {}
        }
    }
    out
}

/// CQB: siti della bomba (`S x y z largo alto profondo`, il primo e' A) e partenze di chi attacca (`T`) e difende (`D`).
#[derive(Default)]
pub struct Teams { pub sites: Vec<(Vec3, Vec3)>, pub attack: Vec<Vec3>, pub defend: Vec<Vec3> }

pub fn teams(text: &str) -> Teams {
    let mut out = Teams::default();
    let limit = |v: Vec3| v.clamp(Vec3::splat(-224.0), Vec3::splat(224.0)) * 32.0;
    for Record { kind, n, .. } in records(text).unwrap_or_default() {
        match (kind, n.as_slice()) {
            ("S", &[x, y, z, w, h, d]) if out.sites.len() < 2 => { let a = limit(vec3(x, y, z)); out.sites.push((a, a + vec3(w, h, d).clamp(Vec3::ONE, Vec3::splat(448.0)) * 32.0)); }
            ("T" | "D", &[x, .., z]) => {
                let p = limit(vec3(x, if n.len() == 3 { n[1] } else { 0.0 }, z)) + Vec3::Y;
                if kind == "T" { out.attack.push(p); } else { out.defend.push(p); }
            }
            _ => {}
        }
    }
    out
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
    if old_custom(stem) { return format!("Custom {}", &stem[6..]); }
    let mut words: Vec<&str> = stem.split(['-', '_']).filter(|w| !w.is_empty()).collect();
    let tag = match words.last() {
        Some(&"cqb") => Some("(CQB)"),
        Some(&"cs2") => Some("(CQB)"), // mappe private: stanno con le altre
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
    if !meta.is_file() || meta.len() > MAX_BYTES as u64 { return None; }
    std::fs::read_to_string(path).ok().map(|t| t.trim().to_string()).filter(|t| validate(t))
}

const MAPS_DIR: &str = "assets/maps";

/// Le quattro mappe dell'editor che fino alla 0.2.6 stava dentro il gioco: `maps/custom1.map` ... `custom4.map`.
fn old_custom(stem: &str) -> bool { matches!(stem, "custom1" | "custom2" | "custom3" | "custom4") }
fn load_old(dir: &str, stem: &str) -> Option<String> {
    read_map(format!("{dir}/{stem}.map").as_ref()).filter(|t| old_custom(stem) && !parse(t).0.is_empty())
}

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
    #[cfg(test)] // le prove girano sulle mappe ufficiali, anche se l'editor le ha cambiate
    if let Some(t) = read_map(format!("tools/maps/originali/{stem}.map").as_ref()) { return Some(t); }
    read_obj(format!("{MAPS_DIR}/{stem}.obj").as_ref())
        .or_else(|| read_map(format!("{MAPS_DIR}/{stem}.map").as_ref()))
        .or_else(|| crate::online::load(stem))
        .or_else(|| crate::privata::load(stem))
        .or_else(|| load_old("maps", stem))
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
    stems.extend(crate::online::stems());
    stems.extend(crate::privata::stems());
    stems.extend((1..=4).map(|i| format!("custom{i}")).filter(|s| load_old("maps", s).is_some()));
    #[cfg(test)]
    stems.retain(|s| ORDER.contains(&s.as_str()));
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
    use crate::physics::Brush;
    use macroquad::prelude::{vec3, Vec3};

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
    fn le_mappe_compresse_tornano_uguali_e_quelle_esagerate_si_scartano() {
        for (name, text) in super::all() { let p = super::packed(&text); assert!(p.len() < 8_000, "{name}: {}", p.len()); assert_eq!(super::unpacked(&p).as_deref(), Some(text.as_str())); }
        assert!(super::unpacked(&super::packed(&"b 0 0 0 1 1 1;".repeat(100_000))).is_none());
        assert!(super::unpacked(b"rotto").is_none() && super::unpacked(&vec![0; 20_000]).is_none());
    }

    /// Chi aggiorna dalla 0.2.6 ritrova le sue mappe.
    #[test]
    fn le_mappe_del_vecchio_editor_si_caricano_ancora() {
        let dir = std::env::temp_dir().join(format!("quacher-custom-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // come le scriveva la 0.2.6: `tipo x base z larghezza altezza profondita' materiale`
        let text = "b -20 -1 -20 40 1 40 1;b -4 0 -4 8 4 2 9;r 2 0 2 4 4 6 3;q -8 -2 2 6 4 4 5;s 6 -6;s -10 10";
        for (name, text) in [("custom1", text), ("custom2", ""), ("custom3", "rotta"), ("altra", text)] { std::fs::write(dir.join(format!("{name}.map")), text).unwrap(); }
        let load = |s: &str| super::load_old(dir.to_str().unwrap(), s);
        assert_eq!(load("custom1").as_deref(), Some(text));
        assert!(load("custom2").is_none() && load("custom3").is_none() && load("custom4").is_none() && load("altra").is_none());
        assert_eq!((super::display_name("custom1").as_str(), super::category("Custom 1")), ("Custom 1", "Arena"));
        let (map, spawns, _) = super::parse(text);
        assert!(map.len() >= 4 && spawns.len() == 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn anche_le_mappe_dell_editor_sono_valide() {
        for (stem, text) in super::EMBEDDED { assert!(super::validate(text.trim()), "{stem}"); }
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
    fn arredi_dettagli_e_ambiente() {
        let text = "v;e tramonto;b 0 0 0 9 1 9;p cassa 2 1 2 90;d 0 1 0 1 1 1 7;c 5 1 5 1 1 1";
        assert!(super::validate(text));
        assert!(!super::validate("v;e mare") && !super::validate("v;p ../x 0 0 0 0") && !super::validate("v;p cassa 0 0 0"));
        let (map, _, _) = super::parse(text);
        assert!(map.iter().filter(|b| b.hidden).count() >= 2 && map.iter().filter(|b| !b.hidden).count() == 1);
        let scene = super::scene(text);
        assert_eq!((scene.environment, scene.props.len(), scene.details.len()), ("tramonto", 1, 1));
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
    fn i_pavimenti_non_si_sovrappongono_e_le_arene_sono_grandi() {
        for (name, text) in super::all() {
            let (map, _, _) = super::parse(&text);
            // terreno: blocchi che partono sotto quota zero e finiscono a quota zero
            let floors: Vec<_> = map.iter().filter(|b| !b.hidden && !b.ramp && b.min.y < 0.0 && b.max.y == 0.0).collect();
            for (i, a) in floors.iter().enumerate() {
                for b in &floors[i + 1..] {
                    let (x, z) = (a.max.x.min(b.max.x) - a.min.x.max(b.min.x), a.max.z.min(b.max.z) - a.min.z.max(b.min.z));
                    assert!(x < 0.5 || z < 0.5, "{name}: pavimenti sovrapposti vicino a {} {}", a.min / 32.0, b.min / 32.0);
                }
            }
            assert!(super::category(&name) != "Arena" || super::half(&text) >= 50.0, "{name}: troppo piccola");
        }
    }

    #[test]
    fn le_ripetizioni_sono_uguali_agli_elementi_scritti_per_esteso() {
        let short = super::records("v;b 0 0 0 1 1 1 7;x 2 3 0 0;p cassa 0 1 0 0;x 1 0 0 5 4").unwrap();
        let long = super::records("v;b 0 0 0 1 1 1 7;b 3 0 0 1 1 1 7;b 6 0 0 1 1 1 7;p cassa 0 1 0 0;b 0 0 5 1 1 1 7;b 3 0 5 1 1 1 7;b 6 0 5 1 1 1 7;p cassa 0 1 5 0").unwrap();
        assert_eq!(short, long);
    }

    #[test]
    fn ripetizioni_malevole_rifiutate() {
        for bad in ["x 2 1 0 0", "v;x 1 1 0 0", "b 0 0 0 1 1 1;x 0 1 0 0", "b 0 0 0 1 1 1;x -3 1 0 0", "b 0 0 0 1 1 1;x 1.5 1 0 0", "b 0 0 0 1 1 1;x 2 1 0 0 2",
            "b 0 0 0 1 1 1;x 5000 0 0 0", "b 0 0 0 1 1 1;x 300 5 0 0", "b 0 0 0 1 1 1;x 2 1 0", "b 0 0 0 1 1 1;x 1e30 0 0 0", "b 0 0 0 1 1 1;x 2 1 0 0 1e30", "b 0 0 0 1 1 1;x 1 1 0 0 0",
            "b 0 0 0 1 1 1;x 40 0 0 0;x 40 0 0 0 41", "h 1 2", "R 0 0 0 1 1"] {
            assert!(!super::validate(bad), "accettata: {bad}");
        }
        let bomb = format!("b 0 0 0 1 1 1{}", ";x 1 0 0 0 1".repeat(600)) + &";x 9 0 0 0 600".repeat(9);
        assert!(!super::validate(&bomb));
        assert!(super::validate(&format!("b 0 0 0 1 1 1;x 400 0 0 0;x 400 0 0 0;x 400 0 0 0;x {} 0 0 0", super::MAX_ELEMENTS - 1201)));
    }

    /// Mappe casuali e mappe vere rovinate: lettura senza panic, tempi e quantita' limitati, geometria finita.
    #[test]
    fn fuzz_delle_mappe() {
        let rng = macroquad::rand::RandGenerator::new();
        rng.srand(4242);
        let kinds = ["b", "r", "q", "R", "Q", "s", "j", "c", "d", "h", "a", "m", "p cassa", "p furgone", "p con", "e notte", "z", "x", "v", "o assets/objects/x.obj", "", "?"];
        let odd = ["0", "-0", ".01", "448", "-448", "449", "1e9", "NaN", "inf", "1e-40", "999", "-", "224"];
        let real = super::all();
        let (mut good, mut most) = (0, std::time::Duration::ZERO);
        for i in 0..6000 {
            let mut text = String::new();
            if i % 4 == 0 {
                let mut bytes = real[i % real.len()].1.clone().into_bytes();
                for _ in 0..rng.gen_range(1, 4) { let k = rng.gen_range(0, bytes.len()); bytes[k] = b"0123456789 ;.-xbs"[rng.gen_range(0, 17)]; }
                text = String::from_utf8(bytes).unwrap();
            } else {
                for _ in 0..rng.gen_range(1, 12) {
                    let k = rng.gen_range(0, kinds.len());
                    text += kinds[k];
                    let n = match kinds[k] { "s" | "h" | "a" | "m" => 3, "p cassa" | "p furgone" | "p con" | "x" => 4, "e notte" | "v" => 0, "z" => 1, "d" => 7, _ => 6 };
                    for _ in 0..n + (rng.gen_range(0, 25) == 0) as i32 {
                        text += &if rng.gen_range(0, 12) == 0 { format!(" {}", odd[rng.gen_range(0, odd.len())]) } else { format!(" {}", rng.gen_range(-20, 60)) };
                    }
                    text.push(';');
                }
            }
            let started = std::time::Instant::now();
            if !super::validate(&text) { continue; }
            good += 1;
            let (map, spawns, pads) = super::parse(&text);
            let scene = super::scene(&text);
            most = most.max(started.elapsed());
            assert!(map.len() < 20_000 && scene.props.len() + scene.details.len() + scene.items.len() <= super::MAX_ELEMENTS);
            assert!(map.iter().all(|b| b.min.is_finite() && b.max.is_finite() && b.planes.iter().all(|(n, d)| n.is_finite() && d.is_finite())), "{text}");
            assert!(spawns.iter().all(|s| s.is_finite()) && pads.iter().all(|(a, b)| a.is_finite() && b.is_finite()), "{text}");
            for p in spawns.iter().take(3) { let _ = crate::physics::trace(*p, *p - Vec3::Y * 300.0, Vec3::splat(16.0), &map); }
        }
        assert!(good > 300, "solo {good} mappe valide: il fuzz non prova niente");
        assert!(most.as_secs_f32() < 10.0, "{most:?}");
        assert!(!super::validate(&"o assets/objects/x.obj 0 0 0 1 1 1;".repeat(super::MAX_OBJECTS + 1)));
    }

    /// Esplora a passi di 16 unita' cio' che un giocatore raggiunge camminando, saltando e cadendo.
    /// Restituisce i nodi (posizioni) e per ognuno i nodi da cui ci si arriva.
    fn explore(start: Vec3, map: &[Brush]) -> (Vec<Vec3>, Vec<Vec<usize>>) {
        use crate::physics::trace;
        let (ext, center) = (vec3(16.0, 28.0, 16.0), vec3(0.0, 28.0, 0.0));
        let slide = |from: Vec3, by: Vec3| trace(from + center, from + center + by, ext, map);
        let land = |from: Vec3| {
            let (f, n) = slide(from, vec3(0.0, -600.0, 0.0));
            (f < 1.0 && n.y >= 0.75).then(|| from - vec3(0.0, 600.0 * f, 0.0))
        };
        let key = |p: Vec3| ((p.x / 16.0).round() as i32, (p.z / 16.0).round() as i32, (p.y / 6.0).round() as i32);
        let first = land(vec3((start.x / 16.0).round() * 16.0, start.y + 1.0, (start.z / 16.0).round() * 16.0)).expect("partenza senza pavimento");
        let (mut nodes, mut back, mut seen) = (vec![first], vec![vec![]], std::collections::HashMap::from([(key(first), 0)]));
        let mut i = 0;
        while i < nodes.len() {
            for step in [vec3(16.0, 0.0, 0.0), vec3(-16.0, 0.0, 0.0), vec3(0.0, 0.0, 16.0), vec3(0.0, 0.0, -16.0)] {
                let next = [0.4, 18.0, 44.0].into_iter().find_map(|lift| {
                    let up = nodes[i] + vec3(0.0, (lift * slide(nodes[i], vec3(0.0, lift, 0.0)).0 - 0.2).max(0.0), 0.0); // staccato dal soffitto
                    if slide(up, step).0 < 1.0 { None } else { land(up + step) }
                });
                let Some(p) = next else { continue };
                let j = *seen.entry(key(p)).or_insert_with(|| { nodes.push(p); back.push(vec![]); nodes.len() - 1 });
                back[j].push(i);
            }
            i += 1;
        }
        (nodes, back)
    }

    #[test]
    fn spawn_liberi_collegati_e_oggetti_raggiungibili() {
        let mut errors: Vec<String> = vec![];
        let mut check = |ok: bool, name: &str, what: &str, p: Vec3| if !ok { errors.push(format!("{name}: {what} {}", p / 32.0)); };
        for (name, text) in super::all() {
            let (map, spawns, _) = super::parse(&text);
            let ext = vec3(16.0, 28.0, 16.0);
            for s in &spawns {
                let c = *s + vec3(0.0, 28.1, 0.0);
                // dentro un solido il primo passo e' gia' bloccato in ogni direzione
                let stuck = map.iter().any(|b| b.planes.iter().all(|(n, d)| n.dot(c) - n.abs().dot(ext) < *d - 0.1));
                check(!stuck, &name, "spawn incastrato", *s);
            }
            let category = super::category(&name);
            if matches!(category, "Surf" | "Sandbox") { continue; }
            assert!(spawns.len() >= 8, "{name}: pochi spawn");
            if category != "Competitiva" { // le squadre partono vicine
                let eye = vec3(0.0, 46.0, 0.0);
                for (i, a) in spawns.iter().enumerate() {
                    for b in &spawns[i + 1..] {
                        check(crate::physics::trace(*a + eye, *b + eye, Vec3::ZERO, &map).0 < 1.0, &name, "spawn a vista", *a);
                    }
                }
            }
            let (nodes, back) = explore(spawns[0], &map);
            // da quali nodi si torna alla partenza
            let (mut home, mut queue) = (vec![false; nodes.len()], vec![0]);
            home[0] = true;
            while let Some(i) = queue.pop() {
                for &j in &back[i] { if !home[j] { home[j] = true; queue.push(j); } }
            }
            let reached = |p: Vec3, r: f32| nodes.iter().zip(&home).any(|(n, ok)| *ok && (n.x - p.x).abs() <= r && (n.z - p.z).abs() <= r && (n.y - p.y).abs() < 24.0);
            for s in &spawns { check(reached(*s, 16.0), &name, "spawn scollegato", *s); }
            for (_, p) in super::scene(&text).items { check(reached(p, 20.0), &name, "oggetto irraggiungibile", p); }
        }
        assert!(errors.is_empty(), "{}", errors.join("\n"));
    }
}
