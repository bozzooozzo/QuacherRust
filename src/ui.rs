use macroquad::prelude::*;
use crate::i18n::{LANGUAGES, set_language, tr, trf};
use std::cell::Cell;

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
    draw_rectangle(x + 7.0, y + 9.0, w, h, Color::new(0.0, 0.0, 0.0, 0.42));
    draw_rectangle(x, y, w, h, Color::new(0.018, 0.027, 0.05, 0.96));
    draw_rectangle(x + 1.0, y + 1.0, w - 2.0, 38.0, Color::new(0.08, 0.10, 0.15, 0.55));
    draw_rectangle(x, y, w, 3.0, ORANGE);
    draw_rectangle(x, y + 3.0, 3.0, h - 6.0, Color::new(0.95, 0.38, 0.10, 0.65));
    draw_rectangle_lines(x, y, w, h, 1.0, Color::new(0.95, 0.55, 0.22, 0.34));
    draw_line(x + 18.0, y + 44.0, x + w - 18.0, y + 44.0, 1.0, Color::new(0.75, 0.82, 0.95, 0.12));
}

thread_local!(static CLICKED: Cell<bool> = const { Cell::new(false) });
/// Vero se dall'ultima chiamata e' stato premuto un pulsante (per il suono del clic).
pub fn clicked() -> bool { CLICKED.with(|v| v.replace(false)) }

pub fn button(label: &str, x: f32, y: f32, w: f32) -> bool {
    let h = 48.0;
    let r = Rect::new(x, y, w, h);
    let index = NAV_INDEX.with(|v| { let n = v.get(); v.set(n + 1); n });
    NAV_COUNT.with(|v| v.set(v.get().max(index + 1)));
    let focused = PAD_NAV.with(Cell::get) && NAV_SELECTED.with(|v| v.get() == index);
    let mouse_over = r.contains(mouse_position().into());
    let over = mouse_over || focused;
    let press = mouse_over && is_mouse_button_pressed(MouseButton::Left)
        || focused && NAV_CONFIRM.with(|v| { let yes = v.get(); v.set(false); yes });
    if press { CLICKED.with(|v| v.set(true)); }
    let accent = if over { Color::new(1.0, 0.56, 0.20, 1.0) } else { ORANGE };
    let fill = if over { Color::new(0.17, 0.105, 0.075, 0.99) } else { Color::new(0.045, 0.062, 0.095, 0.98) };
    draw_rectangle(x + 3.0, y + 5.0, w, h, Color::new(0.0, 0.0, 0.0, 0.40));
    draw_rectangle(x, y, w, h, fill);
    draw_rectangle(x, y, 3.0, h, accent);
    draw_rectangle(x + 3.0, y, w - 3.0, 1.0, Color::new(1.0, 1.0, 1.0, if over { 0.22 } else { 0.08 }));
    if over {
        draw_rectangle(x + 3.0, y + h - 2.0, w - 3.0, 2.0, Color::new(1.0, 0.48, 0.14, 0.7));
        draw_circle(x + 17.0, y + h * 0.5, 3.0, accent);
    }
    let font_size = fit(label, if w < 115.0 { 21.0 } else { 23.0 }, w - if w < 115.0 { 10.0 } else { 36.0 }) as u16;
    let size = measure_text(label, None, font_size, 1.0);
    let tx = x + (w - size.width) * 0.5;
    draw_text(label, tx, y + 30.0, font_size as f32, if over { WHITE } else { Color::new(0.88, 0.91, 0.97, 1.0) });
    press
}



pub const ACTIONS: [&str; 6] = ["Avanti", "Indietro", "Sinistra", "Destra", "Salto", "Ultima arma"];
use KeyCode as K;
const KEYS: [KeyCode; 46] = [K::W, K::S, K::A, K::D, K::Space, K::Q, K::E, K::R, K::F, K::C, K::V, K::X, K::Z, K::B, K::G, K::H, K::I, K::J, K::K, K::L, K::M, K::N, K::O, K::P, K::T, K::U, K::Y,
    K::LeftShift, K::LeftControl, K::LeftAlt, K::Tab, K::Up, K::Down, K::Left, K::Right, K::Key0, K::Key9, K::RightShift, K::RightControl, K::CapsLock, K::Comma, K::Period, K::Slash, K::Semicolon, K::Apostrophe, K::Minus];
const COLORS: [(&str, Color); 5] = [("bianco", WHITE), ("verde", GREEN), ("rosso", RED), ("giallo", YELLOW), ("azzurro", SKYBLUE)];
const STYLES: [&str; 5] = ["croce", "punto", "cerchio", "croce + punto", "nessuno"];
const RETICLES: [&str; 3] = ["punto", "cerchio + punto", "croce"];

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
    pub sniper_toggle_aim: bool,
    pub vol_weapons: f32,
    pub vol_effects: f32,
    pub vol_signals: f32,
    pub vol_music: f32,
    pub ads_sens: f32,
    pub scope_sens: f32,
    pub ads_toggle: bool,
    pub ads_fov: f32,
    pub scope_fov: f32,
    reticle: [usize; 2], // forma, colore
    lang: usize,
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
        set_language(g(35, 0.0) as usize);
        let cross = [g(12, 0.0) as usize % 5, (g(13, 6.0) as usize).clamp(1, 20), (g(14, 4.0) as usize).min(15), g(15, 0.0) as usize % 5];
        Settings { sens: g(0, 3.0), auto_hop: g(1, 1.0) > 0.0, speed: g(2, 1.0) > 0.0, fov: g(3, 90.0), fullscreen: g(4, 0.0) > 0.0, volume: g(5, 0.3), pad_sens: g(16, 1.0).clamp(0.3, 3.0), pad_invert: g(17, 0.0) > 0.0, aim_mouse: g(18, 0.0) > 0.0, aim_pad: g(19, 1.0) > 0.0, aim_strength: g(20, 0.45).clamp(0.1, 1.0), fps: g(21, 0.0) as u32, sniper_toggle_aim: g(22, 0.0) > 0.0, vol_weapons: g(31, 1.0), vol_effects: g(32, 1.0), vol_signals: g(33, 1.0), vol_music: g(34, 0.7), ads_sens: g(24, 0.8).clamp(0.1, 2.0), scope_sens: g(25, 0.4).clamp(0.1, 2.0), ads_toggle: g(26, 0.0) > 0.0, ads_fov: g(27, 55.0).clamp(40.0, 75.0), scope_fov: g(28, 18.0).clamp(10.0, 35.0), reticle: [g(29, 0.0) as usize % 3, g(30, 2.0) as usize % 5], lang: g(35, 0.0) as usize % LANGUAGES.len(), keys, cross, waiting: None, tab: 0 }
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

    /// Reticolo mostrato mentre si mira con MP5K e M4.
    pub fn draw_reticle(&self, x: f32, y: f32) {
        let [style, color] = self.reticle;
        let col = COLORS[color].1;
        if style == 2 {
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                draw_line(x + dx * 3.0, y + dy * 3.0, x + dx * 11.0, y + dy * 11.0, 1.5, col);
            }
        }
        if style == 1 {
            draw_circle_lines(x, y, 12.0, 1.5, col);
        }
        draw_circle(x, y, 4.5, Color { a: 0.3, ..col });
        draw_circle(x, y, 2.2, col);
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
        s += &format!(" {} {}", self.fps, self.sniper_toggle_aim as u8);
        s += &format!(" {} {} {} {} {} {}", 0, /* posizione non piu' usata */ self.ads_sens, self.scope_sens, self.ads_toggle as u8, self.ads_fov, self.scope_fov);
        s += &format!(" {} {}", self.reticle[0], self.reticle[1]);
        s += &format!(" {} {} {} {}", self.vol_weapons, self.vol_effects, self.vol_signals, self.vol_music);
        s += &format!(" {}", self.lang);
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
        for (slot, (name, tab)) in [("Gioco", 0), ("Video", 1), ("Audio", 2), ("Tasti", 3), ("Mira", 7), ("Mirino", 4), ("Pad", 5), ("Stats", 6)].iter().enumerate() {
            if button(name, 60.0 + slot as f32 * 94.0, 60.0, 90.0) { self.tab = *tab; }
        }
        let row = |i: usize, label: String| {
            let y = 160.0 + i as f32 * 60.0;
            draw_text(&label, 60.0, y + 31.0, fit(&label, 26.0, 525.0), WHITE);
            button(" -", 600.0, y, 50.0) as i32 * -1 + button(" +", 660.0, y, 50.0) as i32
        };
        let on = |b| if b { "sì" } else { "no" };
        match self.tab {
            0 => {
                self.sens = (self.sens + row(0, trf("Sensibilità: {}", &[&format!("{:.2}", self.sens)])) as f32 * 0.25).clamp(0.25, 12.0);
                self.auto_hop ^= row(1, trf("Autohop: {}", &[&tr(on(self.auto_hop))])) != 0;
                self.speed ^= row(2, trf("Mostra velocità: {}", &[&tr(on(self.speed))])) != 0;
                self.aim_mouse ^= row(3, trf("Mira assistita mouse: {}", &[&tr(on(self.aim_mouse))])) != 0;
                let step = row(4, trf("Lingua: {}", &[LANGUAGES[self.lang]]));
                if step != 0 {
                    self.lang = (self.lang as i32 + step).rem_euclid(LANGUAGES.len() as i32) as usize;
                    set_language(self.lang);
                    self.save();
                }
                if button(&trf("Nome giocatore: {}", &[&profile.name]), 60.0, 468.0, 420.0) {
                    profile.begin_edit();
                }
            }
            1 => {
                self.fov = (self.fov + row(0, trf("Campo visivo: {}", &[&self.fov.to_string()])) as f32 * 5.0).clamp(60.0, 120.0);
                if row(1, trf("Schermo intero: {}", &[&tr(on(self.fullscreen))])) != 0 {
                    self.toggle_fullscreen();
                }
                // Preset comuni, dai portatili ai monitor ad alto refresh.
                // 0 disattiva il limite; il valore resta salvato in quacher.cfg.
                const CAPS: [u32; 13] = [30, 45, 60, 75, 90, 120, 144, 165, 180, 240, 300, 360, 0];
                let name = if self.fps == 0 { tr("illimitati").into_owned() } else { format!("{} FPS", self.fps) };
                let step = row(2, trf("Limite FPS: {}", &[&name]));
                if step != 0 {
                    let i = CAPS.iter().position(|&c| c == self.fps).unwrap_or(6) as i32;
                    self.fps = CAPS[(i + step).rem_euclid(CAPS.len() as i32) as usize];
                    self.save();
                }
            }
            2 => {
                let level = |i: usize, name: &str, v: &mut f32| {
                    let step = row(i, format!("{}: {:.0}%", tr(name), *v * 100.0));
                    *v = ((*v * 10.0 + step as f32).round() / 10.0).clamp(0.0, 1.0);
                };
                level(0, "Volume generale", &mut self.volume);
                level(1, "Armi", &mut self.vol_weapons);
                level(2, "Passi, salti, esplosioni", &mut self.vol_effects);
                level(3, "Colpi a segno e avvisi", &mut self.vol_signals);
                level(4, "Musica e ambiente", &mut self.vol_music);
            }
            3 => {
                // Clic su un'azione, poi premi il nuovo tasto.
                for i in 0..6 {
                    let name = if self.waiting == Some(i) { tr("premi un tasto...").into_owned() } else { format!("{:?}", self.keys[i]) };
                    if button(&format!("{}: {name}", tr(ACTIONS[i])), 60.0, 140.0 + i as f32 * 56.0, 440.0) {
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
                self.pad_sens = (self.pad_sens + row(0, trf("Sensibilità stick: {}", &[&format!("{:.1}", self.pad_sens)])) as f32 * 0.1).clamp(0.3, 3.0);
                self.pad_invert ^= row(1, trf("Inverti asse verticale: {}", &[&tr(on(self.pad_invert))])) != 0;
                self.aim_pad ^= row(2, trf("Mira assistita controller: {}", &[&tr(on(self.aim_pad))])) != 0;
                self.aim_strength = (self.aim_strength + row(3, trf("Intensità mira: {}%", &[&format!("{:.0}", self.aim_strength * 100.0)])) as f32 * 0.05).clamp(0.1, 1.0);
                draw_text("MOVIMENTO · Stick sinistro", 60.0, 450.0, 20.0, GOLD);
                draw_text("MIRA · Stick destro  FUOCO · RT", 60.0, 480.0, 20.0, GOLD);
                draw_text("SALTO · A / X", 60.0, 510.0, 20.0, GOLD);
            }
            6 => {
                let stats = Stats::load();
                draw_text("STATISTICHE GENERALI", 60.0, 165.0, 30.0, GOLD);
                draw_text(&trf("Ore giocate: {}", &[&format!("{:.2}", stats.seconds / 3600.0)]), 60.0, 225.0, 28.0, WHITE);
                draw_text(&trf("Eliminazioni: {}     Morti: {}", &[&stats.kills.to_string(), &stats.deaths.to_string()]), 60.0, 275.0, 28.0, WHITE);
                let hs = if stats.kills > 0 { stats.headshots as f32 * 100.0 / stats.kills as f32 } else { 0.0 };
                draw_text(&trf("Headshot: {} ({}%)", &[&stats.headshots.to_string(), &format!("{hs:.1}")]), 60.0, 325.0, 28.0, WHITE);
                draw_text(&trf("Colpi sparati: {}", &[&stats.shots.to_string()]), 60.0, 375.0, 28.0, WHITE);
                draw_text("Statistiche salvate in locale", 60.0, 430.0, 20.0, LIGHTGRAY);
            }
            7 => {
                let hold = |t| if t { "premi e ripremi" } else { "tieni premuto" };
                self.ads_sens = (self.ads_sens + row(0, trf("Sensibilità con mirino: {}%", &[&format!("{:.0}", self.ads_sens * 100.0)])) as f32 * 0.05).clamp(0.1, 2.0);
                self.scope_sens = (self.scope_sens + row(1, trf("Sensibilità cecchino: {}%", &[&format!("{:.0}", self.scope_sens * 100.0)])) as f32 * 0.05).clamp(0.1, 2.0);
                self.ads_toggle ^= row(2, trf("Mirino MP5K/M4: {}", &[&tr(hold(self.ads_toggle))])) != 0;
                self.sniper_toggle_aim ^= row(3, trf("Cannocchiale: {}", &[&tr(hold(self.sniper_toggle_aim))])) != 0;
                self.ads_fov = (self.ads_fov - row(4, trf("Zoom mirino: {}x", &[&format!("{:.1}", 90.0 / self.ads_fov)])) as f32 * 5.0).clamp(40.0, 75.0);
                self.scope_fov = (self.scope_fov - row(5, trf("Zoom cecchino: {}x", &[&format!("{:.1}", 90.0 / self.scope_fov)])) as f32 * 2.0).clamp(10.0, 34.0);
            }
            _ => {
                let [st, size, gap, col] = self.cross;
                self.cross[0] = (st as i32 + row(0, trf("Senza mira: {}", &[&tr(STYLES[st])]))).rem_euclid(5) as usize;
                self.cross[1] = (size as i32 + row(1, trf("Dimensione: {}", &[&size.to_string()]))).clamp(1, 20) as usize;
                self.cross[2] = (gap as i32 + row(2, trf("Spazio: {}", &[&gap.to_string()]))).clamp(0, 15) as usize;
                self.cross[3] = (col as i32 + row(3, trf("Colore: {}", &[&tr(COLORS[col].0)]))).rem_euclid(5) as usize;
                let [shape, tint] = self.reticle;
                self.reticle[0] = (shape as i32 + row(4, trf("Con mirino: {}", &[&tr(RETICLES[shape])]))).rem_euclid(3) as usize;
                self.reticle[1] = (tint as i32 + row(5, trf("Colore con mirino: {}", &[&tr(COLORS[tint].0)]))).rem_euclid(5) as usize;
                panel(722.0, 190.0, 90.0, 100.0);
                self.crosshair(767.0, 240.0);
                panel(722.0, 408.0, 90.0, 90.0);
                self.draw_reticle(767.0, 453.0);
            }
        }
        let back = button("Indietro", 60.0, 560.0, 200.0);
        if back {
            self.save();
        }
        back
    }
}

/// Simboli del killfeed.
#[derive(Clone, Copy)]
pub enum KillIcon { Headshot, Airshot, Noscope }

impl KillIcon {
    pub fn width(self) -> f32 {
        match self { KillIcon::Headshot => 20.0, KillIcon::Airshot => 38.0, KillIcon::Noscope => 22.0 }
    }

    /// `x` bordo sinistro, `cy` centro verticale; alto circa 22 pixel.
    pub fn draw(self, x: f32, cy: f32) {
        let cx = x + self.width() * 0.5;
        let hole = Color::new(0.02, 0.03, 0.05, 1.0);
        let line = |a: (f32, f32), b: (f32, f32), t: f32, c: Color| draw_line(cx + a.0, cy + a.1, cx + b.0, cy + b.1, t, c);
        match self {
            // Cranio con una crepa e un pezzo staccato.
            KillIcon::Headshot => {
                let bone = Color::new(0.93, 0.91, 0.84, 1.0);
                draw_circle(cx, cy - 2.0, 9.0, bone);
                draw_rectangle(cx - 5.0, cy + 4.0, 10.0, 7.0, bone);
                draw_circle(cx - 3.8, cy, 2.6, hole);
                draw_circle(cx + 3.8, cy, 2.6, hole);
                draw_triangle(vec2(cx, cy + 2.0), vec2(cx - 1.6, cy + 5.0), vec2(cx + 1.6, cy + 5.0), hole);
                for dx in [-2.5, 0.0, 2.5] { line((dx, 7.0), (dx, 11.0), 1.0, hole); }
                for (a, b) in [((2.0, -11.0), (-0.5, -7.0)), ((-0.5, -7.0), (2.5, -5.0)), ((2.5, -5.0), (0.5, -2.0)), ((2.5, -5.0), (7.0, -5.5))] {
                    line(a, b, 1.6, hole);
                }
                draw_triangle(vec2(cx + 7.0, cy - 12.0), vec2(cx + 11.0, cy - 11.0), vec2(cx + 9.0, cy - 7.0), bone);
            }
            // Due ali spiegate.
            KillIcon::Airshot => {
                let white = Color::new(0.92, 0.96, 1.0, 1.0);
                for side in [-1.0f32, 1.0] {
                    let p = |px: f32, py: f32| vec2(cx + side * px, cy + py);
                    for (tip, low) in [((19.0, -9.0), (14.0, -2.0)), ((16.0, -3.0), (11.0, 3.0)), ((12.0, 2.0), (7.0, 7.0))] {
                        draw_triangle(p(1.5, -3.0), p(tip.0, tip.1), p(low.0, low.1), white);
                        draw_triangle(p(1.5, -3.0), p(low.0, low.1), p(1.5, 3.0), white);
                    }
                }
                draw_circle(cx, cy, 2.5, SKYBLUE);
            }
            // Mirino barrato da una X: ucciso senza usarlo.
            KillIcon::Noscope => {
                draw_circle_lines(cx, cy, 8.0, 1.6, WHITE);
                for (a, b) in [((-11.0, 0.0), (-4.0, 0.0)), ((4.0, 0.0), (11.0, 0.0)), ((0.0, -11.0), (0.0, -4.0)), ((0.0, 4.0), (0.0, 11.0))] {
                    line(a, b, 1.4, WHITE);
                }
                let red = Color::new(1.0, 0.18, 0.14, 1.0);
                line((-8.0, -8.0), (8.0, 8.0), 2.8, red);
                line((-8.0, 8.0), (8.0, -8.0), 2.8, red);
            }
        }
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
                trf("CGNAT: da internet non sei raggiungibile, usa Tailscale. In LAN: {}", &[&lan.to_string()])
            }
            Ok(ip) => trf("Internet: {}   Stessa rete: {}", &[&ip.to_string(), &lan.to_string()]),
            Err(_) => trf("Porta NON aperta: usa Tailscale o inoltra UDP {}. In LAN: {}", &[&port.to_string(), &lan.to_string()]),
        };
        let _ = tx.send(msg);
    });
    rx
}

// ====================== Arsenale e fine round: elementi grafici ======================

/// Portata relativa di ogni arma (0..1), nell'ordine di WEAPONS.
const RANGE_VALUE: [f32; 12] = [0.05, 0.20, 0.25, 0.50, 0.55, 0.55, 0.70, 0.35, 0.50, 1.00, 0.30, 0.60];
const RANGE_LABEL: [&str; 12] = ["MISCHIA", "CORTA", "CORTA", "MEDIA", "MEDIA", "MEDIA", "MEDIA", "CORTA", "MEDIA", "LUNGA", "CORTA", "MEDIA"];

fn class_color(id: usize) -> Color {
    match RANGE_LABEL.get(id).copied().unwrap_or("MEDIA") {
        "MISCHIA" => Color::new(0.65, 0.68, 0.74, 1.0),
        "CORTA" => Color::new(1.0, 0.55, 0.12, 1.0),
        "LUNGA" => Color::new(0.35, 0.9, 0.55, 1.0),
        _ => Color::new(0.35, 0.65, 1.0, 1.0),
    }
}

/// Silhouette dell'arma, disegnata in un riquadro largo `w` e alto circa 0,4 w.
pub fn weapon_icon(id: usize, x: f32, y: f32, w: f32, color: Color) {
    let s = w / 100.0;
    let dark = Color::new(color.r * 0.55, color.g * 0.55, color.b * 0.55, color.a);
    let r = |dx: f32, dy: f32, dw: f32, dh: f32, c: Color| draw_rectangle(x + dx * s, y + dy * s, dw * s, dh * s, c);
    let l = |x1: f32, y1: f32, x2: f32, y2: f32, t: f32, c: Color| draw_line(x + x1 * s, y + y1 * s, x + x2 * s, y + y2 * s, t * s, c);
    match id {
        0 => { l(8.0, 36.0, 66.0, 10.0, 4.0, color); l(58.0, 6.0, 92.0, 16.0, 5.0, color); r(60.0, 14.0, 10.0, 4.0, dark); }
        1 => { r(28.0, 12.0, 68.0, 5.0, color); r(28.0, 19.0, 50.0, 4.0, dark); r(18.0, 11.0, 16.0, 13.0, color); l(0.0, 26.0, 20.0, 16.0, 8.0, dark); r(50.0, 20.0, 14.0, 6.0, color); }
        2 => { r(30.0, 9.0, 66.0, 4.0, color); r(30.0, 15.0, 66.0, 4.0, color); r(16.0, 9.0, 20.0, 13.0, color); l(0.0, 27.0, 18.0, 16.0, 8.0, dark); r(30.0, 22.0, 8.0, 3.0, dark); }
        3 => { r(18.0, 10.0, 52.0, 14.0, color); r(70.0, 13.0, 26.0, 5.0, color); r(36.0, 24.0, 10.0, 12.0, dark); r(24.0, 24.0, 8.0, 12.0, color); r(92.0, 11.0, 4.0, 9.0, dark); }
        4 => { r(50.0, 7.0, 46.0, 3.0, color); r(50.0, 12.0, 46.0, 3.0, color); r(50.0, 17.0, 46.0, 3.0, color); draw_circle(x + 38.0 * s, y + 18.0 * s, 12.0 * s, dark); r(12.0, 14.0, 26.0, 10.0, color); r(22.0, 24.0, 8.0, 12.0, color); }
        5 => { draw_circle(x + 44.0 * s, y + 20.0 * s, 14.0 * s, dark); r(50.0, 13.0, 46.0, 9.0, color); r(26.0, 14.0, 12.0, 12.0, color); l(0.0, 28.0, 22.0, 18.0, 8.0, dark); r(40.0, 30.0, 8.0, 10.0, color); }
        6 => { r(6.0, 10.0, 80.0, 15.0, color); draw_triangle(vec2(x + 86.0 * s, y + 10.0 * s), vec2(x + 86.0 * s, y + 25.0 * s), vec2(x + 100.0 * s, y + 17.5 * s), color); r(34.0, 25.0, 8.0, 12.0, dark); r(20.0, 5.0, 6.0, 5.0, dark); r(60.0, 6.0, 5.0, 4.0, dark); }
        7 => { r(12.0, 13.0, 42.0, 13.0, color); r(54.0, 9.0, 42.0, 3.0, color); r(54.0, 24.0, 42.0, 3.0, color); for (a, b) in [(58.0, 16.0), (66.0, 10.0), (74.0, 22.0), (82.0, 12.0), (90.0, 20.0)].windows(2).map(|p| (p[0], p[1])) { l(a.0, a.1, b.0, b.1, 1.6, Color::new(0.45, 0.85, 1.0, color.a)); } r(24.0, 26.0, 8.0, 11.0, dark); }
        8 => { draw_circle(x + 30.0 * s, y + 20.0 * s, 13.0 * s, color); r(40.0, 14.0, 52.0, 11.0, color); draw_circle_lines(x + 70.0 * s, y + 19.5 * s, 9.0 * s, 2.5 * s, dark); l(18.0, 8.0, 30.0, 0.0, 3.0, dark); r(22.0, 32.0, 8.0, 8.0, dark); }
        9 => { r(30.0, 17.0, 66.0, 3.0, color); r(0.0, 15.0, 30.0, 10.0, dark); r(30.0, 14.0, 22.0, 9.0, color); r(34.0, 6.0, 30.0, 6.0, color); r(38.0, 11.0, 3.0, 4.0, dark); r(56.0, 11.0, 3.0, 4.0, dark); r(40.0, 23.0, 8.0, 9.0, dark); l(70.0, 20.0, 64.0, 34.0, 1.5, dark); l(74.0, 20.0, 80.0, 34.0, 1.5, dark); }
        10 => { r(16.0, 12.0, 56.0, 11.0, color); r(72.0, 15.0, 18.0, 4.0, color); l(46.0, 23.0, 52.0, 38.0, 8.0, dark); r(24.0, 23.0, 8.0, 14.0, color); l(0.0, 18.0, 16.0, 16.0, 6.0, dark); r(28.0, 8.0, 18.0, 4.0, dark); }
        _ => { r(30.0, 12.0, 42.0, 11.0, color); r(72.0, 13.0, 26.0, 8.0, dark); r(0.0, 13.0, 30.0, 10.0, dark); r(34.0, 8.0, 28.0, 4.0, color); l(52.0, 23.0, 56.0, 38.0, 7.0, dark); r(26.0, 23.0, 8.0, 13.0, color); r(94.0, 14.0, 6.0, 5.0, color); }
    }
}

/// Barre di statistica DANNO / CADENZA / PORTATA, alte 7 px, sovrapposte.
pub fn weapon_bars(id: usize, x: f32, y: f32, w: f32) {
    let info = crate::game::WEAPONS.get(id).copied().unwrap_or(crate::game::WEAPONS[0]);
    let per_shot = (info.2 * info.3 as i32) as f32;
    let values = [
        ("DANNO", if id == 9 { 1.0 } else { (per_shot / 80.0).clamp(0.06, 1.0) }),
        ("CADENZA", (1.0 / info.1.max(0.05) / 9.0).clamp(0.06, 1.0)),
        ("PORTATA", RANGE_VALUE.get(id).copied().unwrap_or(0.5)),
    ];
    for (i, (label, v)) in values.iter().enumerate() {
        let by = y + i as f32 * 15.0;
        draw_text(label, x, by + 6.0, 12.0, Color::new(0.66, 0.7, 0.8, 1.0));
        let bx = x + 58.0;
        draw_rectangle(bx, by, w - 58.0, 6.0, Color::new(1.0, 1.0, 1.0, 0.1));
        draw_rectangle(bx, by, (w - 58.0) * v, 6.0, class_color(id));
    }
}

/// Barre compatte (D = danno, C = cadenza, P = portata) per le schede strette.
fn weapon_bars_compact(id: usize, x: f32, y: f32, w: f32) {
    let info = crate::game::WEAPONS.get(id).copied().unwrap_or(crate::game::WEAPONS[0]);
    let per_shot = (info.2 * info.3 as i32) as f32;
    let values = [
        ("D", if id == 9 { 1.0 } else { (per_shot / 80.0).clamp(0.06, 1.0) }),
        ("C", (1.0 / info.1.max(0.05) / 9.0).clamp(0.06, 1.0)),
        ("P", RANGE_VALUE.get(id).copied().unwrap_or(0.5)),
    ];
    for (i, (label, v)) in values.iter().enumerate() {
        let by = y + i as f32 * 15.0;
        draw_text(label, x, by + 7.0, 13.0, Color::new(0.66, 0.7, 0.8, 1.0));
        draw_rectangle(x + 13.0, by, w - 13.0, 6.0, Color::new(1.0, 1.0, 1.0, 0.1));
        draw_rectangle(x + 13.0, by, (w - 13.0) * v, 6.0, class_color(id));
    }
}

/// Scheda arma nella griglia dell'Arsenale.
pub fn weapon_card(id: usize, r: Rect, allowed: bool, equipped: bool, active: bool, hovered: bool, note: &str) {
    let fill = if !allowed { Color::new(0.025, 0.03, 0.045, 0.98) }
        else if active { Color::new(0.30, 0.19, 0.05, 0.98) }
        else if equipped { Color::new(0.09, 0.2, 0.17, 0.98) }
        else if hovered { Color::new(0.15, 0.19, 0.28, 0.98) }
        else { Color::new(0.06, 0.08, 0.13, 0.98) };
    draw_rectangle(r.x + 3.0, r.y + 4.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(r.x, r.y, r.w, r.h, fill);
    draw_rectangle(r.x, r.y, r.w, 1.0, Color::new(1.0, 1.0, 1.0, if hovered { 0.28 } else { 0.1 }));
    let accent = if allowed { class_color(id) } else { Color::new(0.3, 0.3, 0.34, 1.0) };
    draw_rectangle(r.x, r.y, 5.0, r.h, accent);
    if active || (hovered && allowed) {
        draw_rectangle_lines(r.x, r.y, r.w, r.h, if active { 2.5 } else { 1.5 }, if active { GOLD } else { Color::new(1.0, 1.0, 1.0, 0.5) });
    }
    let tint = if !allowed { Color::new(0.35, 0.36, 0.4, 1.0) } else if equipped { GOLD } else { Color::new(0.9, 0.92, 0.97, 1.0) };
    weapon_icon(id, r.x + 12.0, r.y + (r.h - 30.0) * 0.5, 76.0, tint);
    let info = crate::game::WEAPONS[id];
    let name_size = if info.0.chars().count() > 12 { 17.0 } else { 20.0 };
    draw_text(info.0, r.x + 98.0, r.y + 25.0, name_size, if allowed { WHITE } else { GRAY });
    draw_text(RANGE_LABEL.get(id).copied().unwrap_or(""), r.x + 98.0, r.y + 41.0, 13.0, accent);
    if r.h >= 62.0 {
        draw_text(note, r.x + 98.0, r.y + r.h - 10.0, 12.0, if equipped { GREEN } else { Color::new(0.5, 0.55, 0.65, 1.0) });
    }
    if allowed { weapon_bars_compact(id, r.x + r.w - 88.0, r.y + 12.0, 78.0); }
}

/// Cornice di uno slot dell'arsenale con numero e tasto rapido.
pub fn slot_frame(x: f32, y: f32, w: f32, h: f32, slot: usize, selected: bool, drop_hint: bool) {
    draw_rectangle(x + 3.0, y + 4.0, w, h, Color::new(0.0, 0.0, 0.0, 0.35));
    let fill = if drop_hint { Color::new(0.33, 0.2, 0.04, 0.98) } else if selected { Color::new(0.24, 0.15, 0.04, 0.98) } else { Color::new(0.06, 0.08, 0.13, 0.98) };
    draw_rectangle(x, y, w, h, fill);
    draw_rectangle(x, y, 52.0, h, if selected || drop_hint { Color::new(1.0, 0.55, 0.12, 0.95) } else { Color::new(0.14, 0.17, 0.25, 1.0) });
    draw_text(&format!("{}", slot + 1), x + 16.0, y + h * 0.5 + 14.0, 44.0, if selected || drop_hint { BLACK } else { Color::new(0.75, 0.8, 0.9, 1.0) });
    draw_text("TASTO", x + 8.0, y + 16.0, 11.0, if selected || drop_hint { Color::new(0.0, 0.0, 0.0, 0.6) } else { Color::new(0.5, 0.55, 0.65, 1.0) });
    draw_rectangle_lines(x, y, w, h, if selected || drop_hint { 2.5 } else { 1.0 }, if selected || drop_hint { GOLD } else { Color::new(0.4, 0.45, 0.55, 0.7) });
}

/// Anteprima dell'arma trascinata, attaccata al cursore.
pub fn drag_ghost(id: usize, mx: f32, my: f32) {
    let w = 230.0;
    let (x, y) = (mx + 14.0, my + 10.0);
    draw_rectangle(x + 4.0, y + 5.0, w, 54.0, Color::new(0.0, 0.0, 0.0, 0.45));
    draw_rectangle(x, y, w, 54.0, Color::new(0.95, 0.42, 0.08, 0.97));
    weapon_icon(id, x + 10.0, y + 9.0, 70.0, BLACK);
    draw_text(crate::game::WEAPONS[id].0, x + 92.0, y + 25.0, 22.0, BLACK);
    draw_text("RILASCIA SU UNO SLOT", x + 92.0, y + 43.0, 12.0, Color::new(0.0, 0.0, 0.0, 0.65));
}

pub struct ScoreRow {
    pub name: String,
    pub frags: i64,
    pub kills: i64,
    pub deaths: i64,
    pub headshots: i64,
    pub me: bool,
}

/// Podio dei primi tre e tabella completa di fine partita.
pub fn end_scoreboard(rows: &[ScoreRow], y: f32, alpha: f32) {
    let w = screen_width();
    let a = alpha.clamp(0.0, 1.0);
    let metal = [Color::new(1.0, 0.76, 0.2, a), Color::new(0.78, 0.82, 0.9, a), Color::new(0.82, 0.52, 0.28, a)];
    // podio: secondo a sinistra, primo al centro, terzo a destra
    let px = (w * 0.5 - 570.0).max(30.0);
    let base = y + 330.0;
    for (slot, rank) in [(0usize, 1usize), (1, 0), (2, 2)] {
        let Some(row) = rows.get(rank) else { continue };
        let bw = 140.0;
        let bh = [150.0, 215.0, 105.0][slot];
        let bx = px + slot as f32 * (bw + 14.0);
        draw_rectangle(bx + 4.0, base - bh + 5.0, bw, bh, Color::new(0.0, 0.0, 0.0, 0.4 * a));
        draw_rectangle(bx, base - bh, bw, bh, Color::new(0.07, 0.09, 0.14, 0.97 * a));
        draw_rectangle(bx, base - bh, bw, 6.0, metal[rank]);
        draw_text(&format!("{}", rank + 1), bx + bw * 0.5 - 18.0, base - bh + 70.0, 70.0, Color { a: 0.9 * a, ..metal[rank] });
        let name: String = row.name.chars().take(11).collect();
        let size = measure_text(&name, None, 22, 1.0);
        draw_text(&name, bx + (bw - size.width) * 0.5, base - bh - 28.0, 22.0, if row.me { Color::new(1.0, 0.78, 0.2, a) } else { Color::new(1.0, 1.0, 1.0, a) });
        let line = trf("{} KILL", &[&row.frags.to_string()]);
        let size = measure_text(&line, None, 17, 1.0);
        draw_text(&line, bx + (bw - size.width) * 0.5, base - bh - 8.0, 17.0, Color::new(0.75, 0.8, 0.9, a));
    }
    draw_rectangle(px - 10.0, base, 3.0 * 154.0 + 6.0, 4.0, Color::new(1.0, 0.55, 0.1, a));
    // tabella
    let tx = w * 0.5 + 10.0;
    let tw = (w * 0.5 - 50.0).min(560.0);
    let shown = rows.len().min(10);
    panel(tx, y, tw, 62.0 + shown as f32 * 34.0);
    let cols = [tx + tw - 230.0, tx + tw - 160.0, tx + tw - 90.0, tx + tw - 36.0];
    for (label, cx) in ["KILL", "MORTI", "HS", "K/D"].iter().zip(cols) {
        draw_text(label, cx, y + 38.0, 15.0, Color::new(1.0, 0.6, 0.15, a));
    }
    draw_text("GIOCATORE", tx + 54.0, y + 38.0, 15.0, Color::new(1.0, 0.6, 0.15, a));
    for (i, row) in rows.iter().take(shown).enumerate() {
        let ry = y + 52.0 + i as f32 * 34.0;
        if row.me {
            draw_rectangle(tx + 6.0, ry, tw - 12.0, 30.0, Color::new(0.45, 0.28, 0.05, 0.75 * a));
        } else if i % 2 == 0 {
            draw_rectangle(tx + 6.0, ry, tw - 12.0, 30.0, Color::new(1.0, 1.0, 1.0, 0.04 * a));
        }
        let c = if row.me { Color::new(1.0, 0.82, 0.3, a) } else { Color::new(0.92, 0.94, 0.98, a) };
        draw_text(&format!("{}", i + 1), tx + 18.0, ry + 22.0, 22.0, Color::new(0.6, 0.65, 0.75, a));
        let name: String = row.name.chars().take(16).collect();
        draw_text(&name, tx + 54.0, ry + 22.0, 22.0, c);
        let kd = if row.deaths == 0 { row.kills as f32 } else { row.kills as f32 / row.deaths as f32 };
        for (text, cx) in [row.kills.to_string(), row.deaths.to_string(), row.headshots.to_string(), format!("{kd:.1}")].iter().zip(cols) {
            draw_text(text, cx, ry + 22.0, 22.0, c);
        }
    }
}

/// Barra con il conto alla rovescia verso la votazione.
pub fn end_countdown(left: f32, total: f32) {
    let (w, h) = (screen_width(), screen_height());
    let bw = 460.0;
    let x = (w - bw) * 0.5;
    let y = h - 86.0;
    let text = trf("VOTAZIONE MAPPA TRA {}", &[&(left.ceil() as i32).to_string()]);
    let size = measure_text(&text, None, 26, 1.0);
    draw_text(&text, (w - size.width) * 0.5, y - 12.0, 26.0, WHITE);
    draw_rectangle(x, y, bw, 8.0, Color::new(1.0, 1.0, 1.0, 0.12));
    draw_rectangle(x, y, bw * (1.0 - left / total).clamp(0.0, 1.0), 8.0, Color::new(1.0, 0.55, 0.12, 1.0));
}

pub fn category_color(name: &str) -> Color {
    match name {
        "Arena" => Color::new(1.0, 0.55, 0.12, 1.0),
        "Competitiva" => Color::new(1.0, 0.3, 0.28, 1.0),
        "Surf" => Color::new(0.3, 0.85, 1.0, 1.0),
        "Sandbox" => Color::new(0.45, 0.9, 0.45, 1.0),
        "CQB" => Color::new(1.0, 0.8, 0.2, 1.0),
        _ => Color::new(0.75, 0.55, 1.0, 1.0),
    }
}

type Thumb = (Vec<[f32; 5]>, Vec<[f32; 3]>);
thread_local!(static THUMBS: std::cell::RefCell<std::collections::HashMap<String, Thumb>> = std::cell::RefCell::new(std::collections::HashMap::new()));

/// Mini mappa vista dall'alto, calcolata una volta sola per mappa.
fn thumb(name: &str, text: &str) -> Thumb {
    THUMBS.with(|cache| {
        if let Some(t) = cache.borrow().get(name) { return t.clone(); }
        let (brushes, spawns, pads) = crate::maps::parse(text);
        let extent = |b: &crate::physics::Brush| (b.max.x - b.min.x).max(b.max.z - b.min.z);
        let biggest = brushes.iter().map(extent).fold(0.0f32, f32::max);
        let inner: Vec<&crate::physics::Brush> = brushes.iter().filter(|b| extent(b) < biggest * 0.5).collect();
        let basis: Vec<&crate::physics::Brush> = if inner.is_empty() { brushes.iter().collect() } else { inner };
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for b in &basis {
            lo = (lo.0.min(b.min.x), lo.1.min(b.min.z));
            hi = (hi.0.max(b.max.x), hi.1.max(b.max.z));
        }
        for s in &spawns { lo = (lo.0.min(s.x), lo.1.min(s.z)); hi = (hi.0.max(s.x), hi.1.max(s.z)); }
        if lo.0 > hi.0 { lo = (-1.0, -1.0); hi = (1.0, 1.0); }
        let (mx, mz) = ((hi.0 - lo.0) * 0.08 + 1.0, (hi.1 - lo.1) * 0.08 + 1.0);
        lo = (lo.0 - mx, lo.1 - mz);
        hi = (hi.0 + mx, hi.1 + mz);
        let (ex, ez) = ((hi.0 - lo.0).max(1.0), (hi.1 - lo.1).max(1.0));
        let norm = |x: f32, z: f32| ((x - lo.0) / ex, (z - lo.1) / ez);
        let mut rects: Vec<[f32; 5]> = brushes.iter().filter_map(|b| {
            let (x0, z0) = norm(b.min.x, b.min.z);
            let (x1, z1) = norm(b.max.x, b.max.z);
            let (x0, z0, x1, z1) = (x0.clamp(0.0, 1.0), z0.clamp(0.0, 1.0), x1.clamp(0.0, 1.0), z1.clamp(0.0, 1.0));
            (x1 > x0 && z1 > z0).then_some([x0, z0, x1, z1, if b.ramp { -1.0 } else { (b.max.y / 256.0).clamp(0.0, 1.0) }])
        }).collect();
        rects.sort_by(|a, b| a[4].total_cmp(&b[4]));
        let mut dots: Vec<[f32; 3]> = spawns.iter().map(|s| { let (x, z) = norm(s.x, s.z); [x, z, 0.0] }).collect();
        dots.extend(pads.iter().map(|(p, _)| { let (x, z) = norm(p.x, p.z); [x, z, 1.0] }));
        let t = (rects, dots);
        cache.borrow_mut().insert(name.to_string(), t.clone());
        t
    })
}

fn draw_thumb(name: &str, text: &str, x: f32, y: f32, w: f32, h: f32) {
    let (rects, dots) = thumb(name, text);
    draw_rectangle(x, y, w, h, Color::new(0.02, 0.03, 0.05, 1.0));
    let side = (w.min(h) - 8.0).max(10.0);
    let (ox, oy) = (x + (w - side) * 0.5, y + (h - side) * 0.5);
    for r in &rects {
        let (rx, ry, rw, rh) = (ox + r[0] * side, oy + r[1] * side, ((r[2] - r[0]) * side).max(1.0), ((r[3] - r[1]) * side).max(1.0));
        let col = if r[4] < 0.0 { Color::new(0.25, 0.6, 1.0, 1.0) } else { let t = r[4]; Color::new(0.12 + 0.75 * t, 0.14 + 0.45 * t, 0.2 + 0.1 * t, 1.0) };
        draw_rectangle(rx, ry, rw, rh, col);
    }
    for d in &dots {
        draw_circle(ox + d[0] * side, oy + d[1] * side, 2.2, if d[2] > 0.5 { SKYBLUE } else { GREEN });
    }
}

pub fn vote_header(category: Option<&str>) {
    draw_text("VOTA LA PROSSIMA MAPPA", 30.0, 64.0, 44.0, GOLD);
    let sub = match category { Some(c) => trf("Categoria: {}", &[&tr(c)]), None => "Scegli una categoria".to_string() };
    draw_text(&sub, 32.0, 96.0, 22.0, LIGHTGRAY);
    draw_rectangle(30.0, 108.0, 120.0, 3.0, ORANGE);
}

pub fn category_grid(names: &[String], counts: &[usize], y: f32) -> Option<usize> {
    let w = ((screen_width() - 60.0 - 28.0) / 3.0).clamp(200.0, 380.0);
    let mut chosen = None;
    for (i, name) in names.iter().enumerate() {
        let (x, cy) = (30.0 + (i % 3) as f32 * (w + 14.0), y + (i / 3) as f32 * 118.0);
        let r = Rect::new(x, cy, w, 104.0);
        let over = r.contains(mouse_position().into());
        let col = category_color(name);
        draw_rectangle(x + 3.0, cy + 4.0, w, 104.0, Color::new(0.0, 0.0, 0.0, 0.4));
        draw_rectangle(x, cy, w, 104.0, if over { Color::new(0.16, 0.2, 0.3, 0.98) } else { Color::new(0.06, 0.08, 0.13, 0.98) });
        draw_rectangle(x, cy, 8.0, 104.0, col);
        draw_text(&tr(name).to_uppercase(), x + 26.0, cy + 48.0, 32.0, WHITE);
        draw_text(&trf("{} mappe", &[&counts.get(i).copied().unwrap_or(0).to_string()]), x + 26.0, cy + 78.0, 18.0, Color::new(0.7, 0.75, 0.85, 1.0));
        draw_text(">", x + w - 36.0, cy + 62.0, 36.0, if over { col } else { Color::new(0.4, 0.45, 0.55, 1.0) });
        if over && is_mouse_button_pressed(MouseButton::Left) { chosen = Some(i); }
    }
    chosen
}

pub fn map_grid(entries: &[(String, String)], y: f32) -> Option<usize> {
    let cols = ((screen_width() - 40.0) / 250.0).floor().clamp(3.0, 5.0) as usize;
    let w = (screen_width() - 60.0 - (cols as f32 - 1.0) * 14.0) / cols as f32;
    let h = 124.0;
    let mut chosen = None;
    for (i, (name, text)) in entries.iter().enumerate() {
        let (x, cy) = (30.0 + (i % cols) as f32 * (w + 14.0), y + (i / cols) as f32 * (h + 12.0));
        let r = Rect::new(x, cy, w, h);
        let over = r.contains(mouse_position().into());
        draw_rectangle(x + 3.0, cy + 4.0, w, h, Color::new(0.0, 0.0, 0.0, 0.4));
        draw_rectangle(x, cy, w, h, if over { Color::new(0.16, 0.2, 0.3, 0.98) } else { Color::new(0.06, 0.08, 0.13, 0.98) });
        draw_thumb(name, text, x + 6.0, cy + 6.0, w - 12.0, h - 50.0);
        let cat = crate::maps::category(name);
        draw_rectangle(x, cy + h - 40.0, w, 40.0, Color::new(0.0, 0.0, 0.0, 0.35));
        draw_rectangle(x, cy + h - 40.0, 5.0, 40.0, category_color(cat));
        let label: String = name.chars().take(((w - 24.0) / 10.0) as usize).collect();
        draw_text(&label, x + 14.0, cy + h - 22.0, 22.0, WHITE);
        draw_text(&tr(cat).to_uppercase(), x + 14.0, cy + h - 7.0, 12.0, category_color(cat));
        if over { draw_rectangle_lines(x, cy, w, h, 2.5, GOLD); }
        if over && is_mouse_button_pressed(MouseButton::Left) { chosen = Some(i); }
    }
    chosen
}

// ====================== Font dell'interfaccia ======================
thread_local!(static FONTS: std::cell::RefCell<Option<(Font, Font)>> = const { std::cell::RefCell::new(None) });
thread_local!(static WIDE: std::cell::RefCell<Option<(Font, Font)>> = const { std::cell::RefCell::new(None) });

/// Rajdhani (SIL OFL) incluso nell'eseguibile. Per cambiare carattere basta mettere
/// assets/fonts/ui.ttf (testo) e assets/fonts/ui-bold.ttf (titoli) accanto al gioco.
pub fn load_fonts() {
    let load = |custom: &str, embedded: &[u8]| {
        let font = std::fs::read(custom).ok().and_then(|b| load_ttf_font_from_bytes(&b).ok()).or_else(|| load_ttf_font_from_bytes(embedded).ok());
        font.map(|mut f| { f.set_filter(FilterMode::Linear); f })
    };
    let regular = load("assets/fonts/ui.ttf", include_bytes!("../assets/fonts/Rajdhani-Medium.ttf"));
    let bold = load("assets/fonts/ui-bold.ttf", include_bytes!("../assets/fonts/Rajdhani-Bold.ttf"));
    if let (Some(r), Some(b)) = (regular, bold) {
        FONTS.with(|f| *f.borrow_mut() = Some((r, b)));
    }
    let wide_regular = load("assets/fonts/ui-cjk.otf", include_bytes!("../assets/fonts/NotoSansSC-Regular-sub.otf"));
    let wide_bold = load("assets/fonts/ui-cjk-bold.otf", include_bytes!("../assets/fonts/NotoSansSC-Bold-sub.otf"));
    if let (Some(r), Some(b)) = (wide_regular, wide_bold) {
        WIDE.with(|f| *f.borrow_mut() = Some((r, b)));
    }
}

/// Rajdhani ha lettere più piccole del carattere predefinito: si compensa.
const FONT_SCALE: f32 = 1.14;

/// Corpo del carattere ridotto quanto basta perche' il testo stia in `max` pixel.
pub fn fit(text: &str, size: f32, max: f32) -> f32 {
    let width = measure_text(text, None, size as u16, 1.0).width;
    if width > max { (size * max / width).floor() } else { size }
}

/// Font di riserva per cirillico e cinese (Noto Sans CJK ridotto, SIL OFL).
fn needs_fallback(text: &str) -> bool {
    text.chars().any(|c| ('\u{400}'..='\u{52f}').contains(&c) || c >= '\u{2e80}')
}

/// Sostituisce `draw_text` di macroquad: traduce, sceglie il font, da 36 in su usa il grassetto.
pub fn draw_text(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let text = &*tr(text);
    let wide = needs_fallback(text);
    let (fonts, scale) = if wide { (&WIDE, 1.0) } else { (&FONTS, FONT_SCALE) };
    fonts.with(|f| match f.borrow().as_ref() {
        Some((regular, bold)) => {
            let font = if size >= 36.0 { bold } else { regular };
            draw_text_ex(text, x, y, TextParams { font: Some(font), font_size: (size * scale).round() as u16, color, ..Default::default() });
        }
        None => { macroquad::text::draw_text(text, x, y, size, color); }
    });
}

pub fn measure_text(text: &str, _font: Option<&Font>, size: u16, scale: f32) -> TextDimensions {
    let text = &*tr(text);
    let wide = needs_fallback(text);
    let (fonts, factor) = if wide { (&WIDE, 1.0) } else { (&FONTS, FONT_SCALE) };
    fonts.with(|f| match f.borrow().as_ref() {
        Some((regular, bold)) => {
            let font = if size >= 36 { bold } else { regular };
            macroquad::text::measure_text(text, Some(font), (size as f32 * factor).round() as u16, scale)
        }
        None => macroquad::text::measure_text(text, None, size, scale),
    })
}
