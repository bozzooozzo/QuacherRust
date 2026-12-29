//! Controller e schermo touch: producono gli stessi comandi, cosi' il gioco non deve distinguerli.
use crate::ui::{self, fade, fit_face, u, width, write, Face, INCHIOSTRO, OSSO, PIANO};
use macroquad::prelude::*;
use std::collections::HashMap;

/// Comandi premuti in un istante.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct State {
    pub forward: f32,
    pub side: f32,
    /// Visuale con lo stick destro: velocita', -1..1 (y positiva = in alto).
    pub look: Vec2,
    pub jump: bool,
    pub fire: bool,
    pub alt: bool,
    pub duck: bool,
    pub low: bool,
    pub weapon: bool,
    pub grenade: bool,
    /// Innesca / disinnesca la bomba.
    pub action: bool,
    /// Ricarica (CQB); sul pad e' lo stesso tasto dell'arsenale.
    pub reload: bool,
    pub loadout: bool,
    pub board: bool,
    pub start: bool,
    // solo nei menu
    pub nav: IVec2,
    pub confirm: bool,
    pub back: bool,
    pub tabs: IVec2, // x = precedente, y = successiva
}

impl State {
    fn join(self, o: State) -> State {
        State {
            forward: (self.forward + o.forward).clamp(-1.0, 1.0), side: (self.side + o.side).clamp(-1.0, 1.0), look: self.look + o.look,
            jump: self.jump || o.jump, fire: self.fire || o.fire, alt: self.alt || o.alt, duck: self.duck || o.duck, low: self.low || o.low,
            weapon: self.weapon || o.weapon, grenade: self.grenade || o.grenade, action: self.action || o.action, reload: self.reload || o.reload, loadout: self.loadout || o.loadout, board: self.board || o.board, start: self.start || o.start,
            nav: self.nav, confirm: self.confirm, back: self.back, tabs: self.tabs,
        }
    }
}

#[derive(Default)]
pub struct Controls {
    pad: Pad,
    pub touch: Touch,
    pub now: State,
    before: State,
    /// L'ultimo comando e' arrivato dal controller (e non da mouse, tastiera o dito).
    pub pad_used: bool,
    repeat: f32,
}

impl Controls {
    /// Una volta per fotogramma, prima di tutto. `playing`: si sta giocando, quindi il touch comanda il soldato e non i menu.
    pub fn update(&mut self, playing: bool, size: f32) {
        self.before = self.now;
        let pad = self.pad.read();
        let touch = self.touch.read(playing, size);
        self.now = pad.join(touch);
        if pad != State::default() { self.pad_used = true; }
        else if mouse_delta_position().length() > 0.002 || is_mouse_button_pressed(MouseButton::Left) || get_last_key_pressed().is_some() || self.touch.any { self.pad_used = false; }
        // Tenendo premuta una direzione la selezione continua a scorrere.
        let d = self.now.nav;
        let mut step = if d != self.before.nav { d } else { IVec2::ZERO };
        if d == IVec2::ZERO || step != IVec2::ZERO { self.repeat = 0.38; }
        else {
            self.repeat -= get_frame_time();
            if self.repeat <= 0.0 { (self.repeat, step) = (0.11, d); }
        }
        ui::begin_ui_frame(step, self.edge(|s| s.confirm), self.edge(|s| s.back), self.edge(|s| s.tabs.y > 0) as i32 - self.edge(|s| s.tabs.x > 0) as i32, self.pad_used, self.touch.active);
    }

    /// Vero nel fotogramma in cui il comando viene premuto.
    pub fn edge(&self, f: fn(&State) -> bool) -> bool { f(&self.now) && !f(&self.before) }

    /// Mira assistita da usare: quella per controller e touch, piu' forte.
    pub fn assisted(&self) -> bool { self.pad_used || self.touch.active }
}

// ---------------------------------------------------------------- controller
#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
struct Pad { gilrs: Option<gilrs::Gilrs>, last: Option<gilrs::GamepadId> }

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
impl Default for Pad { fn default() -> Self { Pad { gilrs: gilrs::Gilrs::new().ok(), last: None } } }

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
impl Pad {
    fn read(&mut self) -> State {
        use gilrs::{Axis, Button as B};
        let Some(g) = self.gilrs.as_mut() else { return State::default() };
        // Con piu' controller collegati comanda l'ultimo toccato.
        while let Some(e) = g.next_event() { if !matches!(e.event, gilrs::EventType::Connected | gilrs::EventType::Disconnected | gilrs::EventType::Dropped) { self.last = Some(e.id); } }
        let Some(pad) = self.last.and_then(|id| g.connected_gamepad(id)).or_else(|| g.gamepads().map(|p| p.1).find(|p| p.is_connected())) else { return State::default() };
        // Zona morta: fuori da li' si riparte da zero, senza scatti.
        let stick = |x: Axis, y: Axis| { let v = vec2(pad.value(x), pad.value(y)); v.normalize_or_zero() * ((v.length() - 0.16) / 0.84).clamp(0.0, 1.0) };
        let on = |b: B| pad.is_pressed(b);
        // Alcuni controller danno i grilletti solo come valore analogico.
        let pull = |b: B| pad.is_pressed(b) || pad.button_data(b).is_some_and(|d| d.value() > 0.4);
        let (left, look) = (stick(Axis::LeftStickX, Axis::LeftStickY), stick(Axis::RightStickX, Axis::RightStickY));
        let push = |v: f32| if v.abs() > 0.55 { v.signum() as i32 } else { 0 };
        let main = if left.x.abs() > left.y.abs() { ivec2(push(left.x), 0) } else { ivec2(0, -push(left.y)) };
        let cross = ivec2(on(B::DPadRight) as i32 - on(B::DPadLeft) as i32, on(B::DPadDown) as i32 - on(B::DPadUp) as i32);
        State {
            forward: left.y, side: left.x, look,
            jump: on(B::South), fire: pull(B::RightTrigger2), alt: pull(B::LeftTrigger2), duck: on(B::East), low: on(B::RightThumb) || on(B::DPadDown),
            weapon: on(B::RightTrigger) || on(B::North), grenade: on(B::LeftTrigger), action: on(B::North), reload: on(B::West), loadout: on(B::West), board: on(B::Select), start: on(B::Start),
            nav: if cross != IVec2::ZERO { cross } else { main }, confirm: on(B::South), back: on(B::East), tabs: ivec2(on(B::LeftTrigger) as i32, on(B::RightTrigger) as i32),
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
#[derive(Default)]
struct Pad;
#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
impl Pad { fn read(&mut self) -> State { State::default() } }

// ---------------------------------------------------------------- touch
#[derive(Clone, Copy, PartialEq, Debug)]
enum Key { Fire, Jump, Aim, Duck, Low, Weapon, Grenade, Bomb, Reload, Loadout, Board, Pause }

/// Tasti a schermo: distanza dal bordo destro, distanza dal basso (o dall'alto, se negativa) e raggio, per uno schermo alto 720.
const KEYS: [(Key, &str, f32, f32, f32); 12] = [
    (Key::Fire, "Fuoco", 176.0, 236.0, 66.0), (Key::Jump, "Salta", 66.0, 122.0, 50.0), (Key::Aim, "Mira", 60.0, 268.0, 44.0), (Key::Duck, "Scivola", 184.0, 84.0, 46.0),
    (Key::Low, "Giù", 290.0, 60.0, 38.0), (Key::Weapon, "Arma", 106.0, 372.0, 40.0), (Key::Grenade, "Granata", 208.0, 372.0, 38.0), (Key::Bomb, "Bomba", 330.0, 200.0, 54.0), (Key::Reload, "Ricarica", 300.0, 340.0, 38.0),
    (Key::Pause, "Pausa", 48.0, -46.0, 32.0), (Key::Loadout, "Arsenale", 122.0, -46.0, 32.0), (Key::Board, "Punti", 196.0, -46.0, 32.0),
];
const STICK: f32 = 78.0;

enum Finger { Stick(Vec2, Vec2), Look(Vec2), Key(Key, Vec2) }

#[derive(Default)]
pub struct Touch {
    fingers: HashMap<u64, Finger>,
    /// Si sta usando un touch: i tasti a schermo vanno mostrati.
    pub active: bool,
    any: bool,
    /// Spostamento della visuale in questo fotogramma, in altezze di schermo.
    pub drag: Vec2,
    size: f32,
    /// Il tasto della bomba c'e' solo quando serve.
    pub bomb: bool,
    /// In CQB c'e' anche il tasto per ricaricare.
    pub tactical: bool,
    cooldown: f32,
}

fn place(k: &(Key, &str, f32, f32, f32), size: f32, screen: Vec2) -> (Vec2, f32) {
    let s = screen.y / 720.0 * size;
    let y = if k.3 < 0.0 { -k.3 * s } else { screen.y - k.3 * s };
    (vec2(screen.x - k.2 * s, y), k.4 * s)
}

impl Touch {
    fn read(&mut self, playing: bool, size: f32) -> State {
        #[allow(unused_mut)]
        let mut list: Vec<(u64, Vec2, TouchPhase)> = touches().iter().map(|t| (t.id, t.position, t.phase)).collect();
        self.any = !list.is_empty();
        self.active |= self.any || cfg!(target_os = "android");
        // Prove sul PC: con QUACHER_TOUCH il mouse fa da dito.
        #[cfg(feature = "workshop")]
        if std::env::var_os("QUACHER_TOUCH").is_some() {
            self.active = true;
            if playing && is_mouse_button_down(MouseButton::Left) { list.push((0, mouse_position().into(), if is_mouse_button_pressed(MouseButton::Left) { TouchPhase::Started } else { TouchPhase::Moved })); }
        }
        // Su un portatile si puo' tornare al mouse: in partita un clic senza dita lo riattiva.
        if playing && !self.any && !cfg!(target_os = "android") && std::env::var_os("QUACHER_TOUCH").is_none() && is_mouse_button_pressed(MouseButton::Left) { self.active = false; }
        (self.drag, self.size) = (Vec2::ZERO, size);
        // Nei menu il dito fa da mouse; in partita no, altrimenti ogni tocco sparerebbe.
        if self.active { simulate_mouse_with_touch(!playing); }
        // Il dito che ha premuto "Gioca" non deve diventare un comando.
        self.cooldown = if playing { (self.cooldown - get_frame_time()).max(0.0) } else { 0.15 };
        if !playing { self.fingers.clear(); return State::default(); }
        self.step(&list, vec2(screen_width(), screen_height()))
    }

    fn step(&mut self, list: &[(u64, Vec2, TouchPhase)], screen: Vec2) -> State {
        self.fingers.retain(|id, _| list.iter().any(|t| t.0 == *id && !matches!(t.2, TouchPhase::Ended | TouchPhase::Cancelled)));
        let mut s = State::default();
        let reach = STICK * screen.y / 720.0 * self.size;
        for &(id, at, phase) in list {
            if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) { continue; }
            if phase == TouchPhase::Started && self.cooldown <= 0.0 && !self.fingers.contains_key(&id) {
                let key = KEYS.iter().filter(|k| (self.bomb || k.0 != Key::Bomb) && (self.tactical || k.0 != Key::Reload)).find(|k| { let (c, r) = place(k, self.size, screen); c.distance(at) < r * 1.12 });
                let stick = self.fingers.values().any(|f| matches!(f, Finger::Stick(..)));
                self.fingers.insert(id, if let Some(k) = key { Finger::Key(k.0, at) } else if at.x < screen.x * 0.42 && !stick { Finger::Stick(at, at) } else { Finger::Look(at) });
            }
            match self.fingers.get_mut(&id) {
                Some(Finger::Stick(from, now)) => {
                    *now = at;
                    // La base segue il dito quando si allontana troppo.
                    let far = at - *from;
                    if far.length() > reach { *from = at - far.normalize() * reach; }
                    let v = (at - *from) / reach;
                    let v = v.normalize_or_zero() * ((v.length() - 0.15) / 0.75).clamp(0.0, 1.0);
                    (s.side, s.forward) = (v.x, -v.y);
                }
                Some(Finger::Look(last)) => { self.drag += (at - *last) / screen.y; *last = at; }
                Some(Finger::Key(key, last)) => {
                    match key {
                        // Tenendo premuto si puo' anche girare la visuale.
                        Key::Fire => { s.fire = true; self.drag += (at - *last) / screen.y; }
                        Key::Aim => { s.alt = true; self.drag += (at - *last) / screen.y; }
                        Key::Jump => s.jump = true, Key::Duck => s.duck = true, Key::Low => s.low = true, Key::Weapon => s.weapon = true,
                        Key::Grenade => s.grenade = true, Key::Bomb => s.action = true, Key::Reload => s.reload = true, Key::Loadout => s.loadout = true, Key::Board => s.board = true, Key::Pause => s.start = true,
                    }
                    *last = at;
                }
                None => {}
            }
        }
        s
    }

    /// Tasti e levetta sopra la partita. `grenades`: ce ne sono da usare; `arsenal`: la modalita' ha un arsenale.
    pub fn draw(&self, grenades: bool, arsenal: bool) {
        if !self.active { return; }
        for k in KEYS.iter().filter(|k| (grenades || k.0 != Key::Grenade) && (self.bomb || k.0 != Key::Bomb) && (self.tactical || k.0 != Key::Reload) && (arsenal || k.0 != Key::Loadout)) {
            let (c, r) = place(k, self.size, vec2(screen_width(), screen_height()));
            let on = self.fingers.values().any(|f| matches!(f, Finger::Key(key, _) if *key == k.0));
            draw_circle(c.x, c.y, r, fade(if on { OSSO } else { PIANO }, if on { 0.8 } else { 0.42 }));
            draw_circle_lines(c.x, c.y, r, 2.0 * u(), fade(OSSO, 0.55));
            let size = fit_face(k.1, r * 0.52, r * 1.65, Face::Strong);
            write(k.1, c.x - width(k.1, size, Face::Strong) * 0.5, c.y + size * 0.33, size, if on { INCHIOSTRO } else { fade(OSSO, 0.92) }, Face::Strong);
        }
        let r = STICK * screen_height() / 720.0 * self.size;
        let stick = self.fingers.values().find_map(|f| if let Finger::Stick(a, b) = f { Some((*a, *b)) } else { None });
        // A riposo si vede appena, dove di solito sta il pollice.
        let (base, knob, k) = stick.map_or_else(|| { let c = vec2(r * 2.0, screen_height() - r * 2.3); (c, c, 0.35) }, |(a, b)| (a, b, 1.0));
        draw_circle_lines(base.x, base.y, r, 3.0 * u(), fade(OSSO, 0.5 * k));
        draw_circle(knob.x, knob.y, r * 0.42, fade(OSSO, 0.45 * k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TouchPhase::*;

    fn pad() -> Touch { Touch { size: 1.0, ..Default::default() } }
    const S: Vec2 = Vec2::new(1280.0, 720.0);

    #[test]
    fn levetta_e_visuale_insieme() {
        let mut t = pad();
        // Lontano da ogni tasto: a sinistra la levetta, al centro la visuale.
        let start = t.step(&[(1, vec2(200.0, 500.0), Started), (2, vec2(700.0, 300.0), Started)], S);
        assert_eq!((start.forward, start.side), (0.0, 0.0));
        let s = t.step(&[(1, vec2(200.0, 420.0), Moved), (2, vec2(772.0, 300.0), Moved)], S);
        assert!(s.forward > 0.99 && s.side.abs() < 0.01, "in su = avanti: {s:?}");
        assert!((t.drag.x - 0.1).abs() < 1e-4 && t.drag.y == 0.0);
        t.drag = Vec2::ZERO;
        let s = t.step(&[(1, vec2(200.0, 420.0), Ended)], S);
        assert!(s == State::default() && t.fingers.is_empty());
    }

    #[test]
    fn un_secondo_dito_a_sinistra_non_ruba_la_levetta() {
        let mut t = pad();
        t.step(&[(1, vec2(200.0, 500.0), Started)], S);
        t.step(&[(1, vec2(280.0, 500.0), Moved), (2, vec2(100.0, 200.0), Started)], S);
        let s = t.step(&[(1, vec2(280.0, 500.0), Moved), (2, vec2(100.0, 100.0), Moved)], S);
        assert!(s.side > 0.99 && s.forward.abs() < 0.01);
    }
}
