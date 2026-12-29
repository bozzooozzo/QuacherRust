#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod anim;
mod bake;
mod bomb;
mod character;
mod controls;
mod course;
mod draw;
mod fx;
#[cfg(feature = "workshop")]
mod foto;
mod game;
mod gfx;
mod hud;
mod grenades;
mod guard;
mod grenades_fx;
mod hitbox;
mod audio;
mod i18n;
mod loadout;
mod maps;
mod menu;
mod objmap;
mod online;
mod bot;
mod chance;
mod nav;
mod net;
mod physics;
mod recoil;
mod pickups;
mod platform;
mod privata;
mod props;
mod room;
mod skin;
mod ui;
mod weapon;
mod walls;
mod world;

use game::{apply_pads, look, Mode, World};
use macroquad::prelude::*;
use i18n::trf;
use physics::{Input, TICK};

fn window() -> Conf {
    // Cartelle (mappe, suoni, impostazioni) accanto all'eseguibile installato.
    if !cfg!(debug_assertions) {
        if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
            if !dir.join("Cargo.toml").exists() && !dir.ends_with("release") {
                let _ = std::env::set_current_dir(dir);
            }
        }
    }
    let quality = ui::Settings::load().quality;
    Conf { window_title: "Quacher".into(), window_width: 1280, window_height: 720,
        // VSync spento: il limite lo decide l'impostazione "Limite FPS".
        // Se la scheda video non lo offre, miniquad sceglie da solo il formato piu' vicino.
        sample_count: if cfg!(target_os = "android") { 1 } else { [1, 2, 4][quality] },
        platform: macroquad::miniquad::conf::Platform { swap_interval: Some(0), ..Default::default() },
        ..Default::default() }
}

thread_local!(static SHOW_FPS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Aspetta quanto basta per rispettare il limite di FPS.
fn limit_fps(cap: u32) {
    ui::end_frame(SHOW_FPS.with(|v| v.get()));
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
    // Col touch il puntatore resta libero.
    let on = on && !ui::touching();
    thread_local!(static NOW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if NOW.with(|n| n.replace(on)) != on {
        set_cursor_grab(on);
        show_mouse(!on);
    }
}

struct Session {
    world: World,
    server: Option<net::Server>,
    client: Option<net::Client>,
}

/// Nome da mostrare per un giocatore.
fn player_name(s: &Session, id: u32, bot: bool) -> String {
    if bot { return format!("BOT {id}"); }
    s.client.as_ref().and_then(|c| c.names.get(&id)).or_else(|| s.server.as_ref().and_then(|sv| sv.names.get(&id)))
        .cloned().unwrap_or_else(|| if s.client.is_some() { format!("BOT {id}") } else { format!("Player {id}") }) // chi ospita manda solo i nomi delle persone
}

/// Round vinti dalla mia squadra e dall'altra.
fn squad_score(w: &World, my_id: u32) -> (u32, u32) {
    let mine = w.actors.iter().find(|a| a.id == my_id).map_or(0, |a| a.squad as usize & 1);
    (w.siege.score[mine], w.siege.score[1 - mine])
}

/// Righe della classifica, dal migliore.
fn ranking(s: &Session, my_id: u32, my_name: &str) -> Vec<hud::Row> {
    let mine = s.world.actors.iter().find(|a| a.id == my_id).map_or(0, |a| a.squad);
    let mut rows: Vec<_> = s.world.actors.iter().map(|a| {
        let me = a.id == my_id;
        let ping = if me { Some(s.client.as_ref().map_or(0, |c| c.ping_ms)) } else { None };
        hud::Row { name: if me { my_name.to_string() } else { player_name(s, a.id, a.bot) }, frags: a.frags, kills: a.kills, deaths: a.deaths, headshots: a.headshots, ping, me, foe: s.world.tactical().then_some(a.squad != mine) }
    }).collect();
    rows.sort_by(|a, b| a.foe.cmp(&b.foe).then(b.frags.cmp(&a.frags)).then(b.kills.cmp(&a.kills)));
    rows
}

#[macroquad::main(window)]
async fn main() {
    platform::prepare();
    chance::srand(macroquad::miniquad::date::now() as u64);
    let mut session: Option<Session> = None;
    let (mut ip, mut error) = (String::new(), String::new());
    let (mut yaw, mut pitch, mut acc) = (std::f32::consts::FRAC_PI_2, 0.0f32, 0.0f32);
    let (mut wheel, mut click, mut grabbed) = (false, false, false);
    let mut previous = Vec3::ZERO;
    let mut weapon_loadout = vec![6usize, 3usize, 8usize];
    let mut weapon_slot = 0usize;
    let mut weapon = 6usize;
    let mut sniper_aiming = false;
    let mut recoil = recoil::Recoil::default();
    let mut previous_pad_alt = false;
    let mut arsenal = loadout::Arsenal::load();
    let mut loadout_open = false;
    let mut loadout_ping = 0.0f64;
    let mut worn: Option<[usize; 3]> = None; // armi indossate in questa vita
    let (mut hand, mut blindness) = (grenades::Hand::default(), grenades_fx::Blindness::default());
    let (mut chat_open, mut chat_text, mut chat_log): (bool, String, Vec<(f64, String)>) = (false, String::new(), Vec::new());

    let mut set = ui::Settings::load();
    gfx::set_quality(set.quality);
    let mut controls = controls::Controls::default();
    let mut profile = ui::PlayerProfile::load();
    let mut stats = ui::Stats::load();
    let mut last_stats_save = 0.0f64;
    let mut last_shots = 0u64;
    let mut last_deaths = 0u64;
    set_fullscreen(set.fullscreen);
    if std::env::args().any(|a| a == "--esporta-mappe") {
        match objmap::export("originali/mappe") {
            Ok(n) => println!("Esportate {n} mappe in originali/mappe"),
            Err(e) => eprintln!("Esportazione fallita: {e}"),
        }
        return;
    }
    ui::load_fonts();
    grenades_fx::load();
    #[cfg(feature = "workshop")]
    {
        let args: Vec<String> = std::env::args().collect();
        if let Some(i) = args.iter().position(|a| a == "--foto") { foto::run(&args[i + 1..]).await; return; }
        if let Some(i) = args.iter().position(|a| a == "--operatori") { foto::operators(&args[i + 1..]).await; return; }
    }
    online::start();
    let (mut shown, mut shown_at) = (6usize, 0.0);
    let mut thrown = (0usize, -9.0f64); // ultima granata lanciata, per il gesto del braccio
    let (mut held, mut held_at) = (usize::MAX, 0.0f64); // ultimo cambio d'arma, per il HUD
    let mut pause_settings = false;
    let mut menu_page = 0usize;
    let mut ballot = ui::Browser::default();
    let (mut settings_open, mut picking) = (false, None::<Mode>);
    let mut setup = ui::Setup::new();
    let mut upnp = None;
    let mut lobby: Option<room::Room> = None;
    let (mut room_code, mut joining, mut ended) = (String::new(), false, None::<f64>);
    let mut parts = fx::Particles::default();
    let (mut last_seq, mut marker, mut notice, mut voting) = (0u32, (0.0f64, false), (0.0f64, String::new()), false);
    let mut end_vote_opened = false;
    let mut vote_submitted = false;
    let mut damage_flash = 0.0f32;
    let mut killfeed: Vec<hud::Kill> = Vec::new();
    let mut damage_direction: Option<f32> = None;
    let mut damage_direction_timer = 0.0f32;
    let mut sound = audio::Audio::new(audio::Mix { master: set.volume, weapons: set.vol_weapons, effects: set.vol_effects, signals: set.vol_signals, music: set.vol_music });
    let mut trackers: std::collections::HashMap<u32, audio::Tracker> = Default::default();
    let (mut last_weapon, mut last_supplies, mut last_count, mut was_over) = (usize::MAX, (0i32, 0i32), 0i32, false);
    let mut render_debug = false;
    let (mut typing_code, mut enter_code) = (false, false);
    // Posizione scelta con il tasto "accucciati" (0 in piedi, 1 accucciato, 2 a terra) e da quanto lo si tiene.
    let (mut posture, mut low_held, mut low_used) = (0u8, 0.0f32, false);
    let mut eye_height = 46.0f32;
    // Schermata di preparazione del round, zona chiesta attaccando e difendendo (+ 1).
    let (mut prep_open, mut was_prep, mut zone_wish) = (false, false, [0u8; 2]);
    let mut watch = 0usize; // quale compagno si guarda da morti
    let (mut beep_at, mut round_seen) = (0.0f64, (0u32, false));
    let mut loading_since = 0.0f64;
    // Percorsi: mappa in corso, record su questo PC, ultimo punto annunciato.
    let (mut course_text, mut course_best, mut course_seen) = (String::new(), None::<f32>, (0usize, false));
    let mut last_handicap_seen: Option<usize> = None;
    let mut handicap_banner_until = 0.0f64;

    let mut spawn_seen = 0;
    let (mut sound_map, mut sound_place) = (String::new(), "giorno"); // luce e sottofondo della mappa in corso
    let mut was_lobby = false;
    // Avvio diretto del test map dalla versione developer: il gioco normale
    // resta invariato se non riceve --test-map <file.map>.
    let args: Vec<String> = std::env::args().collect();
    if let Some(index) = args.iter().position(|a| a == "--test-map") {
        if let Some(path) = args.get(index + 1) {
            if let Ok(text) = std::fs::read_to_string(path) {
                if maps::validate(&text) {
                    // --cqb: la mappa si prova con le regole e i bot del CQB.
                    let mut world = World::new(if args.iter().any(|a| a == "--cqb") { Mode::Siege } else { Mode::Practice });
                    if world.tactical() { world.actors.retain(|a| !a.bot); for _ in 0..9 { world.add(true); } }
                    world.load(&text);
                    session = Some(Session { world, server: None, client: None });
                    grabbed = true;
                    grab(true);
                }
            }
        }
    }
    // Prove in rete senza codice stanza: --entra 127.0.0.1
    #[cfg(feature = "workshop")]
    if let Some(client) = args.iter().position(|a| a == "--entra").and_then(|i| args.get(i + 1)).and_then(|ip| net::Client::new(ip).ok()) {
        let mut world = World::new(Mode::Host);
        world.actors.clear();
        world.lobby = true;
        session = Some(Session { world, server: None, client: Some(client) });
    }
    loop {
        // Il touch comanda il soldato solo mentre si gioca davvero: con un menu aperto fa da mouse.
        let in_play = session.as_ref().is_some_and(|s| !s.world.lobby && !s.world.over()) && grabbed && !loadout_open && !pause_settings && !chat_open;
        controls.update(in_play, set.touch_size);
        if in_play { grab(true); }
        let input_now = controls.now;
        let (pad_fire, pad_alt) = (input_now.fire, input_now.alt);
        let (pad_start_edge, pad_weapon_edge, pad_loadout_edge) = (controls.edge(|s| s.start), controls.edge(|s| s.weapon), controls.edge(|s| s.loadout));
        // Col touch il primo dito puo' restare "premuto" come mouse: in partita contano solo i tasti a schermo.
        let mouse = |b: MouseButton| !controls.touch.active && is_mouse_button_down(b);
        let mouse_now = |b: MouseButton| !controls.touch.active && is_mouse_button_pressed(b);
        SHOW_FPS.with(|v| v.set(set.show_fps));
        sound.mix = audio::Mix { master: set.volume, weapons: set.vol_weapons, effects: set.vol_effects, signals: set.vol_signals, music: set.vol_music };
        if ui::clicked() { sound.play("menu_click", 1.0); }
        if is_key_pressed(KeyCode::F9) { sound.reload(); }
        match session.as_ref() {
            None => { sound.place(""); sound.background("musica_menu"); }
            Some(s) => {
                if sound_map != s.world.text { sound_map.clone_from(&s.world.text); sound_place = maps::scene(&sound_map).environment; }
                sound.place(sound_place);
                sound.background(&format!("ambiente_{sound_place}"));
            }
        }
        let alt_enter = (is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt)) && is_key_pressed(KeyCode::Enter);
        if is_key_pressed(KeyCode::F10) { render_debug = !render_debug; }
        if is_key_pressed(KeyCode::F11) || alt_enter {
            set.toggle_fullscreen();
        }
        if profile.open && session.is_none() { profile.menu(); limit_fps(set.fps); next_frame().await; continue; }
        let Some(s) = session.as_mut() else {
            last_handicap_seen = None;
            if settings_open {
                menu::scene();
                settings_open = !set.menu(&mut profile);
                limit_fps(set.fps); next_frame().await;
                continue;
            }
            if loadout_open {
                if arsenal.screen(false, ui::tabs(), "Le granate si usano solo in CQB") == loadout::Outcome::Close { loadout_open = false; }
                limit_fps(set.fps); next_frame().await;
                continue;
            }
            if let Some(mode) = picking {
                match setup.menu(mode) {
                    ui::SetupChoice::Stay => {}
                    ui::SetupChoice::Back => picking = None,
                    ui::SetupChoice::Arsenal => {
                        arsenal.open(if mode == Mode::Host && setup.cqb { Mode::Siege } else { mode });
                        loadout_open = true;
                    }
                    ui::SetupChoice::Start => {
                        let server = if mode == Mode::Host { net::Server::new().map(|mut server| { server.set_host_name(&profile.name); server.bot_count = if setup.cqb { setup.squad_bots } else { setup.bots }; Some(server) }) } else { Ok(None) };
                        match server {
                            Ok(server) => {
                                if server.is_some() {
                                    upnp = Some(ui::upnp(net::PORT));
                                    room_code = room::new_code();
                                    lobby = Some(room::open(&room_code, true));
                                }
                                // Ospitare in CQB: stesse regole di CQB da soli, i bot li gestisce il server.
                                let mut world = World::new(if mode == Mode::Host && setup.cqb { Mode::Siege } else { mode });
                                if mode == Mode::Host { world.actors.retain(|a| !a.bot); }
                                world.level = setup.level;
                                if world.tactical() {
                                    world.siege.rules = setup.rules;
                                    if mode == Mode::Siege {
                                        world.actors.retain(|a| !a.bot);
                                        for _ in 0..setup.squad_bots { world.add(true); }
                                    }
                                } else { (world.limit, world.minutes) = (setup.limit, setup.minutes as f32); }
                                if let Some((_, text)) = setup.maps.map() { world.load(text); }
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
                    }
                }
                limit_fps(set.fps); next_frame().await;
                continue;
            }
            (spawn_seen, last_seq, voting, ended) = (0, 0, false, None);
            (prep_open, was_prep, zone_wish) = (false, false, [0; 2]);
            (worn, hand, blindness) = (None, Default::default(), Default::default());
            sound.muffle(0.0);
            was_lobby = false;
            (lobby, upnp) = (None, None);
            room_code.clear();
            if typing_code {
                match ui::type_screen("Codice stanza", &mut ip, 8, true) {
                    ui::Typed::Stay => {}
                    ui::Typed::Done => (typing_code, enter_code) = (false, true),
                    ui::Typed::Cancel => typing_code = false,
                }
                limit_fps(set.fps); next_frame().await;
                continue;
            }
            let mut choice = menu::menu(&ip, &error, &profile.name, &mut menu_page);
            // Senza una tastiera vera il codice si scrive a schermo.
            if choice == Some(21) && ip.len() < 8 && ui::soft_input() { (choice, typing_code) = (None, true); ip.clear(); }
            if std::mem::take(&mut enter_code) { choice = Some(21); }
            // Ctrl+V incolla il codice dell'amico
            if (is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl)) && is_key_pressed(KeyCode::V) {
                if let Some(t) = macroquad::miniquad::window::clipboard_get() {
                    ip = t.chars().filter(char::is_ascii_alphanumeric).take(8).collect();
                }
                while get_char_pressed().is_some() {}
            }
            while let Some(c) = get_char_pressed() {
                if menu_page == 2 && c.is_ascii_alphanumeric() && ip.len() < 8 {
                    ip.push(c);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                ip.pop();
            }
            match choice {
                Some(0) => { picking = Some(Mode::Practice); },
                Some(1) => menu_page = 1,
                Some(2) => menu_page = 2,
                Some(3) => settings_open = true,
                Some(30) => { arsenal.open(Mode::Practice); loadout_open = true; }
                Some(5) => break,
                Some(6) => profile.begin_edit(),
                Some(10) => { picking = Some(Mode::Deathmatch); },
                Some(11) => { picking = Some(Mode::HandicapRoulette); },
                Some(12) => { picking = Some(Mode::GunGame); },
                Some(13) => { picking = Some(Mode::Siege); },
                Some(20) => { picking = Some(Mode::Host); },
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
            if picking.is_some() { setup.maps.open(); }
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
        } else if online_chat && grabbed && !loadout_open && !profile.open && is_key_pressed(KeyCode::Y) {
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
        let typing = chat_open || loadout_open && arsenal.typing();
        if !typing && !pause_settings && !loadout_open && (is_key_pressed(KeyCode::Escape) || pad_start_edge) {
            grabbed = !grabbed;
            prep_open = false;
            loadout_open = false;
            grab(grabbed);
            pause_settings = false;
        }
        if !profile.open && !typing && !pause_settings && is_key_pressed(KeyCode::M) && !set.keys.contains(&KeyCode::M) {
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
        } else if was_lobby {
            loadout_open = false;
            grabbed = true;
            grab(true);
            pause_settings = false;
        }
        was_lobby = s.world.lobby;
        click |= grabbed && (mouse_now(MouseButton::Left) || controls.edge(|s| s.fire));
        let delta = mouse_delta_position() * vec2(screen_width(), screen_height()) * 0.5;
        let before = vec2(yaw, pitch);
        if grabbed {
            let slow = if !sniper_aiming { 1.0 } else if weapon == 9 { set.scope_sens } else { set.ads_sens };
            let delta = if controls.touch.active { Vec2::ZERO } else { delta };
            yaw -= (delta.x * set.sens * slow * 0.022).to_radians();
            pitch = (pitch + (delta.y * set.sens * slow * 0.022).to_radians()).clamp(-1.55, 1.55);
            // Lo stick risponde piano vicino al centro e veloce in fondo.
            let look = input_now.look * input_now.look.length();
            yaw += look.x * set.pad_sens * slow * 3.4 * get_frame_time();
            pitch = (pitch + look.y * if set.pad_invert { -1.0 } else { 1.0 } * set.pad_sens * slow * 2.4 * get_frame_time()).clamp(-1.55, 1.55);
            yaw += controls.touch.drag.x * set.touch_sens * slow * 2.6;
            pitch = (pitch - controls.touch.drag.y * set.touch_sens * slow * 2.0).clamp(-1.55, 1.55);
            let id = s.client.as_ref().map_or(0, |c| c.id);
            if let Some(a) = s.world.actors.iter().find(|a| a.id == id && a.hp > 0) {
                let kick = recoil.step(a.weapon, a.shots_fired, sniper_aiming, a.body.stance, vec2(yaw, pitch) - before, get_frame_time());
                (yaw, pitch) = (yaw + kick.x, (pitch + kick.y).clamp(-1.55, 1.55));
            }
        }
        let pad_connected = controls.assisted();
        if grabbed && ((pad_connected && set.aim_pad) || (!pad_connected && set.aim_mouse)) {
            let my_id_for_aim = s.client.as_ref().map_or(0, |c| c.id);
            if let Some(origin) = s.world.actors.iter().find(|a| a.id == my_id_for_aim).map(|a| a.body.pos + a.body.eye()) {
                let max_angle = if pad_connected { 0.22 } else { 0.12 };
                let target = s.world.actors.iter().filter(|a| a.id != my_id_for_aim && a.hp > 0 && a.dead <= 0.0 && !s.world.allies(a.id, my_id_for_aim))
                    .filter(|a| s.world.sees(origin, a.body.pos + a.body.part(34.0)))
                    .filter_map(|a| {
                        let d = a.body.pos + a.body.part(34.0) - origin;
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
        set.auto_hop ^= !profile.open && !typing && is_key_pressed(KeyCode::H) && !set.keys.contains(&KeyCode::H);
        let auto_hop = set.auto_hop;
        let online = s.server.is_some() || s.client.is_some();
        // Non caricare la mappa votata prima che tutti abbiano visto il risultato.
        if s.world.over() && ended.is_some_and(|since| get_time() - since >= 5.0) {
            if let Some(i) = s.server.as_mut().and_then(|sv| sv.winner()) {
            if let Some((_, text)) = maps::all().get(i).filter(|m| s.world.mode != Mode::Siege || maps::category(&m.0) == "CQB") {
                s.world.load(text);
                for actor in &mut s.world.actors {
                    actor.frags = 0;
                    actor.kills = 0;
                    actor.deaths = 0;
                    actor.headshots = 0;
                }
                voting = false;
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
                    if let Ok(a) = public.parse() { sv.add_friend(a); }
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
        let tactical = s.world.tactical();
        let bhop = s.world.siege.rules.bhop;
        // La rotella salta nell'arena; in CQB sceglie la granata, o l'arma se non se ne ha una in mano.
        let scroll = if grabbed && !chat_open && !loadout_open { -mouse_wheel().1.signum() as i32 * (mouse_wheel().1 != 0.0) as i32 } else { 0 };
        wheel |= !tactical && mouse_wheel().1 != 0.0;
        let turn = if tactical && hand.holding == 0 && scroll != 0 { Some((weapon_slot as i32 + scroll).rem_euclid(weapon_loadout.len() as i32) as usize) } else { None };
        let slots = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3];
        let slot_pick = slots.iter().position(|&k| is_key_pressed(k)).or_else(|| is_key_pressed(set.keys[5]).then_some((weapon_slot + 1) % weapon_loadout.len())).or(turn);
        let slot_pick = if chat_open || loadout_open { None } else { slot_pick };
        // Accanto alla bomba lo stesso tasto del controller innesca invece di cambiare arma.
        let my_job = s.world.actors.iter().find(|a| a.id == s.client.as_ref().map_or(0, |c| c.id)).filter(|_| tactical).and_then(|a| s.world.siege.job(a));
        controls.touch.bomb = my_job.is_some();
        controls.touch.tactical = tactical;
        let on_course = !s.world.course.is_empty();
        // Sui percorsi si corre a mani libere: gli stessi tasti riportano all'ultimo punto o alla partenza.
        let want_reload = (tactical || on_course) && grabbed && !chat_open && !loadout_open && s.world.start <= 0.0 && (is_key_down(set.keys[11]) || is_key_pressed(set.keys[11]) || input_now.reload);
        if pad_weapon_edge && !(my_job.is_some() && input_now.action) { hand.put_away(); weapon_slot = (weapon_slot + 1) % weapon_loadout.len(); weapon = weapon_loadout[weapon_slot]; }
        if let Some(slot) = slot_pick {
            hand.put_away();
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
        // Dotazione: decide il mondo (qui o da chi ospita) quando si indossa.
        let my_id = s.client.as_ref().map_or(0, |c| c.id);
        if s.world.mode != Mode::GunGame {
            let kit = arsenal.kit(s.world.mode);
            if s.client.is_none() { s.world.set_kit(my_id, kit); }
            let now = if game::uses_loadout(s.world.mode) { s.world.actors.iter().find(|a| a.id == my_id).and_then(|a| a.owned) } else { Some(kit.weapons) };
            if now.is_some() && now != worn {
                worn = now;
                weapon_loadout.clear();
                for w in now.unwrap_or_default() { if !weapon_loadout.contains(&w) { weapon_loadout.push(w); } }
                weapon_slot = 0;
                weapon = weapon_loadout[0];
            }
        }
        if on_course { (weapon, weapon_slot, worn) = (0, 0, None); weapon_loadout.clear(); weapon_loadout.push(0); }
        // Granate: G, 4, la rotella (o LB) le scorrono, da 5 a 9 si sceglie il tipo; il tasto sinistro lancia lontano, il destro vicino.
        let nades = s.world.actors.iter().find(|a| a.id == my_id && a.hp > 0).map(|a| a.nades);
        if let Some(n) = nades.as_ref().filter(|_| grabbed && !chat_open && !loadout_open) {
            if is_key_pressed(set.keys[6]) || is_key_pressed(KeyCode::Key4) || controls.edge(|s| s.grenade) { hand.cycle(n, 1); }
            else if hand.holding > 0 && scroll != 0 { hand.cycle(n, scroll); }
            for (k, key) in [KeyCode::Key5, KeyCode::Key6, KeyCode::Key7, KeyCode::Key8, KeyCode::Key9].into_iter().enumerate() { if is_key_pressed(key) { hand.pick(k, n); } }
        }
        let playing = grabbed && !chat_open && !loadout_open && !s.world.lobby && s.world.start <= 0.0 && !s.world.over();
        let (long, short) = (mouse(MouseButton::Left) || pad_fire, mouse(MouseButton::Right) || pad_alt);
        if let Some((id, long)) = hand.update(get_frame_time(), long, short, &nades.unwrap_or_default(), playing && nades.is_some()) {
            thrown = (id, get_time());
            if let Some(c) = s.client.as_mut() { c.throw(id, long); } else { s.world.throw_grenade(my_id, id, long); }
            click = false;
        }
        if hand.holding > 0 { click = false; }
        if !(9..=11).contains(&weapon) || hand.holding > 0 {
            sniper_aiming = false;
        } else if controls.touch.active || if weapon == 9 { set.sniper_toggle_aim } else { set.ads_toggle } {
            if grabbed && (mouse_now(MouseButton::Right) || (pad_alt && !previous_pad_alt)) {
                sniper_aiming = !sniper_aiming;
            }
        } else {
            sniper_aiming = grabbed && (mouse(MouseButton::Right) || pad_alt);
        }
        previous_pad_alt = pad_alt;

        // Accucciati: un tocco abbassa o rialza, tenendo premuto ci si stende. Il salto rialza sempre.
        if playing {
            if is_key_down(set.keys[8]) || input_now.low {
                low_held += get_frame_time();
                if low_held > 0.28 && !low_used { (posture, low_used) = (physics::PRONE, true); }
            } else {
                if low_held > 0.0 && !low_used { posture = if posture == physics::STAND { physics::CROUCH } else { physics::STAND }; }
                (low_held, low_used) = (0.0, false);
            }
            if is_key_pressed(set.keys[4]) || controls.edge(|s| s.jump) || wheel { posture = physics::STAND; }
        }

        let using = (tactical || on_course) && playing && (is_key_down(set.keys[10]) || input_now.action);
        let soft = vec2(input_now.forward, input_now.side).length();
        let walk = tactical && (is_key_down(set.keys[9]) || soft > 0.0 && soft < 0.6);
        // Prove: F8 porta al sito A con la bomba in mano.
        #[cfg(feature = "workshop")]
        if tactical && is_key_pressed(KeyCode::F8) {
            let (lo, hi) = s.world.siege.sites[0];
            if let Some(a) = s.world.actors.iter_mut().find(|a| a.id == my_id) { a.body.pos = vec3((lo.x + hi.x) * 0.5, lo.y + 1.0, (lo.z + hi.z) * 0.5); }
            s.world.siege.bomb = bomb::Bomb::Carried(my_id);
        }
        let axis = |p, m| (is_key_down(p) as i32 - is_key_down(m) as i32) as f32;
        if let Some(c) = s.client.as_mut() {
            c.receive(&mut s.world);
        }
        // La mappa si prepara su un altro thread: intanto la rete continua e il gioco aspetta.
        let ready = s.world.lobby || s.world.text.is_empty() || world::load(&s.world.map, &s.world.text, false);
        if ready { loading_since = get_time(); }
        acc += get_frame_time().min(0.1);
        while acc >= TICK {
            if let Some(sv) = s.server.as_mut() {
                sv.receive(&mut s.world);
            }
            let input = Input { forward: if grabbed { (axis(set.keys[0], set.keys[1]) + input_now.forward).clamp(-1.0, 1.0) } else { 0.0 }, side: if grabbed { (axis(set.keys[3], set.keys[2]) + input_now.side).clamp(-1.0, 1.0) } else { 0.0 }, jump_held: grabbed && (is_key_down(set.keys[4]) || input_now.jump), wheel_jump: grabbed && wheel, yaw, duck: grabbed && (is_key_down(set.keys[7]) || is_key_pressed(set.keys[7]) || input_now.duck), posture, walk };
            let armed = hand.holding == 0;
            let fire = armed && (click || grabbed && (mouse(MouseButton::Left) || pad_fire));
            let alt = armed && grabbed && ((weapon == 6 && (mouse(MouseButton::Right) || pad_alt)) || ((9..=11).contains(&weapon) && sniper_aiming));
            let (input, fire, alt) = if chat_open { (Input { yaw, ..Default::default() }, false, false) } else { (input, fire, alt) };
            let frozen = s.world.lobby || s.world.start > 0.0 || s.world.over() || !grabbed || loadout_open || pause_settings || !ready;
            let a_mode = s.world.mode;
            let kit = arsenal.kit(a_mode);
            let mut mine = s.world.actors.iter_mut().find(|a| a.id == my_id);
            if let Some(a) = mine.as_mut() {
                previous = a.body.pos;
                a.alt = alt;
                a.holding = hand.holding;
                a.using = using && a.hp > 0;
                a.want_reload = want_reload && a.hp > 0;
                (a.yaw, a.pitch, a.fire, a.body.auto_hop) = (yaw, pitch, fire, auto_hop);
                if s.world.mode != Mode::GunGame {
                    a.weapon = weapon;
                }
            }
            if let Some(c) = s.client.as_mut() {
                if let Some(a) = mine {
                    if a.hp > 0 && !frozen {
                        // Stesse regole di movimento di chi ospita.
                        a.body.tactical = tactical;
                        a.body.hop = tactical && bhop;
                        a.body.drag = if tactical { game::gait(a, walk) } else { 0.0 };
                        let still = Input { yaw: input.yaw, duck: input.duck, posture: input.posture, ..Default::default() };
                        a.body.tick(if a.using && my_job.is_some() { &still } else { &input }, &s.world.map);
                        apply_pads(&s.world.pads, &mut a.body);
                        // Il cronometro di chi e' collegato gira qui; dove tornare lo decide chi ospita.
                        if on_course { if a.using { a.course.stage = 0; } a.course.step(&a.body, &s.world.course, &s.world.map, TICK); }
                    }
                    c.send_name(&profile.name);
                    if game::uses_loadout(a_mode) && get_time() - loadout_ping > 0.5 { c.send_loadout(kit); loadout_ping = get_time(); }
                    c.send(Some(a), fire);
                } else {
                    c.send_name(&profile.name);
                    if game::uses_loadout(a_mode) && get_time() - loadout_ping > 0.5 { c.send_loadout(kit); loadout_ping = get_time(); }
                    c.send(None, false);
                }
            } else if !ready || !grabbed && s.server.is_none() && !prep_open {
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

        // Preparazione: si apre da sola all'inizio di ogni round e si chiude quando comincia.
        {
            let mine = s.world.actors.iter_mut().find(|a| a.id == my_id && a.hp > 0);
            let prep = tactical && ready && !s.world.lobby && s.world.start > 0.0 && s.world.siege.live() && mine.is_some();
            if prep && !was_prep {
                if let Some(a) = mine { a.ready = false; }
                if let Some(c) = s.client.as_mut() { c.ready = false; }
                if s.world.start > 1.0 { (prep_open, grabbed, pause_settings) = (true, false, false); grab(false); }
            } else if !prep && prep_open {
                prep_open = false;
                if loadout_open { loadout_open = false; }
                if !s.world.over() && !s.world.lobby { grabbed = true; grab(true); }
            }
            was_prep = prep;
            let side = s.world.actors.iter().find(|a| a.id == my_id).map_or(0, |a| s.world.siege.side(a.squad) as usize);
            if let Some(c) = s.client.as_mut() { c.zone = if prep { zone_wish[side] } else { 0 }; }
            else if prep && zone_wish[side] > 0 { s.world.choose_zone(my_id, zone_wish[side] - 1); }
        }

        if !ready {
            let name = ballot.all().iter().find(|m| m.1 == s.world.text).map_or(String::new(), |m| m.0.clone());
            ui::loading(&name, &s.world.text, get_time() - loading_since);
            limit_fps(if set.fps == 0 { 60 } else { set.fps.min(60) }); next_frame().await;
            continue;
        }

        let my_id = s.client.as_ref().map_or(0, |c| c.id);
        if let Some(a) = s.world.actors.iter().find(|a| a.id == my_id) {
            let life = s.client.as_ref().map_or(a.spawn, |c| c.spawn);
            if life != spawn_seen {
                spawn_seen = life;
                posture = physics::STAND;
                recoil = Default::default();
                hand.put_away();
                (yaw, pitch) = ((-a.body.pos.z).atan2(-a.body.pos.x), 0.0);
                if let Some(z) = s.world.course.get(a.course.stage + 1) { let d = course::point(z) - a.body.pos; yaw = d.z.atan2(d.x); }
                previous = a.body.pos;
            }
        }
        if weapon != held { (held, held_at) = (weapon, get_time()); }
        clear_background(BLACK);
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
        // Gli occhi scendono e risalgono in un attimo, non di scatto.
        let wanted = s.world.actors.iter().find(|a| a.id == my_id).map_or(46.0, |a| a.body.eye().y);
        eye_height += (wanted - eye_height) * (get_frame_time() * 16.0).min(1.0);
        let eye = pos + vec3(0.0, eye_height, 0.0);
        // Morto in CQB: si guarda la partita con gli occhi di un compagno (clic o salto per cambiarlo).
        let mut watched = None;
        if tactical && s.world.actors.iter().any(|a| a.id == my_id && a.hp <= 0) {
            let squad = s.world.actors.iter().find(|a| a.id == my_id).map(|a| a.squad);
            let mates: Vec<u32> = s.world.actors.iter().filter(|a| a.hp > 0 && a.id != my_id && Some(a.squad) == squad).map(|a| a.id).collect();
            if grabbed && (mouse_now(MouseButton::Left) || controls.edge(|s| s.fire) || is_key_pressed(set.keys[4]) || controls.edge(|s| s.jump)) { watch += 1; }
            if !mates.is_empty() { watched = Some(mates[watch % mates.len()]); }
        }
        let (eye, yaw, pitch) = watched.and_then(|id| s.world.actors.iter().find(|a| a.id == id)).map_or((eye, yaw, pitch), |a| (a.seen + a.body.eye(), a.yaw, a.pitch));
        let world_camera = Camera3D { position: eye, target: eye + look(yaw, pitch), up: Vec3::Y, fovy: 2.0 * ((((if !sniper_aiming { set.fov } else if weapon == 9 { set.scope_fov } else { set.ads_fov }).to_radians()) / 2.0).tan() * screen_height() / screen_width()).atan(), z_near: 7.0, z_far: 10000.0, ..Default::default() };
        set_camera(&world_camera);
        gfx::set_view(world_camera.matrix(), eye);
        parts.set_light(eye);
        world::refresh(&s.world.walls);
        if !s.world.lobby { world::draw(&s.world.map, &s.world.text, eye); } // la stanza copre tutto
        let role = [0u8, 1].map(|q| tactical.then(|| s.world.siege.side(q)));
        for a in s.world.actors.iter_mut() {
            // Interpolazione: niente scatti per i giocatori in rete.
            let target = a.body.pos;
            let p = if a.seen.distance(target) > 150.0 { target } else { a.seen.lerp(target, (get_frame_time() * 25.0).min(1.0)) };
            // Proiezione sul pavimento: ombra più larga e trasparente durante i salti.
            let shadow_from = p + vec3(0.0, 3.0, 0.0);
            let shadow_to = shadow_from - vec3(0.0, 1200.0, 0.0);
            let (shadow_fraction, _) = physics::trace(shadow_from, shadow_to, Vec3::ZERO, &s.world.map);
            if shadow_fraction < 1.0 {
                let floor = shadow_from.lerp(shadow_to, shadow_fraction);
                let altitude = (p.y - floor.y).max(0.0);
world::shadow(floor, altitude);
            }
            character::animate(a, p, get_frame_time());
            a.anim.shade += (1.0 - world::sun_at(p + vec3(0.0, 40.0, 0.0), &s.world.map) - a.anim.shade) * (get_frame_time() * 8.0).min(1.0);
            if a.id != my_id && Some(a.id) != watched && a.dead < if tactical { 60.0 } else { 1.5 } {
                weapon::set_sun(world::sun_at(p + vec3(0.0, 40.0, 0.0), &s.world.map));
                character::soldier(p, a, role[a.squad as usize & 1]);
                if a.shield && a.hp > 0 && !tactical {
                    draw_sphere_wires(p + a.body.part(30.0), 40.0, None, SKYBLUE);
                }
            }
        }
        parts.shots(&s.world.actors, watched.unwrap_or(my_id), eye, &s.world.map);
        // I tre colpi piantati piu' vicini si sentono, ognuno con il suo materiale.
        let mut struck = std::mem::take(&mut parts.struck);
        struck.sort_by(|a, b| a.0.distance_squared(eye).total_cmp(&b.0.distance_squared(eye)));
        for (at, material) in struck.into_iter().take(3) {
            sound.play_at(audio::hit_sound(material), 0.9, eye, yaw, at, 1900.0, false);
        }
        if on_course && !s.world.lobby { if let Some(z) = s.world.actors.iter().find(|a| a.id == my_id).filter(|a| !a.course.finished).and_then(|a| s.world.course.get(a.course.stage + 1)) { pickups::gate(z, s.world.course.last() == Some(z)); } }
        if tactical && !s.world.lobby { pickups::bomb(&s.world.siege, &s.world.map, eye); }
        pickups::draw(&s.world.pads, &s.world.items, &s.world.map, eye);
        for shot in &s.world.shots {
            fx::projectile(&mut parts, shot.kind, shot.pos, shot.vel, world::sun_at(shot.pos, &s.world.map));
        }
        // Eventi: esplosioni, colpi a segno, uccisioni
        let mut heard: std::collections::BTreeSet<&str> = Default::default();
        for e in s.world.events.iter().filter(|e| e.seq > last_seq) {
            if e.kind == grenades::EVENT {
                grenades_fx::event(e, &s.world, &mut parts, &mut sound, eye, yaw);
                continue;
            }
            if e.kind == bomb::EVENT {
                let mut play = |name: &str, range: f32| { let blocked = !s.world.visible(eye, e.pos + vec3(0.0, 8.0, 0.0)); sound.play_at(name, 1.0, eye, yaw, e.pos, range, blocked); };
                match e.flags {
                    bomb::E_WORK => play("bomba_tasti", 1500.0),
                    bomb::E_PLANTED => { play("bomba_innescata", 9000.0); notice = (get_time() + 1.6, "Bomba innescata".into()); }
                    bomb::E_DEFUSED => play("bomba_disinnescata", 9000.0),
                    bomb::E_BLAST => {
                        for k in 0..7 { let a = k as f32 * 0.9; parts.explosion(e.pos + vec3(a.cos() * 26.0 * k as f32, 20.0 + 14.0 * k as f32, a.sin() * 26.0 * k as f32), &s.world.map); }
                        parts.light(e.pos + vec3(0.0, 60.0, 0.0), 2200.0, vec3(9.0, 6.0, 3.0), 0.7);
                        sound.play_at("bomba_esplosione", 1.0, eye, yaw, e.pos, 14000.0, false);
                    }
                    bomb::E_DROP => play("atterraggio", 1200.0),
                    _ => play("raccolta", 900.0),
                }
                continue;
            }
            if e.kind == 0 {
                parts.explosion(e.pos, &s.world.map);
                let ear = s.world.actors.iter().find(|a| a.id == my_id).map_or(e.pos, |a| a.body.pos + a.body.eye());
                let blocked = physics::trace(ear, e.pos + vec3(0.0, 8.0, 0.0), Vec3::ZERO, &s.world.map).0 < 1.0;
                sound.play_at("esplosione", 1.0, ear, yaw, e.pos, 3500.0, blocked);
                continue;
            }
            let head = e.kind == 2 || e.kind == 4;
            if e.kind >= 3 {
                sound.play_at("caduta", 0.8, eye, yaw, e.pos, 1500.0, !s.world.visible(eye, e.pos));
                let name = |id: u32| s.world.actors.iter().find(|a| a.id == id).map_or(String::new(), |a| if a.id == my_id { profile.name.clone() } else { player_name(s, a.id, a.bot) });
                let weapon = s.world.actors.iter().find(|a| a.id == e.by).map_or(0, |a| a.weapon);
                killfeed.push(hud::Kill { at: get_time(), by: name(e.by), on: name(e.on), weapon, head, flags: e.flags, by_me: e.by == my_id, on_me: e.on == my_id });
            }
            parts.blood(e.pos, head);
            if e.by == my_id {
                if e.kind >= 3 { stats.kills += 1; }
                if e.kind == 4 { stats.headshots += 1; }
                marker = (get_time(), e.kind >= 3);
                heard.insert(if head { "headshot" } else { "colpito" });
                if e.kind >= 3 {
                    heard.insert("uccisione");
                    let victim = s.world.actors.iter().find(|a| a.id == e.on).map_or(String::new(), |a| player_name(s, a.id, a.bot));
                    notice = (get_time(), trf("Eliminato {}", &[&victim]));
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
        let fallen = std::mem::take(&mut s.world.walls.fallen);
        parts.crumble(&fallen);
        for (glass, name) in [(true, "vetro_rotto"), (false, "muro_rotto")] {
            // Un suono solo, dal pezzo piu' vicino.
            if let Some(f) = fallen.iter().filter(|f| f.glass == glass).min_by(|a, b| a.at.distance(eye).total_cmp(&b.at.distance(eye))) { sound.play_at(name, 1.0, eye, yaw, f.at, 2200.0, false); }
        }
        world::draw_glass();
        parts.draw(get_frame_time(), eye);
        grenades_fx::draw(&s.world, eye, yaw, pitch);
        if let Some(a) = watched.and_then(|id| s.world.actors.iter().find(|a| a.id == id && a.hp > 0)) {
            // Con gli occhi di un compagno si vedono anche le sue mani.
            let held = if a.holding > 0 { a.holding } else { a.weapon };
            let who = 1000 + a.id as usize * 100 + held;
            if who != shown { (shown, shown_at) = (who, get_time()); }
            let hand_camera = weapon::camera(eye, yaw, pitch);
            set_camera(&hand_camera);
            gfx::set_view(hand_camera.matrix(), eye);
            gfx::clear_depth();
            weapon::set_sun(world::sun_at(eye, &s.world.map));
            weapon::set_reload(game::reload_progress(a));
            weapon::set_throw(if a.anim.throw > 0.0 { 1.0 + (1.0 - a.anim.throw) * weapon::THROW } else { 0.0 });
            weapon::viewmodel(eye, yaw, pitch, held, if a.holding == 0 { a.flash } else { 0.0 }, a.walk, a.amp * (1.0 - a.air), ((get_time() - shown_at) * 5.0).min(1.0) as f32, a.alt && a.holding == 0 && a.weapon != 9);
        }
        if let Some(a) = s.world.actors.iter().find(|a| a.id == my_id && a.hp > 0) {
            // Dopo il rilascio il braccio finisce il gesto, poi torna l'arma.
            let since = (get_time() - thrown.1) as f32;
            let throwing = since < weapon::THROW && hand.holding == 0;
            let held = if throwing { thrown.0 } else if hand.holding > 0 { hand.holding } else { weapon };
            if held != shown {
                (shown, shown_at) = (held, get_time());
            }
            let raise = ((get_time() - shown_at) * 5.0).min(1.0) as f32;
            let hand_camera = weapon::camera(eye, yaw, pitch);
            set_camera(&hand_camera);
            gfx::set_view(hand_camera.matrix(), eye);
            gfx::clear_depth();
            weapon::set_sun(world::sun_at(eye, &s.world.map));
            let reloading = game::reload_progress(a).filter(|_| tactical);
            if reloading.is_some() { sniper_aiming = false; }
            weapon::set_reload(reloading.filter(|_| held == weapon));
            weapon::set_throw(if throwing { 1.0 + since } else { hand.pull() });
            if !on_course && !(sniper_aiming && weapon == 9) { weapon::viewmodel(eye, yaw, pitch, held, if held == weapon { a.flash } else { 0.0 }, a.walk, a.amp * (1.0 - a.air), raise, sniper_aiming); }
        }
        set_default_camera();
        grenades_fx::smoke_veil(&s.world.zones, eye);
        let drawn = gfx::count(true);
        if render_debug {
            let player_present = s.world.actors.iter().any(|a| a.id == my_id);
            hud::debug(&[
                format!("Mappa {} blocchi, {} attori", s.world.map.len(), s.world.actors.len()),
                format!("Giocatore {my_id} {}, stanza {}", if player_present { "presente" } else { "assente" }, s.world.lobby),
                format!("Disegni {}, triangoli {}", drawn.0, drawn.1),
                format!("Camera {:.0} {:.0} {:.0}, {} fps", eye.x, eye.y, eye.z, get_fps()),
            ]);
        }
        let matrix = world_camera.matrix();
        for a in s.world.actors.iter().filter(|a| a.id != my_id && a.hp > 0) {
            // In CQB si vedono solo i nomi dei compagni, anche dietro i muri; mai quelli degli avversari.
            if tactical && !s.world.allies(a.id, my_id) || Some(a.id) == watched { continue; }
            let head = a.seen + vec3(0.0, a.body.height() + 16.0, 0.0);
            let clip = matrix * head.extend(1.0);
            if clip.w <= 0.0 || eye.distance(head) > 3000.0 || !tactical && !s.world.sees(eye, a.seen + a.body.part(50.0)) {
                continue;
            }
            let (x, y) = ((clip.x / clip.w + 1.0) * 0.5 * screen_width(), (1.0 - clip.y / clip.w) * 0.5 * screen_height());
            hud::nameplate(&player_name(s, a.id, a.bot), x, y, tactical.then_some(s.world.siege.bomb == bomb::Bomb::Carried(a.id)));
        }
        let blind = s.world.actors.iter().find(|a| a.id == my_id && a.hp > 0).map_or(0.0, |a| a.blind);
        if blindness.draw(blind) { sound.play("fischio", (blind / 3.0).min(1.0)); }
        sound.muffle(blindness.deaf());
        // Indicatore direzionale: la punta indica il lato da cui è arrivato il colpo.
        if damage_direction_timer > 0.0 {
            if let Some(angle) = damage_direction {
                hud::damage_arrow(angle, damage_direction_timer);
            }
        }
        if damage_flash > 0.0 { hud::damage_edges(damage_flash); }
        // Suoni dei giocatori: i miei al centro, quelli degli altri nel punto in cui si trovano.
        {
            let over = s.world.over();
            let single = s.server.is_none() && s.client.is_none();
            let running = !s.world.lobby && s.world.start <= 0.0 && !over && !(single && !grabbed);
            let dt = get_frame_time();
            let ear = s.world.actors.iter().find(|a| a.id == my_id).map_or(eye, |a| a.body.pos + a.body.eye());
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
                let moves = t.update(dt, a.weapon, a.flash, speed, rise, ground, walking && a.body.stance != physics::SLIDE);
                let slid = walking && t.slides(a.body.stance == physics::SLIDE);
                let quiet = a.body.stance != physics::STAND || tactical && speed < 135.0;
                let weapon_sound = audio::WEAPON_SOUNDS.get(a.weapon).copied().unwrap_or("sparo_m4");
                let at = if mine { a.body.pos } else { a.seen };
                // Passi e atterraggi cambiano con il pavimento.
                let step = if moves.step { physics::trace_hit(at + vec3(0.0, 8.0, 0.0), at - vec3(0.0, 40.0, 0.0), &s.world.map).map_or("passo", |h| audio::step_sound(physics::surface(&s.world.map, h.2, at + vec3(0.0, 8.0 - 48.0 * h.0, 0.0)))) } else { "passo" };
                let reload = match a.weapon { 9 => "ricarica_cecchino", 10 => "ricarica_mp5k", _ => "ricarica_m4" };
                // Il bossolo tocca terra poco dopo lo sparo; a raffica se ne sente uno su due.
                if moves.shot && (matches!(a.weapon, 1 | 9) || matches!(a.weapon, 10 | 11) && crate::chance::gen_range(0, 2) == 0) {
                    sound.play_later("bossolo", 1.0, ear, yaw, at, 420.0, match a.weapon { 1 => 0.62, 9 => 0.9, _ => 0.42 });
                }
                for (on, name, gain, range) in [(moves.shot, weapon_sound, 1.0, 4500.0), (moves.step, step, if quiet { 0.35 } else { 1.0 }, if quiet { 450.0 } else { 1400.0 }), (moves.jump, "salto", 0.7, 1400.0), (moves.land, "atterraggio", 0.9, 1400.0), (slid, "scivolata", 0.9, 1200.0), (tactical && t.reloads(a.reload > 0.0 && a.hp > 0), reload, 1.0, 900.0)] {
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
                let won = if tactical { s.world.actors.iter().any(|a| a.id == my_id && Some(a.squad) == s.world.siege.winner) } else { best == Some(my_id) };
                sound.play(if won { "vittoria" } else { "sconfitta" }, 1.0);
            }
            was_over = over;
            if tactical && !s.world.lobby {
                let m = &s.world.siege;
                // il bip accelera con l'avvicinarsi dell'esplosione
                if m.bomb == bomb::Bomb::Planted && m.live() && running && get_time() >= beep_at {
                    beep_at = get_time() + (m.fuse / bomb::FUSE).clamp(0.0, 1.0) as f64 * 0.95 + 0.09;
                    sound.play_at("bomba_bip", 1.0, ear, yaw, m.at, 2600.0, !s.world.visible(ear, m.at + vec3(0.0, 8.0, 0.0)));
                }
                let now = (m.round, m.pause > 0.0);
                if now != round_seen && now.1 {
                    let mine = s.world.actors.iter().find(|a| a.id == my_id).map(|a| a.squad);
                    sound.play(if m.last.map(|l| l.0) == mine { "round_vinto" } else { "round_perso" }, 0.8);
                }
                round_seen = now;
            }
        }
        if on_course {
            if course_text != s.world.text { (course_text, course_best, course_seen) = (s.world.text.clone(), course::best(&s.world.text), (0, false)); }
            if let Some(r) = s.world.actors.iter().find(|a| a.id == my_id).map(|a| a.course.clone()) {
                if r.finished && !course_seen.1 {
                    let new = course::record(&s.world.text, r.time);
                    sound.play("vittoria", 0.8);
                    notice = (get_time() + 4.0, trf(if new { "Nuovo record: {}" } else { "Arrivo: {}" }, &[&course::clock(r.time)]));
                    if new { course_best = Some(r.time); }
                } else if r.stage > course_seen.0 { sound.play("raccolta", 0.8); notice = (get_time() + 0.8, format!("{}   {}", trf("Punto {} di {}", &[&r.stage.to_string(), &(s.world.course.len() - 1).to_string()]), course::clock(r.time))); }
                course_seen = (r.stage, r.finished);
            }
        } else { course_text.clear(); }
        // Il HUD si vede solo mentre si gioca: niente numeri sotto pausa, stanza e fine partita.
        let playing = grabbed && !loadout_open && !s.world.lobby && !s.world.over();
        if let Some(a) = s.world.actors.iter().find(|a| a.id == my_id).filter(|_| playing) {
            if a.hp > 0 && !(sniper_aiming && weapon == 9) {
                if !on_course { hud::vitals(a.hp, a.armor, damage_flash); }
                let mag = game::mag_slot(weapon).filter(|_| tactical);
                if !on_course { hud::weapon(&weapon_loadout, weapon_slot, weapon, mag.map_or(a.ammo[weapon], |m| a.mag[m]), mag.map(|m| a.ammo[weapon] - a.mag[m]), (get_time() - held_at) as f32); }
                if let Some(m) = mag.filter(|_| hand.holding == 0) {
                    let low = a.mag[m] * 5 <= game::MAGS[m] && a.ammo[weapon] > a.mag[m];
                    let key = if ui::pad_active() { "X".to_string() } else { ui::key_name(set.keys[11]) };
                    hud::reload(game::reload_progress(a), (low && !ui::touching()).then_some(key.as_str()));
                }
                if s.world.mode == Mode::Siege {
                    let list: Vec<(usize, u32)> = a.nades.iter().enumerate().map(|(k, n)| (k + grenades::FRAG, *n as u32)).collect();
                    hud::grenades(&list, hand.holding, &ui::key_name(set.keys[6]));
                }
            }
            let versus = s.world.mode != Mode::Practice;
            let best = s.world.actors.iter().filter(|b| b.id != my_id && versus).max_by_key(|b| b.frags).map(|b| (player_name(s, b.id, b.bot), b.frags));
            if on_course {
                let hint = (a.course.time < 6.0).then(|| (ui::key_name(set.keys[11]), ui::key_name(set.keys[10])));
                hud::course(a.course.time, a.course.stage, s.world.course.len() - 1, a.course.finished, course_best, hint);
            }
            if !tactical && !(sniper_aiming && weapon == 9) { hud::clock(s.world.time_left, versus.then_some(a.frags), best); }
        }
        if tactical && playing {
            let project = |p: Vec3| { let c = matrix * p.extend(1.0); (c.w > 0.0).then(|| vec2((c.x / c.w + 1.0) * 0.5 * screen_width(), (1.0 - c.y / c.w) * 0.5 * screen_height())) };
            let spectating = watched.map(|id| player_name(s, id, s.world.actors.iter().any(|a| a.id == id && a.bot)));
            hud::round(&s.world, my_id, eye, project, &ui::key_name(set.keys[10]), spectating.as_deref());
        }
        if let (true, true, Some((_, _, _, vel))) = (set.speed && !(tactical && me.is_some_and(|m| m.1 <= 0)), playing, me) { hud::speed(vel.x.hypot(vel.z)); }
        // La classifica appare solo tenendo premuto Tab.
        if (is_key_down(KeyCode::Tab) || input_now.board) && s.world.mode != Mode::Practice && playing {
            let map = ballot.all().iter().find(|m| m.1 == s.world.text).map_or(String::new(), |m| format!("{}  ", i18n::tr(&m.0)));
            hud::scoreboard(&ranking(s, my_id, &profile.name), "Classifica", &format!("{map}{}", if tactical { let (a, b) = squad_score(&s.world, my_id); format!("{a} : {b}") } else { trf("fino a {}", &[&s.world.limit.to_string()]) }), online);
        }
        if s.client.as_ref().is_some_and(|c| c.last.elapsed().as_secs() >= 3 || c.id == u32::MAX) && !s.world.lobby {
            hud::network(&["Connessione persa con chi ospita", "Aspetto che torni..."]);
            if s.client.as_ref().is_some_and(|c| c.mismatch) { hud::notice("Chi ospita usa un'altra versione di Quacher: aggiornate entrambi il gioco."); }
        }
        if s.client.as_ref().is_some_and(|c| c.absent) { hud::notice("Chi ospita gioca una mappa privata di CS2: convertila anche tu con Quacher Editor."); }
        killfeed.retain(|k| get_time() - k.at < 5.0);
        if killfeed.len() > 5 { killfeed.drain(..killfeed.len() - 5); }
        if playing { hud::killfeed(&killfeed); }
        if !playing || (is_key_down(KeyCode::Tab) || input_now.board) {
        } else if s.world.actors.iter().any(|a| a.id == my_id && a.hp <= 0) && tactical {
        } else if !sniper_aiming {
            set.crosshair(screen_width() / 2.0, screen_height() / 2.0);
        } else if weapon != 9 {
            // Il mirino e' sull'arma: qui solo il reticolo al centro.
            set.draw_reticle(screen_width() * 0.5, screen_height() * 0.5);
        } else {
            hud::scope();
        }
        if in_play {
            let nades = s.world.actors.iter().any(|a| a.id == my_id && a.nades.iter().any(|n| *n > 0));
            controls.touch.draw(nades, s.world.mode != Mode::GunGame);
        }
        if s.world.mode == Mode::HandicapRoulette {
            if let Some(a) = s.world.actors.iter().find(|a| a.id == my_id) {
                if last_handicap_seen != Some(a.handicap) {
                    last_handicap_seen = Some(a.handicap);
                    handicap_banner_until = get_time() + 2.6;
                }
                let remaining = s.world.handicap_seconds_left();
                if remaining > 0.0 && playing && !sniper_aiming { hud::handicap(a.handicap, remaining, get_time() < handicap_banner_until); }
            }
        } else {
            last_handicap_seen = None;
        }
        let over = s.world.over();
        if over && !end_vote_opened {
            end_vote_opened = true;
            voting = true;
            ballot.open();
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
        }
        let mut leave = hud::Leave::Stay;
        if over {
            let since = *ended.get_or_insert(get_time());
            if get_time() - since < 5.0 {
                let rows = ranking(s, my_id, &profile.name);
                let mine = s.world.actors.iter().find(|a| a.id == my_id).map(|a| a.squad);
                let outcome = if !tactical { rows.first().is_some_and(|r| r.me) as i32 } else if s.world.siege.winner == Some(bomb::DRAW) { 2 } else { (s.world.siege.winner == mine) as i32 };
                leave = hud::results(&rows, outcome, tactical.then(|| squad_score(&s.world, my_id)), (get_time() - since) as f32);
            }
        } else {
            ended = None;
        }
        if s.world.start > 0.0 && playing && !tactical { hud::countdown(s.world.start); }
        if playing && s.world.start <= 0.0 && s.world.actors.iter().any(|a| a.id == my_id && a.shield && a.hp > 0) && s.world.mode != Mode::Practice && !tactical {
            hud::protected();
        }
        if s.server.is_some() && playing && s.world.actors.len() < 2 { hud::room_code(&room_code); }
        if playing {
            hud::hit_marker((get_time() - marker.0) as f32, marker.1);
            if get_time() - notice.0 < 0.9 { hud::notice(&notice.1); }
        }

        if s.world.mode != Mode::GunGame && ((!profile.open && !typing && is_key_pressed(KeyCode::B) && !set.keys.contains(&KeyCode::B)) || pad_loadout_edge && !(tactical && !was_prep)) && !over && !s.world.lobby {
            if was_prep && !loadout_open {
                prep_open = !prep_open;
                grabbed = !prep_open;
                grab(grabbed);
            } else {
            loadout_open = !loadout_open;
            }
            if was_prep {
            } else if loadout_open {
                arsenal.open(s.world.mode);
                grabbed = false;
                grab(false);
            } else {
                grabbed = true;
                grab(true);
            }
        }
        if loadout_open {
            let ready = s.world.lobby || !game::uses_loadout(s.world.mode) || s.world.mode == Mode::Practice || s.world.actors.iter().any(|a| a.id == my_id && a.shield && a.hp > 0);
            let note = if ready { "La scelta vale subito" } else { if tactical { "La scelta vale dal prossimo round" } else { "La scelta vale dalla prossima rinascita" } };
            if arsenal.screen(true, 0, note) == loadout::Outcome::Close {
                loadout_open = false;
                if !s.world.lobby && !prep_open { grabbed = true; grab(true); }
            }
        } else if prep_open {
            let m = &s.world.siege;
            let me = s.world.actors.iter().find(|a| a.id == my_id);
            let side = me.map_or(0, |a| m.side(a.squad) as usize);
            let people: Vec<bool> = s.world.actors.iter().filter(|a| s.client.as_ref().map_or(!a.bot, |c| a.id == my_id || c.names.contains_key(&a.id))).map(|a| a.ready).collect();
            let data = loadout::Prep {
                attacking: side == 0, seconds: s.world.start, round: (m.round, m.rules.rounds), map: &s.world.text,
                zones: m.zones[side].iter().map(|z| z.iter().copied().sum::<Vec3>() / z.len() as f32).collect(),
                zone: me.map_or(0, |a| a.zone[side] as usize), ready: me.is_some_and(|a| a.ready),
                count: (people.iter().filter(|r| **r).count(), people.len()),
            };
            match arsenal.prep(&data) {
                loadout::PrepChoice::Stay => {}
                loadout::PrepChoice::Edit => loadout_open = true,
                loadout::PrepChoice::Zone(z) => zone_wish[side] = z + 1,
                loadout::PrepChoice::Ready => {
                    if let Some(c) = s.client.as_mut() { c.ready = true; }
                    else if let Some(a) = s.world.actors.iter_mut().find(|a| a.id == my_id) { a.ready = true; }
                    // si torna a guardare il gioco: B riapre la scelta finche' c'e' tempo
                    (prep_open, grabbed) = (false, true);
                    grab(true);
                }
            }
        } else if !grabbed {
            if pause_settings && profile.open {
                profile.menu();
            } else if pause_settings {
                pause_settings = !set.menu(&mut profile);
            } else if s.world.lobby {
                let cqb = s.world.mode == Mode::Siege;
                let list: Vec<_> = ballot.all().iter().filter(|m| !cqb || maps::category(&m.0) == "CQB").cloned().collect();
                let current = list.iter().position(|m| m.1 == s.world.text).unwrap_or(0);
                let (host, me) = (s.server.is_some(), s.client.as_ref().map_or(0, |c| c.id));
                let people = |id: u32| id == me || s.client.as_ref().is_none_or(|c| c.names.contains_key(&id));
                let players = s.world.actors.iter().filter(|a| !a.bot && people(a.id)).map(|a| (if a.id == me { profile.name.clone() } else { player_name(s, a.id, false) }, a.id == me, a.id == 0, a.squad)).collect();
                let searching = s.client.as_ref().is_some_and(|c| c.id == u32::MAX || c.last.elapsed().as_secs() >= 3);
                let note = if s.client.as_ref().is_some_and(|c| c.mismatch) { "Chi ospita usa un'altra versione di Quacher: aggiornate entrambi il gioco." }
                    else if s.client.as_ref().is_some_and(|c| c.absent) { "Chi ospita gioca una mappa privata di CS2: convertila anche tu con Quacher Editor." }
                    else if s.server.as_ref().and_then(|sv| sv.stranger).is_some_and(|t| t.elapsed().as_secs() < 10) { "Un giocatore con un'altra versione del gioco prova a entrare" } else { "" };
                match hud::room(&hud::Room { code: &room_code, players, map: (&list[current].0, &s.world.text), host, searching, cqb, note }) {
                    hud::RoomChoice::Stay => {}
                    hud::RoomChoice::Squad => {
                        let now = s.world.actors.iter().find(|a| a.id == me).map_or(0, |a| a.squad);
                        if let Some(c) = s.client.as_mut() { c.squad = 2 - now; } else if let Some(a) = s.world.actors.iter_mut().find(|a| a.id == me) { a.squad = 1 - now; }
                    }
                    hud::RoomChoice::Map(step) => s.world.load(&list[(current as i32 + step).rem_euclid(list.len() as i32) as usize].1),
                    hud::RoomChoice::Start => {
                        s.world.lobby = false;
                        let map = s.world.text.clone();
                        s.world.load(&map);
                        s.world.actors.iter_mut().for_each(|a| (a.frags, a.kills, a.deaths, a.headshots) = (0, 0, 0, 0));
                    }
                    hud::RoomChoice::Arsenal => { arsenal.open(s.world.mode); loadout_open = true; }
                    hud::RoomChoice::Settings => pause_settings = true,
                    hud::RoomChoice::Leave => {
                        session = None;
                        while get_char_pressed().is_some() {}
                    }
                }
            } else if over && ended.is_some_and(|since| get_time() - since < 5.0) {
                // Mostra prima il risultato; solo dopo il breve riepilogo apre la votazione.
            } else if voting {
                let (pick, exit) = hud::vote(&mut ballot, s.world.mode == Mode::Siege, vote_submitted);
                leave = exit;
                if let Some(v) = pick {
                    if let Some(c) = s.client.as_mut() {
                        c.vote = v as f32 + 1.0;
                        vote_submitted = true;
                    } else if let Some(sv) = s.server.as_mut() {
                        sv.votes.insert(0, v);
                        vote_submitted = true;
                    } else if let Some((_, map_text)) = ballot.map() {
                        // Partita locale: la scelta avvia subito la prossima.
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
                        grabbed = true;
                        grab(true);
                    }
                }
            } else {
                match hud::pause(s.world.mode != Mode::GunGame, s.server.as_ref().map(|_| room_code.as_str())) {
                    hud::Pause::Stay => {}
                    hud::Pause::Resume => { grabbed = true; grab(true); }
                    hud::Pause::Arsenal => { arsenal.open(s.world.mode); loadout_open = true; }
                    hud::Pause::Settings => pause_settings = true,
                    hud::Pause::Menu => leave = hud::Leave::Menu,
                    hud::Pause::Quit => break,
                }
            }
        }
        match leave {
            hud::Leave::Stay => {}
            hud::Leave::Menu => { session = None; while get_char_pressed().is_some() {} }
            hud::Leave::Quit => break,
        }
        // Chat globale: ultimi messaggi per 8 secondi e riga di scrittura
        {
            let now = get_time();
            let mut recent: Vec<&str> = chat_log.iter().filter(|(t, _)| chat_open || now - *t < 8.0).rev().take(6).map(|m| m.1.as_str()).collect();
            recent.reverse();
            if grabbed || chat_open { hud::chat(&recent, chat_open.then_some(chat_text.as_str())); }
        }
        limit_fps(set.fps); next_frame().await;
    }
}
