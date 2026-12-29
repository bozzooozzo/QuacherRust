//! Arredi delle mappe: forma visibile (assets/gfx/props, da tools/props) e scatole di collisione.
#![allow(dead_code)] // `parts` serve alla geometria statica del mondo
use crate::gfx::{self, MeshData};
use macroquad::prelude::*;
use std::rc::Rc;

type Box6 = [f32; 6];

/// Scatole [x0, y0, z0, x1, y1, z1] in unita' di gioco, coordinate del file .obj: base (o muro)
/// nell'origine, fronte +Z. Niente scatole per cio' che sporge poco o non deve fermare nessuno.
const BOXES: &[(&str, &[Box6])] = &[
    // alta 44 a vedersi: 42 di collisione, cosi' il salto ci arriva
    ("cassa", &[[-22.0, 0.0, -22.0, 22.0, 42.0, 22.0]]),
    ("cassa_militare", &[[-22.0, 0.0, -11.5, 22.0, 23.6, 11.5]]),
    ("barile", &[[-9.0, 0.0, -9.0, 9.0, 30.0, 9.0]]),
    ("barile_ruggine", &[[-9.0, 0.0, -9.0, 9.0, 30.0, 9.0]]),
    ("container", &[[-37.5, 0.0, -94.0, 37.5, 80.0, 94.0]]),
    ("bancale", &[[-18.5, 0.0, -12.5, 18.5, 4.5, 12.5]]),
    ("sacchi_sabbia", &[[-32.0, 0.0, -6.5, 32.0, 37.0, 6.5], [-30.0, 0.0, -15.0, 30.0, 12.5, -6.5]]),
    ("new_jersey", &[[-40.0, 0.0, -4.0, 40.0, 32.0, 4.0], [-40.0, 0.0, -9.5, 40.0, 5.0, 9.5]]),
    ("cassonetto", &[[-22.0, 0.0, -17.0, 22.0, 41.0, 17.0]]),
    ("bidone", &[[-9.4, 0.0, -10.5, 9.4, 32.5, 10.5]]),
    // cofano e abitacolo separati: sul cofano e sul tetto si sale
    ("auto", &[[-26.5, 0.0, -65.0, 26.5, 28.0, 65.0], [-22.0, 28.0, -52.0, 22.0, 45.0, 16.0]]),
    ("furgone", &[[-30.5, 0.0, -82.0, 30.5, 38.0, 82.0], [-29.5, 38.0, -81.0, 29.5, 71.5, 56.0]]),
    ("vagone", &[[-43.0, 24.0, -156.0, 43.0, 112.0, 156.0], [-36.0, 0.0, -142.0, 36.0, 24.0, 142.0]]),
    ("condizionatore", &[[-13.5, 9.0, 0.0, 13.5, 27.5, 13.0]]),
    ("tubo", &[[-3.0, 0.0, 0.0, 3.0, 96.0, 8.4]]),
    ("lampione", &[[-3.5, 0.0, -3.5, 3.5, 150.0, 3.5]]),
    ("lampada_muro", &[]),
    // stipiti e architrave; l'anta aperta sta contro il lato dei cardini
    ("porta_legno", &[[-24.0, 0.0, 0.0, -20.0, 80.0, 9.6], [20.0, 0.0, 0.0, 24.0, 80.0, 9.6], [-24.0, 76.0, 0.0, 24.0, 80.0, 9.6], [-20.0, 0.0, 9.6, -17.5, 75.0, 47.0]]),
    ("porta_metallo", &[[-24.0, 0.0, 0.0, -20.0, 80.0, 9.6], [20.0, 0.0, 0.0, 24.0, 80.0, 9.6], [-24.0, 76.0, 0.0, 24.0, 80.0, 9.6], [-20.0, 0.0, 9.6, -17.1, 75.0, 47.0]]),
    ("finestra", &[]),
    ("persiana", &[]),
    ("tenda_sole", &[]),
    ("banco_mercato", &[[-39.0, 0.0, -19.0, 39.0, 28.0, 19.0]]),
    ("vaso_pianta", &[[-8.5, 0.0, -8.5, 8.5, 17.0, 8.5]]),
    ("cespuglio", &[]),
    ("albero", &[[-5.0, 0.0, -5.0, 5.0, 120.0, 5.0]]),
    ("palma", &[[-5.0, 0.0, -5.0, 7.0, 95.0, 5.0], [2.0, 95.0, -4.5, 18.0, 190.0, 4.5]]),
    ("colonna", &[[-15.0, 0.0, -15.0, 15.0, 5.0, 15.0], [-10.5, 5.0, -10.5, 10.5, 122.0, 10.5], [-15.0, 122.0, -15.0, 15.0, 128.0, 15.0]]),
    ("arco", &[[-48.5, 0.0, -10.5, -32.0, 64.0, 10.5], [32.0, 0.0, -10.5, 48.5, 64.0, 10.5], [-48.5, 64.0, -10.5, -29.0, 112.0, 10.5], [29.0, 64.0, -10.5, 48.5, 112.0, 10.5],
        [-29.0, 78.0, -10.5, -18.0, 112.0, 10.5], [18.0, 78.0, -10.5, 29.0, 112.0, 10.5], [-18.0, 91.0, -10.5, 18.0, 112.0, 10.5]]),
    ("ringhiera", &[[-32.0, 0.0, -1.5, 32.0, 33.3, 1.5]]),
    ("scala_pioli", &[[-8.5, 0.0, 0.0, 8.5, 100.0, 8.2]]),
    ("scrivania", &[[-25.0, 0.0, -12.5, 25.0, 23.2, 12.5]]),
    ("sedia", &[[-8.5, 0.0, -8.0, 8.5, 16.4, 8.5], [-7.5, 16.4, -11.0, 7.5, 33.0, -7.0]]),
    ("scaffale", &[[-21.0, 0.0, -8.0, 21.0, 66.0, 8.0]]),
    ("armadietto", &[[-16.5, 0.0, -8.1, 16.5, 61.0, 8.4]]),
    ("server", &[[-9.8, 0.0, -15.6, 9.8, 62.4, 15.6]]),
    ("divano", &[[-32.0, 0.0, -12.0, 32.0, 15.0, 13.5], [-32.0, 15.0, -13.5, 32.0, 26.0, -6.0]]),
    ("letto", &[[-14.5, 0.0, -32.5, 14.5, 17.4, 32.5], [-14.5, 17.4, -33.0, 14.5, 32.0, -31.0]]),
    ("lavello", &[[-20.7, 0.0, -9.8, 20.7, 28.0, 10.0]]),
    ("panchina", &[[-28.0, 0.0, -9.0, 28.0, 14.2, 9.0], [-28.0, 14.2, -12.0, 28.0, 27.5, -8.0]]),
    ("cartello", &[[-1.5, 0.0, -1.5, 1.5, 86.0, 1.5]]),
    ("quadro_elettrico", &[]),
    ("rete", &[[-48.0, 0.0, -1.5, 48.0, 74.0, 1.5]]),
    // solo le quattro gambe: tra loro passano i colpi, non un giocatore
    ("traliccio", &[[-16.0, 0.0, -16.0, -12.0, 192.0, -12.0], [12.0, 0.0, -16.0, 16.0, 192.0, -12.0], [-16.0, 0.0, 12.0, -12.0, 192.0, 16.0], [12.0, 0.0, 12.0, 16.0, 192.0, 16.0]]),
];

/// Collisioni degli arredi aggiunti con l'editor (assets/gfx/props/scatole.dat): `nome x0 y0 z0 x1 y1 z1`.
static ADDED: std::sync::RwLock<Option<Vec<(String, Box6)>>> = std::sync::RwLock::new(None);
fn read_boxes() -> Vec<(String, Box6)> {
    let text = gfx::asset("props/scatole.dat").map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    text.lines().take(500).filter_map(|l| {
        let (name, n) = l.split_once(' ')?;
        let n: Vec<f32> = n.split_whitespace().filter_map(|x| x.parse().ok()).filter(|x: &f32| x.abs() < 1000.0).collect();
        Some((name.to_string(), n.try_into().ok()?))
    }).collect()
}

/// Scatole di collisione (min, max) prima della rotazione. Nome sconosciuto: nessuna.
pub fn boxes(name: &str) -> Vec<(Vec3, Vec3)> {
    if ADDED.read().unwrap().is_none() { let list = read_boxes(); *ADDED.write().unwrap() = Some(list); }
    let added: Vec<_> = ADDED.read().unwrap().iter().flatten().filter(|(n, _)| n == name).map(|(_, b)| (Vec3::from_slice(&b[..3]), Vec3::from_slice(&b[3..]))).collect();
    if !added.is_empty() { return added; }
    let list = BOXES.iter().find(|(n, _)| *n == name).map_or(&[][..], |(_, b)| b);
    list.iter().map(|b| (Vec3::from_slice(&b[..3]), Vec3::from_slice(&b[3..]))).collect()
}

/// Disegna un arredo: una mesh per materiale (di solito una sola, gli atlanti sono condivisi).
pub fn draw(name: &str, m: Mat4, sun: f32) {
    if let Some(model) = gfx::Model::load(&path(name)) { model.draw(m, sun); }
}

type Parts = Rc<Vec<(String, MeshData)>>;
thread_local!(static CACHE: std::cell::RefCell<std::collections::HashMap<String, Option<Parts>>> = Default::default());

fn path(name: &str) -> String { format!("props/{name}.obj") }

/// Le stesse mesh di `draw`, ma sulla CPU: (materiale per `gfx::Material::load`, mesh), da unire
/// nella geometria statica del mondo con `place`.
pub fn parts(name: &str) -> Option<Rc<Vec<(String, MeshData)>>> {
    if let Some(p) = CACHE.with(|c| c.borrow().get(name).cloned()) { return p; }
    let found = gfx::asset(&path(name)).and_then(|b| String::from_utf8(b.into_owned()).ok()).map(|text| {
        Rc::new(gfx::parse_obj(&text).into_iter().map(|(m, data)| (if m.contains('/') { m } else { format!("props/{m}") }, data)).collect())
    });
    CACHE.with(|c| c.borrow_mut().insert(name.into(), found.clone()));
    found
}

/// Aggiunge a `out` una mesh di `parts` spostata con `m` (la matrice di `maps::Prop`). Se `m`
/// specchia, corregge il verso dei triangoli e quello della normal map.
pub fn place(out: &mut MeshData, part: &MeshData, m: Mat4) {
    let (base, flip) = (out.vertices.len() as u32, m.determinant() < 0.0);
    out.vertices.extend(part.vertices.iter().map(|v| {
        let t = m.transform_vector3(v.tangent.truncate()).normalize_or_zero();
        gfx::Vtx { pos: m.transform_point3(v.pos), normal: m.transform_vector3(v.normal).normalize_or_zero(), tangent: t.extend(v.tangent.w), ..*v }
    }));
    out.indices.extend(part.indices.chunks_exact(3).flat_map(|t| if flip { [t[0], t[2], t[1]] } else { [t[0], t[1], t[2]] }).map(|i| i + base));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Elenco "Arredi (`p`)" di docs/GRAFICA.md.
    fn names() -> Vec<String> {
        let doc = include_str!("../docs/GRAFICA.md");
        let list = doc.split("## Arredi (`p`)").nth(1).unwrap().split("##").next().unwrap().split('.').next().unwrap();
        list.split(',').map(|n| n.split_whitespace().collect()).collect()
    }

    #[test]
    fn ogni_arredo_ha_modello_e_scatole_plausibili() {
        let names = names();
        assert!(names.len() >= 43 && names.len() == BOXES.len(), "{} nomi, {} tabelle", names.len(), BOXES.len());
        for name in &names {
            assert!(BOXES.iter().any(|(n, _)| n == name), "{name}: manca nella tabella");
            assert!(gfx::EMBEDDED_GFX.iter().any(|(p, _)| *p == path(name)), "{name}: modello non incorporato");
            let parts = parts(name).unwrap();
            let (mut lo, mut hi, mut tris) = (Vec3::INFINITY, Vec3::NEG_INFINITY, 0);
            for (material, mesh) in parts.iter() {
                assert!(material.starts_with("textures/") || gfx::EMBEDDED_GFX.iter().any(|(p, _)| p.starts_with(&format!("{material}_a."))), "{name}: manca {material}");
                tris += mesh.indices.len() / 3;
                // La X della mesh e' specchiata rispetto al file.
                for v in &mesh.vertices { let p = v.pos * vec3(-1.0, 1.0, 1.0); (lo, hi) = (lo.min(p), hi.max(p)); }
            }
            let height = hi.y - lo.y;
            // larghi: l'editor puo' sostituire i modelli
            assert!((1..=60_000).contains(&tris), "{name}: {tris} triangoli");
            assert!((0.5..=2000.0).contains(&height), "{name}: da {} a {}", lo.y, hi.y);
            for (a, b) in boxes(name) {
                assert!(a.cmple(b).all() && a.is_finite() && b.is_finite(), "{name}: scatola {a}..{b}");
            }
        }
        assert!(boxes("inesistente").is_empty() && super::parts("inesistente").is_none());
    }

    #[test]
    fn unire_un_arredo_conserva_verso_e_normali() {
        let mut all = MeshData::default();
        let m = Mat4::from_translation(vec3(5.0, 0.0, 0.0)) * Mat4::from_rotation_y(1.0) * Mat4::from_scale(vec3(-1.0, 1.0, 1.0));
        for (_, part) in parts("cassa").unwrap().iter() { place(&mut all, part, m); place(&mut all, part, m); }
        for t in all.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| all.vertices[i as usize]);
            assert!((b.pos - a.pos).cross(c.pos - a.pos).dot(a.normal + b.normal + c.normal) >= 0.0);
        }
    }
}
