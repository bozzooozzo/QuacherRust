#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod draw;
mod fx;
mod game;
mod audio;
mod i18n;
mod maps;
mod objmap;
mod net;
mod physics;
mod room;
mod ui;

use game::{apply_pads, look, Mode, World, HANDICAP_NAMES, LEVELS, WEAPONS};
use macroquad::prelude::*;
use ui::{draw_text, measure_text};
use i18n::{tr, trf};
use physics::{Brush, Input, TICK};
#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
use gilrs::{Axis, Button, Gilrs};

fn window() -> Conf {
    Conf { window_title: "Quacher".into(), window_width: 1280, window_height: 720,
        // VSync spento: il limite lo decide l'impostazione "Limite FPS".
        platform: macroquad::miniquad::conf::Platform { swap_interval: Some(0), ..Default::default() },
        ..Default::default() }
}

/// Aspetta quanto basta per rispettare il limite di FPS.
fn limit_fps(cap: u32) {
    use std::time::{Duration, Instant};
    thread_local!(static LAST: std::cell::Cell<Option<Instant>> = Default::default());
    LAST.with(|last| {
        if let (Some(previous), true) = (last.get(), cap > 0) {
            let next = previous + Duration::from_secs_f64(1.0 / cap as f64);
            if let Some(wait) = next.checked_duration_since(Instant::now()) {
                std::thread::sleep(wait.saturating_sub(Duration::from_millis(1)));
                while Instant::now() < next {
                    std::hint::spin_loop();
                }
            }
        }
        last.set(Some(Instant::now()));
    });
}

fn grab(on: bool) {
    set_cursor_grab(on);
    show_mouse(!on);
}

struct Session {
    world: World,
    server: Option<net::Server>,
    client: Option<net::Client>,
}

fn text(s: &str, x: f32, y: f32) {
    draw_text(s, x + 2.0, y + 2.0, 28.0, BLACK);
    draw_text(s, x, y, 28.0, WHITE);
}

/// Nome da mostrare per un giocatore.
fn player_name(s: &Session, id: u32, bot: bool) -> String {
    if bot { return format!("BOT {id}"); }
    s.client.as_ref().and_then(|c| c.names.get(&id)).or_else(|| s.server.as_ref().and_then(|sv| sv.names.get(&id)))
        .cloned().unwrap_or_else(|| format!("Player {id}"))
}

fn draw_brush(b: &Brush, color: Color) {
    if b.mesh.len() >= 3 {
        for chunk in b.mesh.chunks(1500) {
            let vertices = chunk.iter().map(|&v| Vertex::new2(v, Vec2::ZERO, color)).collect();
            draw_mesh(&Mesh { vertices, indices: (0..chunk.len() as u16).collect(), texture: None });
        }
        return;
    }
    let (a, c) = (b.min, b.max);
    if !b.ramp {
        let texture = if b.material > 0 { (b.material - 1).min(8) } else if a.y < 0.0 { 0 } else if c.y - a.y >= 512.0 { 1 } else if c.y <= 96.0 { 2 } else { 3 };
        draw::block(a, c, color, texture);
        // Bordi smussati e profili metallici discreti: danno scala e profondità
        // a muri, coperture e piattaforme senza alterare collisioni o mappe.
        let edge = Color::new(0.10, 0.12, 0.15, 0.72);
        draw_cube_wires((a + c) * 0.5, c - a, edge);
        let sx = (c.x - a.x).abs();
        let sz = (c.z - a.z).abs();
        if sx > 96.0 && sz > 96.0 && c.y - a.y <= 160.0 {
            let y = c.y + 0.7;
            draw_line_3d(vec3(a.x + 12.0, y, a.z + 12.0), vec3(c.x - 12.0, y, a.z + 12.0), Color::new(0.85, 0.62, 0.32, 0.28));
            draw_line_3d(vec3(a.x + 12.0, y, c.z - 12.0), vec3(c.x - 12.0, y, c.z - 12.0), Color::new(0.85, 0.62, 0.32, 0.28));
        }
        return;
    }
    let ramp_color = [BLUE, BROWN, DARKGREEN, GRAY, PURPLE, GOLD, SKYBLUE, DARKGRAY, ORANGE][b.material.min(8)];
    if b.ramp_axis == 1 {
        // Prisma inclinato lungo X: la rampa sale da x=max verso x=min.
        let p = [vec3(a.x, a.y, a.z), vec3(a.x, c.y, a.z), vec3(c.x, a.y, a.z),
            vec3(a.x, a.y, c.z), vec3(a.x, c.y, c.z), vec3(c.x, a.y, c.z)];
        for (tri, col) in [
            ([1u16, 2, 5, 1, 5, 4], ramp_color),
            ([0, 3, 5, 0, 5, 2], DARKBLUE),
            ([0, 1, 4, 0, 4, 3], GRAY),
            ([0, 1, 2, 3, 4, 5], LIGHTGRAY),
        ] {
            let vertices = p.iter().map(|&v| Vertex::new2(v, Vec2::ZERO, col)).collect();
            draw_mesh(&Mesh { vertices, indices: tri.to_vec(), texture: None });
        }
        draw_line_3d(p[1], p[4], WHITE);
    } else {
        // Prisma inclinato lungo Z, usato anche per le rampe surf.
        let p = [vec3(a.x, a.y, a.z), vec3(a.x, c.y, a.z), vec3(a.x, a.y, c.z),
            vec3(c.x, a.y, a.z), vec3(c.x, c.y, a.z), vec3(c.x, a.y, c.z)];
        for (tris, col) in [
            ([1u16, 4, 5, 1, 5, 2], ramp_color),
            ([0, 2, 5, 0, 5, 3], DARKBLUE),
            ([0, 1, 4, 0, 4, 3], GRAY),
            ([0, 1, 2, 3, 4, 5], LIGHTGRAY),
        ] {
            let vertices = p.iter().map(|&v| Vertex::new2(v, Vec2::ZERO, col)).collect();
            draw_mesh(&Mesh { vertices, indices: tris.to_vec(), texture: None });
        }
        draw_line_3d(p[1], p[4], WHITE);
    }
}

#[macroquad::main(window)]
async fn main() {
    // Cartelle (mappe, suoni, impostazioni) accanto all'eseguibile installato.
    if !cfg!(debug_assertions) {
        if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
            if !dir.join("Cargo.toml").exists() && !dir.ends_with("release") {
                let _ = std::env::set_current_dir(dir);
            }
        }
    }
    rand::srand(macroquad::miniquad::date::now() as u64);
    let mut session: Option<Session> = None;
    let (mut ip, mut error) = (String::new(), String::new());
    let (mut yaw, mut pitch, mut acc) = (std::f32::consts::FRAC_PI_2, 0.0f32, 0.0f32);
    let (mut wheel, mut click, mut grabbed) = (false, false, false);
    let mut previous = Vec3::ZERO;
    let mut weapon_loadout = vec![6usize, 3usize, 8usize];
    let mut weapon_slot = 0usize;
    let mut weapon = 6usize;
    let mut sniper_aiming = false;
    let mut previous_pad_alt = false;
    let mut loadout_open = false;
    let mut loadout_ping = 0.0f64;
    let (mut chat_open, mut chat_text, mut chat_log): (bool, String, Vec<(f64, String)>) = (false, String::new(), Vec::new());
    let mut dragging_slot: Option<usize> = None;
    let mut dragging_weapon: Option<usize> = None;

    let mut set = ui::Settings::load();
    #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
    let mut controller = Gilrs::new().ok();
    #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
    let (mut pad_start_prev, mut pad_up_prev, mut pad_down_prev, mut pad_confirm_prev, mut pad_weapon_prev, mut pad_loadout_prev) = (false, false, false, false, false, false);
    let mut profile = ui::PlayerProfile::load();
    let mut stats = ui::Stats::load();
    let mut last_stats_save = 0.0f64;
    let mut last_shots = 0u64;
    let mut last_deaths = 0u64;
    set_fullscreen(set.fullscreen);
    draw::load_models();
    if std::env::args().any(|a| a == "--esporta-mappe") {
        match objmap::export("originali/mappe") {
            Ok(n) => println!("Esportate {n} mappe in originali/mappe"),
            Err(e) => eprintln!("Esportazione fallita: {e}"),
        }
        return;
    }
    ui::load_fonts();
    draw::load_textures();
    let (mut shown, mut shown_at) = (6usize, 0.0);
    let mut pause_settings = false;
    let mut map_category: Option<String> = None;
    let mut menu_page = 0usize;
    let mut voting_category: Option<String> = None;
    let (mut settings_open, mut picking) = (false, None::<Mode>);
    let (mut level, mut limit, mut minutes) = (2usize, 20i32, 10i32);
    let mut bot_count = 3usize;
    let mut upnp = None;
    let mut lobby: Option<room::Room> = None;
    let (mut room_code, mut joining, mut ended) = (String::new(), false, None::<f64>);
    let mut parts = fx::Particles::default();
    let (mut last_seq, mut marker, mut notice, mut voting) = (0u32, (0.0f64, false), (0.0f64, String::new()), false);
    let mut end_vote_opened = false;
    let mut vote_submitted = false;
    let mut damage_flash = 0.0f32;
    let mut killfeed: Vec<(f64, String, String, bool, bool, u8)> = Vec::new(); // ora, chi, vittima, headshot, mio, flag
    let mut damage_direction: Option<f32> = None;
    let mut damage_direction_timer = 0.0f32;
    let mut sound = audio::Audio::new(audio::Mix { master: set.volume, weapons: set.vol_weapons, effects: set.vol_effects, signals: set.vol_signals, music: set.vol_music });
    let mut trackers: std::collections::HashMap<u32, audio::Tracker> = Default::default();
    let (mut last_weapon, mut last_supplies, mut last_count, mut was_over) = (usize::MAX, (0i32, 0i32), 0i32, false);
    let mut render_debug = false;
    let mut last_handicap_seen: Option<usize> = None;
    let mut handicap_banner_until = 0.0f64;

    let mut spawn_seen = 0;
    let mut was_lobby = false;
    // Avvio diretto del test map dalla versione developer: il gioco normale
    // resta invariato se non riceve --test-map <file.map>.
    let args: Vec<String> = std::env::args().collect();
    if let Some(index) = args.iter().position(|a| a == "--test-map") {
        if let Some(path) = args.get(index + 1) {
            if let Ok(text) = std::fs::read_to_string(path) {
                if maps::validate(&text) {
                    let mut world = World::new(Mode::Practice);
                    world.load(&text);
                    session = Some(Session { world, server: None, client: None });
                    grabbed = true;
                    grab(true);
                }
            }
        }
    }
    loop {
        #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
        let (pad_forward, pad_side, pad_look_x, pad_look_y, pad_jump, pad_fire, pad_alt, pad_start, pad_up, pad_down, pad_confirm, pad_weapon, pad_loadout) = {
            let mut values = (0.0f32, 0.0f32, 0.0f32, 0.0f32, false, false, false, false, false, false, false, false, false);
            if let Some(g) = controller.as_mut() {
                while g.next_event().is_some() {}
                if let Some((_, pad)) = g.gamepads().find(|(_, p)| p.is_connected()) {
                    let dead = |v: f32| if v.abs() < 0.16 { 0.0 } else { v };
                    values.0 = dead(pad.value(Axis::LeftStickY));
                    values.1 = dead(pad.value(Axis::LeftStickX));
                    values.2 = dead(pad.value(Axis::RightStickX));
                    values.3 = dead(pad.value(Axis::RightStickY));
                    values.4 = pad.is_pressed(Button::South);
                    values.5 = pad.is_pressed(Button::RightTrigger2);
                    values.6 = pad.is_pressed(Button::LeftTrigger2);
                    values.7 = pad.is_pressed(Button::Start);
                    values.8 = pad.is_pressed(Button::DPadUp);
                    values.9 = pad.is_pressed(Button::DPadDown);
                    values.10 = pad.is_pressed(Button::South);
                    values.11 = pad.is_pressed(Button::RightTrigger);
                    values.12 = pad.is_pressed(Button::West);
                }
            }
            values
        };
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        let (pad_forward, pad_side, pad_look_x, pad_look_y, pad_jump, pad_fire, pad_alt, pad_start, pad_up, pad_down, pad_confirm, pad_weapon, pad_loadout) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, false, false, false, false, false, false, false, false, false);
        #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
        let (pad_start_edge, pad_up_edge, pad_down_edge, pad_confirm_edge, pad_weapon_edge, pad_loadout_edge) = {
            let edges = (pad_start && !pad_start_prev, pad_up && !pad_up_prev, pad_down && !pad_down_prev, pad_confirm && !pad_confirm_prev, pad_weapon && !pad_weapon_prev, pad_loadout && !pad_loadout_prev);
            (pad_start_prev, pad_up_prev, pad_down_prev, pad_confirm_prev, pad_weapon_prev, pad_loadout_prev) = (pad_start, pad_up, pad_down, pad_confirm, pad_weapon, pad_loadout);
            edges
        };
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        let (pad_start_edge, pad_up_edge, pad_down_edge, pad_confirm_edge, pad_weapon_edge, pad_loadout_edge) = (false, false, false, false, false, false);
        ui::begin_ui_frame(pad_up_edge, pad_down_edge, pad_confirm_edge);
        sound.mix = audio::Mix { master: set.volume, weapons: set.vol_weapons, effects: set.vol_effects, signals: set.vol_signals, music: set.vol_music };
        if ui::clicked() { sound.play("menu_click", 1.0); }
        if is_key_pressed(KeyCode::F9) { sound.reload(); }
        sound.background(if session.is_none() { "musica_menu" } else { "ambiente" });
        let alt_enter = (is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt)) && is_key_pressed(KeyCode::Enter);
        if is_key_pressed(KeyCode::F10) { render_debug = !render_debug; }
        if is_key_pressed(KeyCode::F11) || alt_enter {
            set.toggle_fullscreen();
        }
        if profile.open && session.is_none() { profile.menu(); limit_fps(set.fps); next_frame().await; continue; }
        let Some(s) = session.as_mut() else {
            last_handicap_seen = None;
            if settings_open {
                settings_open = !set.menu(&mut profile);
                limit_fps(set.fps); next_frame().await;
                continue;
            }
            if let Some(mode) = picking {
                ui::backdrop();
                draw_text(if mode == Mode::Host { "Configura stanza" } else { "Scegli la mappa" }, 240.0, 74.0, 44.0, ORANGE);
                if mode != Mode::Practice {
                    let y = screen_height() - 70.0;
                    let columns = if mode == Mode::Host { 5.0 } else { 4.0 };
                    let w = (screen_width() - 120.0) / columns;
                    let col = |i: usize| 24.0 + i as f32 * (w + 18.0);
                    ui::panel(18.0, y - 22.0, screen_width() - 36.0, 84.0);
                    if (mode == Mode::Deathmatch || mode == Mode::HandicapRoulette || mode == Mode::Siege) && ui::button(&trf("Bot: {}", &[&tr(LEVELS[level].0)]), col(0), y, w) { level = (level + 1) % 5; }
                    if mode == Mode::Host && ui::button(&trf("Bot: {}", &[&bot_count.to_string()]), col(0), y, w) { bot_count = (bot_count + 1) % 7; }
                    if mode == Mode::Host && ui::button(&trf("Difficoltà: {}", &[&tr(LEVELS[level].0)]), col(1), y, w) { level = (level + 1) % LEVELS.len(); }
                    let offset = if mode == Mode::Host { 3 } else { 1 };
                    let kill_x = col(offset);
                    let kill_w = w / 3.0 - 4.0;
                    if ui::button("-", kill_x, y, kill_w) { limit = (limit - 1).max(1); }
                    draw_text(&trf("Kill: {}", &[&limit.to_string()]), kill_x + kill_w + 5.0, y + 30.0, 18.0, GOLD);
                    if ui::button("+", kill_x + kill_w * 2.0 + 10.0, y, kill_w) { limit = (limit + 1).min(999); }
                    let t = if minutes == 0 { tr("no").into_owned() } else { trf("{} min", &[&minutes.to_string()]) };
                    if ui::button(&trf("Tempo: {}", &[&t]), col(offset + 1), y, w) { minutes = (minutes + 5) % 25; }
                }
                let list = maps::all();
                let categories: &[&str] = if mode == Mode::Siege { &["CQB"] } else { &["Arena", "Competitiva", "Surf", "Sandbox", "CQB"] };
                if let Some(category) = map_category.as_deref() {
                    draw_text(category, 240.0, 112.0, 30.0, GOLD);
                    let filtered: Vec<_> = list.iter().filter(|m| maps::category(&m.0) == category).collect();
                    let names: Vec<String> = filtered.iter().map(|m| m.0.clone()).collect();
                    if let Some((_, text)) = ui::grid(&names, 145.0).and_then(|i| filtered.get(i)) {
                        let server = if mode == Mode::Host { net::Server::new().map(|mut server| { server.set_host_name(&profile.name); server.bot_count = bot_count; Some(server) }) } else { Ok(None) };
                        match server {
                            Ok(server) => {
                                if server.is_some() {
                                    upnp = Some(ui::upnp(net::PORT));
                                    room_code = room::new_code();
                                    lobby = Some(room::open(&room_code, true));
                                }
                                let mut world = World::new(mode);
                                (world.level, world.limit, world.minutes) = (level, limit, minutes as f32);
                                world.load(text);
                                world.lobby = mode == Mode::Host;
                                let starts_in_game = !world.lobby;
                                session = Some(Session { world, server, client: None });
                                if starts_in_game {
                                    grabbed = true;
                                    grab(true);
                                }
                            }
                            Err(e) => error = e.to_string(),
                        }
                        picking = None;
                        map_category = None;
                    }
                    if mode != Mode::Siege && ui::button("Categorie", screen_width() - 210.0, 40.0, 180.0) { map_category = None; }
                } else {
                    if let Some(i) = ui::grid(&categories.iter().map(|s| s.to_string()).collect::<Vec<_>>(), 145.0) {
                        map_category = Some(categories[i].to_string());
                    }
                }
                if ui::button("Indietro", 30.0, 40.0, 180.0) {
                    picking = None;
                    map_category = None;
                }
                limit_fps(set.fps); next_frame().await;
                continue;
            }
            (spawn_seen, last_seq, voting, ended) = (0, 0, false, None);
            was_lobby = false;
            map_category = None;
            voting_category = None;
            lobby = None;
            room_code.clear();
            let choice = draw::menu(&ip, &error, &profile.name, &mut menu_page);
            // Ctrl+V incolla il codice dell'amico
            if (is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl)) && is_key_pressed(KeyCode::V) {
                if let Some(t) = macroquad::miniquad::window::clipboard_get() {
                    ip = t.trim().chars().take(40).collect();
                }
                while get_char_pressed().is_some() {}
            }
            while let Some(c) = get_char_pressed() {
                if (c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == ':') && ip.len() < 40 {
                    ip.push(c);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                ip.pop();
            }
            match choice {
                Some(0) => { weapon_loadout = vec![6, 3, 8]; weapon_slot = 0; weapon = 6; picking = Some(Mode::Practice); },
                Some(1) => menu_page = 1,
                Some(2) => menu_page = 2,
                Some(3) => settings_open = true,
                Some(5) => break,
                Some(10) => { weapon_loadout = vec![6, 3, 8]; weapon_slot = 0; weapon = 6; picking = Some(Mode::Deathmatch); },
                Some(11) => { weapon_loadout = vec![6, 3, 8]; weapon_slot = 0; weapon = 6; picking = Some(Mode::HandicapRoulette); },
                Some(12) => { weapon_loadout = vec![game::GUN_GAME_WEAPONS[0]]; weapon_slot = 0; weapon = game::GUN_GAME_WEAPONS[0]; picking = Some(Mode::GunGame); },
                Some(13) => { weapon_loadout = vec![10, 11, 9]; weapon_slot = 0; weapon = 10; map_category = Some("CQB".to_string()); picking = Some(Mode::Siege); },
                Some(20) => { weapon_loadout = vec![6, 3, 8]; weapon_slot = 0; weapon = 6; picking = Some(Mode::Host); },
                Some(21) => match {
                    let code = ip.trim().to_string();
                    joining = code.len() == 8 && code.chars().all(|c| c.is_ascii_alphanumeric());
                    if joining { lobby = Some(room::open(&code, false)); room_code = code.to_uppercase(); }
                    if joining { net::Client::new("0.0.0.0:9") } else { Err(std::io::Error::other("Il codice ha 8 caratteri")) }
                } {
                    Ok(client) => {
                        let mut world = World::new(Mode::Host);
                        world.actors.clear();
                        world.lobby = true;
                        session = Some(Session { world, server: None, client: Some(client) });
                    }
                    Err(e) => error = e.to_string(),
                },
                Some(99) => { menu_page = 0; error.clear(); },
                _ => {}
            }
            limit_fps(set.fps); next_frame().await;
            continue;
        };

        stats.seconds += get_frame_time() as f64;
        damage_flash = (damage_flash - get_frame_time() * 2.2).max(0.0);
        damage_direction_timer = (damage_direction_timer - get_frame_time()).max(0.0);
        if get_time() - last_stats_save > 4.0 { stats.save(); last_stats_save = get_time(); }
        // Chat globale (tasto Y): mentre si scrive i comandi di gioco sono sospesi.
        let online_chat = s.server.is_some() || s.client.is_some();
        let incoming: Vec<(u32, String)> = s.server.as_mut().map(|sv| sv.chat.drain(..).collect()).or_else(|| s.client.as_mut().map(|c| c.chat.drain(..).collect())).unwrap_or_default();
        for (id, text) in incoming {
            let who = if id == s.client.as_ref().map_or(0, |c| c.id) { profile.name.clone() } else { player_name(&*s, id, false) };
            chat_log.push((get_time(), format!("{who}: {text}")));
        }
        if chat_log.len() > 40 { chat_log.remove(0); }
        if !online_chat { chat_open = false; }
        if chat_open {
            while let Some(c) = get_char_pressed() {
                if !c.is_control() && chat_text.chars().count() < 100 { chat_text.push(c); }
            }
            if is_key_pressed(KeyCode::Backspace) { chat_text.pop(); }
            if is_key_pressed(KeyCode::Enter) {
                let text = std::mem::take(&mut chat_text);
                if let Some(sv) = s.server.as_mut() { sv.say(0, &text); } else if let Some(c) = s.client.as_mut() { c.send_chat(&text); }
                chat_open = false;
            }
            if is_key_pressed(KeyCode::Escape) { chat_open = false; chat_text.clear(); }
        } else if online_chat && grabbed && !loadout_open && !profile.open && !chat_open && is_key_pressed(KeyCode::Y) {
            chat_open = true;
            while get_char_pressed().is_some() {}
        }
        // A partita finita Esc (o Start) torna al menu principale.
        if s.world.over() && !chat_open && (is_key_pressed(KeyCode::Escape) || pad_start_edge) {
            session = None;
            grab(false);
            grabbed = false;
            while get_char_pressed().is_some() {}
            limit_fps(set.fps); next_frame().await;
            continue;
        }
        if !chat_open && (is_key_pressed(KeyCode::Escape) || pad_start_edge) {
            grabbed = !grabbed;
            loadout_open = false;
            dragging_slot = None;
            dragging_weapon = None;
            grab(grabbed);
            pause_settings = false;
        }
        if !profile.open && !chat_open && is_key_pressed(KeyCode::M) && !set.keys.contains(&KeyCode::M) {
            grab(false);
            grabbed = false;
            session = None;
            while get_char_pressed().is_some() {}
            limit_fps(set.fps); next_frame().await;
            continue;
        }
        // In lobby il mouse resta libero; all'avvio si entra subito in gioco.
        if s.world.lobby {
            if grabbed { grabbed = false; grab(false); }
            loadout_open = false;
        } else if was_lobby {
            grabbed = true;
            grab(true);
            pause_settings = false;
        }
        was_lobby = s.world.lobby;
        click |= grabbed && is_mouse_button_pressed(MouseButton::Left);
        let delta = mouse_delta_position() * vec2(screen_width(), screen_height()) * 0.5;
        if grabbed {
            let slow = if !sniper_aiming { 1.0 } else if weapon == 9 { set.scope_sens } else { set.ads_sens };
            yaw -= (delta.x * set.sens * slow * 0.022).to_radians();
            pitch = (pitch + (delta.y * set.sens * slow * 0.022).to_radians()).clamp(-1.55, 1.55);
            yaw += pad_look_x * set.pad_sens * slow * 2.0 * get_frame_time();
            pitch = (pitch + pad_look_y * if set.pad_invert { -1.0 } else { 1.0 } * set.pad_sens * slow * 1.8 * get_frame_time()).clamp(-1.55, 1.55);
        }
        #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
        let pad_connected = controller.as_ref().is_some_and(|g| g.gamepads().any(|(_, p)| p.is_connected()));
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        let pad_connected = false;
        if grabbed && ((pad_connected && set.aim_pad) || (!pad_connected && set.aim_mouse)) {
            let my_id_for_aim = s.client.as_ref().map_or(0, |c| c.id);
            if let Some(origin) = s.world.actors.iter().find(|a| a.id == my_id_for_aim).map(|a| a.body.pos + vec3(0.0, 46.0, 0.0)) {
                let max_angle = if pad_connected { 0.22 } else { 0.12 };
                let target = s.world.actors.iter().filter(|a| a.id != my_id_for_aim && a.hp > 0 && a.dead <= 0.0)
                    .filter_map(|a| {
                        let d = a.body.pos + vec3(0.0, 34.0, 0.0) - origin;
                        let horizontal = (d.x * d.x + d.z * d.z).sqrt();
                        let target_yaw = d.z.atan2(d.x);
                        let target_pitch = d.y.atan2(horizontal);
                        let dy = (target_yaw - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                        let dp = target_pitch - pitch;
                        let angle = (dy * dy + dp * dp).sqrt();
                        (angle < max_angle && d.length() < 1800.0).then_some((angle, dy, dp))
                    }).min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, dy, dp)) = target {
                    let strength = set.aim_strength * if pad_connected { 0.55 } else { 0.28 };
                    let blend = (get_frame_time() * strength * 5.0).clamp(0.0, 0.08);
                    yaw += dy * blend;
                    pitch = (pitch + dp * blend).clamp(-1.55, 1.55);
                }
            }
        }
        set.auto_hop ^= !profile.open && !chat_open && is_key_pressed(KeyCode::H) && !set.keys.contains(&KeyCode::H);
        let auto_hop = set.auto_hop;
        let online = s.server.is_some() || s.client.is_some();
        // Non caricare la mappa votata prima che tutti abbiano visto il risultato.
        if s.world.over() && ended.is_some_and(|since| get_time() - since >= 5.0) {
            if let Some(i) = s.server.as_mut().and_then(|sv| sv.winner()) {
            if let Some((_, text)) = maps::all().get(i) {
                s.world.load(text);
                for actor in &mut s.world.actors {
                    actor.frags = 0;
                    actor.kills = 0;
                    actor.deaths = 0;
                    actor.headshots = 0;
                }
                voting = false;
                voting_category = None;
                vote_submitted = false;
                end_vote_opened = false;
                grabbed = true;
                grab(true);
            }
            }
        }
        // Stanza: annuncio il mio indirizzo e ricevo quello degli altri.
        if let Some(r) = &lobby {
            let mine = s.server.as_ref().map(|x| x.nat.code.clone()).or(s.client.as_ref().map(|x| x.nat.code.clone())).unwrap_or_default();
            let lan = room::lan_ip().map_or(String::new(), |ip| format!("{ip}:{}", net::PORT));
            if !mine.is_empty() && get_time() % 1.0 < get_frame_time() as f64 {
                let _ = r.mine.send(format!("{mine},{lan}"));
            }
            while let Ok(peer) = r.peers.try_recv() {
                let (public, local) = peer.split_once(',').unwrap_or((&peer, ""));
                if let Some(sv) = s.server.as_mut() {
                    if let Ok(a) = public.parse() {
                        if !sv.friends.contains(&a) && sv.friends.len() < 16 {
                            sv.friends.push(a);
                        }
                    }
                }
                if let Some(c) = s.client.as_mut().filter(|c| joining && c.id == u32::MAX && !mine.is_empty()) {
                    // stesso IP pubblico = stessa casa: uso l'indirizzo locale
                    let same = public.split(':').next() == mine.split(':').next();
                    if let Ok(a) = if same { local } else { public }.parse() {
                        c.connect(a);
                    }
                }
            }
        }
        let _ = upnp.as_ref().map(|r: &std::sync::mpsc::Receiver<String>| r.try_recv());
        wheel |= mouse_wheel().1 != 0.0;
        let slots = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3];
        let slot_pick = slots.iter().position(|&k| is_key_pressed(k)).or_else(|| is_key_pressed(set.keys[5]).then_some((weapon_slot + 1) % weapon_loadout.len()));
        let slot_pick = if chat_open { None } else { slot_pick };
        if pad_weapon_edge { weapon_slot = (weapon_slot + 1) % weapon_loadout.len(); weapon = weapon_loadout[weapon_slot]; }
        if let Some(slot) = slot_pick {
            weapon_slot = slot.min(weapon_loadout.len() - 1);
            weapon = weapon_loadout[weapon_slot];
        }
        if s.world.mode == Mode::GunGame {
            let local_id = s.client.as_ref().map_or(0, |c| c.id);
            if let Some(a) = s.world.actors.iter().find(|a| a.id == local_id) {
                weapon = a.weapon;
                weapon_loadout.clear();
                weapon_loadout.push(weapon);
                weapon_slot = 0;
            }
        }
        if !(9..=11).contains(&weapon) {
            sniper_aiming = false;
        } else if if weapon == 9 { set.sniper_toggle_aim } else { set.ads_toggle } {
            if grabbed && (is_mouse_button_pressed(MouseButton::Right) || (pad_alt && !previous_pad_alt)) {
                sniper_aiming = !sniper_aiming;
            }
        } else {
            sniper_aiming = grabbed && (is_mouse_button_down(MouseButton::Right) || pad_alt);
        }
        previous_pad_alt = pad_alt;

        let axis = |p, m| (is_key_down(p) as i32 - is_key_down(m) as i32) as f32;
        let my_id = s.client.as_ref().map_or(0, |c| c.id);
        if let Some(c) = s.client.as_mut() {
            c.receive(&mut s.world);
        }
        acc += get_frame_time().min(0.1);
        while acc >= TICK {
            if let Some(sv) = s.server.as_mut() {
                sv.receive(&mut s.world);
            }
            let input = Input { forward: if grabbed { (axis(set.keys[0], set.keys[1]) + pad_forward).clamp(-1.0, 1.0) } else { 0.0 }, side: if grabbed { (axis(set.keys[3], set.keys[2]) + pad_side).clamp(-1.0, 1.0) } else { 0.0 }, jump_held: grabbed && (is_key_down(set.keys[4]) || pad_jump), wheel_jump: grabbed && wheel, yaw };
            let fire = click || grabbed && (is_mouse_button_down(MouseButton::Left) || pad_fire);
            let alt = grabbed && ((weapon == 6 && (is_mouse_button_down(MouseButton::Right) || pad_alt)) || ((9..=11).contains(&weapon) && sniper_aiming));
            let (input, fire, alt) = if chat_open { (Input { yaw, ..Default::default() }, false, false) } else { (input, fire, alt) };
            let frozen = s.world.lobby || s.world.start > 0.0 || s.world.over() || !grabbed || loadout_open || pause_settings;
            let a_mode = s.world.mode;
            let first = weapon_loadout.first().copied().unwrap_or(6);
            let loadout3 = [first, weapon_loadout.get(1).copied().unwrap_or(first), weapon_loadout.get(2).copied().unwrap_or(first)];
            let mut mine = s.world.actors.iter_mut().find(|a| a.id == my_id);
            if let Some(a) = mine.as_mut() {
                previous = a.body.pos;
                a.alt = alt;
                a.owned = if game::uses_loadout(a_mode) { Some(loadout3) } else { None };
                (a.yaw, a.pitch, a.fire, a.body.auto_hop) = (yaw, pitch, fire, auto_hop);
                if s.world.mode != Mode::GunGame {
                    a.weapon = weapon;
                }
            }
            if let Some(c) = s.client.as_mut() {
                if let Some(a) = mine {
                    if a.hp > 0 && !frozen {
                        a.body.tick(&input, &s.world.map);
                        apply_pads(&s.world.pads, &mut a.body);
                    }
                    c.send_name(&profile.name);
                    if game::uses_loadout(a_mode) && get_time() - loadout_ping > 0.5 { c.send_loadout(loadout3); loadout_ping = get_time(); }
                    c.send(Some(a), fire);
                } else {
                    c.send_name(&profile.name);
                    if game::uses_loadout(a_mode) && get_time() - loadout_ping > 0.5 { c.send_loadout(loadout3); loadout_ping = get_time(); }
                    c.send(None, false);
                }
            } else if !grabbed && s.server.is_none() {
                // In single player la pausa congela anche bot, fisica e timer.
            } else {
                s.world.tick(&input);
            }
            if let Some(sv) = s.server.as_mut() {
                sv.send(&s.world);
            }
            (wheel, click) = (false, false);
            acc -= TICK;
        }

        let my_id = s.client.as_ref().map_or(0, |c| c.id);
        if let Some(a) = s.world.actors.iter().find(|a| a.id == my_id) {
            let life = s.client.as_ref().map_or(a.spawn, |c| c.spawn);
            if life != spawn_seen {
                spawn_seen = life;
                (yaw, pitch) = ((-a.body.pos.z).atan2(-a.body.pos.x), 0.0);
                previous = a.body.pos;
            }
        }
        clear_background(SKYBLUE);
        for i in 0..40 {
            let f = i as f32 / 39.0;
            draw_rectangle(0.0, screen_height() * i as f32 / 40.0, screen_width(), screen_height() / 40.0 + 1.0, Color::new(0.2 + f * 0.6, 0.35 + f * 0.4, 0.65 + f * 0.15, 1.0));
        }
        let me = s.world.actors.iter().find(|a| a.id == my_id).map(|a| (a.body.pos, a.hp, a.frags, a.body.vel));
        if let Some(a) = s.world.actors.iter().find(|a| a.id == my_id) {
            let now = a.shots_fired as u64;
            if now >= last_shots { stats.shots += now - last_shots; }
            last_shots = now;
            let deaths = a.deaths as u64;
            if deaths >= last_deaths { stats.deaths += deaths - last_deaths; }
            last_deaths = deaths;
        }
        let pos = me.map_or(vec3(0.0, 300.0, 0.0), |(p, ..)| {
            if previous.distance(p) > 100.0 { p } else { previous.lerp(p, acc / TICK) }
        });
        let eye = pos + vec3(0.0, 46.0, 0.0);
        let world_camera = Camera3D { position: eye, target: eye + look(yaw, pitch), up: Vec3::Y, fovy: 2.0 * ((((if !sniper_aiming { set.fov } else if weapon == 9 { set.scope_fov } else { set.ads_fov }).to_radians()) / 2.0).tan() * screen_height() / screen_width()).atan(), z_near: 4.0, z_far: 10000.0, ..Default::default() };
        set_camera(&world_camera);
        draw::sky();
        for (i, b) in s.world.map.iter().enumerate() {
            let color = match i {
                0 => Color::new(0.32, 0.34, 0.36, 1.0),
                1..=4 => Color::new(0.42, 0.45, 0.55, 1.0),
                _ if b.max.y <= 96.0 => Color::new(0.8, 0.52, 0.28, 1.0),
                _ if b.max.y <= 160.0 => Color::new(0.7, 0.66, 0.56, 1.0),
                _ => Color::new(0.5, 0.38, 0.4, 1.0),
            };
            draw_brush(b, color);
        }
        for a in s.world.actors.iter_mut() {
            // Interpolazione: niente scatti per i giocatori in rete.
            let target = a.body.pos;
            let p = if a.seen.distance(target) > 150.0 { target } else { a.seen.lerp(target, (get_frame_time() * 25.0).min(1.0)) };
            // Proiezione sul pavimento: ombra più larga e trasparente durante i salti.
            let shadow_from = p + vec3(0.0, 3.0, 0.0);
            let shadow_to = shadow_from - vec3(0.0, 1200.0, 0.0);
            let (shadow_fraction, _) = physics::trace(shadow_from, shadow_to, Vec3::ZERO, &s.world.map);
            if shadow_fraction < 1.0 {
                let floor = shadow_from.lerp(shadow_to, shadow_fraction) + vec3(0.0, 0.12, 0.0);
                let altitude = (p.y - floor.y).max(0.0);
                draw::shadow(floor, 20.0 + altitude * 0.12, 0.22 / (1.0 + altitude / 280.0));
            }
            draw::animate(a, p, get_frame_time());
            if a.id != my_id && a.dead < 1.5 {
                draw::soldier(p, a);
                if a.shield && a.hp > 0 {
                    draw_sphere_wires(p + vec3(0.0, 30.0, 0.0), 40.0, None, SKYBLUE);
                }
            }
            if a.hp <= 0 {
                continue;
            }
            if a.flash > 0.0 && (a.weapon == 1 || a.weapon == 2 || a.weapon == 7 || a.weapon == 8 || a.weapon == 9 || a.weapon == 10 || a.weapon == 11) {
                let from = p + vec3(0.0, 46.0, 0.0);
                let (len, col) = if a.weapon == 8 { (5000.0, PURPLE) } else if a.weapon == 7 { (600.0, SKYBLUE) } else if a.weapon == 9 { (4000.0, WHITE) } else if a.weapon == 10 { (700.0, ORANGE) } else if a.weapon == 11 { (1200.0, YELLOW) } else { (900.0, YELLOW) };
                let dir = look(a.yaw, a.pitch);
                let end = from + dir * len * physics::trace(from, from + dir * len, Vec3::ZERO, &s.world.map).0;
                draw_line_3d(from + dir * 24.0, end, col);
            }
        }
        let spin = Mat4::from_rotation_y(get_time() as f32 * 2.0);
        for (p, _) in &s.world.pads {
            draw_cube(*p + vec3(0.0, 3.0, 0.0), vec3(72.0, 6.0, 72.0), None, SKYBLUE);
            let rise = (get_time() as f32 * 60.0) % 40.0;
            draw_cube_wires(*p + vec3(0.0, 8.0 + rise, 0.0), vec3(56.0, 2.0, 56.0), WHITE);
        }
        for item in s.world.items.iter().filter(|i| i.wait <= 0.0) {
            let m = Mat4::from_translation(item.pos + vec3(0.0, 22.0, 0.0)) * spin;
            if item.shield {
                draw::cuboid(m, Vec3::ZERO, vec3(18.0, 22.0, 6.0), BLUE);
                draw::cuboid(m, Vec3::ZERO, vec3(8.0, 10.0, 9.0), GOLD);
            } else if item.ammo {
                // Munizioni: cassa dorata con due cartucce ben distinguibili
                // dalla croce rossa della salute, anche a distanza.
                let small = m * Mat4::from_scale(Vec3::splat(0.5));
                draw::cuboid(small, Vec3::ZERO, vec3(24.0, 16.0, 18.0), GOLD);
                draw::cuboid(small, vec3(0.0, 0.0, 9.5), vec3(26.0, 4.0, 2.0), DARKGRAY);
                draw::cuboid(small, vec3(-6.0, 13.0, 0.0), vec3(5.0, 14.0, 5.0), ORANGE);
                draw::cuboid(small, vec3(6.0, 13.0, 0.0), vec3(5.0, 14.0, 5.0), ORANGE);
                draw::cuboid(small, vec3(-6.0, 20.0, 0.0), vec3(5.0, 3.0, 5.0), YELLOW);
                draw::cuboid(small, vec3(6.0, 20.0, 0.0), vec3(5.0, 3.0, 5.0), YELLOW);
            } else {
                draw::cuboid(m, Vec3::ZERO, vec3(22.0, 8.0, 8.0), RED);
                draw::cuboid(m, Vec3::ZERO, vec3(8.0, 22.0, 8.0), RED);
            }
        }
        for shot in &s.world.shots {
            fx::projectile(&mut parts, shot.kind, shot.pos, shot.vel);
        }
        // Eventi: esplosioni, colpi a segno, uccisioni
        let mut heard: std::collections::BTreeSet<&str> = Default::default();
        for e in s.world.events.iter().filter(|e| e.seq > last_seq) {
            if e.kind == 0 {
                parts.explosion(e.pos);
                let ear = s.world.actors.iter().find(|a| a.id == my_id).map_or(e.pos, |a| a.body.pos + vec3(0.0, 46.0, 0.0));
                let blocked = physics::trace(ear, e.pos + vec3(0.0, 8.0, 0.0), Vec3::ZERO, &s.world.map).0 < 1.0;
                sound.play_at("esplosione", 1.0, ear, yaw, e.pos, 3500.0, blocked);
                continue;
            }
            let head = e.kind == 2 || e.kind == 4;
            if e.kind >= 3 {
                let name = |id: u32| s.world.actors.iter().find(|a| a.id == id).map_or(String::new(), |a| if a.id == my_id { profile.name.clone() } else { player_name(s, a.id, a.bot) });
                killfeed.push((get_time(), name(e.by), name(e.on), head, e.by == my_id || e.on == my_id, e.flags));
            }
            parts.burst(e.pos, if head { 22 } else { 10 }, 160.0, 0.4, 4.0, if head { GOLD } else { RED }, 500.0);
            if e.by == my_id {
                if e.kind >= 3 { stats.kills += 1; }
                if e.kind == 4 { stats.headshots += 1; }
                marker = (get_time(), e.kind >= 3);
                heard.insert(if head { "headshot" } else { "colpito" });
                if e.kind >= 3 {
                    heard.insert("uccisione");
                    let victim = s.world.actors.iter().find(|a| a.id == e.on).map_or(String::new(), |a| player_name(s, a.id, a.bot));
                    notice = (get_time(), trf("ELIMINATO {}", &[&victim]));
                }
            }
            if e.on == my_id {
                heard.insert("danno");
                damage_flash = 1.0;
                if let (Some(victim), Some(attacker)) = (
                    s.world.actors.iter().find(|a| a.id == my_id),
                    s.world.actors.iter().find(|a| a.id == e.by),
                ) {
                    let delta = attacker.body.pos - victim.body.pos;
                    let flat = vec3(delta.x, 0.0, delta.z);
                    if flat.length_squared() > 1.0 {
                        let forward = vec3(yaw.cos(), 0.0, yaw.sin());
                        let right = vec3(-yaw.sin(), 0.0, yaw.cos());
                        damage_direction = Some(flat.dot(right).atan2(flat.dot(forward)));
                        damage_direction_timer = 2.0;
                    }
                }
            }
        }
        last_seq = s.world.events.iter().map(|e| e.seq).fold(last_seq, u32::max);
        for name in heard {
            sound.play(name, 1.0);
        }
        parts.draw(get_frame_time());
        if let Some(a) = s.world.actors.iter().find(|a| a.id == my_id && a.hp > 0) {
            if weapon != shown {
                (shown, shown_at) = (weapon, get_time());
            }
            let raise = ((get_time() - shown_at) * 5.0).min(1.0) as f32;
            set_camera(&Camera3D { position: eye, target: eye + look(yaw, pitch), up: Vec3::Y, fovy: 62f32.to_radians(), z_near: 4.0, z_far: 10000.0, ..Default::default() });
            if !(sniper_aiming && weapon == 9) { draw::viewmodel(eye, yaw, pitch, weapon, a.flash, a.walk, a.amp * (1.0 - a.air), raise, sniper_aiming); }
        }
        set_default_camera();
        if render_debug {
            let player_present = s.world.actors.iter().any(|a| a.id == my_id);
            draw_rectangle(12.0, 12.0, 430.0, 112.0, Color::new(0.0, 0.0, 0.0, 0.82));
            draw_rectangle_lines(12.0, 12.0, 430.0, 112.0, 2.0, GOLD);
            draw_text("RENDER DEBUG (F10 per chiudere)", 24.0, 36.0, 18.0, GOLD);
            draw_text(&format!("MAPPA: {} brush   ATTORI: {}", s.world.map.len(), s.world.actors.len()), 24.0, 60.0, 17.0, WHITE);
            draw_text(&format!("GIOCATORE: {}   ID: {}   LOBBY: {}", if player_present { "OK" } else { "ASSENTE" }, my_id, s.world.lobby), 24.0, 83.0, 17.0, WHITE);
            draw_text(&format!("CAMERA: {:.0}, {:.0}, {:.0}   FPS: {}", eye.x, eye.y, eye.z, get_fps()), 24.0, 106.0, 16.0, LIGHTGRAY);
        }
        let matrix = world_camera.matrix();
        for a in s.world.actors.iter().filter(|a| a.id != my_id && a.hp > 0) {
            let head = a.seen + vec3(0.0, 72.0, 0.0);
            let clip = matrix * head.extend(1.0);
            if clip.w <= 0.0 || eye.distance(head) > 3000.0 || physics::trace(eye, a.seen + vec3(0.0, 50.0, 0.0), Vec3::ZERO, &s.world.map).0 < 1.0 {
                continue;
            }
            let (x, y) = ((clip.x / clip.w + 1.0) * 0.5 * screen_width(), (1.0 - clip.y / clip.w) * 0.5 * screen_height());
            let name = player_name(s, a.id, a.bot);
            let size = measure_text(&name, None, 20, 1.0);
            draw_rectangle(x - size.width / 2.0 - 6.0, y - 17.0, size.width + 12.0, 23.0, Color::new(0.0, 0.0, 0.0, 0.55));
            draw_text(&name, x - size.width / 2.0, y, 20.0, if a.bot { LIGHTGRAY } else { WHITE });
        }
        // Indicatore direzionale: la punta indica il lato da cui è arrivato il colpo.
        if damage_direction_timer > 0.0 {
            if let Some(angle) = damage_direction {
                let (cx, cy) = (screen_width() * 0.5, screen_height() * 0.5);
                let dir = vec2(angle.sin(), -angle.cos());
                let perp = vec2(-dir.y, dir.x);
                let radius = screen_height().min(screen_width()) * 0.39;
                let tip = vec2(cx, cy) + dir * radius;
                let fade = (damage_direction_timer / 2.0).clamp(0.0, 1.0);
                let col = Color::new(1.0, 0.12, 0.08, fade * 0.95);
                draw_triangle(tip + dir * 13.0, tip - dir * 12.0 + perp * 11.0, tip - dir * 12.0 - perp * 11.0, col);
                draw_circle(tip.x, tip.y, 4.0, Color::new(1.0, 0.45, 0.2, fade));
            }
        }
        // Vignettatura rossa periferica, breve e discreta quando subisci danno.
        if damage_flash > 0.0 {
            for i in 0..9 {
                let edge = i as f32 * 7.0;
                let alpha = damage_flash * (0.055 - i as f32 * 0.0045).max(0.012);
                let col = Color::new(0.72, 0.015, 0.025, alpha);
                draw_rectangle(0.0, edge, screen_width(), 7.5, col);
                draw_rectangle(0.0, screen_height() - edge - 7.5, screen_width(), 7.5, col);
                draw_rectangle(edge, 0.0, 7.5, screen_height(), col);
                draw_rectangle(screen_width() - edge - 7.5, 0.0, 7.5, screen_height(), col);
            }
        }
        // Suoni dei giocatori: i miei al centro, quelli degli altri nel punto in cui si trovano.
        {
            let over = s.world.over();
            let single = s.server.is_none() && s.client.is_none();
            let running = !s.world.lobby && s.world.start <= 0.0 && !over && !(single && !grabbed);
            let dt = get_frame_time();
            let ear = s.world.actors.iter().find(|a| a.id == my_id).map_or(eye, |a| a.body.pos + vec3(0.0, 46.0, 0.0));
            for a in &s.world.actors {
                let mine = a.id == my_id;
                let t = trackers.entry(a.id).or_default();
                // Le velocita' degli altri arrivano dall'animazione, che funziona anche in rete.
                let (speed, rise, ground) = if mine {
                    (a.body.vel.x.hypot(a.body.vel.z), a.body.vel.y, a.body.on_ground)
                } else {
                    (a.amp * 250.0, if a.jumping { 250.0 } else { 0.0 }, a.air < 0.4)
                };
                let walking = running && a.hp > 0 && (!mine || (grabbed && !loadout_open && !pause_settings));
                let moves = t.update(dt, a.weapon, a.flash, speed, rise, ground, walking);
                let weapon_sound = audio::WEAPON_SOUNDS.get(a.weapon).copied().unwrap_or("sparo_m4");
                for (on, name, gain, range) in [(moves.shot, weapon_sound, 1.0, 4500.0), (moves.step, "passo", 1.0, 1400.0), (moves.jump, "salto", 0.7, 1400.0), (moves.land, "atterraggio", 0.9, 1400.0)] {
                    if !on { continue; }
                    if mine {
                        sound.play(name, gain);
                    } else {
                        let at = a.seen + vec3(0.0, 30.0, 0.0);
                        let blocked = physics::trace(ear, at, Vec3::ZERO, &s.world.map).0 < 1.0;
                        sound.play_at(name, gain, ear, yaw, at, range, blocked);
                    }
                }
                if mine && a.hp > 0 {
                    let supplies = (a.armor, a.ammo.iter().sum::<i32>());
                    if running && (supplies.0 > last_supplies.0 || supplies.1 > last_supplies.1) { sound.play("raccolta", 0.7); }
                    last_supplies = supplies;
                    if running && a.weapon != last_weapon && last_weapon != usize::MAX { sound.play("cambio_arma", 0.7); }
                    last_weapon = a.weapon;
                } else if mine {
                    // da morto: al rientro non deve sembrare una raccolta
                    last_supplies = (i32::MAX, i32::MAX);
                }
            }
            let count = if s.world.start > 0.0 && !s.world.lobby { s.world.start.ceil() as i32 } else { 0 };
            if count != last_count {
                if (1..=3).contains(&count) { sound.play("conto", 1.0); } else if count == 0 && last_count == 1 { sound.play("via", 1.0); }
                last_count = count;
            }
            if over && !was_over {
                let best = s.world.actors.iter().max_by_key(|a| a.frags).map(|a| a.id);
                sound.play(if best == Some(my_id) { "vittoria" } else { "sconfitta" }, 1.0);
            }
            was_over = over;
        }
        if online {
        }
        if let Some(a) = s.world.actors.iter().find(|a| a.id == my_id) {
            let h = screen_height();
            let w = screen_width();
            // HUD arena: stato del giocatore in basso a sinistra, arma e munizioni a destra.
            ui::panel(18.0, h - 104.0, 254.0, 86.0);
            draw_rectangle(32.0, h - 82.0, 18.0, 18.0, RED);
            draw_rectangle(38.0, h - 88.0, 6.0, 30.0, RED);
            draw_text(&profile.name, 62.0, h - 72.0, 22.0, GOLD);
            draw_text("HP", 32.0, h - 42.0, 16.0, LIGHTGRAY);
            draw_rectangle(66.0, h - 54.0, 112.0, 13.0, DARKGRAY);
            draw_rectangle(66.0, h - 54.0, 112.0 * a.hp.clamp(0, 100) as f32 / 100.0, 13.0, if a.hp > 50 { GREEN } else if a.hp > 25 { GOLD } else { RED });
            draw_text("AR", 188.0, h - 42.0, 16.0, LIGHTGRAY);
            draw_rectangle(214.0, h - 54.0, 42.0, 13.0, DARKGRAY);
            draw_rectangle(214.0, h - 54.0, 42.0 * a.armor.clamp(0, 100) as f32 / 100.0, 13.0, SKYBLUE);
            ui::panel(w - 292.0, h - 104.0, 274.0, 86.0);
            draw_text(WEAPONS[weapon].0, w - 274.0, h - 72.0, 21.0, WHITE);
            draw_text(&trf("SLOT {} / 3", &[&(weapon_slot + 1).to_string()]), w - 274.0, h - 42.0, 16.0, GOLD);
            draw_text(&format!("{}", a.ammo[weapon]), w - 112.0, h - 43.0, 34.0, GOLD);
            draw_text("AMMO", w - 274.0, h - 23.0, 13.0, LIGHTGRAY);
            draw_text(&trf("FRAG  {}", &[&a.frags.to_string()]), w - 150.0, 34.0, 20.0, GOLD);
        }
        if set.speed {
            if let Some((_, _, _, vel)) = me {
                draw_text(&format!("{:.0} ups", vel.x.hypot(vel.z)), screen_width() - 110.0, screen_height() - 28.0, 20.0, WHITE);
            }
        }
        // La scoreboard è nascosta durante il gioco e appare solo tenendo TAB.
        if is_key_down(KeyCode::Tab) && s.world.mode != Mode::Practice {
            let w = screen_width().min(760.0);
            let x = (screen_width() - w) * 0.5;
            ui::panel(x, 70.0, w, (s.world.actors.len().min(14) as f32 * 34.0) + 82.0);
            draw_text("GIOCATORE", x + 20.0, 105.0, 19.0, GOLD);
            draw_text("K", x + w - 245.0, 105.0, 19.0, GOLD);
            draw_text("D", x + w - 195.0, 105.0, 19.0, GOLD);
            draw_text("HS%", x + w - 145.0, 105.0, 19.0, GOLD);
            draw_text("PING", x + w - 85.0, 105.0, 19.0, GOLD);
            let mut rows: Vec<_> = s.world.actors.iter().collect();
            rows.sort_by(|a, b| b.kills.cmp(&a.kills).then(b.frags.cmp(&a.frags)));
            for (i, a) in rows.iter().take(14).enumerate() {
                let y = 138.0 + i as f32 * 34.0;
                let who = if a.id == my_id { profile.name.clone() } else { player_name(s, a.id, a.bot) };
                let hs = if a.kills > 0 { a.headshots as f32 * 100.0 / a.kills as f32 } else { 0.0 };
                draw_text(&who, x + 20.0, y, 21.0, if a.id == my_id { GOLD } else { WHITE });
                draw_text(&a.kills.to_string(), x + w - 245.0, y, 21.0, WHITE);
                draw_text(&a.deaths.to_string(), x + w - 195.0, y, 21.0, WHITE);
                draw_text(&format!("{hs:.0}%"), x + w - 145.0, y, 21.0, WHITE);
                let ping = if a.id == my_id { s.client.as_ref().map_or(0, |c| c.ping_ms) } else { 0 };
                let ping_text = if a.id == my_id || (s.server.is_some() && a.id == 0) { format!("{ping} ms") } else { "—".to_string() };
                draw_text(&ping_text, x + w - 85.0, y, 21.0, WHITE);
            }
        }
        if s.client.as_ref().is_some_and(|c| c.last.elapsed().as_secs() >= 3 || c.id == u32::MAX) {
            text(if s.client.as_ref().is_some_and(|c| c.id == u32::MAX) { "Cerco la partita..." } else { "Connessione persa con chi ospita" }, 20.0, 70.0);
            text("Controlla codice, firewall di chi ospita e versione.", 20.0, 100.0);
        }
        killfeed.retain(|k| get_time() - k.0 < 5.0);
        if killfeed.len() > 5 { killfeed.drain(..killfeed.len() - 5); }
        if !loadout_open && !sniper_aiming {
            for (row, (_, by, on, head, mine, flags)) in killfeed.iter().enumerate() {
                let width = |t: &str| measure_text(t, None, 20, 1.0).width;
                let icons: Vec<ui::KillIcon> = [(*head, ui::KillIcon::Headshot), (flags & game::AIRSHOT != 0, ui::KillIcon::Airshot), (flags & game::NOSCOPE != 0, ui::KillIcon::Noscope)]
                    .into_iter().filter_map(|(on, icon)| on.then_some(icon)).collect();
                let middle = if icons.is_empty() { width("  >  ") } else { 12.0 + icons.iter().map(|i| i.width() + 6.0).sum::<f32>() + 6.0 };
                let w = width(by) + middle + width(on) + 24.0;
                let (mut x, y) = (screen_width() - w - 18.0, 134.0 + row as f32 * 32.0);
                draw_rectangle(x, y, w, 28.0, Color::new(0.015, 0.025, 0.045, if *mine { 0.95 } else { 0.7 }));
                if *mine { draw_rectangle(x, y, 3.0, 28.0, ORANGE); }
                x += 12.0;
                draw_text(by, x, y + 20.0, 20.0, GOLD);
                x += width(by);
                if icons.is_empty() {
                    draw_text("  >  ", x, y + 20.0, 20.0, LIGHTGRAY);
                } else {
                    let mut ix = x + 12.0;
                    for icon in &icons {
                        icon.draw(ix, y + 14.0);
                        ix += icon.width() + 6.0;
                    }
                }
                x += middle;
                draw_text(on, x, y + 20.0, 20.0, WHITE);
            }
        }
        if !sniper_aiming {
            set.crosshair(screen_width() / 2.0, screen_height() / 2.0);
        } else if weapon != 9 {
            // Il mirino e' sull'arma: qui solo il reticolo al centro.
            set.draw_reticle(screen_width() * 0.5, screen_height() * 0.5);
        } else {
            let (cx, cy) = (screen_width() * 0.5, screen_height() * 0.5);
            let radius = (screen_height() * 0.49).min(screen_width() * 0.49);
            let shade = BLACK;
            draw_rectangle(0.0, 0.0, screen_width(), cy - radius, shade);
            draw_rectangle(0.0, cy + radius, screen_width(), screen_height() - cy - radius, shade);
            draw_rectangle(0.0, cy - radius, cx - radius, radius * 2.0, shade);
            draw_rectangle(cx + radius, cy - radius, screen_width() - cx - radius, radius * 2.0, shade);
            // Chiude gli angoli con triangoli: fuori dalla lente non resta alcuna immagine.
            for quadrant in 0..4 {
                let start = quadrant as f32 * std::f32::consts::FRAC_PI_2;
                let corner = match quadrant {
                    0 => vec2(screen_width(), screen_height()),
                    1 => vec2(0.0, screen_height()),
                    2 => vec2(0.0, 0.0),
                    _ => vec2(screen_width(), 0.0),
                };
                for segment in 0..12 {
                    let a = start + segment as f32 * std::f32::consts::FRAC_PI_2 / 12.0;
                    let b = start + (segment + 1) as f32 * std::f32::consts::FRAC_PI_2 / 12.0;
                    let p1 = vec2(cx + a.cos() * radius, cy + a.sin() * radius);
                    let p2 = vec2(cx + b.cos() * radius, cy + b.sin() * radius);
                    draw_triangle(corner, p1, p2, shade);
                }
            }
            draw_circle_lines(cx, cy, radius, 1.5, WHITE);
            let gap = 7.0;
            draw_line(cx - radius, cy, cx - gap, cy, 1.1, WHITE);
            draw_line(cx + gap, cy, cx + radius, cy, 1.1, WHITE);
            draw_line(cx, cy - radius, cx, cy - gap, 1.1, WHITE);
            draw_line(cx, cy + gap, cx, cy + radius, 1.1, WHITE);
        }
        if s.world.mode == Mode::HandicapRoulette {
            if let Some(a) = s.world.actors.iter().find(|a| a.id == my_id) {
                if last_handicap_seen != Some(a.handicap) {
                    last_handicap_seen = Some(a.handicap);
                    handicap_banner_until = get_time() + 2.6;
                }
                let name = HANDICAP_NAMES.get(a.handicap).copied().unwrap_or("Nessuno");
                let remaining = s.world.handicap_seconds_left();
                if remaining > 0.0 && grabbed && !sniper_aiming {
                    if get_time() < handicap_banner_until {
                        let label = trf("{} · {} secondi", &[&tr(name), &format!("{:.0}", remaining.ceil())]);
                        let width = measure_text(&label, None, 36, 1.0).width + 44.0;
                        let x = (screen_width() - width) * 0.5;
                        let y = screen_height() * 0.5 + 72.0;
                        draw_rectangle(x, y - 34.0, width, 48.0, Color::new(0.015, 0.025, 0.045, 0.92));
                        draw_rectangle(x, y - 34.0, 4.0, 48.0, ORANGE);
                        draw_text(&label, x + 20.0, y, 36.0, WHITE);
                    } else {
                        let label = trf("HANDICAP  {}  ·  {}s", &[&tr(name), &format!("{:.0}", remaining.ceil())]);
                        let x = screen_width() - 330.0;
                        draw_rectangle(x, 78.0, 312.0, 44.0, Color::new(0.015, 0.025, 0.045, 0.9));
                        draw_rectangle(x, 78.0, 4.0, 44.0, ORANGE);
                        draw_text(&label, x + 14.0, 106.0, 19.0, WHITE);
                    }
                }
            }
        } else {
            last_handicap_seen = None;
        }
        if s.world.time_left >= 0.0 && !sniper_aiming {
            let t = s.world.time_left.ceil() as u32;
            text(&format!("{}:{:02}", t / 60, t % 60), screen_width() / 2.0 - 30.0, 34.0);
        }
        let over = s.world.over();
        if over && !end_vote_opened {
            end_vote_opened = true;
            voting = true;
            voting_category = None;
            vote_submitted = false;
            loadout_open = false;
            pause_settings = false;
            grabbed = false;
            grab(false);
        }
        if !over {
            end_vote_opened = false;
            vote_submitted = false;
            voting = false;
            voting_category = None;
        }
        if over {
            let since = *ended.get_or_insert(get_time());
            let w = screen_width();
            draw_rectangle(0.0, 0.0, w, screen_height(), Color::new(0.0, 0.0, 0.0, 0.75));
            let mut ranking: Vec<_> = s.world.actors.iter().map(|a| (a.frags, a.id, a.bot)).collect();
            ranking.sort_by(|a, b| b.0.cmp(&a.0));
            let won = ranking.first().is_some_and(|r| r.1 == my_id);
            let title = if won { "VITTORIA!" } else { "SCONFITTA" };
            let intro = ((get_time() - since) / 0.72).clamp(0.0, 1.0) as f32;
            let eased = 1.0 - (1.0 - intro).powi(3);
            let pulse = if intro < 1.0 { 1.0 + (1.0 - intro) * 0.12 } else { 1.0 + (get_time() as f32 * 3.0).sin().abs() * 0.012 };
            let title_size = (56.0 + 24.0 * eased) * pulse;
            let font_size = title_size as u16;
            let size = measure_text(title, None, font_size, 1.0);
            let title_color = if won { Color::new(1.0, 0.72, 0.18, (0.35 + eased * 0.65).clamp(0.0, 1.0)) } else { Color::new(1.0, 0.18, 0.16, (0.35 + eased * 0.65).clamp(0.0, 1.0)) };
            let title_y = 110.0 + (1.0 - eased) * 34.0;
            draw_text(title, (w - size.width) / 2.0, title_y, font_size as f32, title_color);
            let sweep_w = w * eased;
            draw_rectangle((w - sweep_w) * 0.5, title_y + 15.0, sweep_w, 3.0, title_color);
            let panel_y = 150.0 + (1.0 - eased) * 60.0;
            let mut rows: Vec<ui::ScoreRow> = s.world.actors.iter().map(|a| ui::ScoreRow {
                name: if a.id == my_id { profile.name.clone() } else { player_name(s, a.id, a.bot) },
                frags: a.frags as i64,
                kills: a.kills as i64,
                deaths: a.deaths as i64,
                headshots: a.headshots as i64,
                me: a.id == my_id,
            }).collect();
            rows.sort_by(|a, b| b.frags.cmp(&a.frags).then(b.kills.cmp(&a.kills)));
            ui::end_scoreboard(&rows, panel_y, eased);
            ui::end_countdown((5.0 - (get_time() - since) as f32).max(0.0), 5.0);
        } else {
            ended = None;
        }
        if s.world.start > 0.0 {
            let n = format!("{}", s.world.start.ceil());
            draw_text(&n, screen_width() / 2.0 - 25.0, screen_height() / 2.0 - 80.0, 120.0, GOLD);
        }
        if !over && s.world.actors.iter().any(|a| a.id == my_id && a.shield && a.hp > 0) && s.world.mode != Mode::Practice {
            text("PROTETTO (finché non ti muovi)", screen_width() / 2.0 - 190.0, screen_height() - 120.0);
        }
        if s.server.as_ref().is_some_and(|_| !grabbed || s.world.actors.len() < 2) {
            ui::panel(16.0, 145.0, 410.0, 46.0);
            draw_text(&trf("CODICE STANZA: {}", &[&room_code]), 28.0, 176.0, 32.0, GOLD);
        }
        let (cx, cy) = (screen_width() / 2.0, screen_height() / 2.0);
        if get_time() - marker.0 < 0.18 {
            let col = if marker.1 { RED } else { WHITE };
            for (dx, dy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                draw_line(cx + dx * 9.0, cy + dy * 9.0, cx + dx * 18.0, cy + dy * 18.0, 3.0, col);
            }
        }
        if get_time() - notice.0 < 0.9 {
            let size = measure_text(&notice.1, None, 40, 1.0);
            draw_text(&notice.1, cx - size.width / 2.0, cy + 80.0, 40.0, GOLD);
        }

        if s.world.mode != Mode::GunGame && ((!profile.open && !chat_open && is_key_pressed(KeyCode::B) && !set.keys.contains(&KeyCode::B)) || pad_loadout_edge) {
            loadout_open = !loadout_open;
            if loadout_open {
                grabbed = false;
                grab(false);
            } else {
                grabbed = true;
                grab(true);
                dragging_slot = None;
                dragging_weapon = None;
            }
        }
        if loadout_open {
                ui::backdrop();
                let sw = screen_width();
                let sh = screen_height();
                let panel_w = (sw - 64.0).min(1080.0);
                let panel_x = (sw - panel_w) * 0.5;
                let panel_y = 28.0;
                let panel_h = sh - 56.0;
                ui::panel(panel_x, panel_y, panel_w, panel_h);
                draw_text("ARSENALE", panel_x + 30.0, panel_y + 46.0, 42.0, GOLD);
                draw_rectangle(panel_x + 32.0, panel_y + 82.0, 90.0, 3.0, ORANGE);
                draw_text("Trascina le armi negli slot · massimo 3 equipaggiate", panel_x + 30.0, panel_y + 72.0, 19.0, LIGHTGRAY);

                let (mx, my) = mouse_position();
                let slot_gap = 14.0;
                let slot_w = (panel_w - 80.0 - slot_gap * 2.0) / 3.0;
                let slot_y = panel_y + 100.0;
                let slot_h = 104.0;
                let mut slot_rects = Vec::new();
                for slot in 0..3 {
                    let x = panel_x + 30.0 + slot as f32 * (slot_w + slot_gap);
                    let rect = Rect::new(x, slot_y, slot_w, slot_h);
                    slot_rects.push(rect);
                    let active = slot < weapon_loadout.len();
                    let selected = active && slot == weapon_slot;
                    let drop_hint = (dragging_weapon.is_some() || dragging_slot.is_some()) && rect.contains(vec2(mx, my));
                    ui::slot_frame(x, slot_y, slot_w, slot_h, slot, selected, drop_hint);
                    if active {
                        let id = weapon_loadout[slot];
                        ui::weapon_icon(id, x + 62.0, slot_y + 26.0, 92.0, if selected { GOLD } else { WHITE });
                        draw_text(WEAPONS[id].0, x + 164.0, slot_y + 36.0, match WEAPONS[id].0.chars().count() { 0..=9 => 26.0, 10..=13 => 21.0, _ => 17.0 }, WHITE);
                        ui::weapon_bars(id, x + 164.0, slot_y + 50.0, slot_w - 164.0 - 40.0);
                        let remove_x = x + slot_w - 32.0;
                        draw_rectangle(remove_x, slot_y + 8.0, 22.0, 22.0, Color::new(0.55, 0.08, 0.08, 0.95));
                        draw_text("×", remove_x + 5.0, slot_y + 26.0, 20.0, WHITE);
                        if is_mouse_button_pressed(MouseButton::Left) && rect.contains(vec2(mx, my)) {
                            if mx >= remove_x && my <= slot_y + 34.0 && weapon_loadout.len() > 1 {
                                weapon_loadout.remove(slot);
                                weapon_slot = weapon_slot.min(weapon_loadout.len() - 1);
                                weapon = weapon_loadout[weapon_slot];
                            } else {
                                dragging_slot = Some(slot);
                                weapon_slot = slot;
                                weapon = id;
                            }
                        }
                    } else {
                        draw_text("TRASCINA QUI UN'ARMA", x + 70.0, slot_y + slot_h * 0.5 + 7.0, 20.0, Color::new(0.5, 0.55, 0.65, 1.0));
                    }
                }

                draw_text("TUTTE LE ARMI", panel_x + 30.0, slot_y + slot_h + 40.0, 26.0, WHITE);
                let grid_y = slot_y + slot_h + 54.0;
                let footer_y = sh - 64.0;
                let card_gap = 12.0;
                let card_w = (panel_w - 80.0 - card_gap * 2.0) / 3.0;
                let card_h = ((footer_y - grid_y - 22.0) / 4.0).clamp(44.0, 84.0);
                let mut weapon_rects = Vec::new();
                for id in 0..WEAPONS.len() {
                    if !game::weapon_allowed(s.world.mode, id) {
                        weapon_rects.push(Rect::new(-10000.0, -10000.0, 0.0, 0.0));
                        continue;
                    }
                    let display_index = if s.world.mode == Mode::Siege { id - 9 } else { id };
                    let col = display_index % 3;
                    let row = display_index / 3;
                    let x = panel_x + 30.0 + col as f32 * (card_w + card_gap);
                    let y = grid_y + row as f32 * (card_h + 9.0);
                    let rect = Rect::new(x, y, card_w, card_h);
                    weapon_rects.push(rect);
                    let equipped = weapon_loadout.contains(&id);
                    let allowed = game::weapon_allowed(s.world.mode, id);
                    let active = equipped && weapon_loadout.get(weapon_slot) == Some(&id);
                    let hovered = rect.contains(vec2(mx, my));
                    let note = if equipped { "EQUIPAGGIATA" } else { "TRASCINA IN UNO SLOT" };
                    ui::weapon_card(id, rect, allowed, equipped, active, hovered, note);
                    if is_mouse_button_pressed(MouseButton::Left) && hovered && allowed {
                        dragging_weapon = Some(id);
                    }
                }

                if is_mouse_button_released(MouseButton::Left) {
                    if let Some(from) = dragging_slot.take() {
                        if let Some(to) = slot_rects.iter().position(|r| r.contains(vec2(mx, my))) {
                            if from < weapon_loadout.len() {
                                if to < weapon_loadout.len() {
                                    weapon_loadout.swap(from, to);
                                } else {
                                    let id = weapon_loadout.remove(from);
                                    weapon_loadout.insert(to.min(weapon_loadout.len()), id);
                                }
                                weapon_slot = to.min(weapon_loadout.len() - 1);
                                weapon = weapon_loadout[weapon_slot];
                            }
                        }
                    }
                    if let Some(id) = dragging_weapon.take() {
                        if let Some(to) = slot_rects.iter().position(|r| r.contains(vec2(mx, my))) {
                            if let Some(from) = weapon_loadout.iter().position(|&v| v == id) {
                                if from != to && to < weapon_loadout.len() { weapon_loadout.swap(from, to); }
                            } else if to < weapon_loadout.len() {
                                weapon_loadout[to] = id;
                            } else if weapon_loadout.len() < 3 {
                                weapon_loadout.push(id);
                            }
                            weapon_slot = to.min(weapon_loadout.len() - 1);
                            weapon = weapon_loadout[weapon_slot];
                        } else if weapon_rects.get(id).is_some_and(|r| r.contains(vec2(mx, my))) {
                            if let Some(from) = weapon_loadout.iter().position(|&v| v == id) {
                                if weapon_loadout.len() > 1 {
                                    weapon_loadout.remove(from);
                                    weapon_slot = weapon_slot.min(weapon_loadout.len() - 1);
                                }
                            } else if weapon_loadout.len() < 3 {
                                weapon_loadout.push(id);
                                weapon_slot = weapon_loadout.len() - 1;
                            } else {
                                weapon_loadout[weapon_slot] = id;
                            }
                            weapon = weapon_loadout[weapon_slot];
                        }
                    }
                }

                draw_text(&trf("{} / 3 SLOT · 1 / 2 / 3 CAMBIA ARMA · B APRE L'ARSENALE", &[&weapon_loadout.len().to_string()]),
                    panel_x + 30.0, footer_y + 18.0, 16.0, LIGHTGRAY);
                let close_w = 360.0;
                let close_x = panel_x + panel_w - close_w - 28.0;
                if ui::button("CONFERMA E TORNA AL GIOCO", close_x, footer_y - 8.0, close_w) {
                    loadout_open = false;
                    dragging_slot = None;
                    dragging_weapon = None;
                    weapon_slot = weapon_slot.min(weapon_loadout.len() - 1);
                    weapon = weapon_loadout[weapon_slot];
                    grabbed = true;
                    grab(true);
                }
                if let Some(id) = dragging_weapon {
                    ui::drag_ghost(id, mx, my);
                }
        } else if !grabbed {
            if pause_settings && profile.open {
                profile.menu();
            } else if pause_settings {
                pause_settings = !set.menu(&mut profile);
            } else if s.world.lobby {
                ui::backdrop();
                let x = screen_width() / 2.0 - 300.0;
                ui::panel(x, 40.0, 600.0, screen_height() - 80.0);
                text("LOBBY", x + 30.0, 86.0);
                let host = s.server.is_some();
                let waiting = s.client.as_ref().is_some_and(|c| c.id == u32::MAX || c.last.elapsed().as_secs() >= 3);
                draw_text(&trf("Codice stanza: {}", &[&room_code]), x + 30.0, 132.0, 34.0, GOLD);
                if ui::button("Copia codice", x + 390.0, 100.0, 180.0) {
                    macroquad::miniquad::window::clipboard_set(&room_code);
                }
                let players: Vec<u32> = s.world.actors.iter().filter(|a| !a.bot).map(|a| a.id).collect();
                draw_text(&trf("Giocatori: {}", &[&players.len().to_string()]), x + 30.0, 186.0, 26.0, LIGHTGRAY);
                for (i, id) in players.iter().enumerate().take(8) {
                    let mine = *id == s.client.as_ref().map_or(0, |c| c.id);
                    let name = if mine { profile.name.clone() } else { player_name(s, *id, false) };
                    let tag = if *id == 0 { "  (host)" } else { "" };
                    draw_text(&format!("{name}{tag}"), x + 46.0, 224.0 + i as f32 * 32.0, 28.0, if mine { GOLD } else { WHITE });
                }
                let y = screen_height() - 200.0;
                if host {
                    let list = maps::all();
                    let current = list.iter().position(|m| m.1 == s.world.text).unwrap_or(0);
                    if ui::button(&trf("Mappa: {}  >", &[&tr(&list[current].0)]), x + 30.0, y, 540.0) {
                        s.world.load(&list[(current + 1) % list.len()].1);
                    }
                    if ui::button("AVVIA PARTITA", x + 30.0, y + 58.0, 540.0) {
                        s.world.lobby = false;
                        let map = s.world.text.clone();
                        s.world.load(&map);
                        s.world.actors.iter_mut().for_each(|a| (a.frags, a.kills, a.deaths, a.headshots) = (0, 0, 0, 0));
                    }
                } else {
                    draw_text(if waiting { "Cerco la partita..." } else { "In attesa che l'host avvii la partita..." }, x + 30.0, y + 80.0, 28.0, WHITE);
                }
                if ui::button("Impostazioni", x + 30.0, y + 116.0, 260.0) { pause_settings = true; }
                if ui::button("Esci dalla lobby", x + 310.0, y + 116.0, 260.0) {
                    session = None;
                    while get_char_pressed().is_some() {}
                }
            } else if over && ended.is_some_and(|since| get_time() - since < 5.0) {
                // Mostra prima il risultato; solo dopo il breve riepilogo apre la votazione.
            } else if voting {
                ui::backdrop();
                ui::vote_header(voting_category.as_deref());
                let list = maps::all();
                let categories: &[&str] = if s.world.mode == Mode::Siege { &["CQB"] } else { &["Arena", "Competitiva", "Surf", "Sandbox", "CQB"] };
                if vote_submitted {
                    ui::panel(screen_width() / 2.0 - 250.0, screen_height() / 2.0 - 65.0, 500.0, 130.0);
                    text("VOTO REGISTRATO", screen_width() / 2.0 - 160.0, screen_height() / 2.0 - 8.0);
                    draw_text("In attesa degli altri giocatori...", screen_width() / 2.0 - 180.0, screen_height() / 2.0 + 34.0, 22.0, LIGHTGRAY);
                } else {
                    let pick = if let Some(category) = voting_category.as_deref() {
                        let filtered: Vec<_> = list.iter().enumerate().filter(|(_, m)| maps::category(&m.0) == category).collect();
                        let entries: Vec<(String, String)> = filtered.iter().map(|(_, m)| (m.0.clone(), m.1.clone())).collect();
                        let selected = ui::map_grid(&entries, 130.0);
                        if let Some(i) = selected { filtered.get(i).map(|(original, _)| *original) } else { None }
                    } else {
                        {
                            let names: Vec<String> = categories.iter().map(|c| c.to_string()).collect();
                            let counts: Vec<usize> = categories.iter().map(|c| list.iter().filter(|m| maps::category(&m.0) == *c).count()).collect();
                            ui::category_grid(&names, &counts, 130.0)
                        }.map(|i| { voting_category = Some(categories[i].to_string()); usize::MAX })
                    };
                    if let Some(v) = pick.filter(|v| *v != usize::MAX) {
                        if let Some(c) = s.client.as_mut() {
                            c.vote = v as f32 + 1.0;
                            vote_submitted = true;
                        } else if let Some(sv) = s.server.as_mut() {
                            sv.votes.insert(0, v);
                            vote_submitted = true;
                        } else if let Some((_, map_text)) = list.get(v) {
                            // Match locale: la scelta avvia davvero la prossima partita.
                            s.world.load(map_text);
                            for actor in &mut s.world.actors {
                                actor.frags = 0;
                                actor.kills = 0;
                                actor.deaths = 0;
                                actor.headshots = 0;
                            }
                            ended = None;
                            end_vote_opened = false;
                            vote_submitted = false;
                            voting = false;
                            voting_category = None;
                            grabbed = true;
                            grab(true);
                        }
                    }
                    if ui::button("Indietro", screen_width() - 210.0, 30.0, 180.0) {
                        if voting_category.is_some() { voting_category = None; }
                    }
                }
            } else {
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.5));
                let x = screen_width() / 2.0 - 150.0;
                let rows = 4.0 + if s.world.mode != Mode::GunGame { 1.0 } else { 0.0 } + if online { 1.0 } else { 0.0 } + if s.server.is_some() { 1.0 } else { 0.0 };
                ui::panel(x - 24.0, 130.0, 348.0, 66.0 + rows * 60.0);
                text("PAUSA", x, 168.0);
                let mut y = 184.0;
                if ui::button("Gioca / Riprendi", x, y, 300.0) {
                    grabbed = true;
                    grab(true);
                }
                y += 60.0;
                if s.world.mode != Mode::GunGame {
                    if ui::button("Arsenale", x, y, 300.0) { loadout_open = true; }
                    y += 60.0;
                }
                if online {
                    if ui::button("Vota mappa", x, y, 300.0) { voting = true; }
                    y += 60.0;
                }
                if s.server.is_some() {
                    if ui::button("Copia codice stanza", x, y, 300.0) { macroquad::miniquad::window::clipboard_set(&room_code); }
                    y += 60.0;
                }
                if ui::button("Impostazioni", x, y, 300.0) {
                    pause_settings = true;
                }
                y += 60.0;
                if ui::button("Menu principale", x, y, 300.0) {
                    session = None;
                    while get_char_pressed().is_some() {}
                } else if ui::button("Esci dal gioco", x, y + 60.0, 300.0) {
                    break;
                }
            }
        }
        if over && !chat_open {
            let (w, h) = (screen_width(), screen_height());
            if ui::button("Menu principale", 24.0, h - 66.0, 250.0) {
                session = None;
                while get_char_pressed().is_some() {}
            } else if ui::button("Esci dal gioco", w - 274.0, h - 66.0, 250.0) {
                break;
            }
        }
        // Chat globale: ultimi messaggi per 8 secondi e riga di scrittura
        {
            let (w, h) = (screen_width(), screen_height());
            let now = get_time();
            let recent: Vec<&(f64, String)> = chat_log.iter().filter(|(t, _)| chat_open || now - *t < 8.0).rev().take(6).collect();
            for (i, (_, line)) in recent.iter().rev().enumerate() {
                let y = h - 250.0 + i as f32 * 24.0;
                draw_text(line, 25.0, y + 1.0, 22.0, BLACK);
                draw_text(line, 24.0, y, 22.0, WHITE);
            }
            if chat_open {
                ui::panel(16.0, h - 94.0, (w * 0.45).max(360.0), 40.0);
                draw_text(&trf("CHAT  {}_", &[&chat_text]), 28.0, h - 66.0, 24.0, GOLD);
            }
        }
        limit_fps(set.fps); next_frame().await;
    }
}
