use macroquad::prelude::*;
use std::cell::Cell;
#[cfg(target_os = "android")]
use std::cell::RefCell;
#[cfg(target_os = "android")]
use std::collections::HashSet;

thread_local! {
    static NAV_INDEX: Cell<usize> = const { Cell::new(0) };
    static NAV_SELECTED: Cell<usize> = const { Cell::new(0) };
    static NAV_COUNT: Cell<usize> = const { Cell::new(1) };
    static NAV_CONFIRM: Cell<bool> = const { Cell::new(false) };
    #[cfg(target_os = "android")]
    static TOUCH_BUTTONS_DOWN: RefCell<HashSet<u64>> = RefCell::new(HashSet::new());
}

/// Aggiorna la navigazione dei menu con il D-pad e il tasto di conferma del controller.
pub fn begin_ui_frame(up: bool, down: bool, confirm: bool) {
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
    let focused = NAV_SELECTED.with(|v| v.get() == index);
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
    #[cfg(target_os = "android")]
    let touch_pressed = {
        let active = touches();
        TOUCH_BUTTONS_DOWN.with(|seen| {
            let mut seen = seen.borrow_mut();
            seen.retain(|id| active.iter().any(|t| t.id == *id && !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled)));
            active.iter().any(|t| t.phase == TouchPhase::Started && r.contains(t.position) && seen.insert(t.id))
        })
    };
    #[cfg(not(target_os = "android"))]
    let touch_pressed = false;
    (r.contains(mouse_position().into()) && is_mouse_button_pressed(MouseButton::Left)) || touch_pressed || (focused && NAV_CONFIRM.with(|v| { let yes = v.get(); v.set(false); yes }))
}

#[derive(Default, Clone, Copy)]
pub struct TouchInput {
    pub movement: Vec2,
    pub look: Vec2,
    pub fire: bool,
    pub jump: bool,
    pub weapon: bool,
    pub pause: bool,
}

#[cfg(target_os = "android")]
pub fn touch_input(settings: &Settings, previous: &mut std::collections::HashMap<u64, Vec2>, fire_touches: &mut std::collections::HashSet<u64>, enabled: bool) -> TouchInput {
    if !enabled { previous.clear(); fire_touches.clear(); return TouchInput::default(); }
    let (w, h) = (screen_width(), screen_height());
    let unit = w.min(h);
    let radius = unit * 0.135 * settings.touch_size;
    let button_r = unit * 0.085 * settings.touch_size;
    let joy = vec2(w * settings.touch_move_x, h * settings.touch_move_y);
    let fire = vec2(w * settings.touch_buttons_x, h * settings.touch_buttons_y);
    let jump = vec2(w * settings.touch_jump_x, h * settings.touch_jump_y);
    let weapon = vec2(w * settings.touch_weapon_x, h * settings.touch_weapon_y);
    let pause = vec2(w - 62.0, 62.0);
    let mut result = TouchInput::default();
    let mut current = std::collections::HashMap::new();
    for touch in touches() {
        if matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled) { continue; }
        let p = touch.position;
        let is_new_touch = !previous.contains_key(&touch.id);
        current.insert(touch.id, p);
        let djoy = p.distance(joy);
        if is_new_touch {
            if p.distance(fire) < button_r * 1.25 { fire_touches.insert(touch.id); }
        }
        if fire_touches.contains(&touch.id) {
            result.fire = true;
        } else if p.x < w * 0.48 && djoy < radius * 1.65 {
            let axis = (p - joy) / radius;
            // Convenzione mobile: trascinare verso destra/alto produce destra/avanti.
            result.movement = vec2(axis.x, -axis.y).clamp_length_max(1.0);
        } else if p.distance(jump) < button_r * 1.2 {
            result.jump = true;
        } else if p.distance(weapon) < button_r * 1.2 {
            result.weapon |= touch.phase == TouchPhase::Started && is_new_touch;
        } else if p.distance(pause) < 52.0 {
            result.pause |= touch.phase == TouchPhase::Started && is_new_touch;
        } else if p.x > w * 0.48 {
            if let Some(old) = previous.get(&touch.id) {
                let delta = p - *old;
                result.look += delta;
            }
        }
    }
    previous.retain(|id, _| current.contains_key(id));
    fire_touches.retain(|id| current.contains_key(id));
    previous.extend(current);
    result
}

#[cfg(target_os = "android")]
pub fn draw_touch_controls(settings: &Settings, input: TouchInput) {
    let (w, h) = (screen_width(), screen_height());
    let unit = w.min(h);
    // Le dimensioni visuali devono coincidere con le aree di tocco.
    let radius = unit * 0.135 * settings.touch_size;
    let button_r = unit * 0.085 * settings.touch_size;
    let joy = vec2(w * settings.touch_move_x, h * settings.touch_move_y);
    let fire = vec2(w * settings.touch_buttons_x, h * settings.touch_buttons_y);
    let jump = vec2(w * settings.touch_jump_x, h * settings.touch_jump_y);
    let weapon = vec2(w * settings.touch_weapon_x, h * settings.touch_weapon_y);
    let alpha = settings.touch_opacity;
    let base = Color::new(0.06, 0.08, 0.12, alpha);
    let edge = Color::new(1.0, 0.58, 0.20, (alpha + 0.2).min(1.0));
    draw_circle(joy.x, joy.y, radius, base);
    draw_circle_lines(joy.x, joy.y, radius, 3.0, edge);
    let knob = joy + input.movement * radius * 0.58;
    draw_circle(knob.x, knob.y, radius * 0.40, Color::new(0.95, 0.48, 0.12, (alpha + 0.12).min(1.0)));
    for (p, label, active) in [(fire, "FUOCO", input.fire), (jump, "SALTO", input.jump), (weapon, "ARMA", false)] {
        draw_circle(p.x, p.y, button_r, if active { Color::new(0.95, 0.38, 0.08, (alpha + 0.25).min(1.0)) } else { base });
        draw_circle_lines(p.x, p.y, button_r, 2.5, edge);
        let font_size = (15.0 * settings.touch_size).round().clamp(13.0, 28.0) as u16;
        let size = measure_text(label, None, font_size, 1.0);
        draw_text(label, p.x - size.width * 0.5, p.y + button_r * 0.72, font_size as f32, WHITE);
        match label {
            "FUOCO" => {
                draw_circle(p.x, p.y - button_r * 0.18, button_r * 0.22, ORANGE);
                draw_triangle(vec2(p.x - button_r*0.13, p.y - button_r*0.12), vec2(p.x + button_r*0.13, p.y - button_r*0.12), vec2(p.x, p.y - button_r*0.62), YELLOW);
            }
            "SALTO" => {
                draw_line(p.x, p.y + button_r*0.18, p.x, p.y - button_r*0.42, 4.0, WHITE);
                draw_line(p.x, p.y - button_r*0.42, p.x - button_r*0.22, p.y - button_r*0.18, 4.0, WHITE);
                draw_line(p.x, p.y - button_r*0.42, p.x + button_r*0.22, p.y - button_r*0.18, 4.0, WHITE);
            }
            _ => {
                draw_rectangle(p.x - button_r*0.30, p.y - button_r*0.10, button_r*0.60, button_r*0.20, WHITE);
                draw_rectangle(p.x + button_r*0.18, p.y - button_r*0.18, button_r*0.16, button_r*0.36, ORANGE);
            }
        }
    }
    // Icone disegnate con primitive: non dipendono dai glifi del font Android.
    let pause = vec2(w - 62.0, 62.0);
    draw_circle(pause.x, pause.y, button_r, base);
    draw_circle_lines(pause.x, pause.y, button_r, 3.0, edge);
    draw_rectangle(pause.x - 11.0, pause.y - 13.0, 7.0, 26.0, WHITE);
    draw_rectangle(pause.x + 4.0, pause.y - 13.0, 7.0, 26.0, WHITE);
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
    pub touch_size: f32,
    pub touch_opacity: f32,
    pub touch_move_x: f32,
    pub touch_move_y: f32,
    pub touch_buttons_x: f32,
    pub touch_buttons_y: f32,
    pub aim_touch: bool,
    pub touch_auto_jump: bool,
    pub touch_fov: f32,
    pub touch_jump_x: f32,
    pub touch_jump_y: f32,
    pub touch_weapon_x: f32,
    pub touch_weapon_y: f32,
    touch_editor: bool,
    touch_drag: Option<(u64, u8)>,
}

impl Settings {
    fn path() -> std::path::PathBuf {
        #[cfg(target_os = "android")]
        { std::path::PathBuf::from("/data/user/0/com.audie.quacher/files/quacher.cfg") }
        #[cfg(not(target_os = "android"))]
        { std::path::PathBuf::from("quacher.cfg") }
    }
    pub fn load() -> Self {
        let t = std::fs::read_to_string(Self::path()).unwrap_or_default();
        let v: Vec<f32> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        let g = |i: usize, d: f32| v.get(i).copied().unwrap_or(d);
        let mut keys = [K::W, K::S, K::A, K::D, K::Space, K::Q];
        for (i, k) in keys.iter_mut().enumerate() {
            if let Some(&new) = v.get(6 + i).and_then(|&n| KEYS.get(n as usize)) {
                *k = new;
            }
        }
        let cross = [g(12, 0.0) as usize % 4, (g(13, 6.0) as usize).clamp(1, 20), (g(14, 4.0) as usize).min(15), g(15, 0.0) as usize % 5];
        Settings { sens: g(0, 3.0), auto_hop: g(1, 1.0) > 0.0, speed: g(2, 1.0) > 0.0, fov: g(3, 90.0), fullscreen: g(4, 0.0) > 0.0, volume: g(5, 0.3), pad_sens: g(16, 1.0).clamp(0.3, 3.0), pad_invert: g(17, 0.0) > 0.0, aim_mouse: g(18, 0.0) > 0.0, aim_pad: g(19, 1.0) > 0.0, aim_strength: g(20, 0.45).clamp(0.1, 1.0), keys, cross, waiting: None, tab: 0, touch_size: g(21, 1.35).clamp(0.85, 2.4), touch_opacity: g(22, 0.45).clamp(0.05, 1.0), touch_move_x: g(23, 0.15).clamp(0.07, 0.4), touch_move_y: g(24, 0.80).clamp(0.45, 0.95), touch_buttons_x: g(25, 0.88).clamp(0.55, 0.95), touch_buttons_y: g(26, 0.80).clamp(0.45, 0.95), aim_touch: g(27, 1.0) > 0.0, touch_auto_jump: g(28, 0.0) > 0.0, touch_fov: g(29, 105.0).clamp(80.0, 120.0), touch_jump_x: g(30, 0.76).clamp(0.05, 0.95), touch_jump_y: g(31, 0.88).clamp(0.05, 0.95), touch_weapon_x: g(32, 0.88).clamp(0.05, 0.95), touch_weapon_y: g(33, 0.56).clamp(0.05, 0.95), touch_editor: false, touch_drag: None }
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
        s += &format!(" {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", self.pad_sens, self.pad_invert as u8, self.aim_mouse as u8, self.aim_pad as u8, self.aim_strength, self.touch_size, self.touch_opacity, self.touch_move_x, self.touch_move_y, self.touch_buttons_x, self.touch_buttons_y, self.aim_touch as u8, self.touch_auto_jump as u8, self.touch_fov, self.touch_jump_x, self.touch_jump_y, self.touch_weapon_x, self.touch_weapon_y);
        let path = Self::path();
        if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
        let _ = std::fs::write(path, s);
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
        let tabs: &[&str] = if cfg!(target_os = "android") { &["Gioco", "Video", "Audio", "Tasti", "Mirino", "Pad", "Stats", "Touch"] } else { &["Gioco", "Video", "Audio", "Tasti", "Mirino", "Pad", "Stats"] };
        for (i, name) in tabs.iter().enumerate() {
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
            7 if cfg!(target_os = "android") => {
                let compact = |i: usize, label: String| {
                    let y = 145.0 + i as f32 * 48.0;
                    draw_text(&label, 60.0, y + 28.0, 25.0, WHITE);
                    button(" -", 440.0, y, 50.0) as i32 * -1 + button(" +", 500.0, y, 50.0) as i32
                };
                self.touch_size = (self.touch_size + compact(0, format!("Dimensione: {:.0}%", self.touch_size * 100.0)) as f32 * 0.15).clamp(0.85, 2.4);
                self.touch_opacity = (self.touch_opacity + compact(1, format!("Opacità: {:.0}%", self.touch_opacity * 100.0)) as f32 * 0.05).clamp(0.05, 1.0);
                self.touch_auto_jump ^= compact(2, format!("Autojump: {}", on(self.touch_auto_jump))) != 0;
                self.touch_fov = (self.touch_fov + compact(3, format!("FOV mobile: {:.0}°", self.touch_fov)) as f32 * 5.0).clamp(80.0, 120.0);
                self.aim_touch ^= compact(4, format!("Mira assistita touch: {}", on(self.aim_touch))) != 0;
                if button(if self.touch_editor { "Chiudi editor comandi" } else { "Apri editor comandi" }, 540.0, 150.0, 250.0) {
                    self.touch_editor = !self.touch_editor;
                    self.touch_drag = None;
                }
                if self.touch_editor {
                    let (w, h) = (screen_width(), screen_height());
                    let unit = w.min(h);
                    let rr = unit * 0.085 * self.touch_size;
                    let positions = [
                        vec2(w * self.touch_move_x, h * self.touch_move_y),
                        vec2(w * self.touch_buttons_x, h * self.touch_buttons_y),
                        vec2(w * self.touch_jump_x, h * self.touch_jump_y),
                        vec2(w * self.touch_weapon_x, h * self.touch_weapon_y),
                    ];
                    for t in touches() {
                        if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                            if self.touch_drag.is_some_and(|(id, _)| id == t.id) { self.touch_drag = None; }
                            continue;
                        }
                        if let Some((id, which)) = self.touch_drag {
                            if id == t.id {
                                let nx = (t.position.x / w).clamp(0.05, 0.95);
                                let ny = (t.position.y / h).clamp(0.05, 0.95);
                                match which { 0 => { self.touch_move_x = nx; self.touch_move_y = ny; }, 1 => { self.touch_buttons_x = nx; self.touch_buttons_y = ny; }, 2 => { self.touch_jump_x = nx; self.touch_jump_y = ny; }, _ => { self.touch_weapon_x = nx; self.touch_weapon_y = ny; } }
                            }
                        } else if t.phase == TouchPhase::Started {
                            if let Some((i, _)) = positions.iter().enumerate().map(|(i,p)|(i,p.distance(t.position))).filter(|(_,d)| *d < rr * 1.8).min_by(|a,b| a.1.total_cmp(&b.1)) {
                                self.touch_drag = Some((t.id, i as u8));
                            }
                        }
                    }
                    draw_text("TRASCINA I CERCHI PER SPOSTARE I COMANDI", 540.0, 235.0, 17.0, GOLD);
                    for (i, p) in positions.iter().enumerate() {
                        let c = [SKYBLUE, ORANGE, GREEN, PURPLE][i];
                        draw_circle(p.x, p.y, rr, Color::new(c.r, c.g, c.b, self.touch_opacity));
                        draw_circle_lines(p.x, p.y, rr, 3.0, WHITE);
                        let label = ["MOVE", "FUOCO", "SALTO", "ARMA"][i];
                        let z = measure_text(label, None, 16, 1.0);
                        draw_text(label, p.x-z.width/2.0, p.y+5.0, 16.0, WHITE);
                    }
                } else {
                    draw_text("Trascina il dito a destra per mirare.", 60.0, 430.0, 20.0, GOLD);
                    draw_text("Editor: sposta separatamente joystick, fuoco, salto e arma.", 60.0, 465.0, 18.0, LIGHTGRAY);
                }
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
        let back_y = if cfg!(target_os = "android") && self.tab == 7 { 590.0 } else { 560.0 };
        let back = button("Indietro", 60.0, back_y, 200.0);
        if back {
            self.save();
        }
        back
    }
}

/// Profilo locale: richiesto al primo avvio e modificabile dalle impostazioni.
pub struct PlayerProfile {
    pub name: String,
    pub input: String,
    pub open: bool,
    pub first_run: bool,
    keyboard_requested: bool,
}
impl PlayerProfile {
    fn path() -> std::path::PathBuf {
        #[cfg(target_os = "android")]
        { std::path::PathBuf::from("/data/user/0/com.audie.quacher/files/quacher.profile") }
        #[cfg(not(target_os = "android"))]
        { std::path::PathBuf::from("quacher.profile") }
    }
    pub fn load() -> Self {
        let path = Self::path();
        #[cfg(target_os = "android")]
        let stored = std::fs::read_to_string(&path).or_else(|_| std::fs::read_to_string("quacher.profile")).unwrap_or_default();
        #[cfg(not(target_os = "android"))]
        let stored = std::fs::read_to_string(&path).unwrap_or_default();
        let stored = stored.trim().chars().take(20).collect::<String>();
        let first_run = stored.is_empty();
        let name = if first_run { "Player".to_string() } else { stored };
        Self { input: name.clone(), name, open: first_run, first_run, keyboard_requested: false }
    }
    fn save(&self) {
        let path = Self::path();
        if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
        let _ = std::fs::write(path, &self.name);
    }
    pub fn begin_edit(&mut self) { self.input = self.name.clone(); self.open = true; }
    pub fn menu(&mut self) {
        // La tastiera virtuale viene richiesta solo mentre il campo nome è attivo.
        // Il flag evita di inviare la richiesta a ogni frame.
        if !self.keyboard_requested {
            #[cfg(target_os = "android")]
            miniquad::window::show_keyboard(true);
            self.keyboard_requested = true;
        }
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
            self.name = self.input.trim().to_string(); self.save();
            self.first_run = false;
            self.open = false;
            if self.keyboard_requested {
                #[cfg(target_os = "android")]
                miniquad::window::show_keyboard(false);
                self.keyboard_requested = false;
            }
        }
        if !self.first_run && button("ANNULLA", x + 264.0, y + 210.0, 210.0) {
            self.input = self.name.clone();
            self.open = false;
            if self.keyboard_requested {
                #[cfg(target_os = "android")]
                miniquad::window::show_keyboard(false);
                self.keyboard_requested = false;
            }
        }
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
}

impl Editor {
    pub fn open(slot: usize) -> Self {
        let t = std::fs::read_to_string(format!("maps/custom{slot}.map")).unwrap_or_default();
        let items = t.split(';').filter(|s| !s.is_empty()).map(String::from).collect();
        Editor { items, slot, tool: 0, base: 0, height: 4, material: 0, start: None }
    }

    fn save(&self) {
        let _ = std::fs::create_dir_all("maps");
        let _ = std::fs::write(format!("maps/custom{}.map", self.slot), self.items.join(";"));
    }

    /// Vista dall'alto. 0 = resta, 1 = esci, 2 = prova la mappa.
    pub fn frame(&mut self) -> u8 {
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
        self.height = (self.height + k(KeyCode::Up) as i32 - k(KeyCode::Down) as i32).clamp(1, 16);
        self.base = (self.base + k(KeyCode::PageUp) as i32 - k(KeyCode::PageDown) as i32).clamp(0, 12);
        if inside && is_mouse_button_pressed(MouseButton::Left) {
            if self.tool == 2 {
                self.items.push(format!("s {} {}", at.0, at.1));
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
        let tool = ["blocco", "rampa Z / surf", "spawn", "rampa X"][self.tool];
        let help = [format!("Slot: Custom {}", self.slot), format!("Strumento: {tool}"), format!("Materiale: {}", ["Cemento", "Legno", "Pietra", "Neon", "Oro", "Vetro", "Metallo", "Mattone", "Tecnico"][self.material]), format!("Base {} / altezza {}", self.base, self.height),
            "1 blocco  2 rampa Z  3 spawn  4 rampa X".into(), "Trascina per disegnare".into(), "Su/Giù altezza".into(), "PagSu/PagGiù base".into(), "M: cambia materiale".into(), "Destro: cancella · Z annulla".into()];
        for (i, line) in help.iter().enumerate() {
            draw_text(line, 12.0, 30.0 + i as f32 * 26.0, 22.0, WHITE);
        }
        panel(12.0, 270.0, 250.0, 260.0);
        if button("▰  Blocco", 22.0, 275.0, 220.0) { self.tool = 0; }
        if button("◢  Rampa Z", 22.0, 325.0, 220.0) { self.tool = 1; }
        if button("◎  Spawn", 22.0, 375.0, 220.0) { self.tool = 2; }
        if button("◣  Rampa X", 22.0, 425.0, 220.0) { self.tool = 3; }
        if button("Materiale  ↻", 22.0, 475.0, 220.0) { self.material = (self.material + 1) % 9; }
        if button("Cambia slot", 12.0, 525.0, 220.0) { *self = Self::open(self.slot % 4 + 1); }
        if button("Salva", 12.0, 575.0, 220.0) { self.save(); }
        if button("Salva e prova", 12.0, 625.0, 220.0) { self.save(); return 2; }
        button("Esci", 12.0, 670.0, 220.0) as u8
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
