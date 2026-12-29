//! Solo sviluppo (feature `workshop`): disegna una scena ferma, salva un PNG ed esce.
//! `quacher --foto out.png <mappa> <x> <y> <z> <yaw°> <pitch°> [arma] [mira] [soldati] [granata] [secondi]`
//! x y z sono i piedi, in unita' di mappa (32). `mira` e `soldati` = 0/1. Con arma -1 niente arma, 20..=24 una granata.
//! `granata` 22..=24 ne accende una a 5 metri, 21 acceca chi guarda; `secondi` = da quanto.
//! `quacher --foto cartella/ <mappa> <x> <y> <z> <yaw°> <pitch°> [filtro]`: provino di tutte le armi
//! (fianco, mira, sparo, in mano a un soldato, a terra) e degli effetti; `filtro` sceglie i nomi che lo contengono.
//! `quacher --foto cartella/ giro [filtro] [viste]`: tutte le mappe viste dai punti di partenza e da punti a caso,
//! con disegni e triangoli di ogni vista.
use crate::{character, fx, grenades, grenades_fx, game::{self, look, Mode, World}, gfx, maps, pickups, weapon, world};
use macroquad::prelude::*;

struct Shot { w: usize, flash: f32, aim: bool, walk: f32, raise: f32 }

fn scene(w: &World, parts: &mut fx::Particles, eye: Vec3, yaw: f32, pitch: f32, fov: f32, gun: Option<Shot>) {
    clear_background(BLACK);
    let fovy = 2.0 * ((fov.to_radians() / 2.0).tan() * screen_height() / screen_width()).atan();
    let camera = Camera3D { position: eye, target: eye + look(yaw, pitch), up: Vec3::Y, fovy, z_near: 4.0, z_far: 10000.0, ..Default::default() };
    set_camera(&camera);
    gfx::set_view(camera.matrix(), eye);
    parts.set_light(eye);
    world::refresh(&w.walls);
    world::draw(&w.map, &w.text, eye);
    for a in w.actors.iter().skip(1) {
        weapon::set_sun(world::sun_at(a.body.pos + vec3(0.0, 40.0, 0.0), &w.map));
        world::shadow(a.body.pos, 0.0);
        character::soldier(a.body.pos, a, None);
    }
    pickups::draw(&w.pads, &w.items, &w.map, eye);
    pickups::bomb(&w.siege, &w.map, eye);
    for s in &w.shots { fx::projectile(parts, s.kind, s.pos, s.vel, 1.0); }
    parts.draw(get_frame_time().min(0.03), eye);
    world::draw_glass();
    grenades_fx::draw(w, eye, yaw, pitch);
    if let Some(g) = gun {
        let hand = weapon::camera(eye, yaw, pitch);
        set_camera(&hand);
        gfx::set_view(hand.matrix(), eye);
        gfx::clear_depth();
        weapon::set_sun(world::sun_at(eye, &w.map));
        weapon::viewmodel(eye, yaw, pitch, g.w, g.flash, g.walk, if g.walk > 0.0 { 1.0 } else { 0.0 }, g.raise, g.aim);
    }
    set_default_camera();
    grenades_fx::smoke_veil(&w.zones, eye);
}

pub async fn run(args: &[String]) {
    let num = |i: usize, d: f32| args.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(d);
    let out = args.first().cloned().unwrap_or("foto.png".into());
    if args.get(1).is_some_and(|a| a == "giro") {
        tour(&out, args.get(2).map_or("", |s| s), num(3, 6.0) as usize).await;
        std::process::exit(0);
    }
    let mut w = World::new(Mode::Host);
    if let Some(text) = maps::load(args.get(1).map_or("bazar", |s| s)) { w.load(&text); }
    let pos = vec3(num(2, 0.0), num(3, 0.0), num(4, 0.0)) * 32.0;
    let (yaw, pitch) = (num(5, 0.0).to_radians(), num(6, 0.0).to_radians());
    let eye = pos + vec3(0.0, 46.0, 0.0);
    let mut parts = fx::Particles::default();
    if out.ends_with('/') {
        album(&out, args.get(7).map_or("", |s| s), &mut w, pos, yaw, pitch).await;
        std::process::exit(0);
    }
    let (gun, aim) = (num(7, 6.0), num(8, 0.0) > 0.0);
    if num(9, 1.0) > 0.0 {
        for (i, (ahead, side, id)) in [(110.0, -45.0, 0usize), (150.0, 30.0, 3), (260.0, -20.0, 6), (420.0, 60.0, 9)].into_iter().enumerate() {
            soldier(&mut w, pos, yaw, ahead, side, id as u32 + 1, [11, 9, 10, 6][i], i as f32 * 0.5);
            if i == 1 { let a = w.actors.last_mut().unwrap(); (a.amp, a.walk) = (1.0, 1.1); }
        }
    }
    // dodicesimo numero: ricarica da 0 a 1
    weapon::set_reload(Some(num(12, -1.0)).filter(|r| *r >= 0.0));
    let (kind, age) = (num(10, 0.0) as usize, num(11, 4.0));
    // 99 = la bomba innescata
    if kind == 99 { (w.siege.bomb, w.siege.fuse, w.siege.at) = (crate::bomb::Bomb::Planted, 20.0, pos + vec3(yaw.cos(), 0.0, yaw.sin()) * 52.0); }
    else if kind >= grenades::SMOKE {
        let mut z = grenades::Zone::new(1, kind, pos + vec3(yaw.cos(), 0.02, yaw.sin()) * 155.0, 0, &w.map);
        z.age = age;
        w.zones.push(z);
    }
    // tredicesimo numero: rompe cio' che si guarda (1 raffica, 2 granata, 3 bomba)
    let breach = num(13, 0.0) as usize;
    if breach > 0 {
        let to = eye + look(yaw, pitch) * 2000.0;
        for k in 0..if breach == 1 { 34 } else { 1 } {
            let aim = to + vec3(0.0, (k as f32 * 2.4).sin() * 170.0, 0.0) + vec3(-yaw.sin(), 0.0, yaw.cos()) * (k as f32 * 1.7).cos() * 190.0;
            let Some((f, _, i)) = crate::physics::trace_hit(eye, if breach == 1 { aim } else { to }, &w.map) else { continue };
            let at = eye.lerp(if breach == 1 { aim } else { to }, f);
            if breach == 1 { w.walls.strike(&mut w.map, i, at, 21.0, true); } else { w.walls.blast(&mut w.map, at, [84.0, 620.0][breach - 2], 260.0, true); }
        }
        w.walls.fallen.clear();
    }
    for _ in 0..6 {
        let g = (gun >= 0.0).then(|| Shot { w: gun as usize, flash: 0.0, aim, walk: 0.0, raise: 1.0 });
        scene(&w, &mut parts, eye, yaw, pitch, if aim { 60.0 } else { 90.0 }, g);
        save(&out);
        next_frame().await;
    }
    std::process::exit(0);
}

/// Meta' viste dai punti di partenza verso il centro, meta' da punti a caso verso il lato piu' aperto.
async fn tour(dir: &str, filter: &str, views: usize) {
    let _ = std::fs::create_dir_all(dir);
    for (name, text) in maps::all().into_iter().filter(|m| m.0.to_lowercase().contains(filter)) {
        let mut w = World::new(Mode::Host);
        w.load(&text);
        let mut parts = fx::Particles::default();
        let spawns = maps::parse(&text).1;
        let mut seed = 7u32;
        let mut random = |lo: f32, hi: f32| { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); lo + (hi - lo) * (seed >> 16) as f32 / 65535.0 };
        for i in 0..views {
            let map = maps::parse(&text).0;
            let trace = |a, b| crate::physics::trace(a, b, Vec3::ZERO, &map).0;
            let from_spawn = i < views.div_ceil(2) && !spawns.is_empty();
            let pos = if from_spawn { spawns[i * spawns.len() / views.div_ceil(2)] } else {
                let (lo, hi) = spawns.iter().fold((vec3(-300.0, 0.0, -300.0), vec3(300.0, 0.0, 300.0)), |(a, b), s| (a.min(*s), b.max(*s)));
                let mut found = Vec3::ZERO;
                for _ in 0..60 {
                    let top = vec3(random(lo.x, hi.x), hi.y + random(40.0, 200.0), random(lo.z, hi.z));
                    let k = trace(top, top - Vec3::Y * 900.0);
                    found = top - Vec3::Y * 900.0 * k + Vec3::Y;
                    let inside = map.iter().any(|b| !b.planes.is_empty() && b.planes.iter().all(|(n, d)| n.dot(found + Vec3::Y * 40.0) < *d));
                    if !inside && k > 0.02 && k < 1.0 && (0..8).all(|d| { let d = d as f32 * 0.785; trace(found + Vec3::Y * 40.0, found + vec3(d.cos() * 40.0, 40.0, d.sin() * 40.0)) >= 1.0 }) { break; }
                }
                found
            };
            let eye = pos + vec3(0.0, 46.0, 0.0);
            let yaw = if from_spawn { (-pos.z).atan2(-pos.x) } else {
                (0..24).map(|d| d as f32 * 0.2618).map(|d| (trace(eye, eye + vec3(d.cos(), 0.0, d.sin()) * 2500.0), d)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1
            };
            w.actors.truncate(1);
            for (k, d) in [(0u32, 220.0), (1, 420.0)] {
                let p = eye + vec3((yaw + 0.22).cos(), 0.0, (yaw + 0.22 - k as f32 * 0.4).sin()) * d;
                if trace(eye, p) < 1.0 { continue; }
                let floor = p - Vec3::Y * 600.0 * trace(p, p - Vec3::Y * 600.0);
                soldier(&mut w, floor, yaw, 0.0, 0.0, (i as u32 * 2 + k) % 8, 11, 0.4);
            }
            for f in 0..2 {
                gfx::count(true);
                scene(&w, &mut parts, eye, yaw, 0.0, 90.0, Some(Shot { w: [11, 6, 10][i % 3], flash: 0.0, aim: false, walk: 0.0, raise: 1.0 }));
                if f == 1 { let c = gfx::count(true); println!("{name} {i}: {} disegni, {} mila triangoli, piedi {:.1} {:.1} {:.1} yaw {:.0}", c.0, c.1 / 1000, pos.x / 32.0, pos.y / 32.0, pos.z / 32.0, yaw.to_degrees()); save(&format!("{dir}{}_{i}.png", name.replace(' ', "_"))); }
                next_frame().await;
            }
        }
    }
}

/// L'alfa dello schermo non conta: senza toglierlo ombre e fogliame sembrano chiari.
fn save(path: &str) {
    let mut image = get_screen_data();
    image.bytes.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
    image.export_png(path);
}

#[allow(clippy::too_many_arguments)]
fn soldier(w: &mut World, pos: Vec3, yaw: f32, ahead: f32, side: f32, id: u32, weapon: usize, turn: f32) {
    let p = pos + vec3(yaw.cos(), 0.0, yaw.sin()) * ahead + vec3(-yaw.sin(), 0.0, yaw.cos()) * side;
    w.add(true);
    let a = w.actors.last_mut().unwrap();
    (a.body.pos, a.seen, a.yaw, a.weapon, a.id) = (p, p, yaw + std::f32::consts::PI + turn, weapon, id);
    a.shield = false;
}

async fn album(dir: &str, filter: &str, w: &mut World, pos: Vec3, yaw: f32, pitch: f32) {
    let _ = std::fs::create_dir_all(dir);
    let eye = pos + vec3(0.0, 46.0, 0.0);
    let wanted = |n: &str| n.contains(filter);
    let mut parts = fx::Particles::default();
    for id in (0..12usize).chain(20..25) {
        // (nome, mira, fotogramma dello sparo, fotogramma salvato, camminata, estrazione)
        for (kind, aim, fire, keep, walk, raise) in [("fianco", false, 99, 3, 0.0, 1.0), ("mira", true, 99, 3, 0.0, 1.0), ("sparo", false, 2, 2, 0.0, 1.0), ("dopo", false, 2, 5, 0.0, 1.0), ("passo", false, 99, 8, 1.2, 1.0), ("estrae", false, 99, 3, 0.0, 0.45), ("miraspara", true, 2, 2, 0.0, 1.0)] {
            let name = format!("{id:02}_{kind}");
            if !wanted(&name) || (kind.starts_with("mira") && !(10..=11).contains(&id)) { continue; }
            weapon::settle();
            for f in 0..=keep {
                let flash = if f >= fire { 0.08 - (f - fire) as f32 * 0.03 } else { 0.0 };
                weapon::set_throw(if id < 20 { 0.0 } else if kind == "passo" { 1.0 } else if f >= fire { 1.08 + (f - fire) as f32 * 0.04 } else { 0.0 });
                scene(w, &mut parts, eye, yaw + if walk > 0.0 { f as f32 * 0.03 } else { 0.0 }, pitch, if aim { 55.0 } else { 90.0 }, Some(Shot { w: id, flash, aim, walk: walk * f as f32 * 0.5, raise }));
                if f == keep { save(&format!("{dir}{name}.png")); }
                next_frame().await;
            }
        }
    }
    for id in (0..12usize).filter(|id| wanted(&format!("{id:02}_soldato"))) {
        w.actors.truncate(1);
        soldier(w, pos, yaw, 75.0, -20.0, 1, id, 0.9);
        soldier(w, pos, yaw, 75.0, 24.0, 4, id, -0.5);
        for f in 0..2 {
            scene(w, &mut parts, eye, yaw, pitch - 0.05, 70.0, None);
            if f == 1 { save(&format!("{dir}{id:02}_soldato.png")); }
            next_frame().await;
        }
    }
    w.actors.truncate(1);
    let ahead = |d: f32, s: f32, h: f32| pos + vec3(yaw.cos(), 0.0, yaw.sin()) * d + vec3(-yaw.sin(), 0.0, yaw.cos()) * s + vec3(0.0, h, 0.0);
    if wanted("oggetti") {
        w.items = (0..3).map(|i| game::Item { pos: ahead(75.0, i as f32 * 36.0 - 36.0, 0.0), shield: i == 1, ammo: i == 2, wait: 0.0 }).collect();
        w.pads = vec![(ahead(190.0, 40.0, 0.0), vec3(yaw.cos(), 1.0, yaw.sin()) * 300.0)];
        for f in 0..3 {
            scene(w, &mut parts, eye, yaw, pitch - 0.45, 80.0, None);
            // Granate posate a terra davanti agli oggetti.
            if f == 2 { save(&format!("{dir}oggetti.png")); }
            next_frame().await;
        }
    }
    (w.items, w.pads) = (vec![], vec![]);
    if wanted("volo") {
        w.shots = [5usize, 6, 4, 3, 20, 21, 22, 23, 24].iter().enumerate().map(|(i, &kind)| game::Shot { pos: ahead(60.0, i as f32 * 11.0 - 44.0, 40.0), vel: vec3(-yaw.sin(), 0.3, yaw.cos()) * 300.0, kind, owner: 0, life: 1.0 }).collect();
        for f in 0..9 {
            scene(w, &mut parts, eye, yaw, pitch, 80.0, None);
            if f == 8 { save(&format!("{dir}volo.png")); }
            next_frame().await;
        }
        w.shots.clear();
    }
    if wanted("esplosione") {
        parts = Default::default();
        for f in 0..30 {
            if f == 1 { parts.explosion(ahead(220.0, 0.0, 10.0), &w.map); }
            scene(w, &mut parts, eye, yaw, pitch, 90.0, None);
            if [2, 5, 10, 20].contains(&f) { save(&format!("{dir}esplosione_{f:02}.png")); }
            next_frame().await;
        }
    }
    for id in 1..12usize {
        let name = format!("spara_{id:02}");
        if !wanted(&name) { continue; }
        // Due soldati sparano di lato: traccianti, vampe, impatti visti da fuori.
        parts = Default::default();
        w.actors.truncate(1);
        soldier(w, pos, yaw, 90.0, -40.0, 1, id, 1.9);
        for f in 0..14 {
            let a = w.actors.last_mut().unwrap();
            a.flash = if (2..12).contains(&f) { 0.08 - ((f - 2) % 3) as f32 * 0.025 } else { 0.0 };
            a.pitch = -0.12;
            parts.shots(&w.actors, 0, eye, &w.map);
            scene(w, &mut parts, eye, yaw, pitch, 90.0, None);
            if f == 8 || f == 13 { save(&format!("{dir}{name}_{f:02}.png")); }
            next_frame().await;
        }
    }
}

/// `quacher --operatori out.png <operatore|-1> <posa> <metri> <gradi> [arma] [hitbox] [mira°] [viso]`
/// Operatori su sfondo neutro. -1 = tutti in fila; posa `braccia` = vista in soggettiva, `tutte` = una rassegna di tutte le animazioni.
pub async fn operators(args: &[String]) {
    let num = |i: usize, d: f32| args.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(d);
    let (who, dist, turn, gun, boxes) = (num(1, -1.0) as i32, num(3, 3.0) * 31.1, num(4, 0.0).to_radians(), num(5, 11.0) as usize, num(6, 0.0) > 0.0);
    let close = num(8, 0.0) > 0.0; // primo piano del viso
    let name = args.get(2).map_or("riposo", |s| s);
    let poses = ["riposo", "mira", "alto", "basso", "avanti", "avanti2", "indietro", "destra", "sinistra", "diagonale", "salto", "caduta", "atterra", "colpito", "sparo", "lancio", "lancio2", "cambio",
        "morte0a", "morte0b", "morte0c", "morte1a", "morte1b", "morte1c", "morte2a", "morte2b", "morte2c", "accucciato", "accucciato2", "accucciato3", "scivolata", "terra", "terra2", "terra3"];
    let list: Vec<(u32, &str)> = match (who, name) { (-1, p) => (0..8).map(|i| (i, p)).collect(), (i, "tutte") => poses.map(|p| (i as u32, p)).to_vec(), (i, p) => vec![(i as u32, p)] };
    let row = if list.len() > 8 { 9 } else { list.len() };
    for step in 0..4 {
        clear_background(Color::new(0.55, 0.60, 0.66, 1.0));
        let rows = list.len().div_ceil(row);
        let eye = vec3(0.0, 46.0 + (rows as f32 - 1.0) * 40.0, dist);
        let camera = Camera3D { position: eye, target: vec3(0.0, if close { 47.0 } else { 29.0 + (rows as f32 - 1.0) * 2.0 }, 0.0), up: Vec3::Y, fovy: if close { 0.20 } else if list.len() == 1 { 0.62 } else { 0.75 }, z_near: 4.0, z_far: 5000.0, ..Default::default() };
        set_camera(&camera);
        gfx::set_view(camera.matrix(), eye);
        draw_plane(Vec3::ZERO, vec2(2000.0, 2000.0), None, Color::new(0.42, 0.41, 0.39, 1.0));
        if name == "braccia" {
            use character::Grip;
            let m = crate::draw::frame(eye, -std::f32::consts::FRAC_PI_2, 0.0);
            character::arms(m, vec3(0.0, -8.0, -5.0), [Grip { center: vec3(3.7, -5.5, 9.3), knuckles: Vec3::Z, thumb: Vec3::Y }, Grip { center: vec3(3.0, -3.5, 17.0), knuckles: vec3(0.72, 0.62, 0.3).normalize(), thumb: Vec3::Z }], [0.0, 0.2], 1.0);
        }
        for (i, (id, pose)) in list.iter().enumerate().filter(|_| name != "braccia") {
            let mut a = game::Actor { id: *id, yaw: std::f32::consts::FRAC_PI_2 + turn, weapon: gun, hp: 100, last_hp: 100, pitch: num(7, 0.0).to_radians(), ..Default::default() };
            let mut go = |x: f32, y: f32, phase: f32| {
                let (s, c) = a.yaw.sin_cos();
                for _ in 0..40 {
                    let p = a.seen + (vec3(c, 0.0, s) * y + vec3(-s, 0.0, c) * x) * 320.0 / 60.0;
                    a.body.vel = (p - a.seen) * 60.0;
                    character::animate(&mut a, p, 1.0 / 60.0);
                }
                a.walk = phase;
            };
            let p = pose.trim_end_matches(|c: char| c.is_ascii_digit());
            match p {
                "mira" => { a.alt = true; for _ in 0..40 { character::animate(&mut a, Vec3::ZERO, 0.016); } }
                "alto" => a.pitch = 0.9, "basso" => a.pitch = -0.8,
                "avanti" => go(0.0, 1.0, if pose.ends_with('2') { 1.6 } else { 0.2 }), "indietro" => go(0.0, -1.0, 0.5), "destra" => go(1.0, 0.0, 0.3), "sinistra" => go(-1.0, 0.0, 0.3), "diagonale" => go(0.7, 0.7, 0.3),
                "salto" | "caduta" => for _ in 0..30 { let y = a.seen.y + if p == "salto" { 4.0 } else { -4.0 }; character::animate(&mut a, vec3(0.0, y, 0.0), 0.016); },
                "accucciato" | "scivolata" | "terra" => {
                    a.body.stance = match p { "accucciato" => crate::physics::CROUCH, "terra" => crate::physics::PRONE, _ => crate::physics::SLIDE };
                    if pose.ends_with('3') { a.pitch = 0.5; }
                    for _ in 0..60 { let at = if pose.ends_with('2') { a.seen + vec3(a.yaw.cos(), 0.0, a.yaw.sin()) * 2.3 } else { a.seen }; character::animate(&mut a, at, 0.016); }
                    if pose.ends_with('2') { a.walk = 0.4; }
                }
                "atterra" => a.land = 0.9, "colpito" => a.hurt = 0.9, "sparo" => a.flash = 0.08,
                "lancio" => a.anim.throw = if pose.ends_with('2') { 0.45 } else { 0.68 },
                "cambio" => { a.weapon = 0; character::animate(&mut a, Vec3::ZERO, 0.001); a.weapon = gun; character::animate(&mut a, Vec3::ZERO, 0.15); }
                _ if pose.starts_with("morte") => {
                    let kind = pose.as_bytes()[5] as u32 - 48;
                    a.deaths = (0..3).find(|d| (d + a.id) % 3 == kind).unwrap_or(0);
                    a.dead = [0.25, 0.5, 1.2][(pose.as_bytes()[6] - 97) as usize % 3];
                }
                _ => {}
            }
            let (c, r) = ((i % row) as f32, (i / row) as f32);
            a.body.pos = vec3((c - (row as f32 - 1.0) * 0.5) * if rows > 1 { 46.0 } else { 40.0 }, 0.0, -r * 80.0);
            character::soldier(a.body.pos, &a, None);
            if boxes {
                for h in crate::hitbox::capsules(&a, a.air > 0.5) {
                    let color = match h.zone { crate::hitbox::Zone::Head => RED, crate::hitbox::Zone::Torso => YELLOW, crate::hitbox::Zone::Arms => GREEN, crate::hitbox::Zone::Legs => BLUE };
                    for k in 0..5 { draw_sphere_wires(h.a.lerp(h.b, k as f32 / 4.0), h.r, None, color); }
                }
            }
        }
        set_default_camera();
        if step == 3 { save(args.first().map_or("operatori.png", |s| s)); }
        next_frame().await;
    }
    std::process::exit(0);
}
