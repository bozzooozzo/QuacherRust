use macroquad::prelude::*;
use crate::i18n::{LANGUAGES, set_language, tr, trf};
use std::cell::Cell;

/// Voce registrata nella navigazione: riquadro, e se usa sinistra/destra per se' (cursori, scelte).
type Item = (Rect, bool);

thread_local! {
    static ITEMS: std::cell::RefCell<Vec<Item>> = Default::default();
    static NAV_SELECTED: Cell<usize> = const { Cell::new(0) };
    static NAV_CONFIRM: Cell<bool> = const { Cell::new(false) };
    /// La selezione si vede: si stanno usando frecce o controller.
    static PAD_NAV: Cell<bool> = const { Cell::new(false) };
    static MOVED: Cell<bool> = const { Cell::new(false) };
    static TABS: Cell<i32> = const { Cell::new(0) };
    static DEVICE: Cell<(bool, bool)> = const { Cell::new((false, false)) };
    static SIDE: Cell<i32> = const { Cell::new(0) };
    static BACK: Cell<bool> = const { Cell::new(false) };
}

/// La voce piu' vicina in una direzione; in verticale, dal fondo si torna in cima e viceversa.
fn neighbour(items: &[Item], from: usize, d: IVec2) -> Option<usize> {
    let cur = items.get(from)?.0;
    // Coordinate lungo la direzione (inizio, fine) e di traverso.
    let span = |r: Rect| match (d.x, d.y) {
        (1, _) => ((r.x, r.right()), (r.y, r.bottom())), (-1, _) => ((-r.right(), -r.x), (r.y, r.bottom())),
        (_, 1) => ((r.y, r.bottom()), (r.x, r.right())), _ => ((-r.bottom(), -r.y), (r.x, r.right())),
    };
    let (main, cross) = span(cur);
    // Prima chi sta nella stessa colonna (o riga), solo dopo gli altri.
    let apart = |c: (f32, f32)| { let gap = (c.0 - cross.1).max(cross.0 - c.1); if gap >= 0.0 { 1e5 + gap * 3.0 } else { (c.0 - cross.0).abs() * 0.05 } };
    let all = || items.iter().enumerate().filter(|(i, _)| *i != from).map(|(i, r)| (i, span(r.0)));
    let near = all().filter(|(_, (m, _))| m.0 >= main.1 - 6.0).min_by(|a, b| {
        let cost = |(m, c): ((f32, f32), (f32, f32))| (m.0 - main.1).max(0.0) + apart(c);
        cost(a.1).total_cmp(&cost(b.1))
    });
    if near.is_some() || d.y == 0 { return near.map(|n| n.0); }
    all().filter(|(_, (m, _))| m.1 <= main.0 + 6.0).min_by(|a, b| { let cost = |(m, c): ((f32, f32), (f32, f32))| m.0 + apart(c); cost(a.1).total_cmp(&cost(b.1)) }).map(|n| n.0)
}

/// Aggiorna la navigazione dei menu. `step`: direzione del controller (x destra, y basso); `tabs`: scheda precedente o successiva.
/// Funzionano anche le frecce, Invio ed Esc.
pub fn begin_ui_frame(step: IVec2, confirm: bool, back: bool, tabs: i32, pad: bool, touch: bool) {
    let key = |k| is_key_pressed(k) as i32;
    let alt = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
    let arrows = ivec2(key(KeyCode::Right) - key(KeyCode::Left), key(KeyCode::Down) - key(KeyCode::Up));
    let mut d = (step + arrows).clamp(IVec2::NEG_ONE, IVec2::ONE);
    if d.y != 0 { d.x = 0; }
    let shown = PAD_NAV.with(Cell::get);
    let mut confirm = confirm || key(KeyCode::Enter) > 0 && !alt && shown;
    if d != IVec2::ZERO || confirm || pad {
        // Se la selezione non si vedeva, il primo comando la mostra e basta.
        if !shown && !pad { (d, confirm) = (IVec2::ZERO, false); }
        PAD_NAV.with(|v| v.set(true));
    } else if mouse_delta_position().length() > 0.002 || is_mouse_button_pressed(MouseButton::Left) || touch {
        PAD_NAV.with(|v| v.set(false));
    }
    let (mut side, mut moved) = (0, false);
    ITEMS.with(|items| {
        let mut items = items.borrow_mut();
        let at = NAV_SELECTED.with(Cell::get).min(items.len().saturating_sub(1));
        if d.x != 0 && items.get(at).is_some_and(|i| i.1) { side = d.x; }
        else if let Some(to) = Some(d).filter(|d| *d != IVec2::ZERO).and_then(|d| neighbour(&items, at, d)) { NAV_SELECTED.with(|v| v.set(to)); moved = true; }
        else { NAV_SELECTED.with(|v| v.set(at)); }
        items.clear();
    });
    SIDE.with(|v| v.set(side));
    MOVED.with(|v| v.set(moved));
    NAV_CONFIRM.with(|v| v.set(confirm));
    BACK.with(|v| v.set(back));
    TABS.with(|v| v.set(tabs));
    DEVICE.with(|v| v.set((pad, touch)));
}

/// Si sta usando il controller o il touch: per scrivere serve la tastiera a schermo.
pub fn soft_input() -> bool { DEVICE.with(|v| v.get().0 || v.get().1) }
pub fn touching() -> bool { DEVICE.with(|v| v.get().1) }
pub fn pad_active() -> bool { DEVICE.with(|v| v.get().0) }
/// Scheda precedente (-1) o successiva (1) chiesta con i dorsali del controller.
pub fn tabs() -> i32 { TABS.with(Cell::get) }
/// L'ultima voce disegnata e' quella selezionata, e la selezione ci e' appena arrivata.
fn just_reached() -> bool { MOVED.with(Cell::get) && PAD_NAV.with(Cell::get) && ITEMS.with(|i| i.borrow().len()) == NAV_SELECTED.with(Cell::get) + 1 }

/// Ultime cose del fotogramma: contatore FPS e comandi del controller nei menu.
pub fn end_frame(fps: bool) {
    if DEVICE.with(|v| v.get().0) && ITEMS.with(|i| !i.borrow().is_empty()) {
        let (a, u) = (area(), u());
        let text = format!("A  {}     B  {}     LB RB  {}", tr("scegli"), tr("indietro"), tr("schede"));
        write_raw(&text, a.x, screen_height() - 14.0 * u, 15.0 * u, fade(SALVIA, 0.9), Face::Text);
    }
    if fps {
        // Media su mezzo secondo: un numero che si riesce a leggere.
        thread_local!(static RATE: Cell<(f64, u32, u32)> = const { Cell::new((0.0, 0, 0)) });
        let (since, n, shown) = RATE.with(Cell::get);
        let (now, n) = (get_time(), n + 1);
        let next = if now - since >= 0.5 { (now, 0, (n as f64 / (now - since)).round() as u32) } else { (since, n, shown) };
        RATE.with(|r| r.set(next));
        let (text, size) = (format!("{} fps", next.2), 18.0 * u());
        draw_rectangle(0.0, 0.0, width_raw(&text, size, Face::Strong) + 16.0 * u(), 26.0 * u(), fade(PIANO, 0.7));
        write_raw(&text, 8.0 * u(), 19.0 * u(), size, OSSO, Face::Strong);
    }
}

// ---------------------------------------------------------------- colori e misure (docs/INTERFACCIA.md)
const fn rgb(r: u8, g: u8, b: u8) -> Color { Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0) }
/// Grigioverde: sfondo delle schermate.
pub const FONDO: Color = rgb(47, 55, 49);
/// Riquadri e strisce sopra la partita.
pub const PIANO: Color = rgb(31, 37, 33);
/// Testo, e targhetta di cio' che e' scelto.
pub const OSSO: Color = rgb(236, 235, 228);
/// Testo sopra l'osso.
pub const INCHIOSTRO: Color = rgb(27, 32, 28);
/// Testo secondario.
pub const SALVIA: Color = rgb(163, 175, 163);
/// Rosso minio: danno, morte, errori. Nient'altro.
pub const MINIO: Color = rgb(221, 72, 46);

pub fn fade(c: Color, a: f32) -> Color { Color { a: c.a * a, ..c } }
fn mix(a: Color, b: Color, t: f32) -> Color { Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t) }

/// Unita' delle schermate: 1 a 1280x720, cresce con la finestra.
pub fn u() -> f32 { (screen_height() / 720.0).min(screen_width() / 1200.0).max(0.6) }

/// Zona utile: margini fissi e, sui monitor ultrawide, al massimo 16:9 al centro.
pub fn area() -> Rect {
    let (w, h, u) = (screen_width().min(screen_height() * 16.0 / 9.0), screen_height(), u());
    Rect::new((screen_width() - w) * 0.5 + 64.0 * u, 44.0 * u, w - 128.0 * u, h - 88.0 * u)
}

thread_local! {
    static SCREEN: Cell<(&'static str, f64)> = const { Cell::new(("", 0.0)) };
    static EASES: std::cell::RefCell<std::collections::HashMap<(i32, i32), (f32, f64)>> = Default::default();
}

/// Dichiara la schermata mostrata: quando cambia, la selezione da tastiera riparte dall'alto.
/// Ritorna quanto e' avanzata l'entrata (0..1 in 140 ms).
pub fn screen(name: &'static str) -> f32 {
    let now = get_time();
    if SCREEN.with(Cell::get).0 != name {
        SCREEN.with(|v| v.set((name, now)));
        NAV_SELECTED.with(|v| v.set(0));
        EASES.with(|e| e.borrow_mut().clear());
    }
    let t = ((now - SCREEN.with(Cell::get).1) / 0.14).clamp(0.0, 1.0) as f32;
    1.0 - (1.0 - t) * (1.0 - t)
}

/// Porta la selezione da tastiera sulla voce `index` della schermata.
pub fn select(index: usize) { NAV_SELECTED.with(|v| v.set(index)); }

/// Vero se si torna indietro con Esc o con il controller.
pub fn back() -> bool { pad_back() || is_key_pressed(KeyCode::Escape) }
/// Solo il tasto B del controller.
pub fn pad_back() -> bool { BACK.with(|v| v.replace(false)) }

/// Avvicina un valore a 0 o 1 in circa 90 ms: passaggi morbidi tra gli stati.
fn ease(r: Rect, on: bool) -> f32 {
    let (key, now) = ((r.x as i32, r.y as i32), get_time());
    EASES.with(|e| {
        let mut e = e.borrow_mut();
        let slot = e.entry(key).or_insert((0.0, now));
        let step = ((now - slot.1) / 0.09) as f32;
        slot.0 = if on { (slot.0 + step).min(1.0) } else { (slot.0 - step).max(0.0) };
        slot.1 = now;
        slot.0
    })
}

/// Fondo delle schermate a tutto schermo.
pub fn backdrop() { clear_background(FONDO); }

/// Riquadro sopra la partita: piatto, senza bordi.
pub fn panel(x: f32, y: f32, w: f32, h: f32) { draw_rectangle(x, y, w, h, fade(PIANO, 0.94)); }

/// Rettangolo sfumato in orizzontale da `a` a `b`.
pub fn gradient(r: Rect, a: Color, b: Color) { corners(r, [a, b, b, a]); }

/// Rettangolo con un colore per angolo, in senso orario da in alto a sinistra.
pub fn corners(r: Rect, [a, b, c, d]: [Color; 4]) {
    let v = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0.0, 0.0, 0.0, c);
    draw_mesh(&Mesh { vertices: vec![v(r.x, r.y, a), v(r.right(), r.y, b), v(r.right(), r.bottom(), c), v(r.x, r.bottom(), d)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
}

thread_local!(static CLICKED: Cell<bool> = const { Cell::new(false) });
/// Vero se dall'ultima chiamata e' stato premuto un pulsante (per il suono del clic).
pub fn clicked() -> bool { CLICKED.with(|v| v.replace(false)) }

#[derive(Clone, Copy)]
struct Touch { over: bool, held: bool, focused: bool, press: bool }

/// Mouse, tastiera e controller su un riquadro: registra la voce nella navigazione.
fn touch(r: Rect) -> Touch {
    let index = ITEMS.with(|v| { v.borrow_mut().push((r, false)); v.borrow().len() - 1 });
    let nav = PAD_NAV.with(Cell::get);
    let focused = nav && NAV_SELECTED.with(|v| v.get() == index);
    let mouse = !nav && r.contains(mouse_position().into());
    let press = mouse && is_mouse_button_pressed(MouseButton::Left) || focused && NAV_CONFIRM.with(|v| v.replace(false));
    if press { CLICKED.with(|v| v.set(true)); }
    Touch { over: mouse || focused, held: mouse && is_mouse_button_down(MouseButton::Left), focused, press }
}

/// Riquadro pieno di un comando; ritorna il colore del testo.
fn plate(r: Rect, t: Touch, rest: f32) -> Color {
    let k = ease(r, t.over);
    let on = if t.held { mix(OSSO, SALVIA, 0.5) } else { OSSO };
    draw_rectangle(r.x, r.y, r.w, r.h, mix(fade(OSSO, rest), on, k));
    mix(OSSO, INCHIOSTRO, k)
}

/// Pulsante: testo a sinistra.
pub fn action(label: &str, r: Rect) -> bool {
    let t = touch(r);
    let color = plate(r, t, 0.09);
    let pad = (r.h * 0.33).min(r.w * 0.14);
    let size = fit(label, (r.h * 0.44).round(), r.w - pad * 2.0);
    let x = if r.w < r.h * 1.6 { r.x + (r.w - width(label, size, Face::Text)) * 0.5 } else { r.x + pad };
    write(label, x, r.y + r.h * 0.5 + size * 0.33, size, color, Face::Text);
    t.press
}

/// Comando principale della schermata: gia' pieno a riposo. Spento se `enabled` e' falso.
pub fn primary(label: &str, r: Rect, enabled: bool) -> bool {
    let size = fit(label, (r.h * 0.5).round(), r.w - r.h * 0.7);
    let y = r.y + r.h * 0.5 + size * 0.33;
    if !enabled {
        draw_rectangle(r.x, r.y, r.w, r.h, fade(OSSO, 0.05));
        write(label, r.x + r.h * 0.35, y, size, fade(SALVIA, 0.5), Face::Strong);
        return false;
    }
    let t = touch(r);
    let k = ease(r, t.over);
    draw_rectangle(r.x, r.y, r.w, r.h, if t.held { SALVIA } else { mix(mix(OSSO, SALVIA, 0.25), WHITE, k) });
    write(label, r.x + r.h * 0.35, y, size, INCHIOSTRO, Face::Strong);
    t.press
}

/// Voce di un elenco: la targhetta e' larga quanto il testo, l'area sensibile quanto la riga.
pub fn entry(label: &str, r: Rect, size: f32, chosen: bool, alpha: f32) -> bool {
    let t = touch(r);
    let k = if chosen { 1.0 } else { ease(r, t.over) };
    let size = fit_face(label, size, r.w - size * 0.7, Face::Title);
    let pad = size * 0.32;
    if k > 0.0 { draw_rectangle(r.x - pad, r.y, width(label, size, Face::Title) + pad * 2.0, r.h, fade(if t.held { SALVIA } else { OSSO }, k * alpha)); }
    write(label, r.x, r.y + r.h * 0.5 + size * 0.33, size, fade(mix(OSSO, INCHIOSTRO, k), alpha), Face::Title);
    t.press
}

/// Riga di un elenco fitto (sezioni, mappe): scelta = piena, sotto il mouse = appena accesa.
pub fn line(label: &str, r: Rect, chosen: bool) -> bool {
    let t = touch(r);
    let k = ease(r, t.over);
    draw_rectangle(r.x, r.y, r.w, r.h, if chosen { OSSO } else { fade(OSSO, 0.12 * k) });
    if chosen && t.focused { draw_rectangle_lines(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 3.0, OSSO); }
    let size = fit(label, (r.h * 0.56).round(), r.w - r.h * 0.7);
    write(label, r.x + r.h * 0.35, r.y + r.h * 0.5 + size * 0.33, size, if chosen { INCHIOSTRO } else { mix(SALVIA, OSSO, k) }, Face::Text);
    t.press
}

/// Casella il cui contenuto lo disegna chi chiama con il colore `ink`. `keyed`: scelta da tastiera o controller.
pub struct Tile { pub over: bool, pub press: bool, pub keyed: bool, pub ink: Color }
pub fn tile(r: Rect, chosen: bool) -> Tile {
    let t = touch(r);
    let k = ease(r, t.over);
    let color = if chosen { OSSO } else { fade(OSSO, 0.05 + 0.10 * k) };
    draw_rectangle(r.x, r.y, r.w, r.h, color);
    if t.focused { draw_rectangle_lines(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 3.0, OSSO); }
    Tile { over: t.over, press: t.press, keyed: t.press && t.focused, ink: if chosen { INCHIOSTRO } else { OSSO } }
}

/// Nome del giocatore nel menu: testo semplice, si accende sotto il mouse.
pub fn name_tag(name: &str, r: Rect) -> bool {
    let t = touch(r);
    let ink = plate(r, t, 0.0);
    write_raw(name, r.x + r.h * 0.41, r.y + r.h * 0.7, r.h * 0.62, ink, Face::Strong);
    t.press
}

/// Titolo della schermata, in alto a sinistra.
pub fn heading(text: &str) { let (a, u) = (area(), u()); write(text, a.x, a.y + 36.0 * u, fit_face(text, 48.0 * u, a.w, Face::Title), OSSO, Face::Title); }

/// Comandi in fondo alla schermata: posto `i` da sinistra, o quello principale a destra.
pub fn foot(i: usize) -> Rect { let (a, u) = (area(), u()); Rect::new(a.x + (i as f32 * 214.0 - 12.0) * u, a.bottom() - 42.0 * u, 204.0 * u, 42.0 * u) }
pub fn foot_right() -> Rect { let (a, u) = (area(), u()); Rect::new(a.right() - 260.0 * u, a.bottom() - 42.0 * u, 260.0 * u, 42.0 * u) }

/// Elenco di regolazioni: nome a sinistra, comando a destra.
pub struct Rows { x: f32, y: f32, w: f32 }

impl Rows {
    pub fn new(x: f32, y: f32, w: f32) -> Self { Rows { x, y, w } }

    /// Fascia della riga; ritorna riquadro, stato e spostamento chiesto da tastiera o controller.
    fn row(&mut self, name: &str, sideways: bool) -> (Rect, Touch, i32) {
        let u = u();
        let r = Rect::new(self.x, self.y, self.w, 38.0 * u);
        self.y += 40.0 * u;
        let t = touch(r);
        if sideways { ITEMS.with(|v| if let Some(i) = v.borrow_mut().last_mut() { i.1 = true; }); }
        draw_rectangle(r.x, r.y, r.w, r.h, fade(OSSO, 0.035 + 0.08 * ease(r, t.over)));
        if t.focused { draw_rectangle(r.x, r.y, r.w, r.h, fade(OSSO, 0.10)); draw_rectangle(r.x, r.y, 4.0 * u, r.h, OSSO); }
        write(name, r.x + 14.0 * u, r.y + 25.5 * u, fit(name, 19.0 * u, r.w - self.control() - 34.0 * u), if t.over { WHITE } else { OSSO }, Face::Text);
        (r, t, if t.focused { SIDE.with(Cell::get) } else { 0 })
    }

    /// Larghezza della parte destra della riga.
    fn control(&self) -> f32 { (self.w * 0.54).min(270.0 * u()) }

    pub fn slider(&mut self, name: &str, value: &mut f32, range: (f32, f32), step: f32, shown: &str) {
        let u = u();
        let (r, t, side) = self.row(name, true);
        let label = 62.0 * u;
        let track = Rect::new(r.right() - self.control(), r.y + r.h * 0.5 - 2.0 * u, self.control() - label - 12.0 * u, 4.0 * u);
        let id = (r.x as i32, r.y as i32);
        thread_local!(static DRAG: Cell<Option<(i32, i32)>> = const { Cell::new(None) });
        let grip = Rect::new(track.x - 10.0 * u, r.y, track.w + 20.0 * u, r.h);
        if t.press && !t.focused && grip.contains(mouse_position().into()) { DRAG.with(|d| d.set(Some(id))); }
        if !is_mouse_button_down(MouseButton::Left) { DRAG.with(|d| d.set(None)); }
        let (lo, hi) = range;
        if DRAG.with(Cell::get) == Some(id) { *value = lo + (hi - lo) * ((mouse_position().0 - track.x) / track.w).clamp(0.0, 1.0); }
        *value = ((*value / step).round() * step + side as f32 * step).clamp(lo, hi);
        let k = (*value - lo) / (hi - lo);
        draw_rectangle(track.x, track.y, track.w, track.h, fade(OSSO, 0.18));
        draw_rectangle(track.x, track.y, track.w * k, track.h, if t.over { OSSO } else { SALVIA });
        draw_rectangle((track.x + track.w * k - 3.0 * u).round(), r.y + 11.0 * u, 6.0 * u, r.h - 22.0 * u, OSSO);
        right(shown, r.right() - 14.0 * u, r.y + 25.5 * u, 19.0 * u, OSSO, Face::Text);
    }

    pub fn check(&mut self, name: &str, value: &mut bool) -> bool {
        let u = u();
        let (r, t, side) = self.row(name, true);
        let changed = t.press || side != 0;
        *value ^= changed;
        let s = (18.0 * u).round();
        let (x, y) = ((r.right() - 14.0 * u - s).round(), (r.y + (r.h - s) * 0.5).round());
        draw_rectangle_lines(x, y, s, s, (3.0 * u).round(), if *value { OSSO } else { SALVIA });
        if *value { draw_rectangle(x + 4.0 * u, y + 4.0 * u, s - 8.0 * u, s - 8.0 * u, OSSO); }
        right(if *value { "sì" } else { "no" }, x - 12.0 * u, r.y + 25.5 * u, 19.0 * u, if *value { OSSO } else { SALVIA }, Face::Text);
        changed
    }

    /// Scelta tra piu' valori con le frecce; ritorna -1, 0 o 1.
    pub fn choice(&mut self, name: &str, shown: &str) -> i32 {
        let u = u();
        let (r, t, side) = self.row(name, true);
        let (x, w, mouse) = (r.right() - self.control(), self.control(), mouse_position().0);
        let left = mouse < x + w * 0.35 && mouse >= x;
        for (back, cx) in [(true, x + 6.0 * u), (false, r.right() - 14.0 * u)] {
            let hot = t.over && !t.focused && mouse >= x && back == left;
            let (cy, d) = (r.y + r.h * 0.5, 5.5 * u * if back { 1.0 } else { -1.0 });
            let color = if hot || t.focused { OSSO } else { SALVIA };
            draw_triangle(vec2(cx - d * 0.6, cy), vec2(cx + d * 0.6, cy - d.abs()), vec2(cx + d * 0.6, cy + d.abs()), color);
        }
        let size = fit(shown, 19.0 * u, w - 36.0 * u);
        write(shown, x + (w - 8.0 * u - width(shown, size, Face::Text)) * 0.5, r.y + 25.5 * u, size, OSSO, Face::Text);
        if side != 0 { side } else if t.press { if !t.focused && left { -1 } else { 1 } } else { 0 }
    }

    /// Riga che apre qualcosa: il valore sta a destra.
    pub fn open(&mut self, name: &str, shown: &str, waiting: bool) -> bool {
        let u = u();
        let (r, t, _) = self.row(name, false);
        let size = fit(shown, 19.0 * u, self.control() - 28.0 * u);
        let w = (width(shown, size, Face::Strong) + 20.0 * u).max(34.0 * u);
        let k = Rect::new(r.right() - 8.0 * u - w, r.y + 6.0 * u, w, r.h - 12.0 * u);
        draw_rectangle(k.x, k.y, k.w, k.h, if waiting { OSSO } else { fade(OSSO, if t.over { 0.25 } else { 0.12 }) });
        write(shown, k.x + (w - width(shown, size, Face::Strong)) * 0.5, r.y + 25.5 * u, size, if waiting { INCHIOSTRO } else { OSSO }, Face::Strong);
        t.press
    }

    /// Coppia nome-valore senza comandi.
    pub fn fact(&mut self, name: &str, value: &str) {
        let u = u();
        write(name, self.x + 14.0 * u, self.y + 25.5 * u, fit(name, 19.0 * u, self.w * 0.6), SALVIA, Face::Text);
        right(value, self.x + self.w - 14.0 * u, self.y + 25.5 * u, 19.0 * u, OSSO, Face::Strong);
        draw_rectangle(self.x, self.y + 37.0 * u, self.w, 1.0, fade(OSSO, 0.1));
        self.y += 38.0 * u;
    }

    pub fn space(&mut self) { self.y += 14.0 * u(); }
}

pub const ACTIONS: [&str; 12] = ["Avanti", "Indietro", "Sinistra", "Destra", "Salto", "Ultima arma", "Granate", "Abbassati / scivola", "Accucciati / a terra", "Passo silenzioso (CQB)", "Innesca / disinnesca", "Ricarica (CQB)"];
use KeyCode as K;
const KEYS: [KeyCode; 46] = [K::W, K::S, K::A, K::D, K::Space, K::Q, K::E, K::R, K::F, K::C, K::V, K::X, K::Z, K::B, K::G, K::H, K::I, K::J, K::K, K::L, K::M, K::N, K::O, K::P, K::T, K::U, K::Y,
    K::LeftShift, K::LeftControl, K::LeftAlt, K::Tab, K::Up, K::Down, K::Left, K::Right, K::Key0, K::Key9, K::RightShift, K::RightControl, K::CapsLock, K::Comma, K::Period, K::Slash, K::Semicolon, K::Apostrophe, K::Minus];
const COLORS: [(&str, Color); 5] = [("bianco", WHITE), ("verde", GREEN), ("rosso", RED), ("giallo", YELLOW), ("azzurro", SKYBLUE)];
const STYLES: [&str; 5] = ["croce", "punto", "cerchio", "croce + punto", "nessuno"];
const QUALITIES: [&str; 3] = ["bassa", "media", "alta"];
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
    /// 0 bassa, 1 media, 2 alta (`gfx::quality`).
    pub quality: usize,
    pub keys: [KeyCode; 12],
    pub show_fps: bool,
    pub touch_sens: f32,
    pub touch_size: f32,
    cross: [usize; 4], // stile, dimensione, spazio, colore
    waiting: Option<usize>,
    tab: usize,
}

impl Settings {
    pub fn load() -> Self {
        let t = std::fs::read_to_string("quacher.cfg").unwrap_or_default();
        let v: Vec<f32> = t.split_whitespace().filter_map(|x| x.parse().ok()).map(|x: f32| if x.is_finite() { x } else { 0.0 }).collect();
        let g = |i: usize, d: f32| v.get(i).copied().unwrap_or(d);
        let mut keys = [K::W, K::S, K::A, K::D, K::Space, K::Q, K::G, K::C, K::LeftControl, K::LeftShift, K::E, K::R];
        for (i, k) in keys.iter_mut().enumerate() {
            // i primi sei tasti stanno agli indici 6..=11, quelli aggiunti dopo in coda
            if let Some(&new) = v.get([6, 7, 8, 9, 10, 11, 36, 38, 39, 43, 44, 45][i]).and_then(|&n| KEYS.get(n as usize)) {
                *k = new;
            }
        }
        // File vecchio in cui un tasto nuovo era gia' usato per altro: se ne prende uno libero.
        for i in 6..12 {
            if keys[..i].contains(&keys[i]) { keys[i] = [K::G, K::V, K::T, K::C, K::X, K::F, K::J, K::R, K::Z, K::LeftShift, K::E, K::LeftAlt].into_iter().find(|k| !keys.contains(k)).unwrap_or(K::G); }
        }
        set_language(g(35, 0.0) as usize);
        let cross = [g(12, 0.0) as usize % 5, (g(13, 6.0) as usize).clamp(1, 20), (g(14, 4.0) as usize).min(15), g(15, 0.0) as usize % 5];
        Settings { show_fps: g(40, 0.0) > 0.0, touch_sens: g(41, 1.0).clamp(0.3, 3.0), touch_size: g(42, 1.0).clamp(0.7, 1.4), sens: g(0, 3.0), auto_hop: g(1, 1.0) > 0.0, speed: g(2, 1.0) > 0.0, fov: g(3, 90.0), fullscreen: g(4, 0.0) > 0.0, volume: g(5, 0.3), pad_sens: g(16, 1.0).clamp(0.3, 3.0), pad_invert: g(17, 0.0) > 0.0, aim_mouse: g(18, 0.0) > 0.0, aim_pad: g(19, 1.0) > 0.0, aim_strength: g(20, 0.45).clamp(0.1, 1.0), fps: g(21, 0.0) as u32, sniper_toggle_aim: g(22, 0.0) > 0.0, vol_weapons: g(31, 1.0), vol_effects: g(32, 1.0), vol_signals: g(33, 1.0), vol_music: g(34, 0.7), ads_sens: g(24, 0.8).clamp(0.1, 2.0), scope_sens: g(25, 0.4).clamp(0.1, 2.0), ads_toggle: g(26, 0.0) > 0.0, ads_fov: g(27, 55.0).clamp(40.0, 75.0), scope_fov: g(28, 18.0).clamp(10.0, 35.0), reticle: [g(29, 0.0) as usize % 3, g(30, 2.0) as usize % 5], lang: g(35, 0.0) as usize % LANGUAGES.len(), quality: (g(37, if cfg!(target_os = "android") { 0.0 } else { 1.0 }) as usize).min(2), keys, cross, waiting: None, tab: 0 }
    }

    pub fn crosshair(&self, x: f32, y: f32) {
        let [style, size, gap, color] = self.cross;
        let (x, y, s, g, col) = (x.round(), y.round(), size as f32, gap as f32, COLORS[color].1);
        let shade = Color::new(0.0, 0.0, 0.0, 0.45);
        // Prima il contorno scuro, poi il segno: si vede anche contro il cielo.
        for (grow, col) in [(1.0, shade), (0.0, col)] {
            let bar = |x: f32, y: f32, w: f32, h: f32| draw_rectangle(x - grow, y - grow, w + grow * 2.0, h + grow * 2.0, col);
            if style == 0 || style == 3 {
                bar(x + g, y - 1.0, s, 2.0);
                bar(x - g - s, y - 1.0, s, 2.0);
                bar(x - 1.0, y + g, 2.0, s);
                bar(x - 1.0, y - g - s, 2.0, s);
            }
            if style == 1 { draw_circle(x, y, s * 0.5 + grow, col); }
            if style == 3 { bar(x - 1.0, y - 1.0, 2.0, 2.0); }
            if style == 2 { draw_circle_lines(x, y, s + g - grow, 2.0 + grow * 2.0, col); }
        }
    }

    /// Reticolo mostrato mentre si mira con MP5K e M4.
    pub fn draw_reticle(&self, x: f32, y: f32) {
        let [style, color] = self.reticle;
        let col = COLORS[color].1;
        if style == 2 {
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                draw_line(x + dx * 4.0, y + dy * 4.0, x + dx * 12.0, y + dy * 12.0, 2.0, col);
            }
        }
        if style == 1 { draw_circle_lines(x, y, 12.0, 1.5, col); }
        draw_circle(x, y, 4.0, Color { a: 0.25, ..col });
        draw_circle(x, y, 2.0, col);
    }

    pub fn save(&self) {
        let mut s = format!("{} {} {} {} {} {}", self.sens, self.auto_hop as u8, self.speed as u8, self.fov, self.fullscreen as u8, self.volume);
        for k in &self.keys[..6] {
            s += &format!(" {}", KEYS.iter().position(|x| x == k).unwrap_or(0));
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
        s += &format!(" {}", KEYS.iter().position(|&x| x == self.keys[6]).unwrap_or(14));
        s += &format!(" {}", self.quality);
        for k in &self.keys[7..9] { s += &format!(" {}", KEYS.iter().position(|x| x == k).unwrap_or(0)); }
        s += &format!(" {} {} {}", self.show_fps as u8, self.touch_sens, self.touch_size);
        for k in &self.keys[9..] { s += &format!(" {}", KEYS.iter().position(|x| x == k).unwrap_or(0)); }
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
    /// Si disegna sopra quello che c'e' gia' (la partita o la scena del menu), che resta visibile a destra.
    pub fn menu(&mut self, profile: &mut PlayerProfile) -> bool {
        screen("impostazioni");
        let (a, u) = (area(), u());
        let edge = a.x + 640.0 * u;
        draw_rectangle(0.0, 0.0, edge, screen_height(), fade(FONDO, 0.97));
        gradient(Rect::new(edge, 0.0, screen_width() - edge, screen_height()), fade(FONDO, 0.97), fade(FONDO, 0.6));
        heading("Impostazioni");
        let top = a.y + 84.0 * u;
        let sections: Vec<(&str, usize)> = SECTIONS.into_iter().filter(|s| s.1 != 8 || touching()).collect();
        let open = sections.iter().position(|s| s.1 == self.tab).unwrap_or(0);
        if tabs() != 0 {
            let next = (open as i32 + tabs()).rem_euclid(sections.len() as i32) as usize;
            (self.tab, self.waiting) = (sections[next].1, None);
            select(next);
        }
        for (i, &(name, tab)) in sections.iter().enumerate() {
            let r = Rect::new(a.x - 12.0 * u, top + i as f32 * 36.0 * u, 190.0 * u, 34.0 * u);
            if line(name, r, self.tab == tab) || just_reached() { (self.tab, self.waiting) = (tab, None); }
        }
        let mut rows = Rows::new(a.x + 226.0 * u, top, 580.0 * u);
        let percent = |v: f32| format!("{:.0}%", v * 100.0);
        match self.tab {
            0 => {
                if rows.open("Nome", &profile.name, false) { profile.begin_edit(); }
                let step = rows.choice("Lingua", LANGUAGES[self.lang]);
                if step != 0 {
                    self.lang = (self.lang as i32 + step).rem_euclid(LANGUAGES.len() as i32) as usize;
                    set_language(self.lang);
                    self.save();
                }
                rows.space();
                let shown = format!("{:.2}", self.sens);
                rows.slider("Sensibilità", &mut self.sens, (0.25, 12.0), 0.05, &shown);
                rows.check("Mira assistita", &mut self.aim_mouse);
                rows.space();
                rows.check("Salto continuo", &mut self.auto_hop);
                rows.check("Mostra velocità", &mut self.speed);
            }
            1 => {
                let shown = format!("{:.0}°", self.fov);
                rows.slider("Campo visivo", &mut self.fov, (60.0, 120.0), 1.0, &shown);
                let mut full = self.fullscreen;
                if rows.check("Schermo intero", &mut full) { self.toggle_fullscreen(); }
                if rows.check("Mostra FPS", &mut self.show_fps) { self.save(); }
                let step = rows.choice("Qualità grafica", QUALITIES[self.quality]);
                if step != 0 {
                    self.quality = (self.quality as i32 + step).rem_euclid(3) as usize;
                    crate::gfx::set_quality(self.quality);
                    self.save();
                }
                // Preset comuni, dai portatili ai monitor ad alto refresh; 0 = nessun limite.
                const CAPS: [u32; 13] = [30, 45, 60, 75, 90, 120, 144, 165, 180, 240, 300, 360, 0];
                let step = rows.choice("Limite FPS", &if self.fps == 0 { "nessuno".to_string() } else { self.fps.to_string() });
                if step != 0 {
                    let i = CAPS.iter().position(|&c| c == self.fps).unwrap_or(6) as i32;
                    self.fps = CAPS[(i + step).rem_euclid(CAPS.len() as i32) as usize];
                    self.save();
                }
                thread_local!(static STARTED: Cell<Option<usize>> = const { Cell::new(None) });
                if STARTED.with(|s| s.replace(s.get().or(Some(self.quality)))).is_some_and(|q| q != self.quality) {
                    write("La levigatura dei bordi cambia al prossimo avvio", rows.x + 14.0 * u, rows.y + 26.0 * u, 17.0 * u, SALVIA, Face::Text);
                }
            }
            2 => {
                let mut level = |name: &str, v: &mut f32| { let shown = percent(*v); rows.slider(name, v, (0.0, 1.0), 0.05, &shown); };
                level("Volume generale", &mut self.volume);
                level("Armi", &mut self.vol_weapons);
                level("Passi, salti, esplosioni", &mut self.vol_effects);
                level("Colpi a segno e avvisi", &mut self.vol_signals);
                level("Musica e ambiente", &mut self.vol_music);
                write("Autori dei suoni: github.com/bozzooozzo/QuacherRust, tools/audio/fonti/CREDITI.md", rows.x + 14.0 * u, rows.y + 26.0 * u, 15.0 * u, SALVIA, Face::Text);
            }
            3 => {
                // Clic su un'azione, poi il nuovo tasto.
                let key = get_last_key_pressed();
                for (i, name) in ACTIONS.iter().enumerate() {
                    let waiting = self.waiting == Some(i);
                    let shown = if waiting { "premi un tasto".to_string() } else { key_name(self.keys[i]) };
                    if rows.open(name, &shown, waiting) { self.waiting = if waiting { None } else { Some(i) }; }
                }
                if let (Some(i), Some(k)) = (self.waiting, key.filter(|k| *k != KeyCode::Enter)) {
                    if KEYS.contains(&k) {
                        // se il tasto era già usato, le due azioni si scambiano
                        if let Some(j) = self.keys.iter().position(|&x| x == k) {
                            self.keys[j] = self.keys[i];
                        }
                        self.keys[i] = k;
                    }
                    self.waiting = None;
                    if k == KeyCode::Escape { return false; }
                }
            }
            5 => {
                let shown = format!("{:.1}", self.pad_sens);
                rows.slider("Sensibilità", &mut self.pad_sens, (0.3, 3.0), 0.1, &shown);
                rows.check("Inverti asse verticale", &mut self.pad_invert);
                rows.check("Mira assistita", &mut self.aim_pad);
                let shown = percent(self.aim_strength);
                rows.slider("Forza della mira assistita", &mut self.aim_strength, (0.1, 1.0), 0.05, &shown);
                rows.space();
                // Comandi su due colonne.
                let (x, y, w) = (rows.x, rows.y, (rows.w - 24.0 * u) * 0.5);
                for (k, (name, keys)) in PAD_KEYS.into_iter().enumerate() {
                    let mut cell = Rows::new(x + (k % 2) as f32 * (w + 24.0 * u), y + (k / 2) as f32 * 38.0 * u, w);
                    cell.fact(name, keys);
                }
            }
            8 => {
                let shown = format!("{:.1}", self.touch_sens);
                rows.slider("Sensibilità", &mut self.touch_sens, (0.3, 3.0), 0.1, &shown);
                let shown = percent(self.touch_size);
                rows.slider("Grandezza dei tasti", &mut self.touch_size, (0.7, 1.4), 0.05, &shown);
                rows.check("Mira assistita", &mut self.aim_pad);
            }
            6 => {
                let stats = Stats::load();
                let hs = if stats.kills > 0 { stats.headshots as f32 * 100.0 / stats.kills as f32 } else { 0.0 };
                let kd = stats.kills as f32 / stats.deaths.max(1) as f32;
                let (h, m) = (stats.seconds as u64 / 3600, stats.seconds as u64 / 60 % 60);
                rows.fact("Tempo di gioco", &format!("{h}:{m:02}"));
                rows.fact("Kill", &stats.kills.to_string());
                rows.fact("Morti", &stats.deaths.to_string());
                rows.fact("Kill per morte", &format!("{kd:.2}"));
                rows.fact("Colpi alla testa", &format!("{} ({hs:.0}%)", stats.headshots));
                rows.fact("Colpi sparati", &stats.shots.to_string());
            }
            7 => {
                let hold = |t| if t { "premi" } else { "tieni premuto" };
                let shown = percent(self.ads_sens);
                rows.slider("Sensibilità con mirino", &mut self.ads_sens, (0.1, 2.0), 0.05, &shown);
                let shown = percent(self.scope_sens);
                rows.slider("Sensibilità cecchino", &mut self.scope_sens, (0.1, 2.0), 0.05, &shown);
                rows.space();
                let mut zoom = |name: &str, fov: &mut f32, range: (f32, f32)| {
                    let mut z = 90.0 / *fov;
                    let shown = format!("{z:.1}x");
                    rows.slider(name, &mut z, range, 0.1, &shown);
                    if format!("{z:.1}x") != shown { *fov = 90.0 / z; }
                };
                zoom("Zoom mirino", &mut self.ads_fov, (1.2, 2.2));
                zoom("Zoom cecchino", &mut self.scope_fov, (2.7, 9.0));
                rows.space();
                self.ads_toggle ^= rows.choice("Mira con MP5K e M4", hold(self.ads_toggle)) != 0;
                self.sniper_toggle_aim ^= rows.choice("Mira con il cecchino", hold(self.sniper_toggle_aim)) != 0;
            }
            _ => {
                let side = 200.0 * u;
                rows.w = 540.0 * u;
                let turn = |v: usize, step: i32, n: i32| (v as i32 + step).rem_euclid(n) as usize;
                let y = rows.y;
                self.cross[0] = turn(self.cross[0], rows.choice("Forma", STYLES[self.cross[0]]), 5);
                self.cross[3] = turn(self.cross[3], rows.choice("Colore", COLORS[self.cross[3]].0), 5);
                for (i, name, hi) in [(1, "Dimensione", 20.0), (2, "Spazio al centro", 15.0)] {
                    let mut v = self.cross[i] as f32;
                    rows.slider(name, &mut v, (if i == 1 { 1.0 } else { 0.0 }, hi), 1.0, &self.cross[i].to_string());
                    self.cross[i] = v as usize;
                }
                rows.y = y + side + 18.0 * u;
                let y2 = rows.y;
                self.reticle[0] = turn(self.reticle[0], rows.choice("Forma con mirino", RETICLES[self.reticle[0]]), 3);
                self.reticle[1] = turn(self.reticle[1], rows.choice("Colore con mirino", COLORS[self.reticle[1]].0), 5);
                // Prova su chiaro e su scuro insieme.
                let x = rows.x + rows.w + 24.0 * u;
                for (y, aiming) in [(y, false), (y2, true)] {
                    draw_rectangle(x, y, side, side * 0.5, rgb(186, 196, 196));
                    draw_rectangle(x, y + side * 0.5, side, side * 0.5, rgb(74, 72, 64));
                    let (cx, cy) = (x + side * 0.5, y + side * 0.5);
                    if aiming { self.draw_reticle(cx, cy); } else { self.crosshair(cx, cy); }
                }
            }
        }
        let mut leave = action("Indietro", foot(0));
        // B: prima annulla la scelta del tasto, poi torna all'elenco delle sezioni, poi esce.
        if pad_back() {
            if self.waiting.take().is_none() {
                if NAV_SELECTED.with(Cell::get) < sections.len() { leave = true; } else { select(open); }
            }
        }
        leave |= self.waiting.is_none() && is_key_pressed(KeyCode::Escape);
        if leave { self.save(); }
        leave
    }
}

const SECTIONS: [(&str, usize); 9] = [("Gioco", 0), ("Video", 1), ("Audio", 2), ("Tasti", 3), ("Mira", 7), ("Mirino", 4), ("Pad", 5), ("Touch", 8), ("Statistiche", 6)];
const PAD_KEYS: [(&str, &str); 14] = [("Movimento", "LS"), ("Visuale", "RS"), ("Fuoco", "RT"), ("Mira", "LT"), ("Salto", "A"), ("Scivola", "B"), ("Accucciati", "R3"), ("Cambia arma", "RB"),
    ("Granate", "LB"), ("Arsenale", "X"), ("Classifica", "Back"), ("Pausa", "Start"), ("Bomba", "Y"), ("Ricarica", "X")];

/// Nome leggibile di un tasto.
pub fn key_name(k: KeyCode) -> String {
    let name = format!("{k:?}");
    match k {
        K::Space => tr("Spazio").into_owned(),
        K::LeftShift => "Shift".into(),
        K::LeftControl => "Ctrl".into(),
        K::LeftAlt => "Alt".into(),
        _ => name.strip_prefix("Key").unwrap_or(&name).to_string(),
    }
}

/// Simboli del killfeed.
#[derive(Clone, Copy)]
pub enum KillIcon { Headshot, Airshot, Noscope, Pierced }

impl KillIcon {
    pub fn width(self) -> f32 {
        u() * match self { KillIcon::Headshot => 23.0, KillIcon::Airshot => 38.0, KillIcon::Noscope => 23.0, KillIcon::Pierced => 25.0 }
    }

    /// `x` bordo sinistro, `cy` centro verticale; alto circa 24 u.
    pub fn draw(self, x: f32, cy: f32) {
        let u = u();
        match self {
            KillIcon::Headshot => icon("teschio", x, cy - 13.0 * u, 25.0 * u, WHITE),
            KillIcon::Airshot => icon("ali", x - u, cy - 12.0 * u, 23.0 * u, WHITE),
            KillIcon::Noscope => icon("noscope", x, cy - 12.0 * u, 24.0 * u, WHITE),
            KillIcon::Pierced => icon("attraverso", x, cy - 12.0 * u, 24.0 * u, WHITE),
        };
    }
}

/// Simbolo di `assets/gfx/ui`, alto `h`; ritorna la larghezza.
pub fn icon(name: &str, x: f32, y: f32, h: f32, color: Color) -> f32 {
    thread_local!(static ICONS: std::cell::RefCell<std::collections::HashMap<String, Texture2D>> = Default::default());
    let found = ICONS.with(|c| c.borrow().get(name).cloned());
    let texture = found.unwrap_or_else(|| {
        let mut img = crate::gfx::asset(&format!("ui/{name}.png")).and_then(|b| image::load_from_memory(&b).ok()).map(|i| i.to_rgba8()).unwrap_or_else(|| image::RgbaImage::new(1, 1));
        // I pixel trasparenti nascono neri: cosi' i bordi rimpiccioliti non si scuriscono.
        for p in img.pixels_mut().filter(|p| p[3] == 0) { *p = image::Rgba([255, 255, 255, 0]); }
        let t = Texture2D::from_miniquad_texture(crate::gfx::upload(img.width() as u16, img.height() as u16, &img));
        ICONS.with(|c| c.borrow_mut().insert(name.to_string(), t.clone()));
        t
    });
    let w = h * texture.width() / texture.height();
    draw_texture_ex(&texture, x.round(), y.round(), color, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    w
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
    fn confirm(&mut self) {
        self.name = self.input.trim().to_string();
        let _ = std::fs::write("quacher.profile", &self.name);
        (self.first_run, self.open) = (false, false);
    }
    pub fn begin_edit(&mut self) { self.input = self.name.clone(); self.open = true; }
    pub fn menu(&mut self) {
        if soft_input() {
            match type_screen(if self.first_run { "Come ti chiami?" } else { "Nome" }, &mut self.input, 20, false) {
                Typed::Stay => {}
                Typed::Done => self.confirm(),
                Typed::Cancel => if !self.first_run { self.input = self.name.clone(); self.open = false; },
            }
            return;
        }
        backdrop();
        screen("nome");
        let (a, u) = (area(), u());
        heading(if self.first_run { "Come ti chiami?" } else { "Nome" });
        while let Some(c) = get_char_pressed() { if !c.is_control() && self.input.chars().count() < 20 && (c.is_alphanumeric() || c == ' ' || c == '_' || c == '-') { self.input.push(c); } }
        if is_key_pressed(KeyCode::Backspace) { self.input.pop(); }
        let (y, size) = (a.y + 130.0 * u, 40.0 * u);
        write_raw(&self.input, a.x, y, size, OSSO, Face::Title);
        caret(a.x + width_raw(&self.input, size, Face::Title) + 3.0 * u, y, size);
        draw_rectangle(a.x, y + 14.0 * u, 460.0 * u, 2.0 * u, SALVIA);
        let ready = !self.input.trim().is_empty();
        if primary(if self.first_run { "Continua" } else { "Salva" }, Rect::new(a.x, y + 40.0 * u, 204.0 * u, 42.0 * u), ready) || ready && is_key_pressed(KeyCode::Enter) {
            self.confirm();
        }
        if !self.first_run && (action("Annulla", Rect::new(a.x + 214.0 * u, y + 40.0 * u, 204.0 * u, 42.0 * u)) || back()) { self.input = self.name.clone(); self.open = false; }
    }
}

#[derive(PartialEq)]
pub enum Typed { Stay, Done, Cancel }

/// Scrittura con la tastiera a schermo, per controller e touch (quella vera funziona lo stesso).
/// `code`: solo lettere e cifre, e si conferma da solo quando e' completo.
pub fn type_screen(title: &str, text: &mut String, max: usize, code: bool) -> Typed {
    backdrop();
    screen("tastiera");
    let (a, u) = (area(), u());
    heading(title);
    while let Some(c) = get_char_pressed() { if text.chars().count() < max && if code { c.is_ascii_alphanumeric() } else { c.is_alphanumeric() || " _-".contains(c) } { text.push(c); } }
    if is_key_pressed(KeyCode::Backspace) { text.pop(); }
    let (y, size) = (a.y + 124.0 * u, 44.0 * u);
    let shown = if code { text.to_uppercase() } else { text.clone() };
    write_raw(&shown, a.x, y, size, OSSO, Face::Title);
    caret(a.x + width_raw(&shown, size, Face::Title) + 3.0 * u, y, size);
    draw_rectangle(a.x, y + 14.0 * u, 620.0 * u, 2.0 * u, SALVIA);
    // Maiuscola a inizio parola, come sul telefono.
    let upper = code || text.is_empty() || text.ends_with(' ');
    let (key, gap) = (vec2(94.0, 62.0) * u, 7.0 * u);
    let top = y + 46.0 * u;
    for (r, row) in ["1234567890", "QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM_-"].iter().enumerate() {
        for (k, c) in row.chars().enumerate() {
            if code && !c.is_ascii_alphanumeric() { continue; }
            let c = if upper { c } else { c.to_ascii_lowercase() };
            let x = a.x + k as f32 * (key.x + gap) + [0.0, 0.0, 24.0, 48.0][r] * u;
            if tile_text(&c.to_string(), Rect::new(x, top + r as f32 * (key.y + gap), key.x, key.y)) && text.chars().count() < max { text.push(c); }
        }
    }
    let cancel = action("Annulla", foot(0)) || back();
    if !code && action("Spazio", foot(1)) && text.chars().count() < max && !text.is_empty() { text.push(' '); }
    if action("Cancella", foot(2)) { text.pop(); }
    let ready = if code { text.chars().count() == max } else { !text.trim().is_empty() };
    if primary("Conferma", foot_right(), ready) || ready && is_key_pressed(KeyCode::Enter) { return Typed::Done; }
    if cancel { Typed::Cancel } else { Typed::Stay }
}

/// Tasto della tastiera a schermo: un carattere al centro.
fn tile_text(c: &str, r: Rect) -> bool {
    let t = touch(r);
    let ink = plate(r, t, 0.09);
    let size = r.h * 0.56;
    write_raw(c, r.x + (r.w - width_raw(c, size, Face::Strong)) * 0.5, r.y + r.h * 0.5 + size * 0.33, size, ink, Face::Strong);
    t.press
}

/// Cursore di scrittura lampeggiante.
pub fn caret(x: f32, y: f32, size: f32) {
    if get_time() % 1.0 < 0.55 { draw_rectangle(x.round(), y - size * 0.72, (size * 0.06).max(2.0), size * 0.84, OSSO); }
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
        let open = || -> Result<(std::net::IpAddr, igd_next::Gateway), Box<dyn std::error::Error>> {
            let local = std::net::SocketAddr::new(lan, port);
            let gw = igd_next::search_gateway(Default::default())?;
            gw.add_port(igd_next::PortMappingProtocol::UDP, port, local, 14400, "quacher")?;
            Ok((gw.get_external_ip()?, gw))
        };
        let opened = open();
        let msg = match opened.as_ref().map(|o| o.0) {
            // IP privato o 100.64.x.x: l'operatore condivide l'indirizzo (CGNAT).
            Ok(std::net::IpAddr::V4(ip)) if ip.is_private() || (ip.octets()[0] == 100 && (64..128).contains(&ip.octets()[1])) => {
                trf("CGNAT: da internet non sei raggiungibile, usa Tailscale. In LAN: {}", &[&lan.to_string()])
            }
            Ok(ip) => trf("Internet: {}   Stessa rete: {}", &[&ip.to_string(), &lan.to_string()]),
            Err(_) => trf("Porta NON aperta: usa Tailscale o inoltra UDP {}. In LAN: {}", &[&port.to_string(), &lan.to_string()]),
        };
        let _ = tx.send(msg);
        // La porta resta aperta solo finche' si ospita: si rinnova ogni ora e si chiude all'uscita.
        let Ok((_, gw)) = opened else { return };
        let local = std::net::SocketAddr::new(lan, port);
        let mut since = std::time::Instant::now();
        while tx.send(String::new()).is_ok() {
            std::thread::sleep(std::time::Duration::from_secs(1));
            if since.elapsed().as_secs() >= 3600 {
                let _ = gw.add_port(igd_next::PortMappingProtocol::UDP, port, local, 14400, "quacher");
                since = std::time::Instant::now();
            }
        }
        let _ = gw.remove_port(igd_next::PortMappingProtocol::UDP, port);
    });
    rx
}

// ====================== Armi ======================

/// Portata relativa di ogni arma (0..1), nell'ordine di WEAPONS.

pub fn weapon_icon(id: usize, x: f32, y: f32, w: f32, color: Color) { crate::weapon::icon(id, x, y, w, color) }

// ====================== Scelta della mappa ======================

/// Pianta di una mappa: rettangoli (x, z, larghezza, profondita', altezza 0..1) e limiti.
struct Plan { rects: Vec<[f32; 5]>, spawns: Vec<Vec2>, teams: crate::maps::Teams, bounds: Rect }

fn plan_of(text: &str) -> std::rc::Rc<Plan> {
    thread_local!(static PLANS: std::cell::RefCell<std::collections::HashMap<String, std::rc::Rc<Plan>>> = Default::default());
    if let Some(p) = PLANS.with(|c| c.borrow().get(text).cloned()) { return p; }
    let (mut brushes, spawns, _) = crate::maps::parse(text);
    brushes.retain(|b| !b.hidden);
    let side = |b: &crate::physics::Brush| (b.max.x - b.min.x).max(b.max.z - b.min.z);
    let biggest = brushes.iter().map(side).fold(0.0f32, f32::max);
    // I limiti vengono da cio' che sta dentro: pavimento e muri di cinta sono spesso molto piu' larghi.
    let inner = brushes.iter().filter(|b| side(b) < biggest * 0.5).flat_map(|b| [(b.min.x, b.min.z), (b.max.x, b.max.z)]);
    let points: Vec<(f32, f32)> = inner.chain(spawns.iter().map(|s| (s.x, s.z))).collect();
    let fold = |f: fn(f32, f32) -> f32, k: fn(&(f32, f32)) -> f32, start| points.iter().map(k).fold(start, f);
    let (x0, x1) = (fold(f32::min, |p| p.0, f32::MAX), fold(f32::max, |p| p.0, f32::MIN));
    let (z0, z1) = (fold(f32::min, |p| p.1, f32::MAX), fold(f32::max, |p| p.1, f32::MIN));
    let bounds = if x0 < x1 && z0 < z1 { Rect::new(x0 - 32.0, z0 - 32.0, x1 - x0 + 64.0, z1 - z0 + 64.0) } else { Rect::new(-512.0, -512.0, 1024.0, 1024.0) };
    // I soffitti coprirebbero tutto.
    brushes.retain(|b| b.min.y < 64.0 || (b.max.x - b.min.x) * (b.max.z - b.min.z) < bounds.w * bounds.h * 0.04);
    brushes.sort_by(|a, b| a.max.y.total_cmp(&b.max.y));
    let ground = crate::maps::parse(text).0.into_iter().find(|b| b.soup.is_some()).map(|b| private_plan(&b, &spawns));
    if let Some((rects, bounds)) = ground {
        let plan = std::rc::Rc::new(Plan { rects, spawns: spawns.iter().map(|s| vec2(s.x, s.z)).collect(), teams: crate::maps::teams(text), bounds });
        PLANS.with(|c| c.borrow_mut().insert(text.to_string(), plan.clone()));
        return plan;
    }
    let rects = brushes.iter().filter_map(|b| {
        let (x0, x1) = (b.min.x.max(bounds.x), b.max.x.min(bounds.right()));
        let (z0, z1) = (b.min.z.max(bounds.y), b.max.z.min(bounds.bottom()));
        (x1 > x0 && z1 > z0).then_some([x0, z0, x1 - x0, z1 - z0, (b.max.y / 160.0).clamp(0.0, 1.0)])
    }).collect();
    let plan = std::rc::Rc::new(Plan { rects, spawns: spawns.iter().map(|s| vec2(s.x, s.z)).collect(), teams: crate::maps::teams(text), bounds });
    PLANS.with(|c| c.borrow_mut().insert(text.to_string(), plan.clone()));
    plan
}

/// Pianta di una mappa privata: le zone dove si cammina, partendo dagli spawn, colorate secondo la quota.
fn private_plan(b: &crate::physics::Brush, spawns: &[Vec3]) -> (Vec<[f32; 5]>, Rect) {
    let area = Rect::new(b.min.x, b.min.z, b.max.x - b.min.x, b.max.z - b.min.z);
    let cell = (area.w.max(area.h) / 420.0).max(16.0);
    let (nx, nz) = ((area.w / cell) as usize + 1, (area.h / cell) as usize + 1);
    let map = std::slice::from_ref(b);
    let size = vec3(15.0, 27.0, 15.0); // quanto chi cammina: valgono anche i blocchi invisibili
    let center = |x: usize, z: usize, y: f32| vec3(area.x + (x as f32 + 0.5) * cell, y, area.y + (z as f32 + 0.5) * cell);
    let mut floor = vec![f32::NAN; nx * nz];
    let mut open: std::collections::VecDeque<(usize, usize)> = Default::default();
    for s in spawns {
        let (x, z) = (((s.x - area.x) / cell) as usize, ((s.z - area.y) / cell) as usize);
        if x < nx && z < nz && floor[z * nx + x].is_nan() { floor[z * nx + x] = s.y; open.push_back((x, z)); }
    }
    while let Some((x, z)) = open.pop_front() {
        let foot = floor[z * nx + x];
        for (i, j) in [(x.wrapping_sub(1), z), (x + 1, z), (x, z.wrapping_sub(1)), (x, z + 1)] {
            if i >= nx || j >= nz || !floor[j * nx + i].is_nan() { continue; }
            // camminando, o saltando sopra un gradone
            let Some(y) = [18.0, 45.0].map(|up| foot + up + 28.0).into_iter().find(|y| {
                crate::physics::trace(center(x, z, foot + 28.5), center(x, z, *y), size, map).0 >= 1.0 && crate::physics::trace(center(x, z, *y), center(i, j, *y), size, map).0 >= 1.0
            }) else { continue };
            let to = center(i, j, y);
            let f = crate::physics::trace(to, to - Vec3::Y * 500.0, size, map).0;
            if f >= 1.0 { continue; }
            floor[j * nx + i] = y - 500.0 * f - 27.0;
            open.push_back((i, j));
        }
    }
    let (low, high) = floor.iter().filter(|v| !v.is_nan()).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let rows: Vec<Vec<f32>> = floor.chunks(nx).map(|r| r.iter().map(|v| if v.is_nan() { -1.0 } else { ((v - low) / (high - low).max(1.0) * 12.0).round() / 12.0 }).collect()).collect();
    let (mut rects, mut lo, mut hi) = (vec![], Vec2::INFINITY, Vec2::NEG_INFINITY);
    for (z, row) in rows.iter().enumerate() {
        let mut x = 0;
        while x < nx {
            let n = row[x..].iter().take_while(|v| **v == row[x]).count();
            if row[x] >= 0.0 {
                let r = [area.x + x as f32 * cell, area.y + z as f32 * cell, n as f32 * cell, cell, row[x].max(0.02)];
                (lo, hi) = (lo.min(vec2(r[0], r[1])), hi.max(vec2(r[0] + r[2], r[1] + r[3])));
                rects.push(r);
            }
            x += n;
        }
    }
    (rects, if lo.x < hi.x { Rect::new(lo.x - 48.0, lo.y - 48.0, hi.x - lo.x + 96.0, hi.y - lo.y + 96.0) } else { Rect::new(-512.0, -512.0, 1024.0, 1024.0) })
}

/// Dove cade un punto della mappa nella pianta disegnata dentro `r`.
pub fn plan_point(text: &str, r: Rect, p: Vec3) -> Vec2 {
    let b = plan_of(text).bounds;
    let k = (r.w / b.w).min(r.h / b.h);
    vec2(r.x + (p.x - b.x) * k, r.y + (r.h - b.h * k) * 0.5 + (p.z - b.y) * k)
}

/// Pianta vista dall'alto dentro `r`, in proporzione: piu' chiaro = piu' alto, i punti sono gli arrivi.
pub fn draw_plan(text: &str, r: Rect) {
    let p = plan_of(text);
    let k = (r.w / p.bounds.w).min(r.h / p.bounds.h);
    let (ox, oy) = (r.x, r.y + (r.h - p.bounds.h * k) * 0.5);
    draw_rectangle(ox, oy, p.bounds.w * k, p.bounds.h * k, PIANO);
    for b in &p.rects {
        let color = if b[4] <= 0.01 { mix(PIANO, FONDO, 0.55) } else { mix(rgb(84, 97, 86), rgb(196, 201, 189), b[4]) };
        draw_rectangle(ox + (b[0] - p.bounds.x) * k, oy + (b[1] - p.bounds.y) * k, (b[2] * k).max(1.0), (b[3] * k).max(1.0), color);
    }
    if !p.teams.sites.is_empty() {
        // CQB: siti e partenze delle due squadre
        let at = |v: &Vec3| (ox + (v.x - p.bounds.x) * k, oy + (v.z - p.bounds.y) * k);
        for (i, (lo, hi)) in p.teams.sites.iter().enumerate() {
            let ((x0, y0), (x1, y1)) = (at(lo), at(hi));
            draw_rectangle(x0, y0, x1 - x0, y1 - y0, fade(rgb(217, 178, 48), 0.85));
            let (t, s) = (["A", "B"][i.min(1)], 17.0 * u());
            write_raw(t, (x0 + x1 - width_raw(t, s, Face::Strong)) * 0.5, (y0 + y1) * 0.5 + s * 0.33, s, INCHIOSTRO, Face::Strong);
        }
        for (list, color) in [(&p.teams.attack, rgb(230, 120, 40)), (&p.teams.defend, crate::hud::AMICI)] {
            for s in list { let (x, y) = at(s); draw_circle(x, y, (3.0 * u()).max(2.0), color); }
        }
        return;
    }
    for s in &p.spawns { draw_circle(ox + (s.x - p.bounds.x) * k, oy + (s.y - p.bounds.y) * k, (2.5 * u()).max(2.0), MINIO); }
}

/// Elenco delle mappe per categoria con la pianta accanto. Serve a preparare la partita e al voto.
#[derive(Default)]
pub struct Browser { list: Vec<(String, String)>, category: usize, pub chosen: Option<usize>, scroll: usize, last: f64 }

impl Browser {
    /// Ricarica l'elenco (anche i file aggiunti in assets/maps) tenendo la scelta precedente.
    pub fn open(&mut self) {
        let before = self.map().map(|m| m.0.clone());
        self.list = crate::maps::all();
        self.chosen = self.list.iter().position(|m| Some(&m.0) == before.as_ref());
    }

    /// Tutte le mappe, lette dal disco solo la prima volta.
    pub fn all(&mut self) -> &[(String, String)] {
        if self.list.is_empty() { self.open(); }
        &self.list
    }

    pub fn map(&self) -> Option<&(String, String)> { self.list.get(self.chosen?) }

    /// Ritorna true con il doppio clic su una mappa.
    pub fn show(&mut self, categories: &[&str]) -> bool {
        self.all();
        let (a, u) = (area(), u());
        self.category = self.category.min(categories.len() - 1);
        let mut x = a.x - 12.0 * u;
        if tabs() != 0 { (self.category, self.scroll) = ((self.category as i32 + tabs()).rem_euclid(categories.len() as i32) as usize, 0); }
        if categories.len() > 1 {
            for (i, name) in categories.iter().enumerate() {
                let w = width(name, 19.0 * u, Face::Text) + 24.0 * u;
                if line(name, Rect::new(x, a.y + 64.0 * u, w, 34.0 * u), i == self.category) { (self.category, self.scroll) = (i, 0); }
                x += w + 4.0 * u;
            }
        }
        let shown: Vec<usize> = (0..self.list.len()).filter(|&i| crate::maps::category(&self.list[i].0) == categories[self.category]).collect();
        if !self.chosen.is_some_and(|c| shown.contains(&c)) { self.chosen = shown.first().copied(); }
        let top = a.y + 116.0 * u;
        let (row, bottom) = (32.0 * u, a.bottom() - 62.0 * u);
        let fits = ((bottom - top) / row) as usize;
        let list_area = Rect::new(a.x - 12.0 * u, top, 290.0 * u, bottom - top);
        let extra = shown.len().saturating_sub(fits);
        if list_area.contains(mouse_position().into()) { self.scroll = (self.scroll as i32 - mouse_wheel().1.signum() as i32 * (mouse_wheel().1 != 0.0) as i32).clamp(0, extra as i32) as usize; }
        // Con la tastiera la lista segue la scelta.
        if let Some(at) = shown.iter().position(|i| Some(*i) == self.chosen).filter(|_| PAD_NAV.with(Cell::get)) {
            let scroll = self.scroll.clamp((at + 2).saturating_sub(fits).min(extra), at.saturating_sub(1).min(extra));
            // L'elenco scorre sotto la selezione: la selezione resta sulla stessa mappa.
            if NAV_SELECTED.with(Cell::get) + self.scroll == ITEMS.with(|i| i.borrow().len()) + at { NAV_SELECTED.with(|v| v.set((v.get() + self.scroll).saturating_sub(scroll))); }
            self.scroll = scroll;
        }
        let mut play = false;
        for (i, &m) in shown.iter().skip(self.scroll).take(fits).enumerate() {
            // Il nome senza la categoria tra parentesi: e' gia' scritta sopra.
            let name = self.list[m].0.split(" (").next().unwrap_or_default();
            if line(name, Rect::new(list_area.x, top + i as f32 * row, list_area.w, row - 2.0 * u), self.chosen == Some(m)) {
                play = self.chosen == Some(m) && (get_time() - self.last < 0.4 || PAD_NAV.with(Cell::get));
                (self.chosen, self.last) = (Some(m), get_time());
            } else if just_reached() { self.chosen = Some(m); }
        }
        if extra > 0 {
            let h = (bottom - top) * fits as f32 / shown.len() as f32;
            draw_rectangle(list_area.right() + 6.0 * u, top + (bottom - top - h) * self.scroll as f32 / extra as f32, 3.0 * u, h, fade(OSSO, 0.35));
        }
        if let Some((_, text)) = self.map() { draw_plan(text, Rect::new(a.x + 316.0 * u, top, 460.0 * u, bottom - top)); }
        play
    }
}

const CATEGORIES: [&str; 5] = ["Arena", "Competitiva", "Surf", "Sandbox", "CQB"];
pub fn categories(cqb: bool) -> &'static [&'static str] { if cqb { &["CQB"] } else { &CATEGORIES } }

/// Preparazione della partita: mappa e regole.
pub struct Setup { pub level: usize, pub limit: i32, pub minutes: i32, pub bots: usize, pub cqb: bool, pub squad_bots: usize, pub rules: crate::bomb::Rules, pub maps: Browser }
#[derive(PartialEq)]
pub enum SetupChoice { Stay, Back, Start, Arsenal }

impl Setup {
    pub fn new() -> Self { Setup { level: 2, limit: 20, minutes: 10, bots: 3, cqb: false, squad_bots: 9, rules: Default::default(), maps: Browser::default() } }

    pub fn menu(&mut self, mode: crate::game::Mode) -> SetupChoice {
        use crate::game::{LEVELS, Mode};
        backdrop();
        screen("partita");
        heading(match mode {
            Mode::Practice => "Pratica", Mode::Host => "Nuova stanza", Mode::Deathmatch => "Deathmatch",
            Mode::HandicapRoulette => "Handicap Roulette", Mode::GunGame => "Corsa alle armi", Mode::Siege => "CQB",
        });
        let play = self.maps.show(categories(mode == Mode::Siege || mode == Mode::Host && self.cqb));
        let (a, u) = (area(), u());
        if mode != Mode::Practice {
            let mut rows = Rows::new(a.x + 800.0 * u, a.y + 116.0 * u, a.right() - a.x - 800.0 * u);
            if mode == Mode::Host && rows.choice("Regole", if self.cqb { "CQB" } else { "Arena" }) != 0 {
                self.cqb = !self.cqb;
                self.maps.chosen = None;
            }
            let teams = mode == Mode::Siege || mode == Mode::Host && self.cqb;
            if teams { self.squad_bots = (self.squad_bots as i32 + rows.choice("Bot", &self.squad_bots.to_string())).rem_euclid(10) as usize; }
            else if mode == Mode::Host { self.bots = (self.bots as i32 + rows.choice("Bot", &self.bots.to_string())).rem_euclid(7) as usize; }
            if mode != Mode::GunGame { self.level = (self.level as i32 + rows.choice("Livello bot", LEVELS[self.level].0)).rem_euclid(LEVELS.len() as i32) as usize; }
            if teams {
                self.rules.rounds = (self.rules.rounds as i32 + rows.choice("Round", &self.rules.rounds.to_string()) * 2).clamp(2, 30) as u32;
                let s = self.rules.seconds;
                self.rules.seconds = (s as i32 + rows.choice("Durata del round", &format!("{}:{:02}", s / 60, s % 60)) * 15).clamp(60, 300) as u32;
                rows.check("Spareggio", &mut self.rules.overtime);
                rows.check("Bunnyhop", &mut self.rules.bhop);
            } else {
            let step = if self.limit >= 50 { 10 } else if self.limit >= 10 { 5 } else { 1 };
            self.limit = (self.limit + rows.choice("Kill", &self.limit.to_string()) * step).clamp(1, 200);
            let time = if self.minutes == 0 { "no".to_string() } else { trf("{} min", &[&self.minutes.to_string()]) };
            self.minutes = (self.minutes + rows.choice("Tempo", &time) * 5).rem_euclid(35);
            }
        }
        if action("Indietro", foot(0)) || back() { return SetupChoice::Back; }
        if mode != Mode::GunGame && action("Arsenale", foot(1)) { return SetupChoice::Arsenal; }
        let start = primary(if mode == Mode::Host { "Apri la stanza" } else { "Gioca" }, foot_right(), self.maps.chosen.is_some());
        if start || play { SetupChoice::Start } else { SetupChoice::Stay }
    }
}

/// Attesa mentre la mappa si prepara; per il primo istante solo il fondo, cosi' le mappe veloci non lampeggiano.
pub fn loading(name: &str, text: &str, since: f64) {
    backdrop();
    screen("caricamento");
    let k = ((since - 0.3) / 0.25).clamp(0.0, 1.0) as f32;
    if k <= 0.0 { return; }
    let (a, u) = (area(), u());
    write(name, a.x, a.y + 36.0 * u, fit_face(name, 48.0 * u, a.w, Face::Title), fade(OSSO, k), Face::Title);
    write("Preparo la mappa", a.x, a.bottom() - 22.0 * u, 18.0 * u, fade(SALVIA, k), Face::Text);
    draw_rectangle(a.x, a.bottom() - 4.0 * u, 460.0 * u, 3.0 * u, fade(OSSO, 0.15 * k));
    draw_rectangle(a.x, a.bottom() - 4.0 * u, 460.0 * u * crate::world::loading(), 3.0 * u, fade(OSSO, k));
    if k >= 1.0 { draw_plan(text, Rect::new(a.x, a.y + 84.0 * u, a.w, a.h - 150.0 * u)); }
}

// ====================== Font dell'interfaccia ======================
// Latino e cirillico (testo, neretto, titoli), poi cinese (testo, neretto).
thread_local!(static FONTS: std::cell::RefCell<(Vec<Font>, Vec<Font>)> = Default::default());

/// Sofia Sans (SIL OFL) incluso nell'eseguibile, con il cirillico; Noto Sans per il cinese.
/// Per cambiare carattere basta mettere assets/fonts/ui.ttf (testo) e ui-bold.ttf (titoli) accanto al gioco.
pub fn load_fonts() {
    let load = |custom: &str, embedded: &[u8]| {
        let font = std::fs::read(custom).ok().and_then(|b| load_ttf_font_from_bytes(&b).ok()).or_else(|| load_ttf_font_from_bytes(embedded).ok());
        font.map(|mut f| { f.set_filter(FilterMode::Linear); f })
    };
    let latin = [("ui.ttf", include_bytes!("../assets/fonts/SofiaSansSemiCondensed-Medium.ttf") as &[u8]), ("ui.ttf", include_bytes!("../assets/fonts/SofiaSansSemiCondensed-Bold.ttf")),
        ("ui-bold.ttf", include_bytes!("../assets/fonts/SofiaSansExtraCondensed-ExtraBold.ttf"))];
    let chinese = [("ui-cjk.otf", include_bytes!("../assets/fonts/NotoSansSC-Regular-sub.otf") as &[u8]), ("ui-cjk-bold.otf", include_bytes!("../assets/fonts/NotoSansSC-Bold-sub.otf"))];
    let all = |list: &[(&str, &[u8])]| list.iter().filter_map(|(name, bytes)| load(&format!("assets/fonts/{name}"), bytes)).collect();
    FONTS.with(|f| *f.borrow_mut() = (all(&latin), all(&chinese)));
}

/// Corpo del carattere ridotto quanto basta perche' il testo stia in `max` pixel.
pub fn fit(text: &str, size: f32, max: f32) -> f32 { fit_face(text, size, max, if size >= TITLE { Face::Title } else { Face::Text }) }

pub fn fit_face(text: &str, size: f32, max: f32, face: Face) -> f32 {
    let w = width(text, size, face);
    if w > max { (size * max / w).floor().max(8.0) } else { size }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Face { Text, Strong, Title }

/// Da questo corpo in su `draw_text` usa il carattere dei titoli.
const TITLE: f32 = 36.0;

/// Esegue `f` con il font giusto e il corpo in pixel interi (niente lettere sfocate).
fn with_font<R>(text: &str, size: f32, face: Face, f: impl FnOnce(Option<&Font>, u16) -> R) -> R {
    let chinese = text.chars().any(|c| c >= '\u{2e80}');
    FONTS.with(|fonts| {
        let fonts = fonts.borrow();
        let font = if chinese { fonts.1.get((face != Face::Text) as usize) } else { fonts.0.get(face as usize) };
        // Il cinese riempie tutto il quadrato: a parita' di corpo sembra piu' grande.
        f(font, (size * if chinese { 0.86 } else { 1.0 }).round().max(1.0) as u16)
    })
}

/// Scrive senza tradurre: nomi, codici, messaggi dei giocatori.
pub fn write_raw(text: &str, x: f32, y: f32, size: f32, color: Color, face: Face) {
    with_font(text, size, face, |font, font_size| draw_text_ex(text, x.round(), y.round(), TextParams { font, font_size, color, ..Default::default() }));
}
pub fn width_raw(text: &str, size: f32, face: Face) -> f32 { with_font(text, size, face, |font, s| macroquad::text::measure_text(text, font, s, 1.0).width) }

/// Scrive nella lingua scelta; `y` e' la riga di base.
pub fn write(text: &str, x: f32, y: f32, size: f32, color: Color, face: Face) { write_raw(&tr(text), x, y, size, color, face); }
pub fn width(text: &str, size: f32, face: Face) -> f32 { width_raw(&tr(text), size, face) }
/// Come `write`, allineato a destra su `x`.
pub fn right(text: &str, x: f32, y: f32, size: f32, color: Color, face: Face) { write(text, x - width(text, size, face), y, size, color, face); }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_selezione_va_verso_la_voce_piu_vicina() {
        let r = |x: f32, y: f32, w: f32| (Rect::new(x, y, w, 34.0), false);
        // Sezioni a sinistra (0-2), righe a destra (3-4), due comandi in fondo (5-6), come nelle impostazioni.
        let items = [r(0.0, 0.0, 190.0), r(0.0, 36.0, 190.0), r(0.0, 72.0, 190.0), r(230.0, 0.0, 580.0), r(230.0, 40.0, 580.0), r(0.0, 600.0, 200.0), r(214.0, 600.0, 200.0)];
        let go = |from, x, y| neighbour(&items, from, ivec2(x, y));
        assert_eq!((go(0, 0, 1), go(2, 0, 1), go(1, 1, 0)), (Some(1), Some(5), Some(4)));
        assert_eq!((go(4, -1, 0), go(3, 0, 1), go(4, 0, 1)), (Some(1), Some(4), Some(6)));
        assert_eq!((go(5, 1, 0), go(6, 0, -1), go(5, 0, 1)), (Some(6), Some(4), Some(0)), "dal fondo si torna in cima");
        assert_eq!((go(0, -1, 0), go(0, 0, -1)), (None, Some(5)));
    }
}
