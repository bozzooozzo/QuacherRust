//! Mappe private: quelle convertite dall'editor a partire dai giochi installati su questo PC.
//! Stanno in `mappe-private/` accanto al gioco, o in `%LOCALAPPDATA%\Quacher\mappe-private` (li' le mette l'editor, cosi'
//! le trovano sia il gioco installato sia quello compilato): `<nome>.map` nel formato solito, con un record `M <nome>:<firma>`
//! che richiama `<nome>.geo` (collisioni, forme, texture e luce). Non sono dentro l'eseguibile, Git le ignora e il
//! `.geo` non viene mai spedito: online ognuno deve averle convertite sul proprio PC.
use crate::physics::{Brush, Soup};
use macroquad::math::{vec2, vec3, IVec3, Vec2, Vec3};
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const DIR: &str = "mappe-private";
const MAGIC: &[u8; 8] = b"QMAPPA01";
/// Limiti di sicurezza: un file rovinato non deve riempire la memoria.
const MAX_SECTION: u32 = 400_000_000;

/// Nome valido per un record `M`: "mirage-cs2:1a2b3c4d".
pub fn valid(name: &str) -> bool { name.len() <= 60 && !name.starts_with('-') && name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b':') }

fn folders() -> Vec<PathBuf> {
    if let Some(d) = std::env::var_os("QUACHER_PRIVATE") { return vec![d.into()]; }
    let shared = std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Quacher").join(DIR));
    std::iter::once(PathBuf::from(DIR)).chain(shared).collect()
}
fn find(name: &str) -> PathBuf { let all: Vec<PathBuf> = folders().into_iter().map(|d| d.join(name)).collect(); all.iter().find(|p| p.is_file()).unwrap_or(&all[0]).clone() }
fn file(name: &str) -> PathBuf { find(&format!("{}.geo", name.split(':').next().unwrap_or(""))) }

/// Mappe private presenti e complete.
pub fn stems() -> Vec<String> {
    folders().into_iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().filter_map(|f| {
        let p = f.path();
        let stem = p.file_stem()?.to_str()?.to_string();
        (p.extension()? == "map" && p.with_extension("geo").is_file()).then_some(stem)
    }).collect()
}
pub fn load(stem: &str) -> Option<String> {
    let text = std::fs::read_to_string(find(&format!("{stem}.map"))).ok()?;
    let text = text.trim().to_string();
    (record(&text).is_some() && crate::maps::validate(&text)).then_some(text)
}

/// Il nome richiamato dal record `M`, se c'e'.
pub fn record(text: &str) -> Option<&str> { text.split(';').find_map(|i| i.trim().strip_prefix("M ")).map(str::trim) }

/// La mappa e' privata e su questo PC manca, o e' stata convertita da un'altra versione del gioco d'origine.
pub fn missing(text: &str) -> bool {
    record(text).is_some_and(|name| !valid(name) || !file(name).is_file() || load(name.split(':').next().unwrap_or("")).is_none_or(|t| record(&t) != Some(name)))
}

/// Una sezione del file, o tutte quelle con quel nome.
fn sections(name: &str, wanted: &str) -> Vec<Vec<u8>> {
    let Ok(mut f) = std::fs::File::open(file(name)) else { return vec![] };
    let mut head = [0u8; 8];
    if f.read_exact(&mut head).is_err() || head != *MAGIC { return vec![]; }
    let mut packed = vec![];
    let mut h = [0u8; 16];
    while f.read_exact(&mut h).is_ok() {
        let size = |k: usize| u32::from_le_bytes(h[k..k + 4].try_into().unwrap());
        let (full, z) = (size(8), size(12));
        if full > MAX_SECTION || z > MAX_SECTION { break; }
        if std::str::from_utf8(&h[..8]).is_ok_and(|n| n.trim() == wanted) {
            let mut b = vec![0; z as usize];
            if f.read_exact(&mut b).is_err() { break; }
            packed.push((b, full as usize));
        } else if f.seek(SeekFrom::Current(z as i64)).is_err() { break; }
    }
    crate::bake::parallel(packed.len(), |i| miniz_oxide::inflate::decompress_to_vec_with_limit(&packed[i].0, packed[i].1).unwrap_or_default())
}

struct Reader<'a> { b: &'a [u8], p: usize }
impl Reader<'_> {
    fn u32(&mut self) -> Option<u32> { self.p += 4; self.b.get(self.p - 4..self.p).map(|s| u32::from_le_bytes(s.try_into().unwrap())) }
    fn f32(&mut self) -> Option<f32> { self.u32().map(f32::from_bits).filter(|v| v.is_finite()) }
    fn vec3(&mut self) -> Option<Vec3> { Some(vec3(self.f32()?, self.f32()?, self.f32()?)) }
    fn take(&mut self, n: usize) -> Option<&[u8]> { let s = self.b.get(self.p..self.p.checked_add(n)?); self.p += n; s }
}

static LAST: Mutex<Option<(String, Option<Arc<Soup>>)>> = Mutex::new(None);

/// Il solido unico della mappa. Resta in memoria l'ultima: `parse` viene chiamato piu' volte per la stessa.
pub fn solid(name: &str) -> Option<Brush> {
    let mut last = LAST.lock().unwrap();
    if last.as_ref().is_none_or(|l| l.0 != name) { *last = Some((name.into(), read_solid(name).map(Arc::new))); }
    last.as_ref()?.1.clone().map(Brush::soup)
}
fn read_solid(name: &str) -> Option<Soup> {
    let b = sections(name, "solidi").into_iter().next()?;
    let mut r = Reader { b: &b, p: 0 };
    let (nv, nt) = (r.u32()? as usize, r.u32()? as usize);
    if nv > 4_000_000 || nt > 4_000_000 || nv * 12 + nt * 14 + 8 > b.len() { return None; }
    let verts: Vec<Vec3> = (0..nv).map(|_| r.vec3()).collect::<Option<_>>()?;
    let tris: Vec<[u32; 3]> = (0..nt).map(|_| Some([r.u32()?, r.u32()?, r.u32()?])).collect::<Option<_>>()?;
    let kind: Vec<[u8; 2]> = r.take(nt * 2)?.chunks_exact(2).map(|c| [c[0].min(36), c[1]]).collect();
    if tris.iter().flatten().any(|i| *i as usize >= nv) { return None; }
    Some(Soup::new(verts, tris, kind))
}

/// Vertice di un pezzo: posizione, texture, normale, luce, colore.
pub struct Point { pub pos: Vec3, pub uv: Vec2, pub normal: Vec3, pub light: Vec2, pub color: [u8; 4] }
/// `blend` = trasparente, `loose` = la luce sta nel colore dei vertici, `cut` = ritagliato (foglie, reti).
pub struct Piece { pub image: usize, pub blend: bool, pub loose: bool, pub cut: bool, /** Oggetti piccoli: da lontano non si disegnano. */ pub small: bool, pub points: Vec<Point>, pub index: Vec<u32> }
pub struct Scenery {
    pub to_sun: Vec3, /** Colore (0..1) e forza del sole. */ pub sun: Vec3, pub power: f32,
    pub origin: Vec3, pub cell: f32, pub n: IVec3, pub cells: Vec<Vec3>,
    pub images: Vec<Vec<u8>>, pub lightmap: (usize, usize, Vec<u8>), pub pieces: Vec<Piece>,
}

pub fn scenery(name: &str) -> Option<Scenery> {
    let b = sections(name, "luce").into_iter().next()?;
    let mut r = Reader { b: &b, p: 0 };
    let (to_sun, color, power, _top) = (r.vec3()?, r.vec3()?, r.f32()?, r.f32()?);
    let (origin, cell, n) = (r.vec3()?, r.f32()?, r.vec3()?.as_ivec3());
    if n.min_element() < 1 || n.max_element() > 400 { return None; }
    let cells = r.take((n.x * n.y * n.z) as usize * 3)?.chunks_exact(3).map(|c| vec3(c[0] as f32, c[1] as f32, c[2] as f32) / 255.0).map(|c| c * c).collect();
    let b = sections(name, "immagini").into_iter().next()?;
    let mut r = Reader { b: &b, p: 0 };
    let images = (0..r.u32()?.min(20_000)).map(|_| { let k = r.u32()? as usize; Some(r.take(k)?.to_vec()) }).collect::<Option<_>>()?;
    let b = sections(name, "ombre").into_iter().next()?;
    let mut r = Reader { b: &b, p: 0 };
    let (w, h) = (r.u32()? as usize, r.u32()? as usize);
    if w == 0 || h == 0 || w > 8192 || h > 8192 { return None; }
    let lightmap = (w, h, r.take(w * h * 4)?.to_vec());
    let raw = sections(name, "pezzo");
    let pieces = crate::bake::parallel(raw.len(), |i| piece(&raw[i])).into_iter().flatten().collect();
    Some(Scenery { to_sun: to_sun.normalize_or_zero(), sun: color, power, origin, cell, n, cells, images, lightmap, pieces })
}
fn piece(b: &[u8]) -> Option<Piece> {
    let mut r = Reader { b, p: 0 };
    let (image, kind, nv, ni) = (r.u32()? as usize, r.u32()?, r.u32()? as usize, r.u32()? as usize);
    if nv * 32 + ni * 4 + 16 > b.len() { return None; }
    let points = (0..nv).map(|_| {
        let (pos, uv) = (r.vec3()?, vec2(r.f32()?, r.f32()?));
        let t = r.take(12)?;
        let s = |k: usize| t[k] as i8 as f32 / 127.0;
        let l = |k: usize| u16::from_le_bytes([t[k], t[k + 1]]) as f32 / 65535.0;
        Some(Point { pos, uv, normal: vec3(s(0), s(1), s(2)).normalize_or(Vec3::Y), light: vec2(l(4), l(6)), color: [t[8], t[9], t[10], t[11]] })
    }).collect::<Option<Vec<_>>>()?;
    let index: Vec<u32> = (0..ni).map(|_| r.u32()).collect::<Option<_>>()?;
    if index.iter().any(|i| *i as usize >= nv) { return None; }
    Some(Piece { image, blend: kind & 1 != 0, loose: kind & 2 != 0, cut: kind & 4 != 0, small: kind & 8 != 0, points, index })
}

#[cfg(test)]
mod tests {
    #[test]
    fn un_nome_privato_non_esce_dalla_cartella() {
        for name in ["../segreto", "a/b", "a\\b", "C:x", "", "-x"] { let bad = format!("v;M {name};s 0 0"); assert!(!crate::maps::validate(&bad) || name.is_empty() || !super::file(name).to_string_lossy().contains(".."), "{name}"); }
        assert!(crate::maps::validate("v;M dust2-cs2:0a1b2c3d;s 0 0"));
        assert!(!crate::maps::validate("v;M a;M b;s 0 0"));
        assert!(super::missing("v;M non-c-e:00000000;s 0 0") && !super::missing("v;s 0 0"));
        // la mappa manca: niente solidi, ma nessun errore
        assert!(crate::maps::parse("v;M non-c-e:00000000;s 0 0").0.is_empty());
    }

    /// Con QUACHER_PRIVATE=<cartella>: da dove si cammina, superfici che fermano ma non si vedono, viste da dietro, senza texture o nere.
    #[test]
    #[ignore]
    fn cosa_manca_nelle_mappe_convertite() {
        use macroquad::math::{vec3, Vec3};
        for stem in super::stems() {
            let text = crate::maps::load(&stem).unwrap();
            let name = super::record(&text).unwrap().to_string();
            let (map, spawns, pads) = crate::maps::parse(&text);
            let nav = crate::nav::Nav::build(&map, &pads, &spawns, &[]);
            let s = super::scenery(&name).unwrap();
            let blank: Vec<bool> = s.images.iter().map(|b| image::load_from_memory(b).is_ok_and(|i| image::GenericImageView::dimensions(&i) == (4, 4))).collect();
            let (mut verts, mut tris, mut owner) = (vec![], vec![], vec![]);
            for (k, p) in s.pieces.iter().enumerate() {
                let first = verts.len() as u32;
                verts.extend(p.points.iter().map(|v| v.pos));
                for (n, t) in p.index.chunks_exact(3).enumerate() { tris.push([t[0] + first, t[1] + first, t[2] + first]); owner.push((k, n)); }
            }
            let shown = crate::physics::Soup::new(verts, tris, vec![[1, 0]; owner.len()]);
            let mut order = std::collections::HashMap::new();
            for (i, (k, n)) in owner.iter().enumerate() { let p = &s.pieces[*k]; let t = &p.index[n * 3..n * 3 + 3]; order.insert(t.iter().map(|x| p.points[*x as usize].pos.to_array().map(f32::to_bits)).collect::<Vec<_>>(), i); }
            let mut seed = 5u32;
            let mut random = |lo: f32, hi: f32| { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); lo + (hi - lo) * (seed >> 8) as f32 / 16_777_215.0 };
            let spots: Vec<Vec3> = nav.spots.iter().filter(|n| nav.in_main(**n)).map(|n| nav.pos(*n)).collect();
            let mut bad: std::collections::BTreeMap<(&str, [i32; 3], String), (usize, Vec3)> = Default::default();
            let (mut rays, mut wrong) = (0, 0);
            for p in spots.iter().step_by((spots.len() / 700).max(1)) {
                let eye = *p + vec3(0.0, 46.0, 0.0);
                for _ in 0..60 {
                    let (a, y) = (random(0.0, 6.283), random(-0.8, 0.5));
                    let to = eye + vec3(a.cos(), y, a.sin()).normalize() * 2500.0;
                    let (f, n, _) = crate::physics::trace_hit(eye, to, &map).unwrap_or((1.0, Vec3::Y, 0));
                    rays += 1;
                    let hit = shown.first(eye, to);
                    let at = eye.lerp(to, f);
                    let mut note = |what, extra: String, at: Vec3| { wrong += 1; let e = bad.entry((what, (at / 96.0).round().as_ivec3().to_array(), extra)).or_insert((0, eye)); e.0 += 1; };
                    match hit {
                        None => if f < 1.0 { note("invisibile", format!("n {:.0?}", n), at) },
                        Some((g, front, t)) => {
                            let there = eye.lerp(to, g);
                            if g > f + 0.012 { note("invisibile", format!("n {:.0?}", n), at); continue; }
                            let key: Vec<[u32; 3]> = shown.triangle(t).iter().map(|v| v.to_array().map(f32::to_bits)).collect();
                            let Some(&i) = order.get(&key) else { continue };
                            let (k, n) = owner[i];
                            let q = &s.pieces[k];
                            if !front && !q.cut { note("di spalle", format!("immagine {}", q.image), there); }
                            if blank[q.image] { note("senza texture", format!("immagine {}", q.image), there); }
                            let v = &q.points[q.index[n * 3] as usize];
                            let light = if q.loose { v.color } else { let (w, h, b) = &s.lightmap; let (x, y) = (((v.light.x * *w as f32) as usize).min(w - 1), ((v.light.y * *h as f32) as usize).min(h - 1)); let j = (y * w + x) * 4; [b[j], b[j + 1], b[j + 2], b[j + 3]] };
                            if light.iter().all(|c| *c < 12) { note("nera", format!("immagine {} {}", q.image, if q.loose { "vertici" } else { "mappa" }), there); }
                        }
                    }
                }
            }
            println!("{stem}: {rays} sguardi, {wrong} difetti");
            let mut l: Vec<_> = bad.into_iter().collect();
            l.sort_by_key(|x| std::cmp::Reverse(x.1 .0));
            let mut sums: std::collections::BTreeMap<&str, usize> = Default::default();
            for x in &l { *sums.entry(x.0 .0).or_default() += x.1 .0; }
            println!("{sums:?}");
            for ((what, at, extra), (n, eye)) in l.iter().take(45) { println!("{n:5} {what:14} {:?} {extra}  visto da {:.1} {:.1} {:.1}", at.map(|v| v * 3), eye.x / 32.0, eye.y / 32.0 - 1.4, eye.z / 32.0); }
        }
    }
}
