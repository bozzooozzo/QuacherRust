use macroquad::prelude::*;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};

thread_local! {
    static NAV_INDEX: Cell<usize> = const { Cell::new(0) };
    static NAV_SELECTED: Cell<usize> = const { Cell::new(0) };
    static NAV_COUNT: Cell<usize> = const { Cell::new(1) };
    static NAV_CONFIRM: Cell<bool> = const { Cell::new(false) };
}

// Aggiorna la navigazione dei menu con il D-pad e il tasto di conferma del controller.
thread_local!(static PAD_NAV: Cell<bool> = Cell::new(false));

pub fn begin_ui_frame(up: bool, down: bool, confirm: bool) {
    if up || down || confirm {
        PAD_NAV.with(|v| v.set(true));
    } else if mouse_delta_position() != Vec2::ZERO || is_mouse_button_pressed(MouseButton::Left) {
        PAD_NAV.with(|v| v.set(false));
    }
    let count = NAV_COUNT.with(Cell::get).max(1);
    NAV_SELECTED.with(|v| {
        let current = v.get().min(count - 1);
        v.set(if up { (current + count - 1) % count } else if down { (current + 1) % count } else { current });
    });
    NAV_INDEX.with(|v| v.set(0));
    NAV_COUNT.with(|v| v.set(0));
    NAV_CONFIRM.with(|v| v.set(confirm));
}

/// Sfondo sfumato con linee diagonali in movimento.
pub fn backdrop() {
    clear_background(BLACK);
    let (w, h) = (screen_width(), screen_height());
    for i in 0..32 {
        let f = i as f32 / 31.0;
        draw_rectangle(0.0, h * i as f32 / 32.0, w, h / 32.0 + 1.0, Color::new(0.03 + f * 0.14, 0.04 + f * 0.05, 0.1 + f * 0.03, 1.0));
    }
    let shift = (get_time() as f32 * 18.0) % 90.0;
    for i in -12..30 {
        let x = i as f32 * 90.0 + shift;
        draw_line(x, h, x + h * 0.6, 0.0, 1.0, Color::new(1.0, 0.6, 0.2, 0.08));
    }
}

/// Pannello scuro con bordo accentato.
pub fn panel(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x + 4.0, y + 5.0, w, h, Color::new(0.0, 0.0, 0.0, 0.32));
    draw_rectangle(x, y, w, h, Color::new(0.025, 0.035, 0.065, 0.94));
    draw_rectangle(x, y, w, 2.0, ORANGE);
    draw_rectangle_lines(x, y, w, h, 1.0, Color::new(0.9, 0.55, 0.22, 0.28));
}

pub fn button(label: &str, x: f32, y: f32, w: f32) -> bool {
    let r = Rect::new(x, y, w, 48.0);
    let index = NAV_INDEX.with(|v| { let n = v.get(); v.set(n + 1); n });
    NAV_COUNT.with(|v| v.set(v.get().max(index + 1)));
    let focused = PAD_NAV.with(Cell::get) && NAV_SELECTED.with(|v| v.get() == index);
    let over = r.contains(mouse_position().into()) || focused;
    let dx = if over { 3.0 } else { 0.0 };
    let fill = if over { Color::new(0.82, 0.36, 0.08, 0.98) } else { Color::new(0.075, 0.095, 0.145, 0.96) };
    draw_rectangle(x + 3.0, y + 4.0, w, 48.0, Color::new(0.0, 0.0, 0.0, 0.42));
    draw_rectangle(x + dx, y, w, 48.0, fill);
    draw_rectangle(x + dx, y, 4.0, 48.0, ORANGE);
    draw_rectangle(x + dx, y, w, 1.0, Color::new(1.0, 1.0, 1.0, 0.16));
    let font_size = if w < 115.0 { 22 } else { 25 };
    let size = measure_text(label, None, font_size, 1.0);
    let tx = x + dx + ((w - size.width) / 2.0).max(8.0);
    draw_text(label, tx, y + 31.0, font_size as f32, WHITE);
    (r.contains(mouse_position().into()) && is_mouse_button_pressed(MouseButton::Left)) || (focused && NAV_CONFIRM.with(|v| { let yes = v.get(); v.set(false); yes }))
}

/// Scheda del menu principale: numero, titolo e descrizione.
pub fn card(num: &str, title: &str, sub: &str, x: f32, y: f32, w: f32, h: f32) -> bool {
    let r = Rect::new(x, y, w, h);
    let index = NAV_INDEX.with(|v| { let n = v.get(); v.set(n + 1); n });
    NAV_COUNT.with(|v| v.set(v.get().max(index + 1)));
    let focused = PAD_NAV.with(Cell::get) && NAV_SELECTED.with(|v| v.get() == index);
    let over = r.contains(mouse_position().into()) || focused;
    let dx = if over { 10.0 } else { 0.0 };
    draw_rectangle(x + dx + 4.0, y + 5.0, w, h, Color::new(0.0, 0.0, 0.0, 0.4));
    draw_rectangle(x + dx, y, w, h, if over { Color::new(0.95, 0.42, 0.08, 0.98) } else { Color::new(0.06, 0.08, 0.12, 0.92) });
    draw_rectangle(x + dx, y, 6.0, h, if over { WHITE } else { ORANGE });
    draw_text(num, x + dx + 24.0, y + 34.0, 22.0, if over { Color::new(0.0, 0.0, 0.0, 0.55) } else { ORANGE });
    draw_text(title, x + dx + 66.0, y + 42.0, 38.0, WHITE);
    draw_text(sub, x + dx + 66.0, y + 68.0, 20.0, if over { Color::new(1.0, 0.92, 0.85, 1.0) } else { Color::new(0.65, 0.69, 0.78, 1.0) });
    draw_text(">", x + w - 36.0 + dx, y + h / 2.0 + 10.0, 32.0, if over { WHITE } else { Color::new(0.5, 0.55, 0.65, 1.0) });
    (r.contains(mouse_position().into()) && is_mouse_button_pressed(MouseButton::Left)) || (focused && NAV_CONFIRM.with(|v| { let yes = v.get(); v.set(false); yes }))
}

/// Pulsante secondario: solo contorno.
pub fn ghost(label: &str, x: f32, y: f32, w: f32) -> bool {
    let r = Rect::new(x, y, w, 42.0);
    let index = NAV_INDEX.with(|v| { let n = v.get(); v.set(n + 1); n });
    NAV_COUNT.with(|v| v.set(v.get().max(index + 1)));
    let focused = PAD_NAV.with(Cell::get) && NAV_SELECTED.with(|v| v.get() == index);
    let over = r.contains(mouse_position().into()) || focused;
    if over { draw_rectangle(x, y, w, 42.0, Color::new(0.95, 0.42, 0.08, 0.95)); }
    draw_rectangle_lines(x, y, w, 42.0, 2.0, if over { ORANGE } else { Color::new(0.75, 0.78, 0.85, 0.55) });
    let size = measure_text(label, None, 22, 1.0);
    draw_text(label, x + (w - size.width) / 2.0, y + 28.0, 22.0, if over { BLACK } else { WHITE });
    (r.contains(mouse_position().into()) && is_mouse_button_pressed(MouseButton::Left)) || (focused && NAV_CONFIRM.with(|v| { let yes = v.get(); v.set(false); yes }))
}

pub const ACTIONS: [&str; 6] = ["Avanti", "Indietro", "Sinistra", "Destra", "Salto", "Ultima arma"];
use KeyCode as K;
const KEYS: [KeyCode; 46] = [K::W, K::S, K::A, K::D, K::Space, K::Q, K::E, K::R, K::F, K::C, K::V, K::X, K::Z, K::B, K::G, K::H, K::I, K::J, K::K, K::L, K::M, K::N, K::O, K::P, K::T, K::U, K::Y,
    K::LeftShift, K::LeftControl, K::LeftAlt, K::Tab, K::Up, K::Down, K::Left, K::Right, K::Key0, K::Key9, K::RightShift, K::RightControl, K::CapsLock, K::Comma, K::Period, K::Slash, K::Semicolon, K::Apostrophe, K::Minus];
const COLORS: [(&str, Color); 5] = [("bianco", WHITE), ("verde", GREEN), ("rosso", RED), ("giallo", YELLOW), ("azzurro", SKYBLUE)];
const STYLES: [&str; 4] = ["croce", "punto", "cerchio", "croce + punto"];

pub struct Settings {
    pub sens: f32,
    pub auto_hop: bool,
    pub speed: bool,
    pub fov: f32,
    pub fps: u32, // 0 = illimitati
    pub fullscreen: bool,
    pub volume: f32,
    pub pad_sens: f32,
    pub pad_invert: bool,
    pub aim_mouse: bool,
    pub aim_pad: bool,
    pub aim_strength: f32,
    pub keys: [KeyCode; 6],
    cross: [usize; 4], // stile, dimensione, spazio, colore
    waiting: Option<usize>,
    tab: usize,
}

impl Settings {
    pub fn load() -> Self {
        let t = std::fs::read_to_string("quacher.cfg").unwrap_or_default();
        let v: Vec<f32> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        let g = |i: usize, d: f32| v.get(i).copied().unwrap_or(d);
        let mut keys = [K::W, K::S, K::A, K::D, K::Space, K::Q];
        for (i, k) in keys.iter_mut().enumerate() {
            if let Some(&new) = v.get(6 + i).and_then(|&n| KEYS.get(n as usize)) {
                *k = new;
            }
        }
        let cross = [g(12, 0.0) as usize % 4, (g(13, 6.0) as usize).clamp(1, 20), (g(14, 4.0) as usize).min(15), g(15, 0.0) as usize % 5];
        Settings { sens: g(0, 3.0), auto_hop: g(1, 1.0) > 0.0, speed: g(2, 1.0) > 0.0, fov: g(3, 90.0), fullscreen: g(4, 0.0) > 0.0, volume: g(5, 0.3), pad_sens: g(16, 1.0).clamp(0.3, 3.0), pad_invert: g(17, 0.0) > 0.0, aim_mouse: g(18, 0.0) > 0.0, aim_pad: g(19, 1.0) > 0.0, aim_strength: g(20, 0.45).clamp(0.1, 1.0), fps: g(21, 144.0) as u32, keys, cross, waiting: None, tab: 0 }
    }

    pub fn crosshair(&self, x: f32, y: f32) {
        let [style, size, gap, color] = self.cross;
        let (s, g, col) = (size as f32, gap as f32, COLORS[color].1);
        if style == 0 || style == 3 {
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                draw_line(x + dx * g, y + dy * g, x + dx * (g + s), y + dy * (g + s), 2.0, col);
            }
        }
        if style == 1 || style == 3 {
            draw_circle(x, y, if style == 1 { s * 0.5 } else { 2.0 }, col);
        }
        if style == 2 {
            draw_circle_lines(x, y, s + g, 2.0, col);
        }
    }

    pub fn save(&self) {
        let mut s = format!("{} {} {} {} {} {}", self.sens, self.auto_hop as u8, self.speed as u8, self.fov, self.fullscreen as u8, self.volume);
        for k in self.keys {
            s += &format!(" {}", KEYS.iter().position(|&x| x == k).unwrap_or(0));
        }
        for c in self.cross {
            s += &format!(" {c}");
        }
        s += &format!(" {} {} {} {} {}", self.pad_sens, self.pad_invert as u8, self.aim_mouse as u8, self.aim_pad as u8, self.aim_strength);
        s += &format!(" {}", self.fps);
        let _ = std::fs::write("quacher.cfg", s);
    }

    pub fn toggle_fullscreen(&mut self) {
        self.fullscreen = !self.fullscreen;
        set_fullscreen(self.fullscreen);
        if !self.fullscreen {
            request_new_screen_size(1280.0, 720.0);
        }
        self.save();
    }

    /// Ritorna true quando si preme Indietro (e salva).
    pub fn menu(&mut self, profile: &mut PlayerProfile) -> bool {
        backdrop();
        panel(40.0, 40.0, 780.0, 600.0);
        for (i, name) in ["Gioco", "Video", "Audio", "Tasti", "Mirino", "Pad", "Stats"].iter().enumerate() {
            if button(name, 60.0 + i as f32 * 105.0, 60.0, 100.0) { self.tab = i; }
        }
        let row = |i: usize, label: String| {
            let y = 160.0 + i as f32 * 60.0;
            draw_text(&label, 60.0, y + 31.0, 30.0, WHITE);
            button(" -", 440.0, y, 50.0) as i32 * -1 + button(" +", 500.0, y, 50.0) as i32
        };
        let on = |b| if b { "sì" } else { "no" };
        match self.tab {
            0 => {
                self.sens = (self.sens + row(0, format!("Sensibilità: {:.2}", self.sens)) as f32 * 0.25).clamp(0.25, 12.0);
                self.auto_hop ^= row(1, format!("Autohop: {}", on(self.auto_hop))) != 0;
                self.speed ^= row(2, format!("Mostra velocità: {}", on(self.speed))) != 0;
                self.aim_mouse ^= row(3, format!("Mira assistita mouse: {}", on(self.aim_mouse))) != 0;
                if button(&format!("Nome giocatore: {}", profile.name), 540.0, 450.0, 250.0) {
                    profile.begin_edit();
                }
            }
            1 => {
                self.fov = (self.fov + row(0, format!("Campo visivo: {}", self.fov)) as f32 * 5.0).clamp(60.0, 120.0);
                if row(1, format!("Schermo intero: {}", on(self.fullscreen))) != 0 {
                    self.toggle_fullscreen();
                }
                const CAPS: [u32; 7] = [60, 75, 120, 144, 165, 240, 0];
                let name = if self.fps == 0 { "illimitati".into() } else { self.fps.to_string() };
                let step = row(2, format!("Limite FPS: {name}"));
                if step != 0 {
                    let i = CAPS.iter().position(|&c| c == self.fps).unwrap_or(3) as i32;
                    self.fps = CAPS[(i + step).rem_euclid(7) as usize];
                }
            }
            2 => self.volume = (self.volume + row(0, format!("Volume: {:.0}%", self.volume * 100.0)) as f32 * 0.1).clamp(0.0, 1.0),
            3 => {
                // Clic su un'azione, poi premi il nuovo tasto.
                for i in 0..6 {
                    let name = if self.waiting == Some(i) { "premi un tasto...".into() } else { format!("{:?}", self.keys[i]) };
                    if button(&format!("{}: {name}", ACTIONS[i]), 60.0, 140.0 + i as f32 * 56.0, 440.0) {
                        self.waiting = Some(i);
                    }
                }
                if let (Some(i), Some(k)) = (self.waiting, get_last_key_pressed()) {
                    if KEYS.contains(&k) {
                        // se il tasto era già usato, le due azioni si scambiano
                        if let Some(j) = self.keys.iter().position(|&x| x == k) {
                            self.keys[j] = self.keys[i];
                        }
                        self.keys[i] = k;
                    }
                    self.waiting = None;
                }
            }
            5 => {
                self.pad_sens = (self.pad_sens + row(0, format!("Sensibilità stick: {:.1}", self.pad_sens)) as f32 * 0.1).clamp(0.3, 3.0);
                self.pad_invert ^= row(1, format!("Inverti asse verticale: {}", on(self.pad_invert))) != 0;
                self.aim_pad ^= row(2, format!("Mira assistita controller: {}", on(self.aim_pad))) != 0;
                self.aim_strength = (self.aim_strength + row(3, format!("Intensità mira: {:.0}%", self.aim_strength * 100.0)) as f32 * 0.05).clamp(0.1, 1.0);
                draw_text("MOVIMENTO · Stick sinistro", 60.0, 450.0, 20.0, GOLD);
                draw_text("MIRA · Stick destro | FUOCO · RT", 60.0, 480.0, 20.0, GOLD);
                draw_text("SALTO · A / X", 60.0, 510.0, 20.0, GOLD);
            }
            6 => {
                let stats = Stats::load();
                draw_text("STATISTICHE GENERALI", 60.0, 165.0, 30.0, GOLD);
                draw_text(&format!("Ore giocate: {:.2}", stats.seconds / 3600.0), 60.0, 225.0, 28.0, WHITE);
                draw_text(&format!("Eliminazioni: {}     Morti: {}", stats.kills, stats.deaths), 60.0, 275.0, 28.0, WHITE);
                let hs = if stats.kills > 0 { stats.headshots as f32 * 100.0 / stats.kills as f32 } else { 0.0 };
                draw_text(&format!("Headshot: {} ({hs:.1}%)", stats.headshots), 60.0, 325.0, 28.0, WHITE);
                draw_text(&format!("Colpi sparati: {}", stats.shots), 60.0, 375.0, 28.0, WHITE);
                draw_text("Statistiche salvate in locale", 60.0, 430.0, 20.0, LIGHTGRAY);
            }
            _ => {
                let [st, size, gap, col] = self.cross;
                self.cross[0] = (st as i32 + row(0, format!("Forma: {}", STYLES[st]))).rem_euclid(4) as usize;
                self.cross[1] = (size as i32 + row(1, format!("Dimensione: {size}"))).clamp(1, 20) as usize;
                self.cross[2] = (gap as i32 + row(2, format!("Spazio: {gap}"))).clamp(0, 15) as usize;
                self.cross[3] = (col as i32 + row(3, format!("Colore: {}", COLORS[col].0))).rem_euclid(5) as usize;
                panel(640.0, 200.0, 140.0, 140.0);
                self.crosshair(710.0, 270.0);
            }
        }
        let back = button("Indietro", 60.0, 560.0, 200.0);
        if back {
            self.save();
        }
        back
    }
}

/// Profilo locale: richiesto al primo avvio e modificabile dalle impostazioni.
pub struct PlayerProfile { pub name: String, pub input: String, pub open: bool, pub first_run: bool }
impl PlayerProfile {
    pub fn load() -> Self {
        let path = "quacher.profile";
        let first_run = !std::path::Path::new(path).exists();
        let name = std::fs::read_to_string(path).unwrap_or_default().trim().chars().take(20).collect::<String>();
        let name = if name.is_empty() { "Player".to_string() } else { name };
        Self { input: name.clone(), name, open: first_run, first_run }
    }
    pub fn begin_edit(&mut self) { self.input = self.name.clone(); self.open = true; }
    pub fn menu(&mut self) {
        backdrop();
        let w = 520.0; let x = (screen_width() - w) * 0.5; let y = (screen_height() - 300.0) * 0.5;
        panel(x, y, w, 300.0);
        draw_text(if self.first_run { "BENVENUTO IN QUACHER" } else { "NOME GIOCATORE" }, x + 28.0, y + 54.0, 32.0, GOLD);
        draw_text("Scegli il nome che ti rappresenterà in partita.", x + 28.0, y + 92.0, 19.0, LIGHTGRAY);
        draw_rectangle(x + 28.0, y + 120.0, w - 56.0, 54.0, Color::new(0.02, 0.03, 0.06, 1.0));
        draw_rectangle_lines(x + 28.0, y + 120.0, w - 56.0, 54.0, 2.0, ORANGE);
        draw_text(&format!("{}_", self.input), x + 44.0, y + 155.0, 28.0, WHITE);
        while let Some(c) = get_char_pressed() { if !c.is_control() && self.input.chars().count() < 20 && (c.is_alphanumeric() || c == ' ' || c == '_' || c == '-') { self.input.push(c); } }
        if is_key_pressed(KeyCode::Backspace) { self.input.pop(); }
        if button("SALVA", x + 28.0, y + 210.0, 210.0) && !self.input.trim().is_empty() {
            self.name = self.input.trim().to_string(); let _ = std::fs::write("quacher.profile", &self.name);
            self.first_run = false; self.open = false;
        }
        if !self.first_run && button("ANNULLA", x + 264.0, y + 210.0, 210.0) { self.input = self.name.clone(); self.open = false; }
    }
}
#[derive(Default, Clone, Copy)]
pub struct Stats {
    pub seconds: f64,
    pub kills: u64,
    pub deaths: u64,
    pub headshots: u64,
    pub shots: u64,
}
impl Stats {
    pub fn load() -> Self {
        let v: Vec<f64> = std::fs::read_to_string("quacher.stats").unwrap_or_default()
            .split_whitespace().filter_map(|s| s.parse().ok()).collect();
        Self {
            seconds: *v.first().unwrap_or(&0.0),
            kills: *v.get(1).unwrap_or(&0.0) as u64,
            deaths: *v.get(2).unwrap_or(&0.0) as u64,
            headshots: *v.get(3).unwrap_or(&0.0) as u64,
            shots: *v.get(4).unwrap_or(&0.0) as u64,
        }
    }
    pub fn save(&self) {
        let _ = std::fs::write("quacher.stats", format!("{} {} {} {} {}", self.seconds, self.kills, self.deaths, self.headshots, self.shots));
    }
}

/// Griglia a tre colonne; ritorna l'indice scelto.
pub fn grid(names: &[String], y: f32) -> Option<usize> {
    let w = ((screen_width() - 80.0) / 3.0).min(300.0);
    let mut chosen = None;
    for (i, name) in names.iter().enumerate() {
        if button(name, 30.0 + (i % 3) as f32 * (w + 14.0), y + (i / 3) as f32 * 56.0, w) {
            chosen = Some(i);
        }
    }
    chosen
}

pub struct Editor {
    items: Vec<String>,
    pub slot: usize,
    tool: usize,
    base: i32,
    height: i32,
    material: usize,
    start: Option<(i32, i32)>,
    prefab: usize,
    status: String,
    publish_rx: Option<Receiver<Result<String, String>>>,
}

impl Editor {
    pub fn open(slot: usize) -> Self {
        let t = std::fs::read_to_string(format!("maps/custom{slot}.map")).unwrap_or_default();
        let items = t.split(';').filter(|s| !s.is_empty()).map(String::from).collect();
        Editor { items, slot, tool: 0, base: 0, height: 4, material: 0, start: None, prefab: 0, status: String::new(), publish_rx: None }
    }

    fn save(&self) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all("maps")?;
        let path = std::env::current_dir()?.join(format!("maps/custom{}.map", self.slot));
        std::fs::write(&path, self.items.join(";"))?;
        Ok(path)
    }

    /// Pubblica in background soltanto la mappa salvata sul branch Git corrente.
    fn publish_to_github(map_path: PathBuf, slot: usize) -> Result<String, String> {
        let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
        let root_output = Command::new("git").current_dir(&cwd)
            .args(["rev-parse", "--show-toplevel"])
            .stdin(Stdio::null()).env("GIT_TERMINAL_PROMPT", "0").output()
            .map_err(|e| format!("Git non disponibile: {e}"))?;
        if !root_output.status.success() {
            return Err("Quacher non si trova in un repository Git.".into());
        }
        let root = PathBuf::from(String::from_utf8_lossy(&root_output.stdout).trim());
        let branch_output = Command::new("git").current_dir(&root)
            .args(["branch", "--show-current"]).stdin(Stdio::null())
            .env("GIT_TERMINAL_PROMPT", "0").output().map_err(|e| e.to_string())?;
        if !branch_output.status.success() {
            return Err(String::from_utf8_lossy(&branch_output.stderr).to_string());
        }
        let branch = String::from_utf8_lossy(&branch_output.stdout).trim().to_string();
        if branch.is_empty() || branch == "main" || branch == "master" {
            return Err("Pubblicazione bloccata su main/master: passa a un branch di sviluppo.".into());
        }
        let relative = map_path.strip_prefix(&root)
            .map_err(|_| "La mappa salvata non si trova dentro il repository Git.".to_string())?;
        let relative = relative.to_string_lossy().to_string();
        let run_git = |args: &[&str]| {
            Command::new("git").current_dir(&root).args(args).stdin(Stdio::null())
                .env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never")
                .output()
        };
        let add = run_git(&["add", "--", &relative]).map_err(|e| e.to_string())?;
        if !add.status.success() {
            return Err(String::from_utf8_lossy(&add.stderr).to_string());
        }
        let changed = Command::new("git").current_dir(&root)
            .args(["diff", "--cached", "--quiet", "--", &relative])
            .stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
        match changed.status.code() {
            Some(0) => return Ok("La mappa non contiene modifiche da pubblicare.".into()),
            Some(1) => {}
            _ => return Err(format!("git diff ha restituito un errore: {}", String::from_utf8_lossy(&changed.stderr))),
        }
        let message = format!("Editor: aggiorna Custom {slot}");
        let commit = run_git(&["commit", "--only", "-m", &message, "--", &relative])
            .map_err(|e| e.to_string())?;
        if !commit.status.success() {
            return Err(String::from_utf8_lossy(&commit.stderr).to_string());
        }
        let push = run_git(&["push", "origin", "HEAD"]).map_err(|e| format!("Commit locale creato, push fallito: {e}"))?;
        if !push.status.success() {
            return Err(format!("Commit locale creato; push fallito: {}", String::from_utf8_lossy(&push.stderr)));
        }
        Ok(format!("Custom {slot} pubblicata su GitHub · {branch}"))
    }

    fn place_prefab(&mut self, x: i32, z: i32) {
        let b = |x, y, z, w, h, d, m| format!("b {x} {y} {z} {w} {h} {d} {m}");
        let m = self.material + 1;
        let h = self.height.max(1);
        let blocks = match self.prefab {
            0 => vec![b(x, self.base, z, 1, h, 2, m), b(x + 3, self.base, z, 1, h, 2, m),
                      b(x, self.base + h, z, 4, 1, 2, m)],
            1 => vec![b(x, self.base, z, 4, 1, 2, m), b(x, self.base + h - 1, z, 4, 1, 2, m),
                      b(x, self.base, z, 1, h, 2, m), b(x + 3, self.base, z, 1, h, 2, m)],
            2 => (0..4).map(|i| b(x + i * 2, self.base + i * (h / 4).max(1), z, 2, (h / 4).max(1), 3, m)).collect(),
            _ => vec![b(x, self.base, z, 4, h.max(2), 3, m)],
        };
        self.items.extend(blocks);
    }

    /// Vista dall'alto. 0 = resta, 1 = esci, 2 = prova la mappa.
    pub fn frame(&mut self) -> u8 {
        if let Some(result) = self.publish_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.publish_rx = None;
            self.status = match result { Ok(message) => message, Err(error) => format!("GitHub: {error}") };
        }
        clear_background(Color::new(0.08, 0.09, 0.12, 1.0));
        let cell = (screen_height() - 20.0) / 112.0;
        let (ox, oy) = (300.0 + cell * 56.0, 10.0 + cell * 56.0);
        let m = mouse_position();
        let at = (((m.0 - ox) / cell).floor() as i32, ((m.1 - oy) / cell).floor() as i32);
        let inside = at.0.abs() < 56 && at.1.abs() < 56;
        draw_rectangle_lines(ox - 56.0 * cell, oy - 56.0 * cell, 112.0 * cell, 112.0 * cell, 2.0, GRAY);
        for item in &self.items {
            let p: Vec<&str> = item.split_whitespace().collect();
            let n: Vec<f32> = p.iter().skip(1).filter_map(|v| v.parse().ok()).collect();
            if n.len() >= 6 {
                let material = n.get(6).copied().unwrap_or(0.0) as usize;
                let c = [BROWN, DARKGREEN, GRAY, PURPLE, GOLD, SKYBLUE, DARKGRAY, ORANGE, Color::new(0.82, 0.75, 0.58, 1.0)][material.min(8)];
                let (x, y, w, h) = (ox + n[0] * cell, oy + n[2] * cell, n[3] * cell, n[5] * cell);
                draw_rectangle(x, y, w, h, c);
                draw_rectangle_lines(x, y, w, h, 2.0, BLACK);
                draw_text(&format!("{}+{}", n[1], n[4]), x + 2.0, y + 14.0, 16.0, WHITE);
            } else if n.len() == 2 {
                draw_circle(ox + n[0] * cell, oy + n[1] * cell, cell, GREEN);
            }
        }
        let k = |key| is_key_pressed(key);
        for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4].into_iter().enumerate() {
            if k(key) { self.tool = i; }
        }
        if k(KeyCode::M) { self.material = (self.material + 1) % 9; }
        if k(KeyCode::P) { self.prefab = (self.prefab + 1) % 4; self.tool = 4; }
        self.height = (self.height + k(KeyCode::Up) as i32 - k(KeyCode::Down) as i32).clamp(1, 16);
        self.base = (self.base + k(KeyCode::PageUp) as i32 - k(KeyCode::PageDown) as i32).clamp(0, 12);
        if inside && is_mouse_button_pressed(MouseButton::Left) {
            if self.tool == 2 {
                self.items.push(format!("s {} {}", at.0, at.1));
            } else if self.tool == 4 {
                self.place_prefab(at.0, at.1);
            } else {
                self.start = Some(at);
            }
        }
        if let Some(a) = self.start {
            let (x, z) = (a.0.min(at.0), a.1.min(at.1));
            let (w, d) = ((a.0 - at.0).abs() + 1, (a.1 - at.1).abs() + 1);
            draw_rectangle_lines(ox + x as f32 * cell, oy + z as f32 * cell, w as f32 * cell, d as f32 * cell, 3.0, ORANGE);
            if is_mouse_button_released(MouseButton::Left) {
                let kind = if self.tool == 1 { "r" } else if self.tool == 3 { "q" } else { "b" };
                self.items.push(format!("{kind} {x} {} {z} {w} {} {d} {}", self.base, self.height, self.material + 1));
                self.start = None;
            }
        }
        if k(KeyCode::Z) {
            self.items.pop();
        }
        // Destro: cancella l'elemento sotto il cursore.
        if inside && is_mouse_button_pressed(MouseButton::Right) {
            let hit = self.items.iter().rposition(|item| {
                let n: Vec<i32> = item.split_whitespace().skip(1).filter_map(|v| v.parse().ok()).collect();
                match n[..] {
                    [x, _, z, w, _, d, ..] => at.0 >= x && at.0 < x + w && at.1 >= z && at.1 < z + d,
                    [x, z] => (at.0 - x).abs() <= 1 && (at.1 - z).abs() <= 1,
                    _ => false,
                }
            });
            if let Some(i) = hit {
                self.items.remove(i);
            }
        }
        let material = ["Cemento", "Legno", "Pietra", "Neon", "Oro", "Vetro", "Metallo", "Mattone", "Tecnico"][self.material];
        panel(10.0, 10.0, 282.0, screen_height() - 20.0);
        draw_text(&format!("EDITOR · Custom {}", self.slot), 22.0, 44.0, 28.0, GOLD);
        draw_text(&format!("Base {} · altezza {}", self.base, self.height), 22.0, 76.0, 22.0, WHITE);
        for (i, name) in ["Blocco", "Rampa Z", "Spawn", "Rampa X"].iter().enumerate() {
            let (x, y) = (22.0 + (i % 2) as f32 * 132.0, 92.0 + (i / 2) as f32 * 54.0);
            if button(name, x, y, 124.0) { self.tool = i; }
            if self.tool == i { draw_rectangle_lines(x, y, 124.0, 48.0, 4.0, GOLD); }
        }
        if button(&format!("Prefab: {}", ["Porta", "Finestra", "Scala", "Copertura"][self.prefab]), 22.0, 200.0, 256.0) {
            self.prefab = (self.prefab + 1) % 4; self.tool = 4;
        }
        if self.tool == 4 { draw_rectangle_lines(22.0, 200.0, 256.0, 48.0, 3.0, GOLD); }
        if button(&format!("Materiale: {material}"), 22.0, 256.0, 256.0) { self.material = (self.material + 1) % 9; }
        if button("Cambia slot", 22.0, 310.0, 256.0) { *self = Self::open(self.slot % 4 + 1); }
        if button("Salva sul PC", 22.0, 364.0, 256.0) {
            self.status = match self.save() {
                Ok(_) => format!("Mappa salvata: Custom {}", self.slot),
                Err(e) => format!("Errore salvataggio: {e}"),
            };
        }
        if button("Salva e avvia Quacher", 22.0, 418.0, 256.0) {
            match self.save() {
                Ok(_) => return 2,
                Err(e) => self.status = format!("Errore salvataggio: {e}"),
            }
        }
        if button(if self.publish_rx.is_some() { "Pubblicazione in corso..." } else { "Pubblica mappa su GitHub" }, 22.0, 472.0, 256.0) && self.publish_rx.is_none() {
            match self.save() {
                Ok(map_path) => {
                    let slot = self.slot;
                    let (tx, rx) = mpsc::channel();
                    self.publish_rx = Some(rx);
                    self.status = "Pubblicazione GitHub in corso...".into();
                    std::thread::spawn(move || {
                        let _ = tx.send(Self::publish_to_github(map_path, slot));
                    });
                }
                Err(e) => self.status = format!("Errore salvataggio: {e}"),
            }
        }
        if !self.status.is_empty() { draw_text(&self.status, 22.0, 536.0, 15.0, if self.status.contains("pubblicata") { GREEN } else { GOLD }); }
        for (i, line) in ["Trascina per disegnare", "P: seleziona prefab", "Su/Giù: altezza · M: materiale", "Destro: cancella · Z: annulla"].iter().enumerate() {
            draw_text(line, 22.0, 570.0 + i as f32 * 24.0, 17.0, LIGHTGRAY);
        }
        button("Esci", 22.0, screen_height() - 68.0, 256.0) as u8
    }
}

/// Apre la porta sul router con UPnP, in un thread separato.
pub fn upnp(port: u16) -> std::sync::mpsc::Receiver<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let lan = std::net::UdpSocket::bind("0.0.0.0:0")
            .and_then(|p| p.connect("8.8.8.8:80").and_then(|_| p.local_addr()))
            .map(|a| a.ip());
        let Ok(lan) = lan else {
            let _ = tx.send("Nessuna connessione di rete".into());
            return;
        };
        let open = || -> Result<std::net::IpAddr, Box<dyn std::error::Error>> {
            let local = std::net::SocketAddr::new(lan, port);
            let gw = igd_next::search_gateway(Default::default())?;
            gw.add_port(igd_next::PortMappingProtocol::UDP, port, local, 86400, "quacher")?;
            Ok(gw.get_external_ip()?)
        };
        let msg = match open() {
            // IP privato o 100.64.x.x: l'operatore condivide l'indirizzo (CGNAT).
            Ok(std::net::IpAddr::V4(ip)) if ip.is_private() || (ip.octets()[0] == 100 && (64..128).contains(&ip.octets()[1])) => {
                format!("CGNAT: da internet non sei raggiungibile, usa Tailscale. In LAN: {lan}")
            }
            Ok(ip) => format!("Internet: {ip}   Stessa rete: {lan}"),
            Err(_) => format!("Porta NON aperta: usa Tailscale o inoltra UDP {port}. In LAN: {lan}"),
        };
        let _ = tx.send(msg);
    });
    rx
}
