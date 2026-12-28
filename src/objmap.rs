//! Mappe in formato OBJ (per Blender): lettura ed esportazione.
//! Il nome dell'oggetto decide cos'e': rampa, rampax, spawn, salto/arrivo, altrimenti blocco.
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
                if let (Some(o), Some(n)) = (out.last_mut(), it.next().and_then(|m| m.strip_prefix("mat_")).and_then(|m| m.split('.').next()?.parse::<usize>().ok())) {
                    o.material = n.min(9);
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

fn num(v: f32) -> String {
    let v = (v.clamp(-448.0, 448.0) * 100.0).round() / 100.0;
    format!("{}", if v == 0.0 { 0.0 } else { v })
}

fn bounds(points: &[Vec3]) -> Option<(Vec3, Vec3)> {
    let first = *points.first()?;
    Some(points.iter().fold((first, first), |(a, b), p| (a.min(*p), b.max(*p))))
}

/// Converte un OBJ nel testo di una mappa. Il tipo è deciso dal nome dell'oggetto;
/// ogni solido diventa il parallelepipedo (o la rampa) che lo racchiude.
pub fn obj_to_map(obj: &str) -> Result<String, String> {
    let mut list: Vec<Object> = objects(obj).into_iter().filter(|o| !o.points.is_empty()).collect();
    list.sort_by(|a, b| a.name.cmp(&b.name)); // il pavimento (blocco_000) resta il primo
    let (mut records, mut pads, mut targets) = (vec![], vec![], std::collections::HashMap::new());
    let (mut half, mut extent) = (None, 0.0f32);
    let foot = |a: Vec3, b: Vec3| vec3((a.x + b.x) * 0.5, a.y, (a.z + b.z) * 0.5);
    let triple = |p: Vec3| format!("{} {} {}", num(p.x), num(p.y), num(p.z));
    for o in &list {
        let Some((a, b)) = bounds(&o.points) else { continue };
        if let Some(z) = o.name.strip_prefix("arena_z") {
            half = z.split('.').next().and_then(|z| z.parse::<f32>().ok());
        } else if o.name.starts_with("spawn") {
            records.push(format!("s {}", triple(foot(a, b))));
        } else if let Some(id) = o.name.strip_prefix("salto") {
            pads.push((id.to_string(), foot(a, b)));
        } else if let Some(id) = o.name.strip_prefix("arrivo") {
            targets.insert(id.to_string(), foot(a, b));
        } else {
            let kind = if o.name.starts_with("rampax") { "q" } else if o.name.starts_with("rampa") { "r" } else { "b" };
            let size = b - a;
            let material = if o.material > 0 { format!(" {}", o.material) } else { String::new() };
            records.push(format!("{kind} {} {}{material}", triple(a), triple(size)));
            extent = extent.max(a.x.abs()).max(a.z.abs()).max(b.x.abs()).max(b.z.abs());
        }
    }
    list.clear();
    for (id, from) in pads {
        let to = targets.get(&id).ok_or(format!("salto{id}: manca l'oggetto arrivo{id}"))?;
        records.push(format!("j {} {}", triple(from), triple(*to)));
    }
    if records.is_empty() { return Err("nessun oggetto nel file".into()); }
    let half = half.unwrap_or(extent - 1.0).clamp(12.0, 56.0);
    let text = format!("v;z {};{}", num(half), records.join(";"));
    if !crate::maps::validate(&text) {
        return Err(format!("mappa troppo grande: {} oggetti (massimo 300), {} caratteri (massimo 15000)", records.len(), text.len()));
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

    fn solid(&mut self, name: &str, kind: char, a: Vec3, b: Vec3) {
        let _ = writeln!(self.obj, "o {name}");
        let p = |x: bool, y: bool, z: bool| vec3(if x { b.x } else { a.x }, if y { b.y } else { a.y }, if z { b.z } else { a.z });
        let (o, l) = (false, true);
        // facce con i vertici in senso antiorario visti da fuori
        let faces: Vec<Vec<Vec3>> = match kind {
            // rampa alta a z minimo
            'r' => vec![
                vec![p(o, o, o), p(l, o, o), p(l, o, l), p(o, o, l)],
                vec![p(o, o, o), p(o, l, o), p(l, l, o), p(l, o, o)],
                vec![p(o, l, o), p(o, o, l), p(l, o, l), p(l, l, o)],
                vec![p(o, o, o), p(o, o, l), p(o, l, o)],
                vec![p(l, o, o), p(l, l, o), p(l, o, l)],
            ],
            // rampa alta a x minimo
            'q' => vec![
                vec![p(o, o, o), p(l, o, o), p(l, o, l), p(o, o, l)],
                vec![p(o, o, o), p(o, o, l), p(o, l, l), p(o, l, o)],
                vec![p(o, l, o), p(o, l, l), p(l, o, l), p(l, o, o)],
                vec![p(o, o, o), p(o, l, o), p(l, o, o)],
                vec![p(o, o, l), p(l, o, l), p(o, l, l)],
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

/// Converte il testo di una mappa in OBJ, un oggetto per blocco, con pavimento e muri.
fn map_to_obj(text: &str) -> Writer {
    let colors = [LIGHTGRAY, GRAY, BEIGE, BROWN, DARKGREEN, SKYBLUE, MAROON, GOLD, DARKBLUE, PURPLE];
    let e = crate::maps::half(text);
    let mut records: Vec<String> = vec![];
    if !text.starts_with("v;") {
        records.push(format!("b {} -1 {} {} 1 {}", -e, -e, 2.0 * e, 2.0 * e));
        records.push(format!("b {} 0 {} 1 16 {}", -e - 1.0, -e, 2.0 * e));
        records.push(format!("b {e} 0 {} 1 16 {}", -e, 2.0 * e));
        records.push(format!("b {} 0 {} {} 16 1", -e, -e - 1.0, 2.0 * e));
        records.push(format!("b {} 0 {e} {} 16 1", -e, 2.0 * e));
    }
    records.extend(text.trim().split(';').map(str::to_string));
    let mut w = Writer::default();
    let (mut solids, mut spawns, mut pads) = (0, 0, 0);
    let marker = |w: &mut Writer, name: String, p: Vec3, color: Color, material: &str| {
        let _ = writeln!(w.obj, "o {name}");
        w.material(material, color, None);
        let top = p + vec3(0.0, 1.75, 0.0);
        let ring = [p + vec3(-0.5, 0.0, -0.5), p + vec3(0.5, 0.0, -0.5), p + vec3(0.5, 0.0, 0.5), p + vec3(-0.5, 0.0, 0.5)];
        w.face(&ring, &[]);
        for i in 0..4 { w.face(&[ring[(i + 1) % 4], ring[i], top], &[]); }
    };
    for record in records {
        let mut it = record.split_whitespace();
        let Some(kind) = it.next() else { continue };
        let n: Vec<f32> = it.filter_map(|v| v.parse().ok()).collect();
        match (kind, n.as_slice()) {
            ("b" | "r" | "q", &[x, y, z, sx, sy, sz, ..]) => {
                let prefix = match kind { "r" => "rampa", "q" => "rampax", _ => "blocco" };
                let material = n.get(6).map_or(0, |m| m.clamp(0.0, 9.0) as usize);
                let name = format!("{prefix}_{solids:03}");
                solids += 1;
                // il materiale va scritto dentro l'oggetto, subito dopo il suo nome
                let start = w.obj.len();
                w.solid(&name, kind.chars().next().unwrap(), vec3(x, y, z), vec3(x + sx, y + sy, z + sz));
                if !w.materials.iter().any(|m| m.0 == format!("mat_{material}")) {
                    w.materials.push((format!("mat_{material}"), colors[material], None));
                }
                let after_name = start + w.obj[start..].find('\n').map_or(0, |i| i + 1);
                w.obj.insert_str(after_name, &format!("usemtl mat_{material}\n"));
            }
            ("s", &[x, z]) => { spawns += 1; marker(&mut w, format!("spawn_{spawns:02}"), vec3(x, 0.0, z), GREEN, "spawn"); }
            ("s", &[x, y, z]) => { spawns += 1; marker(&mut w, format!("spawn_{spawns:02}"), vec3(x, y, z), GREEN, "spawn"); }
            ("j", &[x, y, z, tx, ty, tz]) => {
                pads += 1;
                marker(&mut w, format!("salto_{pads:02}"), vec3(x, y, z), BLUE, "salto");
                marker(&mut w, format!("arrivo_{pads:02}"), vec3(tx, ty, tz), YELLOW, "arrivo");
            }
            _ => {}
        }
    }
    // cubetto che ricorda la mezza larghezza dell'arena
    w.solid(&format!("arena_z{e:.0}"), 'b', vec3(-0.25, -3.25, -0.25), vec3(0.25, -2.75, 0.25));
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
        let mut out: Vec<String> = map.iter().map(|b| format!("{:?} {:?} {} {} {}", b.min.round(), b.max.round(), b.ramp, b.ramp_axis, b.material)).collect();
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
        assert!(obj_to_map("o salto_01\nv 0 0 0\nv 1 0 0\nv 1 1 1\nf 1 2 3\n").is_err());
    }
}
