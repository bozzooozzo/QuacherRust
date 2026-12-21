//! Mappe testuali, in blocchi da 32 unità: "b|r x y z largh alt prof", "s x z" (spawn).
use crate::physics::Brush;
use macroquad::prelude::*;

pub const BUILTIN: [(&str, &str); 20] = [
    ("Palestra (surf)", include_str!("../assets/maps/builtin/palestra-surf.map")),
    ("Bastione", include_str!("../assets/maps/builtin/bastione.map")),
    ("Anello", include_str!("../assets/maps/builtin/anello.map")),
    ("Quattro Torri", include_str!("../assets/maps/builtin/quattro-torri.map")),
    ("Trincee", include_str!("../assets/maps/builtin/trincee.map")),
    ("Fonderia", include_str!("../assets/maps/builtin/fonderia.map")),
    ("Acquedotto", include_str!("../assets/maps/builtin/acquedotto.map")),
    ("Bazar", include_str!("../assets/maps/builtin/bazar.map")),
    ("Cantiere", include_str!("../assets/maps/builtin/cantiere.map")),
    ("Ghiacciaia", include_str!("../assets/maps/builtin/ghiacciaia.map")),
    ("Dogana", include_str!("../assets/maps/builtin/dogana.map")),
    ("Osservatorio", include_str!("../assets/maps/builtin/osservatorio.map")),
    ("Cisterna", include_str!("../assets/maps/builtin/cisterna.map")),
    ("Scalo Merci", include_str!("../assets/maps/builtin/scalo-merci.map")),
    ("Monastero", include_str!("../assets/maps/builtin/monastero.map")),
    ("Isole (vuoto)", include_str!("../assets/maps/builtin/isole-vuoto.map")),
    ("Ponte Rotto (vuoto)", include_str!("../assets/maps/builtin/ponte-rotto-vuoto.map")),
    ("Scivolo (surf)", include_str!("../assets/maps/builtin/scivolo-surf.map")),
    ("Distretto (competitiva)", include_str!("../assets/maps/builtin/distretto-competitiva.map")),
    ("Terminale (competitiva)", include_str!("../assets/maps/builtin/terminale-competitiva.map")),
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

/// Nome file stabile per le mappe integrate.
fn builtin_slug(name: &str) -> String {
    name.to_ascii_lowercase().chars().map(|c| {
        if c.is_ascii_alphanumeric() { c } else { '-' }
    }).collect::<String>().split('-').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-")
}

/// Mappe integrate caricate da file modificabili; include_str! mantiene un fallback
/// funzionante quando la cartella dati non è presente (es. prima installazione).
pub fn all() -> Vec<(String, String)> {
    let mut v: Vec<_> = BUILTIN.iter().map(|(name, embedded)| {
        let path = format!("assets/maps/builtin/{}.map", builtin_slug(name));
        let data = std::fs::read_to_string(path).unwrap_or_else(|_| (*embedded).to_string());
        (name.to_string(), data)
    }).collect();
    for i in 1..=4 {
        if let Ok(t) = std::fs::read_to_string(format!("assets/maps/custom{i}.map")) {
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
