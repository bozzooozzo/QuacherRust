//! Dotazioni salvate (5 per Arena, 5 per CQB) e schermata per sceglierle e modificarle.
use crate::game::{self, Mode, WEAPONS};
use crate::grenades::{self, FRAG};
use crate::i18n::{tr, trf};
use crate::ui::{self, area, fade, fit_face, foot, foot_right, right, u, width, width_raw, write, write_raw, Face, INCHIOSTRO, OSSO, PIANO, SALVIA};
use macroquad::prelude::*;

/// Quello che il gioco (e chi ospita) deve sapere di una dotazione.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Kit { pub weapons: [usize; 3], pub grenades: [u8; 5] }

impl Kit {
    pub fn default_for(mode: Mode) -> Self {
        Kit { weapons: game::default_loadout(mode), grenades: if mode == Mode::Siege { [1, 2, 1, 0, 0] } else { [0; 5] } }
    }
    pub fn valid(&self, mode: Mode) -> bool {
        game::loadout_valid(mode, &self.weapons) && grenades_valid(&self.grenades) && (mode == Mode::Siege || self.grenades == [0; 5])
    }
}

fn grenades_valid(g: &[u8; 5]) -> bool {
    g.iter().zip(grenades::LIMITS).all(|(n, max)| *n <= max) && g.iter().map(|&n| n as u32).sum::<u32>() <= grenades::MAX_CARRIED as u32
}

#[derive(Clone, PartialEq, Debug)]
pub struct Preset { pub name: String, pub weapons: Vec<usize>, pub grenades: [u8; 5] }

/// Da dove viene o dove finisce cio' che si trascina.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item { Slot(usize), Weapon(usize), Pouch(usize), Grenade(usize) }

impl Preset {
    pub fn kit(&self) -> Kit {
        let w = |i: usize| self.weapons.get(i).copied().unwrap_or(self.weapons[0]);
        Kit { weapons: [w(0), w(1), w(2)], grenades: self.grenades }
    }

    /// Granate una per una, come occupano le tasche.
    fn pouch(&self) -> Vec<usize> {
        self.grenades.iter().enumerate().flat_map(|(k, &n)| std::iter::repeat_n(k + FRAG, n as usize)).collect()
    }

    fn change_grenade(&mut self, id: usize, step: i32) {
        let mut g = self.grenades;
        let k = id - FRAG;
        g[k] = (g[k] as i32 + step).max(0) as u8;
        if grenades_valid(&g) { self.grenades = g; }
    }

    /// Clic su un'arma: la toglie se c'e' gia', altrimenti va nel primo posto libero o al posto di `slot`.
    fn click(&mut self, id: usize, slot: &mut usize) {
        if let Some(i) = self.weapons.iter().position(|&w| w == id) {
            if self.weapons.len() > 1 { self.weapons.remove(i); }
        } else if self.weapons.len() < 3 {
            self.weapons.push(id);
            *slot = self.weapons.len() - 1;
        } else {
            self.weapons[*slot] = id;
        }
        *slot = (*slot).min(self.weapons.len() - 1);
    }

    /// Rilascio di `from` su `to` (None = fuori da ogni riquadro).
    fn drop(&mut self, from: Item, to: Option<Item>, slot: &mut usize) {
        match (from, to) {
            (Item::Slot(a), Some(Item::Slot(b))) if a < self.weapons.len() => {
                let b = b.min(self.weapons.len() - 1);
                self.weapons.swap(a, b);
                *slot = b;
            }
            (Item::Slot(a), None | Some(Item::Weapon(_))) if a < self.weapons.len() && self.weapons.len() > 1 => {
                self.weapons.remove(a);
                *slot = (*slot).min(self.weapons.len() - 1);
            }
            (Item::Weapon(id), Some(Item::Slot(b))) => {
                match self.weapons.iter().position(|&w| w == id) {
                    Some(a) => { let b = b.min(self.weapons.len() - 1); self.weapons.swap(a, b); *slot = b; }
                    None if b < self.weapons.len() => { self.weapons[b] = id; *slot = b; }
                    None => { self.weapons.push(id); *slot = self.weapons.len() - 1; }
                }
            }
            (Item::Grenade(id), Some(Item::Pouch(b))) => {
                let before = self.grenades;
                // su una tasca piena prende il posto di quella che c'era
                if self.grenades.iter().sum::<u8>() >= grenades::MAX_CARRIED {
                    if let Some(&old) = self.pouch().get(b) { self.change_grenade(old, -1); }
                }
                let freed = self.grenades;
                self.change_grenade(id, 1);
                if self.grenades == freed { self.grenades = before; }
            }
            (Item::Pouch(a), None | Some(Item::Grenade(_))) => if let Some(&old) = self.pouch().get(a) { self.change_grenade(old, -1); },
            _ => {}
        }
    }
}

const FILE: &str = "quacher.loadout";
const GROUPS: [&str; 2] = ["arena", "cqb"];
/// Modalita' che rappresenta le regole di ogni gruppo.
const MODES: [Mode; 2] = [Mode::Deathmatch, Mode::Siege];

fn group(mode: Mode) -> usize { (mode == Mode::Siege) as usize }

fn default_preset(group: usize, i: usize) -> Preset {
    const DEFAULTS: [[(&str, &[usize], [u8; 5]); 5]; 2] = [
        [("Razzi", &[6, 3, 8], [0; 5]), ("Ravvicinato", &[2, 1, 7], [0; 5]), ("Precisione", &[9, 3, 1], [0; 5]), ("Esplosivi", &[6, 5, 4], [0; 5]), ("Energia", &[8, 7, 6], [0; 5])],
        [("Equilibrato", &[10, 11, 9], [1, 2, 1, 0, 0]), ("Irruzione", &[10, 11, 9], [1, 2, 0, 1, 0]), ("Copertura", &[11, 10, 9], [0, 1, 1, 1, 1]), ("Tiratore", &[9, 11, 10], [1, 1, 1, 0, 1]), ("Assalto", &[11, 10, 9], [1, 1, 1, 1, 0])],
    ];
    let (name, weapons, grenades) = DEFAULTS[group][i];
    Preset { name: name.into(), weapons: weapons.to_vec(), grenades }
}

fn clean_name(s: &str) -> String { s.chars().filter(|c| !c.is_control() && *c != '|').take(16).collect() }

/// I dieci preset e quello attivo di ogni gruppo.
#[derive(Clone, PartialEq, Debug)]
pub struct Book { presets: [Vec<Preset>; 2], active: [usize; 2] }

impl Default for Book {
    fn default() -> Self { Book { presets: [0, 1].map(|g| (0..5).map(|i| default_preset(g, i)).collect()), active: [0; 2] } }
}

impl Book {
    /// Righe `gruppo|numero|armi|granate|nome` e `attivo|arena|cqb`; quelle rovinate restano predefinite.
    fn parse(text: &str) -> Self {
        let mut book = Book::default();
        for line in text.lines().take(100) {
            let f: Vec<&str> = line.splitn(5, '|').collect();
            if let ["attivo", a, b] = f[..] {
                for (slot, v) in book.active.iter_mut().zip([a, b]) { if let Ok(n @ 0..5) = v.trim().parse() { *slot = n; } }
                continue;
            }
            let [kind, number, weapons, bombs, name] = f[..] else { continue };
            let (Some(g), Ok(i @ 0..5)) = (GROUPS.iter().position(|x| *x == kind), number.parse::<usize>()) else { continue };
            let Ok(weapons) = weapons.split_whitespace().map(str::parse).collect::<Result<Vec<usize>, _>>() else { continue };
            let bombs: Vec<u8> = bombs.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            let Ok(bombs) = <[u8; 5]>::try_from(bombs) else { continue };
            let distinct = weapons.iter().enumerate().all(|(i, w)| !weapons[..i].contains(w));
            let name = clean_name(name);
            if !(1..=3).contains(&weapons.len()) || !distinct || name.trim().is_empty() { continue; }
            let preset = Preset { name, weapons, grenades: bombs };
            if preset.kit().valid(MODES[g]) { book.presets[g][i] = preset; }
        }
        book
    }

    fn write(&self) -> String {
        let list = |v: &[String]| v.join(" ");
        let mut out = format!("attivo|{}|{}\n", self.active[0], self.active[1]);
        for (g, presets) in self.presets.iter().enumerate() {
            for (i, p) in presets.iter().enumerate() {
                out += &format!("{}|{i}|{}|{}|{}\n", GROUPS[g], list(&p.weapons.iter().map(|w| w.to_string()).collect::<Vec<_>>()), list(&p.grenades.map(|n| n.to_string())), p.name);
            }
        }
        out
    }
}

/// Cosa chiede la schermata a chi la mostra.
#[derive(PartialEq)]
pub enum Outcome { Stay, Close }

/// Preparazione del round: dati da mostrare.
pub struct Prep<'a> {
    pub attacking: bool, pub seconds: f32, pub round: (u32, u32), pub map: &'a str,
    /// Centro di ogni zona di partenza, e quella scelta.
    pub zones: Vec<Vec3>, pub zone: usize,
    pub ready: bool,
    /// Persone pronte e persone in tutto.
    pub count: (usize, usize),
}
#[derive(PartialEq)]
pub enum PrepChoice { Stay, Edit, Ready, Zone(u8) }

/// Schermata dell'arsenale con il suo stato.
pub struct Arsenal {
    book: Book,
    tab: usize,
    editing: bool,
    slot: usize,
    focus: usize,
    drag: Option<(Item, Vec2)>,
    renaming: Option<String>,
    copying: bool,
}

/// Armi in un riquadro alto 0,4 volte `w`, granate in uno quadrato.
fn icon(id: usize, x: f32, y: f32, w: f32, color: Color) {
    if id < FRAG { crate::weapon::icon(id, x, y, w, color) } else { crate::weapon::icon(id, x - w * 0.75, y, w * 2.5, color) }
}

/// Testo che si restringe per stare in `max`.
fn label(text: &str, x: f32, y: f32, size: f32, max: f32, color: Color, face: Face) { write(text, x, y, fit_face(text, size, max, face), color, face); }

/// Danno, cadenza, gittata e precisione: (nome, valore scritto, riempimento 0..1).
fn stats(id: usize) -> [(&'static str, String, f32); 4] {
    let (_, wait, damage, count, spread, speed) = WEAPONS[id];
    // la Ray-Gun colpisce a impulsi di 0,2 s
    let rate = 60.0 / if id == 8 { 0.2 } else { wait };
    // metri utili: oltre, la rosata o la caduta rendono difficile colpire
    let meters = match id { 0 => 2.0, 7 => 19.0, 5 => 25.0, 8 => 60.0, 9 => 120.0, _ if spread > 0.0 => (0.55 / spread).min(60.0), _ if speed > 0.0 => 40.0, _ => 60.0 };
    let total = damage as f32 * count as f32;
    [
        ("Danno", if count > 1 { format!("{damage} x {count}") } else { damage.to_string() }, (total / 120.0).min(1.0)),
        ("Cadenza", trf("{} al minuto", &[&format!("{rate:.0}")]), (rate / 720.0).min(1.0)),
        ("Gittata", format!("{meters:.0} m"), (meters / 100.0f32).min(1.0).sqrt()),
        ("Precisione", format!("{:.0}%", 100.0 - spread * 800.0), 1.0 - spread * 8.0),
    ]
}

fn describe(id: usize) -> &'static str {
    match id - FRAG {
        0 => "Esplode dopo due secondi. Rimbalza: usala oltre gli angoli.",
        1 => "Acceca e stordisce chi guarda verso il lampo.",
        2 => "Nuvola che nasconde per 15 secondi e spegne il fuoco.",
        3 => "Incendia il pavimento per 6 secondi.",
        _ => "Imita degli spari per 10 secondi.",
    }
}

fn item_name(id: usize) -> &'static str { if id >= FRAG { grenades::NAMES[id - FRAG] } else { WEAPONS[id].0 } }

/// Testo a capo entro `w`.
fn paragraph(text: &str, x: f32, mut y: f32, w: f32, size: f32, color: Color) {
    let text = tr(text).into_owned();
    let words: Vec<String> = if text.contains(' ') { text.split(' ').map(|w| format!("{w} ")).collect() } else { text.chars().map(String::from).collect() };
    let mut line = String::new();
    for word in words {
        if !line.is_empty() && width_raw(&format!("{line}{word}"), size, Face::Text) > w {
            write_raw(&line, x, y, size, color, Face::Text);
            y += size * 1.35;
            line.clear();
        }
        line += &word;
    }
    write_raw(&line, x, y, size, color, Face::Text);
}

impl Arsenal {
    pub fn load() -> Self {
        let bytes = std::fs::read(FILE).unwrap_or_default();
        Arsenal { book: Book::parse(&String::from_utf8_lossy(&bytes)), tab: 0, editing: false, slot: 0, focus: 0, drag: None, renaming: None, copying: false }
    }

    fn save(&self) { let _ = std::fs::write(FILE, self.book.write()); }

    pub fn active(&self, mode: Mode) -> &Preset { let g = group(mode); &self.book.presets[g][self.book.active[g]] }
    pub fn kit(&self, mode: Mode) -> Kit { self.active(mode).kit() }

    /// Vero mentre si scrive un nome: i tasti di gioco vanno sospesi.
    pub fn typing(&self) -> bool { self.renaming.is_some() }

    /// Da chiamare quando si apre la schermata.
    pub fn open(&mut self, mode: Mode) { self.tab = group(mode); self.leave(); }

    fn leave(&mut self) { (self.editing, self.drag, self.renaming, self.copying, self.slot) = (false, None, None, false, 0); }

    fn preset(&mut self) -> &mut Preset { let g = self.tab; &mut self.book.presets[g][self.book.active[g]] }

    fn choose(&mut self, i: usize) { self.book.active[self.tab] = i; (self.slot, self.copying) = (0, false); self.save(); }

    /// Disegna la schermata. `locked`: in partita il gruppo e' quello della modalita'. `side`: -1/+1 con i dorsali del pad cambia gruppo.
    /// `note`: quando avra' effetto la scelta.
    pub fn screen(&mut self, locked: bool, side: i32, note: &str) -> Outcome {
        ui::backdrop();
        if side != 0 && !self.editing && !locked { self.tab = 1 - self.tab; }
        if let Some(mut text) = self.renaming.take_if(|_| ui::soft_input()) {
            match ui::type_screen("Rinomina", &mut text, 16, false) {
                ui::Typed::Stay => self.renaming = Some(text),
                ui::Typed::Done => { let name = clean_name(&text).trim().to_string(); if !name.is_empty() { self.preset().name = name; self.save(); } }
                ui::Typed::Cancel => {}
            }
            return Outcome::Stay;
        }
        if self.editing {
            let typing = self.typing();
            self.edit();
            if !typing && ui::back() { self.leave(); }
            return Outcome::Stay;
        }
        if self.select(locked, note) || ui::back() { self.leave(); return Outcome::Close; }
        Outcome::Stay
    }

    /// Inizio del round: dotazione a sinistra, punto di partenza sulla pianta a destra.
    pub fn prep(&mut self, p: &Prep) -> PrepChoice {
        ui::backdrop();
        ui::screen("preparazione");
        self.tab = 1;
        let (a, u) = (area(), u());
        let mut out = PrepChoice::Stay;
        let title = if p.attacking { "Attacca" } else { "Difendi" };
        write(title, a.x, a.y + 44.0 * u, 60.0 * u, OSSO, Face::Title);
        let round = if p.round.0 > p.round.1 { tr("Spareggio").into_owned() } else { trf("Round {} di {}", &[&p.round.0.to_string(), &p.round.1.to_string()]) };
        write_raw(&round, a.x + width(title, 60.0 * u, Face::Title) + 20.0 * u, a.y + 42.0 * u, 20.0 * u, SALVIA, Face::Text);
        let left = p.seconds.max(0.0).ceil() as u32;
        let clock = format!("0:{left:02}");
        write_raw(&clock, a.right() - width_raw(&clock, 60.0 * u, Face::Title), a.y + 44.0 * u, 60.0 * u, if left <= 5 { ui::MINIO } else { OSSO }, Face::Title);

        let (top, bottom) = (a.y + 104.0 * u, a.bottom() - 62.0 * u);
        let half = a.w * 0.47;
        write("Dotazione", a.x, top - 12.0 * u, 19.0 * u, SALVIA, Face::Text);
        let row = ((bottom - top) / 5.0).min(96.0 * u);
        for i in 0..5 {
            let q = self.book.presets[1][i].clone();
            let r = Rect::new(a.x - 12.0 * u, top + i as f32 * row, half, row - 4.0 * u);
            let active = self.book.active[1] == i;
            let t = ui::tile(r, active);
            let soft = if active { INCHIOSTRO } else { SALVIA };
            write_raw(&(i + 1).to_string(), r.x + 14.0 * u, r.y + 31.0 * u, 26.0 * u, soft, Face::Title);
            label(&q.name, r.x + 40.0 * u, r.y + 31.0 * u, 26.0 * u, 190.0 * u, t.ink, Face::Title);
            for (k, id) in q.pouch().into_iter().enumerate() { icon(id, r.right() - 12.0 * u - (4 - k) as f32 * 34.0 * u, r.y + 9.0 * u, 28.0 * u, t.ink); }
            let gun = (r.w - 52.0 * u) / 3.0;
            for (k, &id) in q.weapons.iter().enumerate() { icon(id, r.x + 40.0 * u + k as f32 * gun, r.bottom() - 46.0 * u, 100.0 * u, t.ink); }
            const KEYS: [KeyCode; 5] = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5];
            if t.press || is_key_pressed(KEYS[i]) { self.choose(i); }
        }

        let plan = Rect::new(a.x + half + 26.0 * u, top, a.right() - a.x - half - 26.0 * u, bottom - top);
        write("Punto di partenza", plan.x, top - 12.0 * u, 19.0 * u, SALVIA, Face::Text);
        ui::draw_plan(p.map, plan);
        for (i, z) in p.zones.iter().enumerate() {
            let (c, s) = (ui::plan_point(p.map, plan, *z), 40.0 * u);
            let r = Rect::new((c.x - s * 0.5).clamp(plan.x, plan.right() - s), (c.y - s * 0.5).clamp(plan.y, plan.bottom() - s), s, s);
            let on = i == p.zone;
            draw_rectangle(r.x - 2.0 * u, r.y - 2.0 * u, s + 4.0 * u, s + 4.0 * u, if on { if p.attacking { ui::MINIO } else { crate::hud::AMICI } } else { ui::FONDO });
            let t = ui::tile(r, on);
            let n = (i + 1).to_string();
            write_raw(&n, c.x.clamp(r.x + s * 0.5, r.x + s * 0.5) - width_raw(&n, 26.0 * u, Face::Title) * 0.5, r.y + 29.0 * u, 26.0 * u, t.ink, Face::Title);
            if t.press && !on { out = PrepChoice::Zone(i as u8); }
        }
        if ui::action("Modifica", foot(0)) { (self.editing, self.focus) = (true, self.preset().weapons[0]); out = PrepChoice::Edit; }
        if p.count.1 > 1 {
            let text = trf("Pronti {} di {}", &[&p.count.0.to_string(), &p.count.1.to_string()]);
            write_raw(&text, a.x + 420.0 * u, a.bottom() - 14.0 * u, 20.0 * u, SALVIA, Face::Text);
        }
        if ui::primary("Pronto", foot_right(), !p.ready) || !p.ready && is_key_pressed(KeyCode::Space) { out = PrepChoice::Ready; }
        out
    }

    fn select(&mut self, locked: bool, note: &str) -> bool {
        ui::screen("arsenale");
        ui::heading("Arsenale");
        let (a, u) = (area(), u());
        let mut x = a.x - 12.0 * u;
        for (i, name) in ["Arena", "CQB"].iter().enumerate() {
            if locked && self.tab != i { continue; }
            let w = width(name, 19.0 * u, Face::Text) + 24.0 * u;
            if ui::line(name, Rect::new(x, a.y + 64.0 * u, w, 34.0 * u), self.tab == i) { self.tab = i; }
            x += w + 4.0 * u;
        }
        let (top, bottom) = (a.y + 116.0 * u, a.bottom() - 62.0 * u);
        let row = ((bottom - top) / 5.0).min(96.0 * u);
        let mut done = false;
        for i in 0..5 {
            let p = self.book.presets[self.tab][i].clone();
            let r = Rect::new(a.x - 12.0 * u, top + i as f32 * row, a.w + 24.0 * u, row - 4.0 * u);
            let active = self.book.active[self.tab] == i;
            let t = ui::tile(r, active);
            let (cy, soft) = (r.y + r.h * 0.5, if active { INCHIOSTRO } else { SALVIA });
            write_raw(&(i + 1).to_string(), r.x + 16.0 * u, cy + 9.0 * u, 26.0 * u, soft, Face::Title);
            label(&p.name, r.x + 46.0 * u, cy + 10.0 * u, 30.0 * u, 200.0 * u, t.ink, Face::Title);
            let bags = if self.tab == 1 { 200.0 * u } else { 0.0 };
            let (left, gun) = (r.x + 262.0 * u, (r.w - 262.0 * u - bags) / 3.0);
            for (k, &id) in p.weapons.iter().enumerate() {
                let (x, w) = (left + k as f32 * gun, (gun - 40.0 * u).min(130.0 * u));
                icon(id, x, cy - 14.0 * u - w * 0.2, w, t.ink);
                label(WEAPONS[id].0, x, r.bottom() - 9.0 * u, 16.0 * u, gun - 16.0 * u, soft, Face::Text);
            }
            if self.tab == 1 { for (k, id) in p.pouch().into_iter().enumerate() { icon(id, r.right() - bags + k as f32 * 46.0 * u, cy - 19.0 * u, 38.0 * u, t.ink); } }
            const KEYS: [KeyCode; 5] = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5];
            if t.press || is_key_pressed(KEYS[i]) { self.choose(i); }
        }
        if ui::action(if locked { "Torna al gioco" } else { "Indietro" }, foot(0)) { done = true; }
        if ui::action("Modifica", foot(1)) { (self.editing, self.focus) = (true, self.preset().weapons[0]); }
        let note = if !locked && self.tab == 1 { "" } else { note };
        let size = fit_face(note, 18.0 * u, a.w - 440.0 * u, Face::Text);
        right(note, a.right(), a.bottom() - 14.0 * u, size, SALVIA, Face::Text);
        done
    }

    fn edit(&mut self) {
        ui::screen("dotazione");
        let (a, u) = (area(), u());
        let mouse: Vec2 = mouse_position().into();
        let release = is_mouse_button_released(MouseButton::Left);
        let press = is_mouse_button_pressed(MouseButton::Left);
        let cqb = self.tab == 1;
        let index = self.book.active[self.tab];
        let mut p = self.book.presets[self.tab][index].clone();
        let before = p.clone();

        // Titolo = nome. Mentre si scrive: Invio conferma, Esc annulla.
        if let Some(text) = self.renaming.as_mut() {
            while let Some(c) = get_char_pressed() { if text.chars().count() < 16 { *text += &clean_name(&c.to_string()); } }
            if is_key_pressed(KeyCode::Backspace) { text.pop(); }
            write_raw(text, a.x, a.y + 36.0 * u, 48.0 * u, OSSO, Face::Title);
            ui::caret(a.x + width_raw(text, 48.0 * u, Face::Title) + 3.0 * u, a.y + 36.0 * u, 48.0 * u);
            draw_rectangle(a.x, a.y + 48.0 * u, 460.0 * u, 2.0 * u, SALVIA);
            let accept = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || press;
            if accept && !text.trim().is_empty() { p.name = text.trim().to_string(); }
            if accept || is_key_pressed(KeyCode::Escape) { self.renaming = None; }
        } else {
            ui::heading(&p.name);
        }

        let gap = 6.0 * u;
        let side = 330.0 * u;
        let (x0, w) = (a.x - 12.0 * u, a.w - side - 16.0 * u);
        let mut spots: Vec<(Item, Rect)> = vec![];
        let dragging = self.drag.filter(|d| d.1.distance(mouse) > 6.0).map(|d| d.0);
        let carried = match dragging { Some(Item::Slot(i)) => p.weapons.get(i).copied(), Some(Item::Pouch(i)) => p.pouch().get(i).copied(), Some(Item::Weapon(id) | Item::Grenade(id)) => Some(id), None => None };

        // Le tre armi che si portano: quella scelta e' la targhetta.
        let mut y = a.y + 70.0 * u;
        let slot_w = (w - gap * 2.0) / 3.0;
        for i in 0..3 {
            let r = Rect::new(x0 + i as f32 * (slot_w + gap), y, slot_w, 92.0 * u);
            spots.push((Item::Slot(i), r));
            let t = ui::tile(r, self.slot == i || carried.is_some_and(|id| id < FRAG) && r.contains(mouse));
            if t.press { self.slot = i.min(p.weapons.len() - 1); }
            write_raw(&(i + 1).to_string(), r.x + 12.0 * u, r.y + 27.0 * u, 24.0 * u, t.ink, Face::Title);
            let Some(&id) = p.weapons.get(i).filter(|_| dragging != Some(Item::Slot(i))) else {
                if p.weapons.get(i).is_none() { label("Trascina qui un'arma", r.x + 32.0 * u, r.y + 52.0 * u, 17.0 * u, slot_w - 44.0 * u, SALVIA, Face::Text); }
                continue;
            };
            if t.over { self.focus = id; }
            label(WEAPONS[id].0, r.x + 32.0 * u, r.y + 26.0 * u, 18.0 * u, slot_w - 44.0 * u, t.ink, Face::Strong);
            icon(id, r.x + 32.0 * u, r.y + 34.0 * u, 130.0 * u, t.ink);
        }
        y += 92.0 * u + 20.0 * u;

        let ids: Vec<usize> = (0..WEAPONS.len()).filter(|&id| game::weapon_allowed(MODES[self.tab], id)).collect();
        let columns = if cqb { 3 } else { 4 };
        let card = vec2((w - gap * (columns as f32 - 1.0)) / columns as f32, 88.0 * u);
        for (i, &id) in ids.iter().enumerate() {
            let r = Rect::new(x0 + (i % columns) as f32 * (card.x + gap), y + (i / columns) as f32 * (card.y + gap), card.x, card.y);
            spots.push((Item::Weapon(id), r));
            let t = ui::tile(r, false);
            if t.over { self.focus = id; }
            if t.keyed { p.click(id, &mut self.slot); }
            label(WEAPONS[id].0, r.x + 12.0 * u, r.y + 23.0 * u, 17.0 * u, card.x - 44.0 * u, t.ink, Face::Text);
            icon(id, r.x + 12.0 * u, r.y + 32.0 * u, 122.0 * u, t.ink);
            // Gia' presa: il numero del suo posto, sulla targhetta.
            if let Some(s) = p.weapons.iter().position(|&x| x == id) { tag(s + 1, r); }
        }
        y += ids.len().div_ceil(columns) as f32 * (card.y + gap) + 14.0 * u;

        if cqb {
            write("Granate", a.x, y + 34.0 * u, 26.0 * u, OSSO, Face::Title);
            for i in 0..grenades::MAX_CARRIED as usize {
                let r = Rect::new(a.x + 130.0 * u + i as f32 * 58.0 * u, y, 52.0 * u, 52.0 * u);
                spots.push((Item::Pouch(i), r));
                let t = ui::tile(r, carried.is_some_and(|id| id >= FRAG) && r.contains(mouse));
                if let Some(&id) = p.pouch().get(i).filter(|_| dragging != Some(Item::Pouch(i))) {
                    icon(id, r.x + 8.0 * u, r.y + 8.0 * u, 36.0 * u, t.ink);
                    if t.over { self.focus = id; }
                    if t.keyed { p.change_grenade(id, -1); }
                }
            }
            label("Fino a 4, rifornite a ogni rinascita", a.x + 376.0 * u, y + 32.0 * u, 17.0 * u, w - 390.0 * u, SALVIA, Face::Text);
            y += 52.0 * u + 12.0 * u;
            let card = (w - gap * 4.0) / 5.0;
            for k in 0..5 {
                let id = k + FRAG;
                let r = Rect::new(x0 + k as f32 * (card + gap), y, card, 116.0 * u);
                spots.push((Item::Grenade(id), r));
                let t = ui::tile(r, false);
                if t.over { self.focus = id; }
                if t.keyed { p.change_grenade(id, 1); }
                label(grenades::NAMES[k], r.x + 12.0 * u, r.y + 23.0 * u, 17.0 * u, card - 24.0 * u, t.ink, Face::Text);
                icon(id, r.x + 12.0 * u, r.y + 42.0 * u, 58.0 * u, t.ink);
                let n = format!("{}/{}", p.grenades[k], grenades::LIMITS[k]);
                right(&n, r.right() - 12.0 * u, r.bottom() - 14.0 * u, 26.0 * u, if p.grenades[k] > 0 || t.over { t.ink } else { SALVIA }, Face::Title);
            }
        } else {
            label("Trascina un'arma in uno slot, oppure cliccala per metterla o toglierla", a.x, y + 12.0 * u, 17.0 * u, w - 12.0 * u, SALVIA, Face::Text);
        }

        self.details(Rect::new(a.right() - side, a.y + 70.0 * u, side, a.h - 132.0 * u));

        // Trascinamento: sotto i 6 pixel e' un clic.
        let under = spots.iter().find(|(_, r)| r.contains(mouse)).map(|s| s.0);
        if press && self.renaming.is_none() {
            self.drag = under.filter(|i| match i { Item::Slot(k) => *k < p.weapons.len(), Item::Pouch(k) => *k < p.pouch().len(), _ => true }).map(|i| (i, mouse));
        }
        if release {
            if let Some((from, _)) = self.drag.take() {
                match (dragging, from) {
                    (Some(_), _) => p.drop(from, under, &mut self.slot),
                    (None, Item::Weapon(id)) => p.click(id, &mut self.slot),
                    (None, Item::Grenade(id)) => { let old = p.clone(); p.change_grenade(id, 1); if p == old { p.grenades[id - FRAG] = 0; } }
                    (None, Item::Pouch(i)) => if let Some(&id) = p.pouch().get(i) { p.change_grenade(id, -1); },
                    _ => {}
                }
            }
        } else if let Some(id) = carried {
            let w = if id < FRAG { 130.0 } else { 44.0 } * u;
            icon(id, mouse.x - w * 0.5, mouse.y - 18.0 * u, w, OSSO);
        }

        // Comandi in basso.
        if self.copying {
            write("Copia in", a.x, a.bottom() - 14.0 * u, 20.0 * u, SALVIA, Face::Text);
            let x = a.x + width("Copia in", 20.0 * u, Face::Text) + 16.0 * u;
            for (k, i) in (0..5).filter(|i| *i != index).enumerate() {
                if ui::action(&(i + 1).to_string(), Rect::new(x + k as f32 * 52.0 * u, a.bottom() - 42.0 * u, 46.0 * u, 42.0 * u)) {
                    self.book.presets[self.tab][i] = p.clone();
                    self.choose(i);
                    return;
                }
            }
            if ui::action("Annulla", Rect::new(x + 220.0 * u, a.bottom() - 42.0 * u, 150.0 * u, 42.0 * u)) { self.copying = false; }
        } else {
            if ui::action("Rinomina", foot(0)) {
                // un nome predefinito si vede tradotto: si parte da quello che si legge
                self.renaming = Some(tr(&p.name).into_owned());
                while get_char_pressed().is_some() {}
            }
            if ui::action("Duplica", foot(1)) { self.copying = true; }
            if ui::action("Ripristina", foot(2)) { p = default_preset(self.tab, index); self.slot = 0; }
        }
        let done = ui::primary("Fatto", foot_right(), true);
        if p != before { self.commit(p); }
        if done { self.leave(); }
    }

    fn commit(&mut self, p: Preset) { *self.preset() = p; self.save(); }

    /// Colonna a destra: ritratto e dati dell'oggetto sotto il puntatore.
    fn details(&self, r: Rect) {
        let (id, u) = (self.focus, u());
        let photo = Rect::new(r.x, r.y, r.w, r.w * 0.56);
        draw_rectangle(photo.x, photo.y, photo.w, photo.h, PIANO);
        crate::weapon::portrait(id, Rect::new(photo.x + 8.0 * u, photo.y + 8.0 * u, photo.w - 16.0 * u, photo.h - 16.0 * u));
        label(item_name(id), r.x, photo.bottom() + 40.0 * u, 34.0 * u, r.w, OSSO, Face::Title);
        let y = photo.bottom() + 56.0 * u;
        if id >= FRAG { return paragraph(describe(id), r.x, y + 16.0 * u, r.w, 19.0 * u, SALVIA); }
        for (i, (name, value, fill)) in stats(id).into_iter().enumerate() {
            let y = y + i as f32 * 48.0 * u;
            write(name, r.x, y + 20.0 * u, 18.0 * u, SALVIA, Face::Text);
            right(&value, r.right(), y + 20.0 * u, 18.0 * u, OSSO, Face::Strong);
            draw_rectangle(r.x, y + 29.0 * u, r.w, 4.0 * u, fade(OSSO, 0.12));
            draw_rectangle(r.x, y + 29.0 * u, r.w * fill.clamp(0.02, 1.0), 4.0 * u, SALVIA);
        }
    }
}

/// Numero del posto occupato, nell'angolo di una casella.
fn tag(n: usize, r: Rect) {
    let u = u();
    draw_rectangle(r.right() - 24.0 * u, r.y, 24.0 * u, 26.0 * u, OSSO);
    write_raw(&n.to_string(), r.right() - 16.0 * u, r.y + 20.0 * u, 20.0 * u, INCHIOSTRO, Face::Title);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i_preset_predefiniti_sono_validi_e_il_file_si_rilegge_uguale() {
        let mut book = Book::default();
        for g in 0..2 { for p in &book.presets[g] { assert!(p.kit().valid(MODES[g]), "{p:?}"); } }
        book.active = [3, 4];
        book.presets[1][2] = Preset { name: "Città 1".into(), weapons: vec![11], grenades: [0, 2, 1, 1, 0] };
        assert_eq!(Book::parse(&book.write()), book);
    }

    #[test]
    fn un_file_rovinato_non_fa_danni() {
        let d = Book::default();
        for bad in ["", "\u{0}\u{fffd}||||", "arena|9|6 3 8|0 0 0 0 0|X", "arena|0|6 3 99|0 0 0 0 0|X", "arena|0|10|0 0 0 0 0|X", "arena|0|6 6 3|0 0 0 0 0|X", "arena|0|6|1 0 0 0 0|X",
            "cqb|0|10 11 9|1 2 1 1 0|X", "cqb|0|10 11 9|0 3 0 0 0|X", "cqb|0|10 11 9|0 1|X", "cqb|0||0 0 0 0 0|X", "cqb|0|10|0 0 0 0 0|  ", "attivo|7|-1", "attivo"] {
            assert_eq!(Book::parse(bad), d, "{bad:?}");
        }
        // Una riga rovinata non trascina le altre.
        let b = Book::parse("spazzatura\nattivo|2|x\ncqb|1|9|0 0 1 0 0|Mio\narena|0|");
        assert_eq!((b.active, b.presets[1][1].name.as_str(), b.presets[1][1].weapons.clone()), ([2, 0], "Mio", vec![9]));
    }

    #[test]
    fn trascinare_e_cliccare_le_armi() {
        let mut p = Preset { name: "x".into(), weapons: vec![6, 3, 8], grenades: [0; 5] };
        let mut slot = 0;
        p.drop(Item::Weapon(9), Some(Item::Slot(1)), &mut slot);
        assert_eq!((p.weapons.clone(), slot), (vec![6, 9, 8], 1));
        p.drop(Item::Weapon(8), Some(Item::Slot(0)), &mut slot); // gia' presente: si scambia
        assert_eq!(p.weapons, [8, 9, 6]);
        p.drop(Item::Slot(0), Some(Item::Slot(2)), &mut slot);
        assert_eq!((p.weapons.clone(), slot), (vec![6, 9, 8], 2));
        p.drop(Item::Slot(1), None, &mut slot);
        assert_eq!((p.weapons.clone(), slot), (vec![6, 8], 1));
        p.click(8, &mut slot);
        p.drop(Item::Slot(0), None, &mut slot);
        assert_eq!((p.weapons.clone(), slot), (vec![6], 0), "almeno un'arma resta");
        p.drop(Item::Weapon(1), Some(Item::Slot(2)), &mut slot);
        p.click(2, &mut slot);
        p.click(7, &mut slot);
        assert_eq!(p.weapons, [6, 1, 7]);
    }

    #[test]
    fn granate_entro_i_limiti() {
        let mut p = default_preset(1, 0); // 1 2 1 0 0
        let mut slot = 0;
        p.change_grenade(23, 1);
        assert_eq!(p.grenades, [1, 2, 1, 0, 0], "tasche piene");
        p.drop(Item::Grenade(23), Some(Item::Pouch(0)), &mut slot);
        assert_eq!(p.grenades, [0, 2, 1, 1, 0], "sostituisce quella della tasca");
        p.drop(Item::Grenade(21), Some(Item::Pouch(3)), &mut slot);
        assert_eq!(p.grenades, [0, 2, 1, 1, 0], "limite per tipo");
        p.drop(Item::Pouch(0), None, &mut slot);
        assert_eq!(p.grenades, [0, 1, 1, 1, 0]);
        assert!(!Kit { weapons: [6, 3, 8], grenades: [1, 0, 0, 0, 0] }.valid(Mode::Host), "niente granate fuori dal CQB");
        assert!(!Kit { weapons: [10, 11, 9], grenades: [255, 255, 255, 255, 255] }.valid(Mode::Siege));
    }

    #[test]
    fn la_dotazione_cambia_subito_solo_se_protetti() {
        use crate::game::World;
        let mut w = World::new(Mode::Deathmatch);
        w.start = 0.0;
        let kit = |a| Kit { weapons: [a, 3, 8], grenades: [0; 5] };
        w.set_kit(0, kit(6));
        w.set_kit(0, kit(9));
        assert_eq!(w.actors[0].owned, Some([9, 3, 8]), "ancora protetto: subito");
        w.actors[0].shield = false;
        w.set_kit(0, kit(1));
        assert_eq!(w.actors[0].owned, Some([9, 3, 8]), "in gioco: alla rinascita");
        w.set_kit(0, kit(10));
        w.actors[0].hp = 0;
        for _ in 0..150 { w.tick(&Default::default()); }
        assert_eq!(w.actors[0].owned, Some([1, 3, 8]), "quella non valida non conta");
        let mut w = World::new(Mode::Practice);
        w.set_kit(0, kit(6));
        w.actors[0].shield = false;
        w.set_kit(0, kit(9));
        assert_eq!(w.actors[0].owned, Some([9, 3, 8]), "in Pratica: subito");
    }
}
