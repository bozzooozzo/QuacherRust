#[path = "../physics.rs"]
mod physics;
#[path = "../maps.rs"]
mod maps;

use macroquad::prelude::*;
use physics::Brush;
use std::path::{Path, PathBuf};

fn window_conf() -> Conf {
    Conf {
        window_title: "Quacher Dev Studio · Developer Preview".to_string(),
        window_width: 1440,
        window_height: 900,
        window_resizable: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Workspace { Map, Assets, Materials, Characters, Animations }

const WORKSPACES: [(&str, &str); 5] = [
    ("F1  MAPPE", "Mappe"), ("F2  ASSET", "Asset"), ("F3  MATERIALI", "Materiali"),
    ("F4  PERSONAGGI", "Personaggi"), ("F8  ANIMAZIONI", "Animazioni"),
];

fn draw_studio_tabs(active: Workspace) {
    let tabs = [Workspace::Map, Workspace::Assets, Workspace::Materials, Workspace::Characters, Workspace::Animations];
    draw_rectangle(0.0, 0.0, screen_width(), 58.0, Color::new(0.025, 0.032, 0.045, 0.98));
    draw_text("QUACHER DEV STUDIO", 18.0, 36.0, 20.0, GOLD);
    for (i, ((label, _), tab)) in WORKSPACES.iter().zip(tabs).enumerate() {
        let x = 270.0 + i as f32 * 174.0;
        let selected = active == tab;
        draw_rectangle(x, 10.0, 164.0, 38.0, if selected { Color::new(0.20, 0.24, 0.29, 1.0) } else { Color::new(0.07, 0.09, 0.12, 1.0) });
        draw_rectangle_lines(x, 10.0, 164.0, 38.0, 1.0, if selected { GOLD } else { Color::new(0.22, 0.27, 0.33, 1.0) });
        draw_text(label, x + 10.0, 35.0, 15.0, if selected { GOLD } else { LIGHTGRAY });
    }
}

fn draw_workspace_preview(workspace: Workspace) {
    let (title, subtitle, status, rows): (&str, &str, &str, [&str; 4]) = match workspace {
        Workspace::Assets => ("ASSET LIBRARY", "Importazione e gestione dei modelli 3D del gioco.", "In preparazione · glTF 2.0 / GLB · anteprima mesh e dipendenze", ["Modelli personaggi e props", "Armi e componenti", "Texture e mappe normal", "Importazione, validazione e cache"]),
        Workspace::Materials => ("MATERIAL WORKSHOP", "Libreria condivisa dei materiali PBR.", "In preparazione · metallic / roughness / normal / occlusion", ["Base color e texture", "Metallic e roughness", "Normal e ambient occlusion", "Emissive, alpha e preview"]),
        Workspace::Characters => ("CHARACTER WORKSHOP", "Costruzione e anteprima dei personaggi realistici.", "Prima priorità grafica · rig umanoide e silhouette FPS", ["Modello e parti equipaggiamento", "Scheletro e punti di attacco", "Materiali e varianti", "Preview in terza e prima persona"]),
        Workspace::Animations => ("ANIMATION WORKSHOP", "Timeline e stati di animazione del personaggio.", "In preparazione · clip glTF, blending e livelli animazione", ["Idle, walk e run", "Salto, atterraggio e hit reaction", "Mira, fuoco e ricarica", "Preview sincronizzata con il gioco"]),
        Workspace::Map => ("MAP WORKSHOP", "", "", ["", "", "", ""]),
    };
    clear_background(Color::new(0.045, 0.055, 0.072, 1.0));
    draw_text(title, 72.0, 150.0, 34.0, GOLD);
    draw_text(subtitle, 72.0, 190.0, 21.0, WHITE);
    draw_rectangle(72.0, 225.0, screen_width() - 144.0, 1.0, Color::new(0.28, 0.34, 0.42, 1.0));
    for (i, row) in rows.iter().enumerate() {
        let y = 280.0 + i as f32 * 68.0;
        draw_rectangle(72.0, y - 28.0, (screen_width() - 144.0).min(760.0), 48.0, Color::new(0.075, 0.09, 0.115, 1.0));
        draw_text(row, 94.0, y + 2.0, 19.0, LIGHTGRAY);
    }
    draw_text(status, 72.0, screen_height() - 54.0, 17.0, SKYBLUE);
    draw_text("Le aree condivideranno progetto, libreria asset e renderer.", 72.0, screen_height() - 26.0, 14.0, GRAY);
}

const MATERIALS: [&str; 9] = [
    "Cemento", "Legno", "Pietra", "Neon", "Oro",
    "Vetro", "Metallo", "Mattone", "Tecnico",
];
const COLORS: [Color; 9] = [
    Color::new(0.52, 0.55, 0.59, 1.0),
    Color::new(0.43, 0.27, 0.13, 1.0),
    Color::new(0.36, 0.39, 0.43, 1.0),
    Color::new(0.28, 0.58, 0.70, 1.0),
    Color::new(0.75, 0.57, 0.19, 1.0),
    Color::new(0.35, 0.68, 0.78, 0.72),
    Color::new(0.30, 0.34, 0.39, 1.0),
    Color::new(0.55, 0.25, 0.18, 1.0),
    Color::new(0.19, 0.48, 0.39, 1.0),
];

#[derive(Clone, Copy, PartialEq)]
enum Tool { Block, RampZ, Spawn, RampX, Booster, Select, Prefab }

const PREFABS: [&str; 7] = ["Cassa", "Barile", "Sacchi", "Colonna", "Scala", "Copertura", "Container"];
fn prefab_records(x: i32, y: i32, z: i32, kind: usize, material: usize) -> Vec<String> {
    let m = material + 1;
    let b = |dx: i32, dy: i32, dz: i32, w: i32, h: i32, d: i32, mat: usize| format!("b {} {} {} {} {} {} {}", x+dx, y+dy, z+dz, w, h, d, mat);
    match kind % PREFABS.len() {
        0 => vec![b(0,0,0,4,3,4,m), b(0,3,0,4,1,1,m), b(0,3,3,4,1,1,m)],
        1 => vec![b(1,0,1,2,1,2,7), b(1,1,1,2,2,2,7), b(1,3,1,2,1,2,7)],
        2 => vec![b(0,0,0,4,1,2,2), b(0,1,0,4,1,2,2), b(0,2,0,4,1,2,2)],
        3 => vec![b(1,0,1,2,6,2,m), b(0,6,0,4,1,4,m)],
        4 => vec![b(0,0,0,4,1,2,m), b(1,1,0,3,1,2,m), b(2,2,0,2,1,2,m), b(3,3,0,1,1,2,m)],
        5 => vec![b(0,0,0,5,1,1,m), b(0,0,4,5,1,1,m), b(0,0,1,1,1,3,m), b(4,0,1,1,1,3,m), b(0,3,0,5,1,5,m)],
        _ => vec![b(0,0,0,8,1,5,7), b(0,1,0,1,3,5,7), b(7,1,0,1,3,5,7), b(1,1,0,6,3,1,7), b(1,1,4,6,3,1,7), b(1,4,0,6,1,5,7)],
    }
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

fn map_text(items: &[String], auto_bounds: bool) -> String {
    let records = items.join(";");
    if auto_bounds { records } else if records.is_empty() { "v;".to_string() } else { format!("v;{records}") }
}

fn ray_to_plane(camera_pos: Vec3, target: Vec3, mouse: Vec2, plane_y: f32) -> Option<Vec3> {
    let forward = (target - camera_pos).normalize_or_zero();
    let world_up = if forward.dot(Vec3::Y).abs() > 0.98 { Vec3::Z } else { Vec3::Y };
    let right = forward.cross(world_up).normalize_or_zero();
    let up = right.cross(forward).normalize_or_zero();
    let nx = mouse.x / screen_width() * 2.0 - 1.0;
    let ny = 1.0 - mouse.y / screen_height() * 2.0;
    let aspect = screen_width() / screen_height().max(1.0);
    let tangent = (60.0f32.to_radians() * 0.5).tan();
    let direction = (forward + right * nx * aspect * tangent + up * ny * tangent).normalize_or_zero();
    if direction.y.abs() < 0.0001 { return None; }
    let distance = (plane_y - camera_pos.y) / direction.y;
    if distance < 0.0 { return None; }
    Some(camera_pos + direction * distance)
}

fn grid_coord(v: f32) -> i32 {
    (v / 32.0).round().clamp(-224.0, 224.0) as i32
}

fn draw_grid() {
    let grid = Color::new(0.24, 0.29, 0.34, 0.72);
    let axis_x = Color::new(0.85, 0.28, 0.24, 0.95);
    let axis_z = Color::new(0.25, 0.55, 0.92, 0.95);
    for i in -224..=224 {
        let p = i as f32 * 32.0;
        let c = if i == 0 { axis_x } else { grid };
        draw_line_3d(vec3(p, 0.0, -224.0 * 32.0), vec3(p, 0.0, 224.0 * 32.0), c);
        let c = if i == 0 { axis_z } else { grid };
        draw_line_3d(vec3(-224.0 * 32.0, 0.0, p), vec3(224.0 * 32.0, 0.0, p), c);
    }
}

fn brush_material(b: &Brush) -> Color {
    COLORS[b.material.saturating_sub(1).min(8)]
}

fn draw_map(map: &[Brush], spawns: &[Vec3], pads: &[(Vec3, Vec3)]) {
    for b in map {
        let size = b.max - b.min;
        let center = (b.max + b.min) * 0.5;
        let color = if b.ramp {
            Color::new(brush_material(b).r * 0.82, brush_material(b).g * 0.82, brush_material(b).b * 0.82, 1.0)
        } else { brush_material(b) };
        draw_cube(center, size, None, color);
        draw_cube_wires(center, size, Color::new(0.06, 0.08, 0.10, 1.0));
        if b.ramp {
            let top_a = vec3(b.min.x, b.max.y, b.min.z);
            let top_b = vec3(b.max.x, b.max.y, b.min.z);
            let low_a = vec3(b.min.x, b.min.y, b.max.z);
            let low_b = vec3(b.max.x, b.min.y, b.max.z);
            draw_line_3d(top_a, low_a, WHITE);
            draw_line_3d(top_b, low_b, WHITE);
        }
    }
    for p in spawns {
        draw_sphere(*p + Vec3::Y * 12.0, 10.0, None, GREEN);
        draw_line_3d(*p, *p + Vec3::Y * 72.0, GREEN);
    }
    for (from, velocity) in pads {
        let to = *from + *velocity * 0.35;
        draw_sphere(*from, 9.0, None, ORANGE);
        draw_line_3d(*from, to, ORANGE);
        draw_sphere(to, 7.0, None, YELLOW);
    }
}

fn panel(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, Color::new(0.035, 0.045, 0.06, 0.94));
    draw_rectangle_lines(x, y, w, h, 1.0, Color::new(0.30, 0.36, 0.43, 1.0));
}

fn edit_brush(item: &mut String, dx: i32, dy: i32, dz: i32, dh: i32, material: Option<usize>) {
    let mut parts: Vec<String> = item.split_whitespace().map(str::to_string).collect();
    if parts.len() < 7 || !matches!(parts.first().map(String::as_str), Some("b" | "r" | "q")) { return; }
    for (index, delta) in [(1, dx), (2, dy), (3, dz)] {
        if delta != 0 {
            if let Ok(value) = parts[index].parse::<i32>() { parts[index] = (value + delta).clamp(-224, 224).to_string(); }
        }
    }
    if dh != 0 {
        if let Ok(value) = parts[5].parse::<i32>() { parts[5] = (value + dh).clamp(1, 448).to_string(); }
    }
    if let Some(material) = material {
        if parts.len() == 7 { parts.push((material + 1).to_string()); }
        else { parts[7] = (material + 1).to_string(); }
    }
    *item = parts.join(" ");
}

fn save_file(path: &Path, items: &[String], auto_bounds: bool) -> Result<(), String> {
    let text = map_text(items, auto_bounds);
    if !maps::validate(&text) { return Err("La mappa non supera la validazione del formato .map".into()); }
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    std::fs::write(path, text).map_err(|e| e.to_string())
}

#[macroquad::main(window_conf)]
async fn main() {
    if !cfg!(debug_assertions) {
        if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
            if !dir.join("Cargo.toml").exists() && !dir.ends_with("release") {
                let _ = std::env::set_current_dir(dir);
            }
        }
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let source_path = args.iter().enumerate().find(|(i, a)| {
        !a.starts_with("--") && !args.get(i.saturating_sub(1)).is_some_and(|p| p == "--builtin" || p == "--new")
    }).map(|(_, a)| PathBuf::from(a));
    let builtin_name = args.windows(2).find(|a| a[0] == "--builtin").map(|a| a[1].clone());
    let mut map_name = args.windows(2).find(|a| a[0] == "--new").map(|a| a[1].clone())
        .or_else(|| builtin_name.clone())
        .or_else(|| source_path.as_ref().and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_string())))
        .unwrap_or_else(|| "MiaMappa".into());
    let builtin_text = builtin_name.as_ref().and_then(|name| maps::all().into_iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, text)| text));
    let initial = source_path.as_ref().and_then(|p| std::fs::read_to_string(p).ok())
        .or(builtin_text).unwrap_or_else(|| "v;".into());
    let mut auto_bounds = !initial.starts_with("v;");
    let mut items: Vec<String> = initial.split(';').filter(|s| !s.trim().is_empty() && s.trim() != "v")
        .map(|s| s.trim().to_string()).collect();
    if !maps::validate(&map_text(&items, auto_bounds)) { items.clear(); auto_bounds = false; }
    let mut tool = Tool::Block;
    let mut prefab_kind = 0usize;
    let mut material = 0usize;
    let mut base = 0i32;
    let mut height = 4i32;
    let mut start: Option<(i32, i32)> = None;
    let mut booster_start: Option<(i32, i32)> = None;
    let mut selected: Option<usize> = None;
    let (mut yaw, mut pitch, mut distance) = (0.82f32, 0.62f32, 1850.0f32);
    let mut target = vec3(0.0, 0.0, 0.0);
    let mut last_mouse = mouse_position();
    let mut top_view = false;
    let mut status = "Pronto · Ctrl+S salva, F5 esporta, F6 prova nel gioco".to_string();
    let mut status_until = 0.0f64;
    let mut workspace = Workspace::Map;

    loop {
        if is_key_pressed(KeyCode::F1) { workspace = Workspace::Map; }
        if is_key_pressed(KeyCode::F2) { workspace = Workspace::Assets; }
        if is_key_pressed(KeyCode::F3) { workspace = Workspace::Materials; }
        if is_key_pressed(KeyCode::F4) { workspace = Workspace::Characters; }
        if is_key_pressed(KeyCode::F8) { workspace = Workspace::Animations; }
        let tab_mouse = mouse_position();
        if is_mouse_button_pressed(MouseButton::Left) && tab_mouse.1 >= 8.0 && tab_mouse.1 <= 52.0 {
            let index = ((tab_mouse.0 - 270.0) / 174.0).floor() as i32;
            workspace = match index { 0 => Workspace::Map, 1 => Workspace::Assets, 2 => Workspace::Materials, 3 => Workspace::Characters, 4 => Workspace::Animations, _ => workspace };
        }
        if workspace != Workspace::Map {
            draw_workspace_preview(workspace);
            draw_studio_tabs(workspace);
            last_mouse = mouse_position();
            next_frame().await;
            continue;
        }
        let map_string = map_text(&items, auto_bounds);
        let (brushes, spawns, pads) = maps::parse(&map_string);
        let mouse = mouse_position();
        let delete_click = is_mouse_button_pressed(MouseButton::Right) && is_key_down(KeyCode::LeftShift);
        if is_mouse_button_down(MouseButton::Right) && !is_key_down(KeyCode::LeftShift) {
            let delta = vec2(mouse.0 - last_mouse.0, mouse.1 - last_mouse.1);
            yaw -= delta.x * 0.006;
            pitch = (pitch + delta.y * 0.006).clamp(0.12, 1.48);
        }
        if is_key_down(KeyCode::W) { target += vec3(yaw.cos(), 0.0, yaw.sin()) * 14.0; }
        if is_key_down(KeyCode::S) && !is_key_down(KeyCode::LeftControl) { target -= vec3(yaw.cos(), 0.0, yaw.sin()) * 14.0; }
        if is_key_down(KeyCode::A) { target += vec3(yaw.sin(), 0.0, -yaw.cos()) * 14.0; }
        if is_key_down(KeyCode::D) { target -= vec3(yaw.sin(), 0.0, -yaw.cos()) * 14.0; }
        if is_key_down(KeyCode::Q) { target.y -= 12.0; }
        if is_key_down(KeyCode::E) { target.y += 12.0; }
        distance = (distance - mouse_wheel().1 * 100.0).clamp(250.0, 9000.0);
        if is_key_pressed(KeyCode::Key1) { tool = Tool::Block; }
        if is_key_pressed(KeyCode::Key2) { tool = Tool::RampZ; }
        if is_key_pressed(KeyCode::Key3) { tool = Tool::Spawn; }
        if is_key_pressed(KeyCode::Key4) { tool = Tool::RampX; }
        if is_key_pressed(KeyCode::Key5) { tool = Tool::Booster; }
        if is_key_pressed(KeyCode::Key6) { tool = Tool::Select; }
        if is_key_pressed(KeyCode::Key7) { tool = Tool::Prefab; }
        if is_key_pressed(KeyCode::P) { prefab_kind = (prefab_kind + 1) % PREFABS.len(); tool = Tool::Prefab; }
        if is_key_pressed(KeyCode::M) {
            material = (material + 1) % MATERIALS.len();
            if let Some(index) = selected { if let Some(item) = items.get_mut(index) { edit_brush(item, 0, 0, 0, 0, Some(material)); } }
        }
        if is_key_pressed(KeyCode::Up) {
            if let Some(index) = selected { if let Some(item) = items.get_mut(index) { edit_brush(item, 0, 0, 0, 1, None); } }
            else { height = (height + 1).clamp(1, 32); }
        }
        if is_key_pressed(KeyCode::Down) {
            if let Some(index) = selected { if let Some(item) = items.get_mut(index) { edit_brush(item, 0, 0, 0, -1, None); } }
            else { height = (height - 1).clamp(1, 32); }
        }
        if is_key_pressed(KeyCode::PageUp) {
            if let Some(index) = selected { if let Some(item) = items.get_mut(index) { edit_brush(item, 0, 1, 0, 0, None); } }
            else { base = (base + 1).clamp(-224, 224); }
        }
        if is_key_pressed(KeyCode::PageDown) {
            if let Some(index) = selected { if let Some(item) = items.get_mut(index) { edit_brush(item, 0, -1, 0, 0, None); } }
            else { base = (base - 1).clamp(-224, 224); }
        }
        if let Some(index) = selected {
            if is_key_pressed(KeyCode::J) { if let Some(item) = items.get_mut(index) { edit_brush(item, -1, 0, 0, 0, None); } }
            if is_key_pressed(KeyCode::L) { if let Some(item) = items.get_mut(index) { edit_brush(item, 1, 0, 0, 0, None); } }
            if is_key_pressed(KeyCode::I) { if let Some(item) = items.get_mut(index) { edit_brush(item, 0, 0, -1, 0, None); } }
            if is_key_pressed(KeyCode::K) { if let Some(item) = items.get_mut(index) { edit_brush(item, 0, 0, 1, 0, None); } }
            if is_key_pressed(KeyCode::Backspace) { if index < items.len() { items.remove(index); } selected = None; }
        }
        if is_key_pressed(KeyCode::V) { top_view = !top_view; pitch = if top_view { 1.48 } else { 0.62 }; }
        if is_key_pressed(KeyCode::Z) && (is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl)) {
            items.pop();
            selected = None;
        }
        if is_key_pressed(KeyCode::N) { map_name = format!("{}-edit", map_name); }

        let camera_pos = if top_view {
            target + vec3(0.01, distance, 0.01)
        } else {
            target + vec3(yaw.cos() * pitch.cos(), pitch.sin(), yaw.sin() * pitch.cos()) * distance
        };
        let camera = Camera3D {
            position: camera_pos,
            target,
            up: if top_view { Vec3::Z } else { Vec3::Y },
            fovy: 60.0,
            projection: Projection::Perspective,
            ..Default::default()
        };
        let world_at = ray_to_plane(camera_pos, target, vec2(mouse.0, mouse.1), base as f32 * 32.0);
        let grid_at = world_at.map(|p| (grid_coord(p.x), grid_coord(p.z)));
        // La sidebar è una zona UI: non deve piazzare blocchi quando si cliccano
        // le etichette dei tool o dei materiali.
        let inside = mouse.0 > 320.0 && mouse.1 > 60.0 && grid_at.map(|(x, z)| x.abs() <= 224 && z.abs() <= 224).unwrap_or(false);

        if inside && is_mouse_button_pressed(MouseButton::Left) {
            let at = grid_at.unwrap();
            match tool {
                Tool::Select => {
                    selected = items.iter().enumerate().rev().find(|(_, item)| {
                        let kind = item.split_whitespace().next();
                        let p: Vec<f32> = item.split_whitespace().skip(1).filter_map(|v| v.parse().ok()).collect();
                        matches!(kind, Some("b" | "r" | "q")) && p.len() >= 6 && at.0 as f32 >= p[0] && at.0 as f32 <= p[0] + p[3]
                            && at.1 as f32 >= p[2] && at.1 as f32 <= p[2] + p[5]
                    }).map(|(index, _)| index);
                }
                Tool::Spawn => items.push(format!("s {} {}", at.0, at.1)),
                Tool::Prefab => items.extend(prefab_records(at.0, base, at.1, prefab_kind, material)), 
                Tool::Booster => {
                    if let Some((x, z)) = booster_start.take() {
                        items.push(format!("j {} {} {} {} {} {}", x, base, z, at.0, base, at.1));
                    } else { booster_start = Some(at); }
                }
                Tool::Block | Tool::RampZ | Tool::RampX => start = Some(at),
            }
        }
        if let Some(a) = start {
            if is_mouse_button_released(MouseButton::Left) {
                if let Some((ex, ez)) = grid_at {
                    let x = a.0.min(ex);
                    let z = a.1.min(ez);
                    let w = (a.0 - ex).abs().max(1);
                    let d = (a.1 - ez).abs().max(1);
                    let kind = match tool { Tool::RampZ => "r", Tool::RampX => "q", _ => "b" };
                    items.push(format!("{kind} {x} {base} {z} {w} {height} {d} {}", material + 1));
                }
                start = None;
            }
        }

        if inside && delete_click {
            // Gestione click destro singolo: rimuove il solido sotto il puntatore.
            let (x, z) = grid_at.unwrap();
            let hit = items.iter().rposition(|item| {
                let p: Vec<f32> = item.split_whitespace().skip(1).filter_map(|v| v.parse().ok()).collect();
                p.len() >= 6 && x as f32 >= p[0] && x as f32 <= p[0] + p[3]
                    && z as f32 >= p[2] && z as f32 <= p[2] + p[5]
            });
            if let Some(i) = hit { items.remove(i); selected = None; }
        }

        if is_key_pressed(KeyCode::S) && is_key_down(KeyCode::LeftControl) {
            let path = source_path.clone().unwrap_or_else(|| PathBuf::from(format!("maps/dev/{}.map", slug(&map_name))));
            status = match save_file(&path, &items, auto_bounds) {
                Ok(()) => format!("Salvata: {}", path.display()),
                Err(e) => format!("Errore salvataggio: {e}"),
            };
            status_until = get_time() + 4.0;
        }
        if is_key_pressed(KeyCode::F5) {
            let path = PathBuf::from(format!("maps/overrides/{}.map", slug(&map_name)));
            status = match save_file(&path, &items, auto_bounds) {
                Ok(()) => format!("Esportata: {} · verrà caricata dal gioco al posto della mappa omonima", path.display()),
                Err(e) => format!("Errore export: {e}"),
            };
            status_until = get_time() + 6.0;
        }
        if is_key_pressed(KeyCode::F6) {
            let test_path = PathBuf::from("maps/dev/test.map");
            status = match save_file(&test_path, &items, auto_bounds) {
                Ok(()) => {
                    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(if cfg!(windows) { "quacher.exe" } else { "quacher" })));
                    if let Some(game) = exe.filter(|p| p.exists()) {
                        match std::process::Command::new(game).arg("--test-map").arg(&test_path).spawn() {
                            Ok(_) => "Test avviato nel gioco normale".into(),
                            Err(e) => format!("Mappa salvata, avvio gioco fallito: {e}"),
                        }
                    } else { "Mappa salvata in maps/dev/test.map; eseguibile Quacher non trovato accanto".into() }
                }
                Err(e) => format!("Errore test: {e}"),
            };
            status_until = get_time() + 6.0;
        }

        clear_background(Color::new(0.055, 0.065, 0.08, 1.0));
        set_camera(&camera);
        draw_grid();
        draw_map(&brushes, &spawns, &pads);
        if let Some(index) = selected {
            if let Some(item) = items.get(index) {
                let p: Vec<f32> = item.split_whitespace().skip(1).filter_map(|v| v.parse().ok()).collect();
                if p.len() >= 6 {
                    let center = vec3((p[0] + p[3] * 0.5) * 32.0, (p[1] + p[4] * 0.5) * 32.0, (p[2] + p[5] * 0.5) * 32.0);
                    let size = vec3(p[3] * 32.0, p[4] * 32.0, p[5] * 32.0);
                    draw_cube_wires(center, size + Vec3::splat(3.0), GOLD);
                }
            }
        }
        if let Some((x, z)) = grid_at.filter(|_| inside) {
            let p = vec3(x as f32 * 32.0, base as f32 * 32.0 + 2.0, z as f32 * 32.0);
            draw_sphere(p, 7.0, None, YELLOW);
        }
        if let Some((x, z)) = start {
            if let Some((ex, ez)) = grid_at {
                let center = vec3((x + ex) as f32 * 16.0, base as f32 * 32.0 + height as f32 * 16.0, (z + ez) as f32 * 16.0);
                let size = vec3(((x - ex).abs() + 1) as f32 * 32.0, height as f32 * 32.0, ((z - ez).abs() + 1) as f32 * 32.0);
                draw_cube_wires(center, size, ORANGE);
            }
        }
        set_default_camera();

        panel(12.0, 12.0, 300.0, screen_height() - 24.0);
        draw_text("MAP WORKSPACE", 26.0, 42.0, 22.0, GOLD);
        draw_text(&format!("Mappa: {map_name}"), 26.0, 72.0, 19.0, WHITE);
        draw_text(&format!("Brush: {}  Spawn: {}  Booster: {}", brushes.len(), spawns.len(), pads.len()), 26.0, 98.0, 16.0, LIGHTGRAY);
        draw_text("STRUMENTI", 26.0, 136.0, 17.0, SKYBLUE);
        for (i, label) in ["1  Blocco", "2  Rampa Z", "3  Spawn", "4  Rampa X", "5  Booster", "6  Seleziona", "7  Oggetto prefab"].iter().enumerate() {
            let active = matches!((i, tool), (0, Tool::Block) | (1, Tool::RampZ) | (2, Tool::Spawn) | (3, Tool::RampX) | (4, Tool::Booster) | (5, Tool::Select) | (6, Tool::Prefab));
            let y = 164.0 + i as f32 * 29.0;
            draw_rectangle(24.0, y - 18.0, 270.0, 25.0, if active { Color::new(0.22, 0.25, 0.29, 1.0) } else { Color::new(0.08, 0.10, 0.13, 1.0) });
            draw_text(label, 34.0, y, 17.0, if active { GOLD } else { WHITE });
        }
        draw_text("7: oggetto · P: cambia prefab", 26.0, 306.0, 14.0, GOLD);
        draw_text(&format!("Prefab: {}", PREFABS[prefab_kind]), 26.0, 365.0, 16.0, WHITE);
        draw_text("MATERIALI · M per scorrere", 26.0, 390.0, 17.0, SKYBLUE);
        for i in 0..MATERIALS.len() {
            let x = 26.0 + (i % 3) as f32 * 88.0;
            let y = 406.0 + (i / 3) as f32 * 36.0;
            draw_rectangle(x, y, 22.0, 22.0, COLORS[i]);
            draw_rectangle_lines(x, y, 22.0, 22.0, 1.0, WHITE);
            draw_text(&format!("{}{}", i + 1, if i == material { ">" } else { "" }), x + 28.0, y + 17.0, 15.0, WHITE);
        }
        draw_text(&format!("Base: {base}   Altezza: {height}"), 26.0, 520.0, 17.0, WHITE);
        draw_text("Su/Giu: altezza · PagSu/Giu: base", 26.0, 546.0, 14.0, LIGHTGRAY);
        draw_text("Seleziona: 6 · IJKL: sposta · Backspace: elimina", 26.0, 566.0, 13.0, LIGHTGRAY);
        draw_text("M: materiale · altezza/base su oggetto selezionato", 26.0, 588.0, 12.0, LIGHTGRAY);
        draw_text("Mouse destro: ruota · Shift+destro: elimina", 26.0, 626.0, 14.0, LIGHTGRAY);
        draw_text("WASD: sposta · Q/E: quota", 26.0, 648.0, 14.0, LIGHTGRAY);
        draw_text("Rotella: zoom · V: vista dall'alto", 26.0, 670.0, 14.0, LIGHTGRAY);
        draw_text("Ctrl+Z: annulla · Ctrl+S: salva", 26.0, 692.0, 14.0, LIGHTGRAY);
        draw_text("F5: esporta override · F6: testa", 26.0, 714.0, 14.0, LIGHTGRAY);
        draw_text("N: cambia suffisso · --builtin Nome", 26.0, 736.0, 14.0, LIGHTGRAY);
        draw_text("Coordinate .map: 1 cella = 32u", 26.0, 758.0, 14.0, LIGHTGRAY);
        if get_time() < status_until || status_until == 0.0 {
            draw_text(&status, 330.0, screen_height() - 22.0, 17.0, GREEN);
        }
        draw_text("Click sinistro: crea · Click destro: ruota / elimina da vista dall'alto", 330.0, 28.0, 16.0, WHITE);
        draw_studio_tabs(workspace);

        last_mouse = mouse;
        next_frame().await;
    }
}
