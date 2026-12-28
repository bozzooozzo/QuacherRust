//! Modelli fatti di parallelepipedi orientati, e menu principale.
use crate::game::{look, Actor};
use macroquad::prelude::*;
use crate::ui::{draw_text, measure_text};

static MODELS: std::sync::OnceLock<Vec<Vec<[Vec3; 3]>>> = std::sync::OnceLock::new();
const NAMES: [&str; 13] = ["soldato", "arma1", "arma2", "arma3", "arma4", "arma5", "arma6", "arma7", "arma8", "arma9", "arma10", "arma11", "arma12"];

/// Legge solo vertici e facce di un file OBJ.
fn parse_obj(text: &str) -> Vec<[Vec3; 3]> {
    let (mut v, mut tris) = (Vec::new(), Vec::new());
    for line in text.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("v") => {
                let n: Vec<f32> = it.filter_map(|x| x.parse().ok()).collect();
                if n.len() >= 3 {
                    v.push(vec3(-n[0], n[1], n[2])); // X invertita: il gioco usa +X = destra
                }
            }
            Some("f") => {
                let f: Vec<Vec3> = it.filter_map(|x| {
                    let i: i64 = x.split('/').next()?.parse().ok()?;
                    let i = if i < 0 { v.len() as i64 + i } else { i - 1 };
                    v.get(usize::try_from(i).ok()?).copied()
                }).collect();
                for k in 2..f.len() {
                    tris.push([f[0], f[k - 1], f[k]]);
                }
            }
            _ => {}
        }
    }
    tris.truncate(20000);
    tris
}

pub fn load_models() {
    let _ = std::fs::create_dir_all("assets/models");
    let _ = MODELS.set(NAMES.iter().map(|n| parse_obj(&std::fs::read_to_string(format!("assets/models/{n}.obj")).unwrap_or_default())).collect());
}

/// Disegna il modello personalizzato, se presente.
fn custom(i: usize, m: Mat4, col: Color) -> bool {
    let Some(tris) = MODELS.get().and_then(|a| a.get(i)).filter(|t| !t.is_empty()) else { return false };
    for chunk in tris.chunks(500) {
        let mut vertices = Vec::with_capacity(chunk.len() * 3);
        for t in chunk {
            let p = t.map(|q| m.transform_point3(q));
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            let l = 0.45 + 0.55 * n.dot(vec3(0.3, 0.9, 0.3).normalize()).abs();
            vertices.extend(p.map(|q| Vertex::new2(q, Vec2::ZERO, Color::new(col.r * l, col.g * l, col.b * l, 1.0))));
        }
        let indices = (0..vertices.len() as u16).collect();
        draw_mesh(&Mesh { vertices, indices, texture: None });
    }
    true
}

thread_local!(static TEX: std::cell::RefCell<Vec<Texture2D>> = Default::default());
// 0 pavimento, 1 muro, 2 cassa, 3 pietra, 4..8 corazze
const TEXTURES: [&str; 9] = ["pavimento_hd", "muro_hd", "cassa_hd", "pietra_hd", "armatura1_hd", "armatura2_hd", "armatura3_hd", "armatura4_hd", "armatura5_hd"];

fn pattern(kind: usize, x: u32, y: u32) -> f32 {
    let noise = ((x * 37 + y * 91 + x * y * 7) % 17) as f32 / 170.0;
    let edge = x == 0 || y == 0;
    let v: f32 = match kind {
        0 => if x % 16 == 0 || y % 16 == 0 { 0.7 } else { 0.95 },
        1 => if edge { 0.6 } else if (x == 3 || x == 28) && (y == 3 || y == 28) { 0.65 } else { 0.95 },
        2 => if x < 3 || y < 3 || x > 28 || y > 28 || x.abs_diff(y) < 3 { 0.65 } else if y % 7 == 0 { 0.8 } else { 1.0 },
        3 => if y % 8 == 0 || (x + (y / 8) * 8) % 16 == 0 { 0.65 } else { 0.95 },
        4 => if (x + y) % 16 < 4 { 0.65 } else { 1.0 },           // strisce
        5 => if (x / 8 + y / 8) % 2 == 0 { 1.0 } else { 0.6 },     // scacchi
        6 => if ((x / 5) * 7 + (y / 4) * 3 + x / 9) % 4 == 0 { 0.55 } else { 0.95 }, // mimetica
        7 => if x % 10 == 2 && y > 8 || y % 12 == 8 && x < 20 { 1.3 } else { 0.8 }, // circuiti
        _ => if (x % 8).abs_diff(4) + y % 6 < 3 { 0.8 } else { 1.0 }, // piume
    };
    (v - noise).clamp(0.0, 1.0)
}

/// Texture in assets/textures: create se mancano, poi puoi ridisegnarle.
pub fn load_textures() {
    let _ = std::fs::create_dir_all("assets/textures");
    let list = TEXTURES.iter().enumerate().map(|(k, name)| {
        let path = format!("assets/textures/{name}.png");
        if !std::path::Path::new(&path).exists() {
            // Texture tile 256x256: quattro volte la risoluzione precedente,
            // con micro-variazioni per evitare superfici piatte e ripetizioni evidenti.
            let mut img = Image::gen_image_color(256, 256, WHITE);
            for y in 0..256 {
                for x in 0..256 {
                    let base = pattern(k, x / 8, y / 8);
                    let grain = (((x * 73 + y * 151 + x * y * 19) % 29) as f32 / 290.0) - 0.05;
                    let fleck = if (x * 13 + y * 7) % 113 < 3 { 0.09 } else { 0.0 };
                    let v = (base + grain + fleck).clamp(0.0, 1.0);
                    img.set_pixel(x, y, Color::new(v, v, v, 1.0));
                }
            }
            img.export_png(&path);
        }
        let bytes = std::fs::read(&path).unwrap_or_default();
        let t = Texture2D::from_file_with_format(&bytes, Some(ImageFormat::Png));
        t.set_filter(FilterMode::Linear);
        t
    }).collect();
    TEX.with(|t| *t.borrow_mut() = list);
}

fn tex(i: usize) -> Option<Texture2D> {
    TEX.with(|t| t.borrow().get(i).cloned())
}

/// Parallelepipedo orientato; `top` rastrema la faccia superiore, `tile` ripete la texture.
fn shape(m: Mat4, c: Vec3, s: Vec3, top: f32, col: Color, texture: Option<Texture2D>, tile: f32) {
    let h = s * 0.5;
    let (mut vs, mut is): (Vec<Vertex>, Vec<u16>) = (vec![], vec![]);
    for (axis, sign, light) in [(0, 1.0, 0.8), (0, -1.0, 0.65), (1, 1.0, 1.0), (1, -1.0, 0.45), (2, 1.0, 0.9), (2, -1.0, 0.7)] {
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        let shade = Color::new(col.r * light, col.g * light, col.b * light, 1.0);
        let (nu, nv) = if tile > 0.0 { ((s[u] / tile).ceil().max(1.0) as u32, (s[v] / tile).ceil().max(1.0) as u32) } else { (1, 1) };
        for i in 0..nu {
            for j in 0..nv {
                let start = vs.len() as u16;
                for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                    let mut p = Vec3::ZERO;
                    p[axis] = sign * h[axis];
                    p[u] = -h[u] + s[u] * (i + a) as f32 / nu as f32;
                    p[v] = -h[v] + s[v] * (j + b) as f32 / nv as f32;
                    if p.y > 0.0 {
                        p.x *= top;
                        p.z *= top;
                    }
                    vs.push(Vertex::new2(m.transform_point3(c + p), vec2(a as f32, b as f32), shade));
                }
                is.extend([0, 1, 2, 0, 2, 3].map(|k| start + k));
                if is.len() >= 4200 {
                    draw_mesh(&Mesh { vertices: std::mem::take(&mut vs), indices: std::mem::take(&mut is), texture: texture.clone() });
                }
            }
        }
    }
    draw_mesh(&Mesh { vertices: vs, indices: is, texture });
}

/// Ombra dinamica semplificata: si allarga e si attenua quando il personaggio è in aria.
pub fn shadow(pos: Vec3, radius: f32, opacity: f32) {
    for layer in 0..4 {
        let k = 1.0 + layer as f32 * 0.16;
        let alpha = (opacity * (1.0 - layer as f32 * 0.19)).clamp(0.0, 0.38);
        draw_cube(pos + vec3(0.0, 0.025 + layer as f32 * 0.012, 0.0),
            vec3(radius * k, 0.08, radius * k), None, Color::new(0.008, 0.012, 0.02, alpha));
    }
}
pub fn cuboid(m: Mat4, c: Vec3, s: Vec3, col: Color) {
    shape(m, c, s, 1.0, col, None, 0.0);
}

/// Blocco di mappa con texture ripetuta.
pub fn block(a: Vec3, b: Vec3, col: Color, texture: usize) {
    // Piastrelle più ampie: riduce drasticamente i poligoni generati per pavimenti e pareti enormi.
    shape(Mat4::IDENTITY, (a + b) * 0.5, b - a, 1.0, col, tex(texture), 512.0);
}

pub fn frame(origin: Vec3, yaw: f32, pitch: f32) -> Mat4 {
    let f = look(yaw, pitch);
    let r = vec3(-yaw.sin(), 0.0, yaw.cos());
    Mat4::from_cols(r.extend(0.0), r.cross(f).extend(0.0), f.extend(0.0), origin.extend(1.0))
}

const STEEL: Color = Color::new(0.35, 0.37, 0.42, 1.0);
const DARK: Color = Color::new(0.15, 0.15, 0.18, 1.0);
const CHROME: Color = Color::new(0.75, 0.78, 0.85, 1.0);

/// Altezza del centro del mirino sul modello di MP5K e M4.
fn sight_height(w: usize) -> f32 {
    if w == 10 { 5.6 } else { 6.2 }
}

/// Mirino a riflesso: cornice vuota su un supporto, ci si guarda attraverso.
fn reflex_sight(m: Mat4, w: usize) {
    let (y, z) = (sight_height(w), -1.0);
    let b = |x: f32, y: f32, sx: f32, sy: f32, c: Color| cuboid(m, vec3(x, y, z), vec3(sx, sy, 1.2), c);
    b(0.0, y - 2.4, 4.8, 0.5, BLACK);
    b(0.0, y + 2.4, 4.8, 0.5, BLACK);
    b(-2.4, y, 0.5, 4.8, BLACK);
    b(2.4, y, 0.5, 4.8, BLACK);
    b(0.0, y - 3.0, 1.6, 0.9, DARK);
    b(0.0, y + 2.75, 1.0, 0.3, ORANGE);
}

fn gun(m: Mat4, w: usize, flash: f32) {
    if custom(w + 1, m, LIGHTGRAY) {
        return;
    }
    let t = get_time() as f32;
    let kick = flash.max(0.0);
    let b = |x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32, c: Color| {
        cuboid(m, vec3(x, y, z), vec3(sx, sy, sz), c)
    };
    let bolt = |x: f32, y: f32, z: f32, c: Color| {
        draw_sphere(m.transform_point3(vec3(x, y, z)), 0.48, None, c)
    };
    let barrel = |x: f32, y: f32, z: f32, width: f32, length: f32, c: Color| {
        b(x, y, z + length * 0.5, width, width, length, c);
        b(x, y, z + length - 0.7, width * 1.22, width * 1.22, 1.4, DARK);
        b(x, y, z + length + 0.15, width * 0.72, width * 0.72, 0.5, BLACK);
    };
    let grip = |x: f32, y: f32, z: f32| {
        b(x, y, z, 2.8, 5.8, 3.2, DARK);
        b(x, y - 0.4, z + 0.15, 2.9, 1.0, 3.3, STEEL);
        for k in 0..4 {
            b(x, y - 2.0 + k as f32 * 1.15, z + 1.72, 2.0, 0.28, 0.18, CHROME);
        }
    };
    let rail = |x: f32, y: f32, z: f32, length: f32| {
        b(x, y, z, 0.9, 0.65, length, CHROME);
        for k in 0..(length as i32 / 2).max(1) {
            b(x, y + 0.45, z - length * 0.5 + k as f32 * 2.0, 1.0, 0.25, 0.65, DARK);
        }
    };

    match w {
        // PICCOZZA: attrezzo da demolizione, manico lungo e testa appuntita.
        0 => {
            b(0.0, -0.5, 0.0, 1.7, 1.8, 17.0, BROWN);
            for z in [-5.0, 0.0, 5.0] {
                b(0.0, -0.5, z, 2.2, 2.0, 0.75, DARK);
            }
            b(0.0, 0.4, 8.0, 10.0, 3.0, 2.8, STEEL);
            b(-5.3, 0.4, 8.0, 2.2, 4.0, 2.8, CHROME);
            b(5.3, 0.4, 8.0, 2.2, 4.0, 2.8, CHROME);
            b(-8.1, 0.4, 8.0, 4.0, 1.4, 1.4, STEEL);
            b(8.1, 0.4, 8.0, 4.0, 1.4, 1.4, STEEL);
            b(0.0, 2.0, 8.0, 1.4, 1.3, 3.0, GOLD);
            // Impugnatura fasciata, rivetti della testa e filo di taglio.
            for z in [-6.0, -3.0, 0.0, 3.0, 6.0] { b(0.0, -0.5, z, 2.35, 0.28, 0.55, BROWN); }
            for x in [-4.5, 4.5] { bolt(x, 0.45, 8.0, CHROME); }
            b(0.0, 2.15, 9.65, 0.35, 0.25, 1.0, WHITE);
            return;
        }
        // SCHIOPPO: fucile a pompa classico con calcio, astina mobile e mirino.
        1 => {
            b(0.0, 0.0, -5.0, 3.4, 3.8, 7.0, BROWN);
            b(0.0, 0.2, 0.0, 3.8, 3.6, 8.0, DARK);
            b(0.0, 0.9, 3.0, 2.0, 2.0, 5.0, STEEL);
            barrel(0.0, 0.7, 4.0, 2.0, 10.0, STEEL);
            b(0.0, -2.0, 4.5 - kick * 8.0, 3.4, 2.2, 5.0, BROWN);
            b(0.0, -2.0, 7.2 - kick * 8.0, 3.8, 0.7, 0.8, CHROME);
            b(0.0, 2.0, 9.0, 1.0, 1.1, 1.0, CHROME);
            b(0.0, 1.4, -0.8, 1.0, 0.8, 2.4, DARK);
            grip(0.0, -4.0, -1.0);
            rail(0.0, 2.3, 1.0, 5.0);
            bolt(-1.9, 0.0, -2.0, CHROME);
            // Piastra del castello, finestrella d'espulsione e fascetta sul serbatoio.
            b(2.05, 0.25, -1.0, 0.22, 1.7, 3.0, CHROME);
            b(2.18, 0.35, -1.0, 0.12, 0.85, 1.7, BLACK);
            for z in [-2.0, 1.0, 4.0, 7.0] { b(0.0, -3.15, z, 3.55, 0.22, 0.35, DARK); }
            for x in [-1.6, 1.6] { bolt(x, 1.0, -3.0, CHROME); }
            return;
        }
        // DOPPIA CANNA: due canne parallele, bindella e legno laterale.
        2 => {
            b(0.0, -0.2, -5.0, 5.0, 4.0, 7.0, BROWN);
            b(0.0, 0.1, -0.2, 5.0, 3.6, 8.0, DARK);
            for x in [-1.25, 1.25] {
                barrel(x, 0.65, 3.0, 1.65, 11.0, STEEL);
                b(x, 1.65, 8.0, 0.55, 0.45, 7.0, CHROME);
                b(x, 0.65, 14.0, 2.0, 1.0, 0.8, BLACK);
            }
            b(0.0, 1.7, 8.0, 0.55, 0.55, 8.0, CHROME);
            b(0.0, -2.1, 3.0, 3.4, 2.0, 5.0, BROWN);
            grip(0.0, -4.0, -1.0);
            b(-2.8, 0.0, -1.5, 0.8, 2.0, 4.0, GOLD);
            b(2.8, 0.0, -1.5, 0.8, 2.0, 4.0, GOLD);
            // Cerniera, bindella superiore e perni separati delle due canne.
            for x in [-1.25, 1.25] { bolt(x, 2.0, -2.0, CHROME); b(x, 1.95, 4.0, 0.35, 0.3, 8.0, DARK); }
            b(0.0, 2.15, 6.0, 0.7, 0.25, 9.0, CHROME);
            b(0.0, -0.1, -5.0, 5.2, 0.35, 4.5, DARK);
            return;
        }
        // SPARACHIODI: utensile pneumatico con caricatore verticale di chiodi.
        3 => {
            b(0.0, 0.0, -1.0, 5.0, 5.0, 8.0, DARK);
            b(0.0, 1.0, 2.0, 3.2, 3.0, 6.0, STEEL);
            barrel(0.0, 0.2, 4.0, 1.25, 7.0, CHROME);
            b(0.0, -4.0, 0.0, 2.5, 7.0, 2.0, DARK);
            b(0.0, -7.5, 0.0, 3.6, 1.0, 5.0, STEEL);
            for k in 0..5 {
                b(0.0, -4.0 - k as f32 * 0.95, 1.35, 2.1, 0.38, 0.35, GOLD);
            }
            b(0.0, 2.9, -1.0, 2.0, 1.0, 3.0, ORANGE);
            b(-2.7, 0.0, -2.0, 0.8, 2.0, 5.0, CHROME);
            b(2.7, 0.0, -2.0, 0.8, 2.0, 5.0, CHROME);
            grip(0.0, -4.0, -4.0);
            bolt(-2.6, 1.4, -2.0, GOLD);
            bolt(2.6, 1.4, -2.0, GOLD);
            // Corpo pneumatico, griglia di raffreddamento e indicatore pressione.
            for side in [-1.0f32, 1.0] { for k in 0..4 { b(side * 2.75, -0.4 + k as f32 * 0.9, 0.0, 0.28, 0.35, 2.8, CHROME); } }
            b(0.0, 3.0, 1.4, 1.3, 0.45, 1.0, BLACK);
            b(0.0, 3.28, 1.4, 0.65, 0.12, 0.45, LIME);
            for z in [-2.5, 2.5] { bolt(0.0, 2.1, z, CHROME); }
            return;
        }
        // PERFORATORE: trapano industriale pesante con punta elicoidale e motore.
        4 => {
            b(0.0, 0.0, -3.0, 6.5, 6.0, 10.0, DARK);
            b(0.0, 0.2, 1.5, 5.0, 5.0, 5.0, STEEL);
            b(0.0, 0.2, 4.5, 3.6, 3.6, 4.0, CHROME);
            for x in [-2.7, 2.7] {
                b(x, 0.0, -3.0, 1.4, 5.0, 7.0, MAROON);
                b(x, 0.0, -3.0, 1.8, 1.0, 8.0, DARK);
            }
            barrel(0.0, 0.2, 5.0, 1.7, 7.0, STEEL);
            b(0.0, 0.2, 13.0, 1.1, 1.1, 4.0, CHROME);
            b(0.0, 0.2, 16.0, 0.55, 0.55, 3.0, GOLD);
            b(0.0, -4.0, -3.0, 3.0, 3.0, 4.0, DARK);
            b(0.0, 3.7, -4.0, 3.0, 1.0, 3.0, ORANGE);
            rail(0.0, 3.2, -1.0, 6.0);
            // Feritoie del motore, ghiera del mandrino e impugnatura antiscivolo.
            for side in [-1.0f32, 1.0] { for k in 0..4 { b(side * 3.28, 0.0, -5.0 + k as f32 * 1.35, 0.22, 2.0, 0.7, CHROME); } }
            for z in [5.0, 6.0, 7.0] { b(0.0, 0.2, z, 2.2, 2.2, 0.22, DARK); }
            b(0.0, 0.2, 16.0, 1.0, 1.0, 0.6, GOLD);
            b(0.0, -5.6, -3.0, 3.1, 0.35, 3.5, MAROON);
            return;
        }
        // LANCIAGRANATE: tamburo rotante, camera di lancio e impugnatura robusta.
        5 => {
            b(0.0, 0.0, -5.0, 5.5, 5.0, 8.0, DARKGREEN);
            b(0.0, 0.0, 0.0, 6.0, 6.0, 7.0, STEEL);
            draw_sphere(m.transform_point3(vec3(0.0, 0.0, 1.5)), 4.1, None, DARK);
            for k in 0..6 {
                let a = k as f32 * std::f32::consts::TAU / 6.0;
                let x = a.cos() * 2.7;
                let y = a.sin() * 2.7;
                draw_sphere(m.transform_point3(vec3(x, y, 1.5)), 0.95, None, GOLD);
            }
            barrel(0.0, 0.0, 2.5, 3.1, 9.0, STEEL);
            b(0.0, 2.4, 5.0, 4.8, 1.0, 7.0, DARK);
            b(0.0, -4.0, -3.0, 3.2, 4.5, 4.0, BROWN);
            grip(0.0, -5.0, -5.0);
            b(-3.2, 0.0, -4.0, 0.9, 2.0, 6.0, CHROME);
            b(3.2, 0.0, -4.0, 0.9, 2.0, 6.0, CHROME);
            b(0.0, 3.8, -3.0, 1.5, 1.0, 3.0, LIME);
            // Tamburo con pannelli di accesso, perni e numerazione delle camere.
            for side in [-1.0f32, 1.0] { for k in 0..3 { b(side * 3.15, -1.0 + k as f32 * 1.0, 1.5, 0.35, 0.45, 0.5, CHROME); } }
            b(0.0, 3.2, -4.5, 3.8, 0.35, 1.2, DARKGREEN);
            bolt(-2.8, 2.0, -4.0, GOLD); bolt(2.8, 2.0, -4.0, GOLD);
            return;
        }
        // LANCIARAZZI: tubo di lancio, testata, alette posteriori e mirino.
        6 => {
            b(0.0, 0.0, -5.0, 5.8, 5.8, 8.0, DARK);
            b(0.0, 0.0, 0.0, 5.0, 5.0, 13.0, STEEL);
            b(0.0, 0.0, 7.0, 5.5, 5.5, 1.4, DARK);
            b(0.0, 0.0, 8.0, 3.2, 3.2, 1.0, ORANGE);
            b(0.0, 0.0, 9.0, 1.7, 1.7, 7.0, DARK);
            for side in [-1.0f32, 1.0] {
                b(side * 3.1, 0.0, -4.0, 1.2, 4.0, 5.0, MAROON);
                b(side * 3.6, 0.0, -5.0, 2.4, 0.7, 3.0, CHROME);
            }
            b(0.0, 3.0, -2.0, 1.4, 1.0, 8.0, CHROME);
            b(0.0, 3.8, 1.0, 2.8, 1.0, 2.0, ORANGE);
            b(0.0, -3.0, -2.0, 3.0, 3.0, 5.0, DARK);
            grip(0.0, -5.0, -5.0);
            b(-3.1, 1.0, -1.0, 1.0, 1.0, 7.0, GOLD);
            b(3.1, 1.0, -1.0, 1.0, 1.0, 7.0, GOLD);
            // Fasce strutturali del tubo, marcature e supporti posteriori.
            for z in [-5.0, -1.0, 3.0, 7.0] { b(0.0, 0.0, z, 5.35, 5.35, 0.42, DARK); }
            b(0.0, 3.2, 2.0, 2.0, 0.25, 3.0, ORANGE);
            for side in [-1.0f32, 1.0] { bolt(side * 2.4, 2.2, -4.0, CHROME); }
            return;
        }
        // FOLGORATORE: condensatore centrale e due elettrodi con archi elettrici.
        7 => {
            b(0.0, 0.0, -4.0, 6.0, 5.5, 9.0, DARK);
            b(0.0, 0.0, 0.0, 4.5, 4.5, 8.0, STEEL);
            b(0.0, 0.0, 2.0, 2.7, 2.7, 5.0, SKYBLUE);
            for x in [-3.5, 3.5] {
                b(x, 0.5, 7.0, 1.5, 2.0, 11.0, CHROME);
                b(x, 0.5, 12.0, 2.0, 2.0, 1.0, GOLD);
                b(x, 0.5, 1.0, 2.0, 5.0, 3.0, DARK);
                for k in 0..3 {
                    b(x, 0.5, -3.0 + k as f32 * 3.0, 2.4, 0.55, 0.7, ORANGE);
                }
            }
            for k in 0..5 {
                let pulse = 0.9 + (t * 13.0 + k as f32 * 1.25).sin().abs() * 0.65;
                b(0.0, 0.0, 4.0 + k as f32 * 1.8, pulse, pulse, 0.75, SKYBLUE);
            }
            b(0.0, -4.0, -3.0, 3.0, 3.0, 4.0, DARK);
            grip(0.0, -5.0, -5.0);
            // Isolatori ceramici, bobine e indicatori di carica.
            for side in [-1.0f32, 1.0] { for k in 0..4 { b(side * 3.5, 0.5, 5.0 + k as f32 * 2.0, 1.8, 2.4, 0.55, if k % 2 == 0 { SKYBLUE } else { CHROME }); } }
            b(0.0, 3.0, -2.0, 2.0, 0.35, 3.5, BLACK);
            b(0.0, 3.25, -2.0, 1.1, 0.12, 2.0, LIME);
            if kick > 0.0 {
                for side in [-1.0f32, 1.0] {
                    b(side * 3.5, 0.5, 14.0, 1.2, 1.2, 2.0, WHITE);
                    b(side * 2.0, 0.5, 14.5, 1.0, 1.0, 2.0, SKYBLUE);
                }
            }
            return;
        }
        // FUCILE DI PRECISIONE: calcio, otturatore, canna lunga e ottica telescopica.
        9 => {
            b(0.0, -0.2, -7.0, 4.8, 4.0, 8.0, BROWN);
            b(0.0, 0.0, -1.0, 4.2, 4.2, 8.0, DARK);
            b(0.0, 0.0, 3.5, 3.2, 3.0, 7.0, STEEL);
            barrel(0.0, 0.4, 5.0, 1.35, 18.0, CHROME);
            b(0.0, 2.0, -0.2, 1.1, 1.1, 9.0, BLACK);
            b(0.0, 3.2, 1.5, 2.0, 1.0, 5.0, DARK);
            b(0.0, 4.3, 1.5, 1.4, 1.4, 4.0, CHROME);
            b(0.0, 4.3, 1.5, 0.8, 0.8, 3.0, BLACK);
            b(0.0, 4.3, 1.5, 0.3, 0.3, 2.0, SKYBLUE);
            b(0.0, -3.4, -2.0, 3.0, 4.5, 4.0, BROWN);
            b(0.0, -1.7, 5.5, 3.2, 1.2, 3.0, DARK);
            b(0.0, 1.7, -4.5, 2.2, 0.8, 3.0, CHROME);
            for z in [-6.0, -3.0, 0.0, 3.0, 6.0, 9.0, 12.0, 15.0] { b(0.0, 0.0, z, 2.0, 0.22, 0.32, DARK); }
            bolt(-2.2, 0.5, -2.0, CHROME); bolt(2.2, 0.5, -2.0, CHROME);
            return;
        }
        // SMG: arma compatta con caricatore curvo, canna corta e paramano.
        // MP5K: pistola mitragliatrice compatta, calcio ripiegabile e caricatore curvo.
        10 => {
            b(0.0, 0.0, -5.0, 4.2, 4.0, 7.0, DARK);
            b(0.0, 0.3, -0.5, 4.0, 3.5, 6.0, STEEL);
            barrel(0.0, 0.35, 2.2, 1.0, 7.0, CHROME);
            b(0.0, -2.8, -0.5, 2.6, 4.8, 2.8, DARK);
            b(0.0, -5.0, -1.0, 2.0, 1.0, 5.5, STEEL);
            b(0.0, -1.8, 2.0, 2.5, 2.0, 3.2, DARK);
            b(0.0, -4.6, 3.0, 2.2, 3.2, 2.0, STEEL);
            grip(0.0, -4.0, -2.0);
            b(0.0, 2.2, -1.0, 1.0, 0.7, 7.0, CHROME);
            reflex_sight(m, 10);
            for z in [-4.0, -1.0, 2.0, 5.0] { b(0.0, -1.4, z, 3.3, 0.22, 0.3, CHROME); }
            bolt(-2.0, 0.9, -2.0, GOLD); bolt(2.0, 0.9, -2.0, GOLD);
            return;
        }
        // M4 CQB: carabina corta con calcio telescopico, caricatore STANAG e ottica.
        11 => {
            b(0.0, 0.0, -7.0, 4.2, 4.0, 7.0, DARK);
            b(0.0, 0.2, -2.0, 4.0, 3.8, 8.0, STEEL);
            barrel(0.0, 0.5, 2.5, 1.1, 10.0, CHROME);
            b(0.0, -2.8, -2.0, 2.8, 5.2, 3.0, DARK);
            b(0.0, -4.7, -5.5, 3.0, 1.0, 5.0, STEEL);
            b(0.0, -2.0, 2.0, 3.0, 2.6, 4.0, DARK);
            b(0.0, -5.0, 1.5, 2.8, 4.0, 2.4, MAROON);
            b(0.0, 2.7, -1.0, 1.0, 0.6, 11.0, CHROME);
            reflex_sight(m, 11);
            grip(0.0, -4.0, -3.0);
            for z in [-4.0, -1.0, 2.0, 5.0, 8.0] { b(0.0, 2.5, z, 1.4, 0.22, 0.35, GOLD); }
            bolt(-2.2, 0.4, -3.0, CHROME); bolt(2.2, 0.4, -3.0, CHROME);
            return;
        }
        // RAY-GUN: pistola aliena compatta, camera energetica e ugello luminoso.
        _ => {
            b(0.0, 0.0, -3.5, 6.5, 5.0, 9.0, DARK);
            b(0.0, 0.5, 0.0, 5.0, 4.0, 8.0, STEEL);
            b(0.0, 1.0, 3.0, 4.0, 3.0, 6.0, VIOLET);
            b(0.0, 1.0, 6.5, 3.0, 3.0, 3.0, CHROME);
            b(0.0, 1.0, 8.5, 2.1, 2.1, 2.0, VIOLET);
            draw_sphere(m.transform_point3(vec3(0.0, 1.0, 2.5)), 2.0, None, SKYBLUE);
            b(0.0, 2.8, -1.0, 3.0, 1.0, 6.0, CHROME);
            b(0.0, 3.5, 1.0, 2.0, 0.7, 3.0, GOLD);
            b(0.0, -3.5, -3.0, 3.2, 4.0, 4.0, DARK);
            for side in [-1.0f32, 1.0] {
                b(side * 3.0, 0.0, -2.0, 1.0, 3.0, 6.0, VIOLET);
                b(side * 3.4, 0.5, 4.0, 0.8, 1.0, 4.0, SKYBLUE);
            }
            grip(0.0, -5.0, -5.0);
            // Radiatore laterale, viti del telaio e display di stato.
            for side in [-1.0f32, 1.0] { for k in 0..4 { b(side * 3.55, 0.0, -2.5 + k as f32 * 1.6, 0.3, 2.0, 0.8, CHROME); } }
            for x in [-2.3, 2.3] { bolt(x, 2.0, -3.0, CHROME); }
            b(0.0, 3.7, -3.0, 1.8, 0.22, 2.0, LIME);
            for k in 0..4 {
                let pulse = 0.8 + (t * 7.0 + k as f32 * 1.5).sin().abs() * 0.5;
                b(0.0, 0.0, -1.5 + k as f32 * 2.2, pulse, pulse, 0.6, VIOLET);
            }
            if kick > 0.0 {
                b(0.0, 1.0, 10.5, 3.8, 3.8, 1.0, WHITE);
            }
            return;
        }
    }
}
/// Arma in prima persona: `walk`/`amp` dondolio, `raise` 0..1 dopo il cambio.
pub fn viewmodel(eye: Vec3, yaw: f32, pitch: f32, w: usize, flash: f32, walk: f32, amp: f32, raise: f32, aiming: bool) {
    let t = get_time() as f32;
    let bob = vec3((walk * 0.5).cos() * amp, walk.sin().abs() * amp * 0.8 + (t * 1.8).sin() * 0.15, 0.0);
    let kick = flash.max(0.0) * 30.0;
    let swing = if w == 0 { flash.max(0.0) * 14.0 } else { kick * 0.08 };
    let ads = aiming && (w == 10 || w == 11);
    // Mirando, l'arma va al centro con il mirino sull'asse della visuale.
    let (offset, tilt) = if ads {
        (vec3(0.0, -0.45 * sight_height(w) - (1.0 - raise) * 9.0, 13.45 - kick * 0.25), 0.0)
    } else {
        (vec3(8.0, -7.5 - (1.0 - raise) * 9.0, 19.0 - if w == 0 { 0.0 } else { kick }) + bob, swing)
    };
    let local = frame(eye, yaw, pitch)
        * Mat4::from_translation(offset)
        * Mat4::from_rotation_x(tilt - (1.0 - raise) * 0.6)
        * Mat4::from_scale(Vec3::splat(0.45));
    gun(local, w, flash);
    // mani guantate
    cuboid(local, vec3(0.5, -4.0, -3.0), vec3(3.5, 3.0, 4.0), DARK);
    cuboid(local, vec3(3.0, -6.0, -8.0), vec3(3.5, 3.5, 8.0), STEEL);
    if flash > 0.02 && w != 0 {
        for (size, col) in [(vec3(6.0, 1.2, 1.2), ORANGE), (vec3(1.2, 6.0, 1.2), ORANGE), (vec3(2.5, 2.5, 4.0), YELLOW)] {
            cuboid(local * Mat4::from_translation(vec3(0.0, 0.3, 17.0)) * Mat4::from_rotation_z(t * 40.0), Vec3::ZERO, size, col);
        }
    }
}

/// Aggiorna lo stato dell'animazione dalla posizione disegnata.
pub fn animate(a: &mut Actor, p: Vec3, dt: f32) {
    let d = p - a.seen;
    let dt = dt.max(0.001);
    let flat = vec2(d.x, d.z);
    let step = flat.length().min(20.0);
    let k = (dt * 10.0).min(1.0);
    let (sin, cos) = a.yaw.sin_cos();
    let forward = flat.dot(vec2(cos, sin));
    let side = flat.dot(vec2(-sin, cos));
    // all'indietro il passo scorre al contrario
    a.walk += step * if forward < -0.5 { -0.055 } else { 0.055 };
    a.amp += ((step / dt / 250.0).min(1.0) - a.amp) * k;
    a.lean += ((side / dt / 320.0).clamp(-1.0, 1.0) - a.lean) * k;
    let airborne = (d.y / dt).abs() > 60.0;
    if a.jumping && !airborne {
        a.land = 1.0;
    }
    a.jumping = airborne;
    a.air += (airborne as i32 as f32 - a.air) * k;
    a.land = (a.land - dt * 4.0).max(0.0);
    if a.hp < a.last_hp {
        a.hurt = 1.0;
    }
    a.last_hp = a.hp;
    a.hurt = (a.hurt - dt * 5.0).max(0.0);
    a.dead = if a.hp <= 0 { a.dead + dt } else { 0.0 };
    a.seen = p;
}

fn camo_hash(x: i32, y: i32, seed: i32) -> f32 {
    let mut h = (x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263) ^ seed.wrapping_mul(1442695041)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

/// Rumore a valori interpolato, periodico su 64 pixel (le texture si ripetono senza cuciture).
fn camo_noise(x: f32, y: f32, cell: f32, seed: i32) -> f32 {
    let (fx, fy) = (x / cell, y / cell);
    let (x0, y0) = (fx.floor(), fy.floor());
    let (tx, ty) = ((fx - x0) * (fx - x0) * (3.0 - 2.0 * (fx - x0)), (fy - y0) * (fy - y0) * (3.0 - 2.0 * (fy - y0)));
    let period = (64.0 / cell) as i32;
    let at = |i: f32, j: f32| camo_hash((i as i32).rem_euclid(period), (j as i32).rem_euclid(period), seed);
    let top = at(x0, y0) * (1.0 - tx) + at(x0 + 1.0, y0) * tx;
    let bottom = at(x0, y0 + 1.0) * (1.0 - tx) + at(x0 + 1.0, y0 + 1.0) * tx;
    top * (1.0 - ty) + bottom * ty
}

fn camo_pattern(kind: usize, x: u32, y: u32) -> Color {
    let (fx, fy) = (x as f32, y as f32);
    let grain = (camo_hash(x as i32, y as i32, kind as i32) - 0.5) * 0.10;
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    let rgb = match kind {
        0 => {
            // cemento: macchie, giunti di dilatazione e piccoli fori
            let stain = camo_noise(fx, fy, 16.0, 1) * 0.5 + camo_noise(fx, fy, 8.0, 2) * 0.5;
            let base = 0.42 + stain * 0.16;
            let joint = if x % 32 == 0 || y % 32 == 0 { 0.62 } else { 1.0 };
            let pit = if camo_hash(x as i32 / 2, y as i32 / 2, 9) > 0.985 { 0.7 } else { 1.0 };
            [base * joint * pit, base * joint * pit * 1.01, base * joint * pit * 1.04]
        }
        1 => {
            // intonaco con pannelli e sporco in basso
            let panel = if x % 32 == 0 || y % 32 == 0 { 0.75 } else { 1.0 };
            let dirt = 0.86 + camo_noise(fx, fy, 16.0, 3) * 0.2 - (y as f32 / 64.0) * 0.06;
            mix([0.66, 0.64, 0.60], [0.74, 0.72, 0.68], camo_noise(fx, fy, 8.0, 4)).map(|c| c * panel * dirt)
        }
        2 => {
            // legno: assi orizzontali con venature e traversa a X
            let plank = (y / 16) as i32;
            let vein = (fx * 0.35 + camo_noise(fx, fy, 8.0, plank + 5) * 6.0).sin() * 0.05;
            let tone = 0.85 + camo_hash(plank, 0, 6) * 0.25 + vein;
            let seam = if y % 16 == 0 { 0.55 } else { 1.0 };
            let frame = if x < 4 || x > 59 || y < 4 || y > 59 || x.abs_diff(y) < 3 || (x + y).abs_diff(63) < 3 { 0.72 } else { 1.0 };
            [0.50 * tone * seam * frame, 0.34 * tone * seam * frame, 0.19 * tone * seam * frame]
        }
        3 => {
            // mattoni sfalsati con malta
            let (row, off) = ((y / 8) as i32, if (y / 8) % 2 == 0 { 0 } else { 8 });
            let (bx, by) = ((x + off) % 16, y % 8);
            let id = camo_hash(((x + off) / 16) as i32, row, 7);
            if bx == 0 || by == 0 {
                [0.62, 0.60, 0.56]
            } else {
                mix([0.55, 0.24, 0.17], [0.72, 0.36, 0.24], id).map(|c| c * (0.9 + camo_noise(fx, fy, 4.0, 8) * 0.2))
            }
        }
        _ => {
            // mimetiche: due strati di macchie su un colore di base
            let (c0, c1, c2) = match kind {
                4 => ([0.24, 0.28, 0.17], [0.13, 0.17, 0.10], [0.36, 0.30, 0.19]),
                5 => ([0.68, 0.58, 0.40], [0.52, 0.42, 0.28], [0.80, 0.72, 0.55]),
                6 => ([0.34, 0.35, 0.38], [0.18, 0.19, 0.22], [0.50, 0.51, 0.54]),
                7 => ([0.86, 0.88, 0.92], [0.62, 0.66, 0.72], [0.96, 0.97, 1.0]),
                _ => ([0.14, 0.15, 0.16], [0.07, 0.07, 0.08], [0.22, 0.23, 0.25]),
            };
            let a = camo_noise(fx, fy, 16.0, 20 + kind as i32);
            let b = camo_noise(fx, fy, 8.0, 40 + kind as i32);
            if a > 0.62 { c1 } else if b > 0.66 { c2 } else { c0 }
        }
    };
    Color::new((rgb[0] + grain).clamp(0.0, 1.0), (rgb[1] + grain).clamp(0.0, 1.0), (rgb[2] + grain).clamp(0.0, 1.0), 1.0)
}

thread_local!(static CAMO: std::cell::RefCell<Vec<Texture2D>> = const { std::cell::RefCell::new(Vec::new()) });

/// Mimetiche degli operatori (indici 4..=8), generate al primo utilizzo.
fn camo_tex(kind: usize) -> Option<Texture2D> {
    CAMO.with(|c| {
        let mut list = c.borrow_mut();
        if list.is_empty() {
            for k in 4..=8 {
                let mut img = Image::gen_image_color(64, 64, WHITE);
                for y in 0..64 {
                    for x in 0..64 {
                        img.set_pixel(x, y, camo_pattern(k, x, y));
                    }
                }
                let t = Texture2D::from_image(&img);
                t.set_filter(FilterMode::Linear);
                list.push(t);
            }
        }
        list.get(kind.checked_sub(4)?).cloned()
    })
}


const SKIN: [Color; 4] = [Color::new(0.87, 0.70, 0.58, 1.0), Color::new(0.66, 0.48, 0.36, 1.0), Color::new(0.45, 0.32, 0.24, 1.0), Color::new(0.93, 0.79, 0.68, 1.0)];
const LEATHER: Color = Color::new(0.2, 0.15, 0.11, 1.0);
const GEAR: Color = Color::new(0.09, 0.09, 0.1, 1.0);
/// (mimetica, copricapo, pelle, giubbotto, larghezza, altezza)
const OPERATORS: [(usize, u8, usize, Color, f32, f32); 8] = [
    (4, 1, 0, Color::new(0.22, 0.26, 0.17, 1.0), 1.0, 1.0),
    (6, 1, 1, Color::new(0.10, 0.10, 0.12, 1.0), 1.12, 1.03),
    (5, 2, 2, Color::new(0.55, 0.47, 0.33, 1.0), 0.94, 0.98),
    (4, 3, 3, Color::new(0.30, 0.24, 0.16, 1.0), 0.90, 1.02),
    (8, 4, 0, Color::new(0.07, 0.07, 0.08, 1.0), 1.0, 1.0),
    (7, 1, 1, Color::new(0.62, 0.64, 0.68, 1.0), 1.05, 0.99),
    (6, 5, 2, Color::new(0.10, 0.14, 0.24, 1.0), 0.98, 1.04),
    (5, 0, 3, Color::new(0.50, 0.42, 0.30, 1.0), 0.92, 0.97),
];

fn shade(c: Color, f: f32) -> Color {
    Color::new((c.r * f).min(1.0), (c.g * f).min(1.0), (c.b * f).min(1.0), 1.0)
}

/// Otto operatori originali con equipaggiamento diverso; il colore squadra è sulla fascia al braccio.
pub fn soldier(pos: Vec3, a: &Actor) {
    let (camo, helm, skin_i, vest, wide, tall) = OPERATORS[a.id as usize % 8];
    let team = [BLUE, RED, GREEN, PURPLE, YELLOW, PINK, ORANGE][a.id as usize % 7];
    let t = get_time() as f32 + a.id as f32;
    let fall = (a.dead * a.dead * 6.0).min(1.55);
    // tre cadute diverse: indietro, in avanti, di lato con avvitamento
    let pivot = frame(pos, a.yaw, 0.0) * Mat4::from_translation(vec3(0.0, fall * 4.0, 0.0));
    let death = match (a.frags.unsigned_abs() + a.id) % 3 {
        0 => Mat4::from_rotation_x(-fall),
        1 => Mat4::from_rotation_x(fall),
        _ => Mat4::from_rotation_y(fall * 2.0) * Mat4::from_rotation_z(fall),
    };
    let root = pivot * death * Mat4::from_rotation_z(-a.lean * 0.16) * Mat4::from_scale(vec3(1.0, tall, 1.0));
    if custom(0, root, team) {
        gun(root * Mat4::from_translation(vec3(6.0, 31.0, 14.0)), a.weapon, a.flash);
        return;
    }
    let flash = Color::new(1.0, 1.0 - 0.6 * a.hurt, 1.0 - 0.6 * a.hurt, 1.0);
    let skin = SKIN[skin_i];
    let part = |m: Mat4, c: [f32; 3], s: [f32; 3], top: f32, color: Color| shape(m, c.into(), s.into(), top, color, None, 0.0);
    let cam = |m: Mat4, c: [f32; 3], s: [f32; 3], top: f32| shape(m, c.into(), s.into(), top, flash, camo_tex(camo), 0.0);
    // gambe: anca e ginocchio ruotano, raccolte in salto
    for side in [-1.0f32, 1.0] {
        let phase = a.walk + if side > 0.0 { 0.0 } else { std::f32::consts::PI };
        let hip = phase.sin() * 0.75 * a.amp * (1.0 - a.air) - a.air * (0.7 + side * 0.25) - a.land * 0.5;
        let knee = phase.cos().max(0.0) * a.amp * 1.2 * (1.0 - a.air) + a.air * 1.3 + a.land;
        let thigh = root * Mat4::from_translation(vec3(side * 4.6 * wide, 24.0 - a.land * 4.0, 0.0)) * Mat4::from_rotation_z(a.lean * phase.sin() * 0.25) * Mat4::from_rotation_x(hip);
        cam(thigh, [0.0, -6.0, 0.0], [7.0 * wide, 13.0, 8.0], 1.1);
        part(thigh, [side * 3.6 * wide, -3.0, 1.0], [1.6, 5.0, 6.0], 1.0, GEAR); // tasca laterale
        let shin = thigh * Mat4::from_translation(vec3(0.0, -12.0, 0.0)) * Mat4::from_rotation_x(knee);
        part(shin, [0.0, 0.5, 3.8], [5.4 * wide, 3.2, 1.6], 1.0, GEAR); // ginocchiera
        cam(shin, [0.0, -6.0, 0.0], [6.0 * wide, 12.0, 6.8], 0.85);
        part(shin, [0.0, -10.4, 2.0], [6.6 * wide, 4.6, 11.0], 0.95, LEATHER); // anfibio
        part(shin, [0.0, -12.6, 2.0], [6.9 * wide, 1.0, 11.4], 1.0, GEAR);
    }
    // busto: respira da fermo, si inclina correndo
    let bob = (a.walk * 2.0).sin().abs() * a.amp * 1.5 + (t * 2.0).sin() * 0.4;
    let sway = (t * 0.9).sin() * 0.8 * (1.0 - a.amp);
    let body = root * Mat4::from_translation(vec3(sway, 24.0 + bob - a.land * 4.0, 0.0)) * Mat4::from_rotation_x(a.amp * 0.18 + a.land * 0.2 - a.hurt * 0.35) * Mat4::from_rotation_y((a.walk).sin() * a.amp * 0.12);
    part(body, [0.0, 1.5, 0.0], [12.0 * wide, 4.0, 8.4], 1.0, GEAR); // cintura
    cam(body, [0.0, 10.0, 0.0], [12.6 * wide, 14.0, 8.8], 1.05);
    part(body, [0.0, 13.0, 0.6], [14.2 * wide, 11.5, 9.8], 1.0, vest); // giubbotto
    part(body, [0.0, 13.5, 5.7], [9.6 * wide, 8.0, 1.4], 1.0, shade(vest, 1.35)); // piastra
    for x in [-4.4, 0.0, 4.4] {
        part(body, [x * wide, 6.8, 5.8], [3.5, 3.8, 2.4], 1.0, shade(vest, 0.7)); // caricatori
    }
    part(body, [0.0, 12.5, -7.0], [10.5 * wide, 11.0, 4.4], 0.9, shade(vest, 0.85)); // zaino
    part(body, [0.0, 19.6, 0.0], [4.4, 3.0, 4.6], 1.0, skin); // collo
    part(body, [-6.8 * wide, 16.0, -3.0], [2.6, 5.0, 2.2], 1.0, GEAR); // radio
    part(body, [-6.8 * wide, 20.6, -3.0], [0.5, 6.0, 0.5], 1.0, STEEL); // antenna
    let kick = a.flash.max(0.0) * 25.0;
    // braccia e arma seguono la mira
    let aim = body * Mat4::from_translation(vec3(0.0, 15.0, 0.0)) * Mat4::from_rotation_x(-a.pitch * 0.8 - a.air * 0.15) * Mat4::from_translation(vec3(0.0, -15.0, 0.0));
    for side in [-1.0f32, 1.0] {
        part(body, [side * 8.4 * wide, 18.5, 0.0], [4.6, 3.6, 6.0], 0.85, vest); // spallina
        cam(aim, [side * 9.2 * wide, 14.0, 1.0], [4.6, 9.0, 5.0], 1.1);
        part(aim, [side * 9.2 * wide, 9.6, 1.0], [5.0, 2.2, 5.4], 1.0, GEAR); // gomitiera
        cam(aim, [side * 7.0 * wide, 9.2, 7.5 - kick], [4.4, 4.4, 10.0], 0.9);
        part(aim, [side * 6.2 * wide, 9.2, 13.5 - kick], [4.4, 4.4, 4.6], 1.0, GEAR); // guanti
    }
    part(aim, [-9.4 * wide, 15.5, 1.0], [5.2, 2.2, 5.6], 1.0, team); // fascia di squadra
    part(body, [10.9 * wide, 18.5, 0.0], [0.6, 2.6, 3.2], 1.0, team); // toppa sulla spalla
    gun(aim * Mat4::from_translation(vec3(5.0, 8.0, 14.0 - kick)), a.weapon, a.flash);
    // testa e copricapo
    let head = body * Mat4::from_translation(vec3(0.0, 22.0, 0.0)) * Mat4::from_rotation_y((t * 0.8).sin() * 0.25 * (1.0 - a.amp));
    if helm == 3 {
        cam(head, [0.0, 5.0, -1.8], [11.0, 11.0, 9.0], 0.9); // cappuccio
    }
    part(head, [0.0, 3.5, 0.0], [8.4, 9.0, 8.8], 0.95, skin);
    let lens = |y: f32| {
        part(head, [0.0, y, 4.9], [9.4, 2.4, 1.2], 1.0, GEAR);
        part(head, [0.0, y, 5.6], [8.2, 1.5, 0.3], 1.0, Color::new(0.2, 0.45, 0.6, 1.0));
    };
    match helm {
        1 => {
            cam(head, [0.0, 8.0, 0.0], [10.4, 5.2, 10.8], 0.8);
            part(head, [0.0, -0.6, 3.4], [8.6, 0.6, 3.0], 1.0, GEAR); // sottogola
            for x in [-4.9, 4.9] {
                part(head, [x, 3.5, 0.5], [1.2, 3.2, 3.4], 1.0, GEAR); // cuffie
            }
            part(head, [0.0, 6.2, 3.0], [9.8, 0.8, 5.5], 1.0, GEAR);
            part(head, [0.0, 8.8, 5.4], [3.0, 2.0, 1.4], 1.0, GEAR);
            if a.id % 8 == 0 { lens(5.2); }
        }
        2 => {
            part(head, [0.0, 7.4, 0.0], [16.0, 0.9, 16.0], 1.0, shade(OPERATORS[2].3, 0.9));
            cam(head, [0.0, 9.4, 0.0], [9.6, 3.6, 9.6], 0.9);
            part(head, [0.0, -1.2, 0.8], [9.6, 3.2, 9.6], 1.0, Color::new(0.75, 0.68, 0.5, 1.0)); // sciarpa
        }
        4 => {
            part(head, [0.0, 4.5, 0.0], [9.0, 10.0, 9.4], 0.95, GEAR);
            part(head, [0.0, 4.9, 4.8], [7.0, 1.8, 0.3], 1.0, skin);
            lens(5.0);
        }
        5 => {
            part(head, [0.8, 8.8, 0.0], [11.6, 2.2, 11.6], 0.8, Color::new(0.5, 0.08, 0.1, 1.0));
            part(head, [-3.0, 8.4, 5.0], [2.0, 2.0, 0.6], 1.0, GOLD);
        }
        0 => {
            part(head, [0.0, 8.2, -0.5], [9.2, 3.2, 9.6], 0.9, Color::new(0.1, 0.07, 0.05, 1.0));
            part(head, [0.0, 6.9, 0.0], [9.4, 1.2, 9.8], 1.0, team);
            for x in [-2.8, 2.8] {
                part(head, [x, 2.2, 4.6], [2.2, 0.6, 0.3], 1.0, GEAR); // pittura sul viso
            }
        }
        _ => {}
    }
    if helm != 4 {
        part(head, [0.0, 2.9, 4.8], [1.4, 2.2, 1.0], 1.0, shade(skin, 0.88)); // naso
        part(head, [0.0, 0.9, 4.5], [3.0, 0.5, 0.4], 1.0, shade(skin, 0.6)); // bocca
    }
    for x in [-2.1, 2.1] {
        part(head, [x, 4.5, 4.5], [1.9, 1.2, 0.4], 1.0, Color::new(0.95, 0.95, 0.95, 1.0)); // occhio
        if helm != 4 {
            part(head, [x * 0.92, 4.5, 4.85], [0.9, 1.0, 0.3], 1.0, GEAR); // pupilla
            part(head, [x, 5.9, 4.6], [2.3, 0.55, 0.4], 1.0, shade(skin, 0.42)); // sopracciglio
        }
    }
}

/// Disegna il menu; ritorna la voce cliccata.
pub fn menu(ip: &str, error: &str, player_name: &str, page: &mut usize) -> Option<usize> {
    crate::ui::backdrop();
    let t = get_time() as f32;
    let sw = screen_width();
    let sh = screen_height();

    // Vetrina 3D: i personaggi sono il fulcro visivo, senza coprire i comandi.
    set_camera(&Camera3D {
        position: vec3(0.0, 78.0, 250.0),
        target: vec3(8.0, 34.0, 0.0),
        up: Vec3::Y,
        fovy: 43f32.to_radians(),
        z_near: 4.0,
        z_far: 2200.0,
        ..Default::default()
    });
    for (i, (x, z, w)) in [(-55.0, 24.0, 7), (-20.0, -18.0, 2), (20.0, 32.0, 6), (54.0, -12.0, 4), (82.0, 42.0, 5)].into_iter().enumerate() {
        let base = Mat4::from_translation(vec3(x, -5.0, z));
        shape(base, Vec3::ZERO, vec3(32.0, 8.0, 32.0), 0.85, DARK, None, 0.0);
        cuboid(base, vec3(0.0, 4.5, 0.0), vec3(25.0, 1.0, 25.0), Color::new(0.9, 0.34, 0.08, 1.0));
        let yaw = std::f32::consts::FRAC_PI_2 + (t * 0.55 + i as f32 * 1.7).sin() * 0.32;
        soldier(vec3(x, 0.0, z), &Actor { id: (i + (t / 8.0) as usize) as u32, yaw, weapon: w, hp: 100, ..Default::default() });
    }
    set_default_camera();

    // Pannello principale coerente con le altre schermate e adattato alla finestra.
    let panel_w = (sw * 0.36).clamp(360.0, 470.0).min(sw - 40.0);
    let panel_x = 38.0;
    let panel_y = 132.0;
    let panel_h = (sh - panel_y - 34.0).max(500.0).min(sh - 150.0);
    crate::ui::panel(panel_x, panel_y, panel_w, panel_h);
    draw_text("QUACHER", panel_x + 22.0, 91.0, 66.0, Color::new(0.0, 0.0, 0.0, 0.55));
    draw_text("QUACHER", panel_x + 18.0, 87.0, 66.0, GOLD);
    draw_rectangle(panel_x + 20.0, 99.0, 210.0, 3.0, ORANGE);
    draw_text("ARENA COMBAT  /  ONLINE & OFFLINE", panel_x + 22.0, 122.0, 14.0, LIGHTGRAY);

    let name = if player_name.trim().is_empty() { "OPERATORE" } else { player_name };
    let tag_w = measure_text(name, None, 20, 1.0).width + 54.0;
    let tag_x = (sw - tag_w - 28.0).max(panel_x + panel_w + 16.0);
    draw_rectangle(tag_x, 28.0, tag_w, 38.0, Color::new(0.025, 0.04, 0.075, 0.88));
    draw_rectangle(tag_x, 28.0, 3.0, 38.0, ORANGE);
    draw_circle(tag_x + 19.0, 47.0, 5.0, LIME);
    draw_text(name, tag_x + 32.0, 54.0, 20.0, WHITE);

    let mut chosen = None;
    let button_w = panel_w - 42.0;
    let start_y = panel_y + 26.0;
    let gap = if sh < 650.0 { 42.0 } else { 58.0 };
    let labels: &[&str] = match *page {
        1 => &["Deathmatch FFA", "Handicap Roulette", "Corsa alle armi", "CQB", "Indietro"],
        2 => &["Ospita partita", "Entra con codice", "Indietro"],
        _ => &["Pratica", "Singleplayer", "Multiplayer"],
    };
    for (i, label) in labels.iter().enumerate() {
        if crate::ui::button(label, panel_x + 21.0, start_y + i as f32 * gap, button_w) {
            chosen = Some(match *page {
                1 => [10, 11, 12, 13, 99][i],
                2 => [20, 21, 99][i],
                _ => [0, 1, 2][i],
            });
        }
    }
    if *page == 2 {
        let input_y = (panel_y + panel_h - 58.0).max(start_y + 2.0 * gap + 5.0);
        draw_text("CODICE STANZA", panel_x + 22.0, input_y, 14.0, GOLD);
        draw_text(&format!("{ip}_"), panel_x + 22.0, input_y + 28.0, 20.0, LIGHTGRAY);
        if !error.is_empty() {
            draw_text(error, panel_x + 22.0, (input_y + 52.0).min(sh - 8.0), 16.0, RED);
        }
    }
    if crate::ui::button("IMPOSTAZIONI", sw - 224.0, sh - 78.0, 190.0) { chosen = Some(3); }
    if crate::ui::button("ESCI DAL GIOCO", sw - 466.0, sh - 78.0, 230.0) { chosen = Some(5); }
    if *page != 0 && crate::ui::button("MENU PRINCIPALE", panel_x + 21.0, panel_y + panel_h - 54.0, button_w) {
        chosen = Some(99);
    }
    draw_text(concat!("v", env!("CARGO_PKG_VERSION")), sw - 90.0, sh - 10.0, 14.0, Color::new(0.72, 0.76, 0.84, 0.72));
    chosen
}
pub fn sky() {
    let drift = get_time() as f32 * 12.0;
    // Nuvole stratificate e morbide: più volumi sovrapposti, meno cubi piatti.
    for i in 0..14 {
        let x = ((i as f32 * 977.0 + drift) % 7000.0) - 3500.0;
        let z = ((i * 613) % 6000) as f32 - 3000.0;
        let y = 1500.0 + (i % 3) as f32 * 90.0;
        for (dx, dz, r) in [(0.0, 0.0, 180.0), (170.0, 60.0, 125.0), (-150.0, -50.0, 105.0), (35.0, 75.0, 135.0)] {
            draw_sphere(vec3(x + dx, y, z + dz), r, None, Color::new(0.82, 0.87, 0.94, 0.22));
        }
    }
    // Disco solare e alone atmosferico tenue.
    draw_sphere(vec3(2600.0, 2200.0, 3400.0), 310.0, None, Color::new(1.0, 0.78, 0.48, 0.10));
    draw_sphere(vec3(2600.0, 2200.0, 3400.0), 220.0, None, Color::new(1.0, 0.9, 0.68, 1.0));
}
