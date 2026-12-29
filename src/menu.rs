//! Menu principale: due colonne di voci sopra una scena vera, con un soldato in primo piano.
use crate::ui::{self, area, entry, fade, fit, gradient, icon, right, screen, u, write, write_raw, Face, FONDO, MINIO, OSSO, SALVIA};
use crate::{character, game::Actor, physics::Brush, gfx, world};
use macroquad::prelude::*;

/// Angolo di magazzino costruito apposta per il menu (non compare tra le mappe).
const SET: &str = include_str!("../assets/maps/_menu.map");

/// La scena dietro al menu e alle impostazioni.
pub fn scene() {
    clear_background(FONDO);
    thread_local!(static MAP: Vec<Brush> = crate::maps::parse(SET.trim()).0);
    if !MAP.with(|map| world::load(map, SET.trim(), false)) { return; }
    let (w, h, t) = (screen_width(), screen_height(), get_time() as f32);
    let fovy = 34f32.to_radians();
    // Il soldato resta a due terzi della larghezza con qualunque proporzione dello schermo.
    let dist = 92.0;
    let half = dist * (fovy * 0.5).tan() * w / h;
    let shift = -half * if w / h < 1.5 { 0.42 } else { 0.34 };
    let eye = vec3(shift + (t * 0.13).sin() * 1.2, 41.0 + (t * 0.17).sin() * 0.5, dist);
    let camera = Camera3D { position: eye, target: vec3(shift, 37.5, 0.0), up: Vec3::Y, fovy, z_near: 4.0, z_far: 6000.0, ..Default::default() };
    set_camera(&camera);
    gfx::set_view(camera.matrix(), eye);
    MAP.with(|map| world::draw(map, SET.trim(), eye));
    let yaw = 1.93 + (t * 0.21).sin() * 0.035;
    character::soldier(Vec3::ZERO, &Actor { id: 6, yaw, pitch: -0.12, weapon: 11, hp: 100, ..Default::default() }, None);
    set_default_camera();
}

/// Disegna il menu; ritorna la voce cliccata.
pub fn menu(code: &str, error: &str, player_name: &str, page: &mut usize) -> Option<usize> {
    screen("menu");
    scene();
    let (a, u) = (area(), u());
    gradient(Rect::new(0.0, 0.0, a.x + 300.0 * u, screen_height()), fade(FONDO, 0.96), fade(FONDO, 0.82));
    gradient(Rect::new(a.x + 300.0 * u, 0.0, 330.0 * u, screen_height()), fade(FONDO, 0.82), fade(FONDO, 0.0));
    icon("scritta", a.x - 2.0 * u, a.y - 4.0 * u, 84.0 * u, OSSO);

    let mut chosen = None;
    let (row, size) = (47.0 * u, 34.0 * u);
    let top = a.y + 150.0 * u;
    for (i, (name, value)) in [("Pratica", 0), ("Singleplayer", 1), ("Multiplayer", 2), ("Arsenale", 30), ("Esci dal gioco", 5)].into_iter().enumerate() {
        let y = top + i as f32 * row + if value == 5 { 18.0 * u } else { 0.0 };
        if entry(name, Rect::new(a.x, y, 220.0 * u, 44.0 * u), size, *page != 0 && *page == value, 1.0) {
            // Un secondo clic sulla voce aperta la richiude.
            chosen = Some(if *page != 0 && *page == value { 99 } else { value });
            if chosen == Some(1) || chosen == Some(2) { ui::select(6); }
        }
    }
    if ui::action("Impostazioni", Rect::new(a.right() - 190.0 * u, a.bottom() - 42.0 * u, 190.0 * u, 42.0 * u)) { chosen = Some(3); }

    // Seconda colonna, all'altezza della prima voce.
    thread_local!(static OPENED: std::cell::Cell<(usize, f64)> = const { std::cell::Cell::new((0, 0.0)) });
    if OPENED.with(|o| o.get().0) != *page { OPENED.with(|o| o.set((*page, get_time()))); }
    let k = ((get_time() - OPENED.with(|o| o.get().1)) / 0.12).min(1.0) as f32;
    let x = a.x + 268.0 * u - (1.0 - k) * 14.0 * u;
    let list: &[(&str, usize)] = match *page {
        1 => &[("Deathmatch", 10), ("Handicap Roulette", 11), ("Corsa alle armi", 12), ("CQB", 13)],
        2 => &[("Ospita", 20), ("Entra con codice", 21)],
        _ => &[],
    };
    if !list.is_empty() { draw_rectangle((a.x + 240.0 * u).round(), top, (2.0 * u).round(), row * list.len() as f32, fade(OSSO, 0.3 * k)); }
    for (i, &(name, value)) in list.iter().enumerate() {
        if entry(name, Rect::new(x, top + i as f32 * row, 290.0 * u, 44.0 * u), size, false, k) { chosen = Some(value); }
    }
    if *page == 2 {
        let y = top + row * 2.0 + 14.0 * u;
        for i in 0..8 {
            let cx = x + i as f32 * 29.0 * u + if i > 3 { 10.0 * u } else { 0.0 };
            let c = code.chars().nth(i);
            draw_rectangle(cx, y, 26.0 * u, 36.0 * u, fade(OSSO, if c.is_some() { 0.16 } else { 0.08 }));
            match c {
                Some(c) => { let s = c.to_uppercase().to_string(); write_raw(&s, cx + (26.0 * u - ui::width_raw(&s, 26.0 * u, Face::Title)) * 0.5, y + 27.0 * u, 26.0 * u, OSSO, Face::Title) }
                None if i == code.chars().count() => ui::caret(cx + 11.0 * u, y + 27.0 * u, 26.0 * u),
                None => {}
            }
        }
        if !error.is_empty() { write(error, x, y + 62.0 * u, fit(error, 18.0 * u, 330.0 * u), MINIO, Face::Strong); }
        if is_key_pressed(KeyCode::Enter) && code.chars().count() == 8 { chosen = Some(21); }
    }
    if *page != 0 && ui::back() { chosen = Some(99); }

    let name = if player_name.trim().is_empty() { "Player" } else { player_name };
    let w = ui::width_raw(name, 21.0 * u, Face::Strong) + 28.0 * u;
    if ui::name_tag(name, Rect::new(a.right() - w, a.y, w, 34.0 * u)) { chosen = Some(6); }
    right(env!("CARGO_PKG_VERSION"), a.right(), a.bottom() + 24.0 * u, 14.0 * u, SALVIA, Face::Text);
    chosen
}
