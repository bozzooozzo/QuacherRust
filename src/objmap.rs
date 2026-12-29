//! Mappe in formato OBJ (per Blender): lettura ed esportazione.
//! Il nome dell'oggetto decide cos'e' (vedi assets/maps/README.md); senza un nome noto e' un blocco.
use crate::maps::{Record, MATERIALS};
use macroquad::prelude::*;
use std::fmt::Write;
use std::path::Path;

// ---------------------------------------------------------------- OBJ -> mappa

struct Object { name: String, points: Vec<Vec3>, material: usize }

fn objects(obj: &str) -> Vec<Object> {
    let mut vertices = Vec::<Vec3>::new();
    let mut out = Vec::<Object>::new();
    for line in obj.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("o") => out.push(Object { name: it.collect::<Vec<_>>().join("_").to_ascii_lowercase(), points: vec![], material: 0 }),
            Some("v") => {
                let n: Vec<f32> = it.filter_map(|x| x.parse().ok()).collect();
                // un vertice illeggibile resta al suo posto per non sfasare gli indici
                vertices.push(if n.len() >= 3 { vec3(n[0], n[1], n[2]) } else { Vec3::ZERO });
            }
            Some("usemtl") => {
                if let (Some(o), Some(n)) = (out.last_mut(), it.next().and_then(material_number)) {
                    o.material = n;
                }
            }
            Some("f") => {
                if out.is_empty() { out.push(Object { name: String::new(), points: vec![], material: 0 }); }
                let object = out.last_mut().unwrap();
                for token in it {
                    let Some(i) = token.split('/').next().and_then(|x| x.parse::<i64>().ok()) else { continue };
                    let i = if i < 0 { vertices.len() as i64 + i } else { i - 1 };
                    if let Some(v) = usize::try_from(i).ok().and_then(|i| vertices.get(i)) { object.points.push(*v); }
                }
            }
            _ => {}
        }
    }
    out
}

/// "mat_07_mattoni_rossi", "mat_7", "mattoni_rossi" e le copie di Blender ("....001") danno 7.
fn material_number(name: &str) -> Option<usize> {
    let name = name.split('.').next()?.trim_start_matches("mat_");
    name.split('_').next()?.parse().ok().filter(|n| *n < MATERIALS.len()).or_else(|| MATERIALS.iter().position(|m| *m == name))
}

fn material_name(n: usize) -> String { format!("mat_{n:02}_{}", MATERIALS[n]) }

pub fn num(v: f32) -> String {
    let v = (v.clamp(-448.0, 448.0) * 100.0).round() / 100.0;
    if v == 0.0 { return "0".into(); }
    let text = v.to_string();
    // ".5" invece di "0.5": in rete ogni byte conta
    if v.abs() < 1.0 { text.replacen("0.", ".", 1) } else { text }
}

fn bounds(points: &[Vec3]) -> Option<(Vec3, Vec3)> {
    let first = *points.first()?;
    Some(points.iter().fold((first, first), |(a, b), p| (a.min(*p), b.max(*p))))
}

/// Tipo di rampa dalla forma: conta da che parte sta lo spigolo alto (cosi' si puo' ruotare in Blender).
fn ramp_kind(points: &[Vec3], a: Vec3, b: Vec3) -> Option<&'static str> {
    let top: Vec<Vec3> = points.iter().filter(|p| p.y > b.y - 0.02).copied().collect();
    let (lo, hi) = bounds(&top)?;
    let thin = |v: f32, size: f32| v < size * 0.05;
    match (thin(hi.x - lo.x, b.x - a.x), thin(hi.z - lo.z, b.z - a.z)) {
        (true, false) => Some(if lo.x - a.x < b.x - hi.x { "q" } else { "Q" }),
        (false, true) => Some(if lo.z - a.z < b.z - hi.z { "r" } else { "R" }),
        _ => None,
    }
}

/// Segnaposto di un arredo: il vertice alto sta sull'origine, quello piu' lontano indica il davanti.
fn prop_pose(points: &[Vec3], base: f32) -> Option<(Vec3, f32)> {
    let top = points.iter().copied().max_by(|a, b| a.y.total_cmp(&b.y))?;
    let flat = |p: &Vec3| vec2(p.x - top.x, p.z - top.z);
    let tip = points.iter().map(flat).max_by(|a, b| a.length().total_cmp(&b.length()))?;
    // gradi del formato: 0 guarda verso +Z, 90 verso -X
    Some((vec3(top.x, base, top.z), (-tip.x).atan2(tip.y).to_degrees().rem_euclid(360.0).round() % 360.0))
}

type Cell = [i64; 3];

/// Divide posizioni intere in serie a passo costante: (inizio, ripetizioni, passo).
fn series(mut cells: Vec<Cell>) -> Vec<(Cell, usize, Cell)> {
    let mut out = vec![];
    cells.sort();
    cells.dedup();
    while let Some(&start) = cells.first() {
        let (mut best, mut step) = (0, [0; 3]);
        let at = |by: Cell, k: usize| [0, 1, 2].map(|i| start[i] + by[i] * k as i64);
        for other in cells.iter().skip(1) {
            let by = [0, 1, 2].map(|i| other[i] - start[i]);
            let run = (1..).take_while(|k| cells.binary_search(&at(by, *k)).is_ok()).count();
            if run > best { (best, step) = (run, by); }
        }
        out.push((start, best, step));
        for k in 0..=best {
            if let Ok(i) = cells.binary_search(&at(step, k)) { cells.remove(i); }
        }
    }
    out
}

/// Riunisce gli elementi uguali a passo costante (e le serie di serie) in ripetizioni `x`: la mappa resta corta.
pub fn compact(records: Vec<String>) -> Vec<String> {
    let mut groups: Vec<(String, String, Vec<Cell>)> = vec![]; // cosa viene prima e dopo la posizione
    let mut out = vec![];
    for record in records {
        let words: Vec<&str> = record.split(' ').collect();
        let first = if words[0] == "p" { 2 } else { 1 };
        if !matches!(words[0], "b" | "r" | "q" | "R" | "Q" | "c" | "d" | "p") { out.push(record); continue; }
        let cell = [0, 1, 2].map(|i| (words[first + i].parse::<f32>().unwrap_or(0.0) * 100.0).round() as i64);
        let (head, tail) = (words[..first].join(" "), words[first + 3..].join(" "));
        match groups.iter_mut().find(|g| g.0 == head && g.1 == tail) {
            Some(g) => g.2.push(cell),
            None => groups.push((head, tail, vec![cell])),
        }
    }
    let text = |c: Cell| c.map(|v| num(v as f32 / 100.0)).join(" ");
    for (head, tail, cells) in groups {
        let mut rows: Vec<((usize, Cell), Vec<Cell>)> = vec![];
        for (start, times, step) in series(cells) {
            match rows.iter_mut().find(|r| r.0 == (times, step)) {
                Some(r) => r.1.push(start),
                None => rows.push(((times, step), vec![start])),
            }
        }
        for ((times, step), starts) in rows {
            for (start, times2, step2) in series(starts) {
                out.push(format!("{head} {} {tail}", text(start)).trim_end().to_string());
                if times > 0 { out.push(format!("x {times} {}", text(step))); }
                if times2 > 0 { out.push(format!("x {times2} {}{}", text(step2), if times > 0 { format!(" {}", times + 1) } else { String::new() })); }
            }
        }
    }
    out
}

/// Converte un OBJ nel testo di una mappa. Il tipo è deciso dal nome dell'oggetto;
/// ogni solido diventa il parallelepipedo (o la rampa) che lo racchiude.
pub fn obj_to_map(obj: &str) -> Result<String, String> {
    let mut list: Vec<Object> = objects(obj).into_iter().filter(|o| !o.points.is_empty()).collect();
    list.sort_by(|a, b| a.name.cmp(&b.name)); // il pavimento (blocco_000) resta il primo
    let (mut records, mut pads, mut targets) = (vec![], vec![], std::collections::HashMap::new());
    let (mut half, mut extent, mut environment) = (None, 0.0f32, String::new());
    let foot = |a: Vec3, b: Vec3| vec3((a.x + b.x) * 0.5, a.y, (a.z + b.z) * 0.5);
    let triple = |p: Vec3| format!("{} {} {}", num(p.x), num(p.y), num(p.z));
    for o in &list {
        let Some((a, b)) = bounds(&o.points) else { continue };
        let marker = [("spawn", "s"), ("vita", "h"), ("scudo", "a"), ("munizioni", "m"), ("attacco", "T"), ("difesa", "D")].into_iter().find(|(n, _)| o.name.starts_with(n));
        if let Some(z) = o.name.strip_prefix("arena_z") {
            half = z.split('.').next().and_then(|z| z.parse::<f32>().ok());
        } else if let Some(name) = o.name.strip_prefix("ambiente_") {
            environment = crate::maps::ENVIRONMENTS.iter().find(|e| name.starts_with(**e)).map_or(String::new(), |e| format!("e {e};"));
        } else if let Some((_, kind)) = marker {
            records.push(format!("{kind} {}", triple(foot(a, b))));
        } else if o.name.starts_with("sito") {
            records.push(format!("S {} {}", triple(a), triple(b - a)));
        } else if let Some(id) = o.name.strip_prefix("salto") {
            pads.push((id.to_string(), foot(a, b)));
        } else if let Some(id) = o.name.strip_prefix("arrivo") {
            targets.insert(id.to_string(), foot(a, b));
        } else if let Some(name) = o.name.strip_prefix("arredo_") {
            let name = name.trim_end_matches(|c: char| c == '_' || c == '.' || c.is_ascii_digit());
            let Some((at, angle)) = prop_pose(&o.points, a.y) else { continue };
            records.push(format!("p {name} {} {}", triple(at), num(angle)));
        } else {
            let detail = o.name.starts_with("dettaglio");
            let kind = if o.name.starts_with("rampa") {
                ramp_kind(&o.points, a, b).unwrap_or(if o.name.starts_with("rampax") { "q" } else { "r" })
            } else if detail { "d" } else if o.name.starts_with("collisione") { "c" } else { "b" };
            let size = vec3((b.x * 100.0).round() - (a.x * 100.0).round(), (b.y * 100.0).round() - (a.y * 100.0).round(), (b.z * 100.0).round() - (a.z * 100.0).round()) / 100.0;
            let material = if detail || (o.material > 0 && kind != "c") { format!(" {}", o.material) } else { String::new() };
            records.push(format!("{kind} {} {}{material}", triple(a), triple(size)));
            if !detail { extent = extent.max(a.x.abs()).max(a.z.abs()).max(b.x.abs()).max(b.z.abs()); }
        }
    }
    list.clear();
    for (id, from) in pads {
        let to = targets.get(&id).ok_or(format!("salto{id}: manca l'oggetto arrivo{id}"))?;
        records.push(format!("j {} {}", triple(from), triple(*to)));
    }
    if records.is_empty() { return Err("nessun oggetto nel file".into()); }
    let half = half.unwrap_or(extent - 1.0).clamp(12.0, 56.0);
    let count = records.len();
    let records = compact(records);
    let text = format!("v;z {};{environment}{}", num(half), records.join(";"));
    if !crate::maps::validate(&text) {
        return Err(format!("mappa troppo grande o nome di arredo sbagliato: {count} oggetti (massimo {}), {} righe dopo aver riunito le serie uguali (massimo {}), {} caratteri (massimo {})",
            crate::maps::MAX_ELEMENTS, records.len(), crate::maps::MAX_RECORDS, text.len(), crate::maps::MAX_BYTES));
    }
    Ok(text)
}

// ---------------------------------------------------------------- mappa -> OBJ

#[derive(Default)]
struct Writer { obj: String, materials: Vec<(String, Color, Option<String>)>, vertices: usize, uvs: usize }

impl Writer {
    fn material(&mut self, name: &str, color: Color, texture: Option<String>) {
        if !self.materials.iter().any(|m| m.0 == name) { self.materials.push((name.to_string(), color, texture)); }
        let _ = writeln!(self.obj, "usemtl {name}");
    }

    fn face(&mut self, points: &[Vec3], uvs: &[Vec2]) {
        let mut line = String::from("f");
        for (i, p) in points.iter().enumerate() {
            let _ = writeln!(self.obj, "v {} {} {}", p.x, p.y, p.z);
            self.vertices += 1;
            if let Some(uv) = uvs.get(i) {
                let _ = writeln!(self.obj, "vt {} {}", uv.x, 1.0 - uv.y);
                self.uvs += 1;
                let _ = write!(line, " {}/{}", self.vertices, self.uvs);
            } else {
                let _ = write!(line, " {}", self.vertices);
            }
        }
        self.obj.push_str(&line);
        self.obj.push('\n');
    }

    fn solid(&mut self, name: &str, kind: &str, a: Vec3, b: Vec3, material: Option<usize>) {
        let _ = writeln!(self.obj, "o {name}");
        if let Some(m) = material { self.material(&material_name(m), palette(m), None); }
        let p = |x: bool, y: bool, z: bool| vec3(if x { b.x } else { a.x }, if y { b.y } else { a.y }, if z { b.z } else { a.z });
        let (o, l) = (false, true);
        // facce con i vertici in senso antiorario visti da fuori
        let faces: Vec<Vec<Vec3>> = match kind {
            // rampa alta a z minimo
            "r" => vec![
                vec![p(o, o, o), p(l, o, o), p(l, o, l), p(o, o, l)],
                vec![p(o, o, o), p(o, l, o), p(l, l, o), p(l, o, o)],
                vec![p(o, l, o), p(o, o, l), p(l, o, l), p(l, l, o)],
                vec![p(o, o, o), p(o, o, l), p(o, l, o)],
                vec![p(l, o, o), p(l, l, o), p(l, o, l)],
            ],
            // rampa alta a x minimo
            "q" => vec![
                vec![p(o, o, o), p(l, o, o), p(l, o, l), p(o, o, l)],
                vec![p(o, o, o), p(o, o, l), p(o, l, l), p(o, l, o)],
                vec![p(o, l, o), p(o, l, l), p(l, o, l), p(l, o, o)],
                vec![p(o, o, o), p(o, l, o), p(l, o, o)],
                vec![p(o, o, l), p(l, o, l), p(o, l, l)],
            ],
            // rampa alta a z massimo
            "R" => vec![
                vec![p(o, o, o), p(l, o, o), p(l, o, l), p(o, o, l)],
                vec![p(o, o, l), p(l, o, l), p(l, l, l), p(o, l, l)],
                vec![p(o, o, o), p(o, l, l), p(l, l, l), p(l, o, o)],
                vec![p(o, o, o), p(o, o, l), p(o, l, l)],
                vec![p(l, o, o), p(l, l, l), p(l, o, l)],
            ],
            // rampa alta a x massimo
            "Q" => vec![
                vec![p(o, o, o), p(l, o, o), p(l, o, l), p(o, o, l)],
                vec![p(l, o, o), p(l, l, o), p(l, l, l), p(l, o, l)],
                vec![p(o, o, o), p(o, o, l), p(l, l, l), p(l, l, o)],
                vec![p(o, o, o), p(l, l, o), p(l, o, o)],
                vec![p(o, o, l), p(l, o, l), p(l, l, l)],
            ],
            _ => vec![
                vec![p(o, o, o), p(l, o, o), p(l, o, l), p(o, o, l)],
                vec![p(o, l, o), p(o, l, l), p(l, l, l), p(l, l, o)],
                vec![p(o, o, o), p(o, o, l), p(o, l, l), p(o, l, o)],
                vec![p(l, o, o), p(l, l, o), p(l, l, l), p(l, o, l)],
                vec![p(o, o, o), p(o, l, o), p(l, l, o), p(l, o, o)],
                vec![p(o, o, l), p(l, o, l), p(l, l, l), p(o, l, l)],
            ],
        };
        for f in faces { self.face(&f, &[]); }
    }

    fn save(self, dir: &Path, name: &str) -> std::io::Result<()> {
        let mut mtl = String::new();
        for (n, c, t) in &self.materials {
            let _ = writeln!(mtl, "newmtl {n}\nKd {:.4} {:.4} {:.4}", c.r, c.g, c.b);
            if let Some(t) = t { let _ = writeln!(mtl, "map_Kd {t}"); }
        }
        std::fs::write(dir.join(format!("{name}.mtl")), mtl)?;
        std::fs::write(dir.join(format!("{name}.obj")), format!("mtllib {name}.mtl\n{}", self.obj))
    }
}

/// Colore indicativo di un materiale, per riconoscerlo in Blender.
fn palette(material: usize) -> Color {
    const RGB: [u32; 37] = [0xb0b0b0, 0x9a9a96, 0x7d7a72, 0xd6c29a, 0xe6e2d8, 0x8fb0c4, 0x9db592, 0x9a4f3c, 0xc9a873, 0x8d8a82, 0x3d3e41,
        0x86827a, 0xc9d0cf, 0xe4e0da, 0x9c7a52, 0xb08a58, 0x2f5d8c, 0x9c3a2c, 0x80503a, 0x9aa3a8, 0x6f7678, 0x4a4f55, 0xd9b230, 0x6e5238,
        0xd8bf8a, 0x8c867c, 0x5c7d3a, 0xeef2f6, 0xb4d8e6, 0x6a655e, 0xa85a3a, 0x5a6478, 0xdcd8d0, 0xeeeeea, 0x9fc6d2, 0x5b3e28, 0x2b2b2b];
    Color::from_hex(RGB[material])
}

/// Converte il testo di una mappa in OBJ, un oggetto per elemento, con pavimento e muri.
fn map_to_obj(text: &str) -> Writer {
    let e = crate::maps::half(text);
    let mut records = crate::maps::records(text).unwrap_or_default();
    if !text.starts_with("v;") {
        let walls = [[-e, -1.0, -e, 2.0 * e, 1.0, 2.0 * e], [-e - 1.0, 0.0, -e, 1.0, 16.0, 2.0 * e], [e, 0.0, -e, 1.0, 16.0, 2.0 * e],
            [-e, 0.0, -e - 1.0, 2.0 * e, 16.0, 1.0], [-e, 0.0, e, 2.0 * e, 16.0, 1.0]];
        records.splice(0..0, walls.map(|n| Record { kind: "b", name: "", n: n.to_vec() }));
    }
    let mut w = Writer::default();
    let marker = |w: &mut Writer, name: String, p: Vec3, color: Color, material: &str| {
        let _ = writeln!(w.obj, "o {name}");
        w.material(material, color, None);
        let top = p + vec3(0.0, 1.75, 0.0);
        let ring = [p + vec3(-0.5, 0.0, -0.5), p + vec3(0.5, 0.0, -0.5), p + vec3(0.5, 0.0, 0.5), p + vec3(-0.5, 0.0, 0.5)];
        w.face(&ring, &[]);
        for i in 0..4 { w.face(&[ring[(i + 1) % 4], ring[i], top], &[]); }
    };
    for (i, record) in records.iter().enumerate() {
        match (record.kind, record.n.as_slice()) {
            (kind @ ("b" | "r" | "q" | "R" | "Q" | "c" | "d"), &[x, y, z, sx, sy, sz, ..]) => {
                let prefix = match kind { "b" => "blocco", "c" => "collisione", "d" => "dettaglio", _ => "rampa" };
                let material = record.n.get(6).map_or(0, |m| m.clamp(0.0, crate::maps::MAX_MATERIAL) as usize);
                w.solid(&format!("{prefix}_{i:03}"), kind, vec3(x, y, z), vec3(x + sx, y + sy, z + sz), Some(material));
            }
            ("s", &[x, z]) => marker(&mut w, format!("spawn_{i:03}"), vec3(x, 0.0, z), GREEN, "spawn"),
            ("s", &[x, y, z]) => marker(&mut w, format!("spawn_{i:03}"), vec3(x, y, z), GREEN, "spawn"),
            ("h", &[x, y, z]) => marker(&mut w, format!("vita_{i:03}"), vec3(x, y, z), RED, "vita"),
            ("a", &[x, y, z]) => marker(&mut w, format!("scudo_{i:03}"), vec3(x, y, z), SKYBLUE, "scudo"),
            ("m", &[x, y, z]) => marker(&mut w, format!("munizioni_{i:03}"), vec3(x, y, z), ORANGE, "munizioni"),
            (kind @ ("T" | "D"), &[x, .., z]) => {
                let y = if record.n.len() == 3 { record.n[1] } else { 0.0 };
                let (name, color) = if kind == "T" { ("attacco", ORANGE) } else { ("difesa", BLUE) };
                marker(&mut w, format!("{name}_{i:03}"), vec3(x, y, z), color, name);
            }
            ("S", &[x, y, z, sx, sy, sz]) => {
                let letter = if records[..i].iter().any(|r| r.kind == "S") { "b" } else { "a" };
                w.solid(&format!("sito_{letter}_{i:03}"), "b", vec3(x, y, z), vec3(x + sx, y + sy, z + sz), None);
            }
            ("j", &[x, y, z, tx, ty, tz]) => {
                marker(&mut w, format!("salto_{i:03}"), vec3(x, y, z), BLUE, "salto");
                marker(&mut w, format!("arrivo_{i:03}"), vec3(tx, ty, tz), YELLOW, "arrivo");
            }
            ("e", _) => w.solid(&format!("ambiente_{}", record.name), "b", vec3(-0.25, -4.25, -0.25), vec3(0.25, -3.75, 0.25), None),
            ("p", &[x, y, z, angle]) => {
                // freccia grande come l'arredo: punta sul davanti, vertice alto sull'origine
                let (lo, hi) = crate::props::boxes(record.name).into_iter().fold((Vec3::splat(-8.0), vec3(8.0, 16.0, 8.0)), |(a, b), (c, d)| (a.min(c), b.max(d)));
                let (side, back, high) = (lo.x.abs().max(hi.x) / 32.0, lo.z.abs() / 32.0, hi.y / 32.0);
                let turn = Mat4::from_translation(vec3(x, y, z)) * Mat4::from_rotation_y(-angle.to_radians());
                let at = |x: f32, y: f32, z: f32| turn.transform_point3(vec3(x, y, z));
                let (l, r, tip, top) = (at(-side, 0.0, -back), at(side, 0.0, -back), at(0.0, 0.0, side.hypot(back) * 1.15), at(0.0, high, 0.0));
                let _ = writeln!(w.obj, "o arredo_{}_{i:03}", record.name);
                w.material("arredo", VIOLET, None);
                for f in [[l, r, tip], [r, l, top], [tip, r, top], [l, tip, top]] { w.face(&f, &[]); }
            }
            _ => {}
        }
    }
    // cubetto che ricorda la mezza larghezza dell'arena
    w.solid(&format!("arena_z{e:.0}"), "b", vec3(-0.25, -3.25, -0.25), vec3(0.25, -2.75, 0.25), None);
    w
}


/// Esporta tutte le mappe in `dir`, pronte da aprire in Blender.
pub fn export(dir: &str) -> std::io::Result<usize> {
    let dir = Path::new(dir);
    std::fs::create_dir_all(dir)?;
    let mut count = 0;
    for stem in crate::maps::stems() {
        let Some(text) = crate::maps::load(&stem) else { continue };
        map_to_obj(&text).save(dir, &stem)?;
        count += 1;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solids(text: &str) -> Vec<String> {
        let (map, spawns, pads) = crate::maps::parse(text);
        let scene = crate::maps::scene(text);
        let brush = |b: &crate::physics::Brush| format!("{:?} {:?} {} {} {}", b.min.round(), b.max.round(), b.ramp, b.ramp_axis, b.material);
        // le scatole degli arredi seguono da nome, posizione e angolo, controllati qui sotto
        let mut out: Vec<String> = map.iter().filter(|b| !b.hidden).map(brush).collect();
        out.extend(scene.details.iter().map(|b| format!("d {}", brush(b))));
        out.extend(crate::maps::records(text).unwrap().iter().filter(|r| r.kind == "c").map(|r| format!("c {:?}", r.n)));
        out.extend(scene.props.iter().map(|p| format!("p {} {:?} {}", p.name, p.pos.round(), p.yaw.to_degrees().round().rem_euclid(360.0))));
        out.extend(scene.items.iter().map(|(k, p)| format!("{k:?} {:?}", p.round())));
        let teams = crate::maps::teams(text);
        out.extend(teams.sites.iter().enumerate().map(|(i, s)| format!("S {i} {:?} {:?}", s.0.round(), s.1.round())));
        out.extend(teams.attack.iter().map(|p| format!("T {:?}", p.round())).chain(teams.defend.iter().map(|p| format!("D {:?}", p.round()))));
        out.push(scene.environment.into());
        out.extend(spawns.iter().map(|s| format!("s {:?}", s.round())));
        out.extend(pads.iter().map(|p| format!("j {:?} {:?}", p.0.round(), p.1.round())));
        out.sort();
        out
    }

    #[test]
    fn ogni_mappa_resta_identica_dopo_esportazione_e_rilettura() {
        for stem in crate::maps::stems() {
            let text = crate::maps::load(&stem).unwrap();
            let back = obj_to_map(&map_to_obj(&text).obj).unwrap_or_else(|e| panic!("{stem}: {e}"));
            assert_eq!(solids(&text), solids(&back), "{stem}");
        }
    }

    #[test]
    fn un_cubo_nuovo_diventa_un_blocco_e_il_salto_vuole_l_arrivo() {
        let cube = "o Cube\nv 0 0 0\nv 2 0 0\nv 2 3 4\nf 1 2 3\n";
        assert_eq!(obj_to_map(cube).unwrap(), "v;z 12;b 0 0 0 2 3 4");
        assert_eq!(obj_to_map(&cube.replace("f 1", "usemtl mat_07_mattoni_rossi.001\nf 1")).unwrap(), "v;z 12;b 0 0 0 2 3 4 7");
        assert!(obj_to_map("o salto_01\nv 0 0 0\nv 1 0 0\nv 1 1 1\nf 1 2 3\n").is_err());
    }

    #[test]
    fn i_record_nuovi_sopravvivono_a_blender() {
        let text = "v;z 20;e notte;b -20 -1 -20 40 1 40 10;R 1 0 1 2 3 4 14;Q 5 0 5 4 1 2 14;r -5 0 1 2 1 4 2;q -9 0 5 4 1 2 2;c 9 0 9 1 1 1;\
            d 3 1 0 1 0.2 0.05 21;x 6 1.5 0 0;p cassa_militare 2 0 -3 90;x 3 0 0 2;p auto -7 0 -7 215;s 0 0 0;h 4 0 4;a 5 0 4;m 6 0 4";
        let back = obj_to_map(&map_to_obj(text).obj).unwrap();
        assert_eq!(solids(text), solids(&back));
        assert!(back.contains("x 6 1.5 0 0") && back.contains("x 3 0 0 2"), "serie non riunite: {back}");
    }
}
