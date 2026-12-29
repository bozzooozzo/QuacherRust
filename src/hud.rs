//! Tutto cio' che si vede sopra la partita: stato, killfeed, tabella, pausa, stanza, chat.
//! Regole in docs/INTERFACCIA.md.
use crate::game::{self, HANDICAP_NAMES, WEAPONS};
use crate::i18n::{tr, trf};
use crate::ui::{self, action, area, entry, fade, fit_face, foot, foot_right, gradient, icon, primary, right, screen, u, width, width_raw, write, write_raw, Face, KillIcon, Rows, INCHIOSTRO, MINIO, OSSO, PIANO, SALVIA};
use macroquad::prelude::*;

/// Angoli del HUD: margine stretto, ma sugli ultrawide non oltre 2:1.
fn corners() -> Rect {
    let (w, h, m) = (screen_width().min(screen_height() * 2.0), screen_height(), 26.0 * u());
    Rect::new((screen_width() - w) * 0.5 + m, m, w - m * 2.0, h - m * 2.0)
}

/// Testo leggibile su qualunque sfondo: un'ombra corta e secca.
fn over(text: &str, x: f32, y: f32, size: f32, color: Color, face: Face) {
    let d = (size * 0.05).max(1.0).round();
    write_raw(text, x + d, y + d, size, Color::new(0.0, 0.0, 0.0, 0.6 * color.a), face);
    write_raw(text, x, y, size, color, face);
}

fn over_center(text: &str, y: f32, size: f32, color: Color, face: Face) {
    let text = tr(text);
    over(&text, (screen_width() - width_raw(&text, size, face)) * 0.5, y, size, color, face);
}

/// Angolo in basso scurito dietro ai numeri: sfuma verso l'alto e verso il centro.
fn shadow(on_right: bool) {
    let (w, h, u) = (screen_width(), screen_height(), u());
    let (size, none, full) = (vec2(420.0, 130.0) * u, Color::new(0.0, 0.0, 0.0, 0.0), Color::new(0.0, 0.0, 0.0, 0.62));
    if on_right { ui::corners(Rect::new(w - size.x, h - size.y, size.x, size.y), [none, none, full, none]); }
    else { ui::corners(Rect::new(0.0, h - size.y, size.x, size.y), [none, none, none, full]); }
}

/// Vita e armatura, in basso a sinistra.
pub fn vitals(hp: i32, armor: i32, hurt: f32) {
    let (c, u) = (corners(), u());
    let y = c.bottom();
    shadow(false);
    let hp = hp.max(0);
    let color = if hp <= 25 || hurt > 0.45 { MINIO } else { OSSO };
    let x = c.x + icon("vita", c.x, y - 34.0 * u, 26.0 * u, color) + 9.0 * u;
    over(&hp.to_string(), x, y - 6.0 * u, 46.0 * u, color, Face::Title);
    if armor > 0 {
        let x = c.x + 124.0 * u;
        let x = x + icon("armatura", x, y - 30.0 * u, 21.0 * u, SALVIA) + 7.0 * u;
        over(&armor.to_string(), x, y - 6.0 * u, 32.0 * u, OSSO, Face::Title);
    }
}

/// Arma e munizioni, in basso a destra. `since` = secondi dall'ultimo cambio: per un attimo si vedono anche le altre.
/// `reserve` = colpi fuori dal caricatore, dove si ricarica (allora `ammo` sono quelli dentro).
pub fn weapon(slots: &[usize], slot: usize, id: usize, ammo: i32, reserve: Option<i32>, since: f32) {
    let (c, u) = (corners(), u());
    // Col touch l'angolo in basso a destra e' dei tasti.
    let (r, y) = (c.right() - if ui::touching() { 330.0 * u } else { 0.0 }, c.bottom());
    if !ui::touching() { shadow(true); }
    let mut x = r;
    if id != 0 {
        if let Some(r) = reserve {
            let t = format!("/{}", r.max(0));
            x -= width_raw(&t, 25.0 * u, Face::Strong);
            over(&t, x, y - 6.0 * u, 25.0 * u, SALVIA, Face::Strong);
            x -= 4.0 * u;
        }
        let n = ammo.max(0).to_string();
        let low = ammo <= if matches!(id, 3 | 4 | 7 | 8 | 10 | 11) { if reserve.is_some() { 7 } else { 10 } } else { 2 };
        x -= width_raw(&n, 46.0 * u, Face::Title).max(40.0 * u);
        over(&n, x, y - 6.0 * u, 46.0 * u, if low { MINIO } else { OSSO }, Face::Title);
        x -= 16.0 * u;
    }
    ui::weapon_icon(id, x - 84.0 * u, y - 35.0 * u, 84.0 * u, OSSO);
    let alpha = ((1.7 - since) / 0.25).clamp(0.0, 1.0);
    if slots.len() > 1 && alpha > 0.0 {
        for (i, &w) in slots.iter().enumerate() {
            let (name, size) = (tr(WEAPONS[w].0), 19.0 * u);
            let ly = y - 62.0 * u - (slots.len() - 1 - i) as f32 * 26.0 * u;
            let color = fade(if i == slot { OSSO } else { SALVIA }, alpha);
            over(&(i + 1).to_string(), r - 10.0 * u, ly, size, color, Face::Strong);
            over(&name, r - 22.0 * u - width_raw(&name, size, if i == slot { Face::Strong } else { Face::Text }), ly, size, color, if i == slot { Face::Strong } else { Face::Text });
        }
    }
}

/// Granate rimaste (id 20-24, quante), accanto alla vita, precedute dal tasto; `selected` = quella in mano, 0 se nessuna:
/// di lei si legge anche il nome.
pub fn grenades(list: &[(usize, u32)], selected: usize, key: &str) {
    if list.iter().all(|g| g.1 == 0) { return; }
    let (c, u) = (corners(), u());
    let mut x = c.x + 250.0 * u;
    let y = c.bottom() - 36.0 * u;
    over(key, x - 10.0 * u - width_raw(key, 18.0 * u, Face::Strong), y + 21.0 * u, 18.0 * u, SALVIA, Face::Strong);
    if let Some(name) = selected.checked_sub(crate::grenades::FRAG).and_then(|k| crate::grenades::NAMES.get(k)) {
        over(&tr(name), x, y - 11.0 * u, 18.0 * u, OSSO, Face::Strong);
    }
    for &(id, n) in list.iter().filter(|g| g.1 > 0) {
        let w = if n > 1 { 46.0 } else { 32.0 } * u;
        let on = id == selected;
        draw_rectangle(x, y - 2.0 * u, w, 34.0 * u, if on { OSSO } else { Color::new(0.0, 0.0, 0.0, 0.35) });
        let ink = if on { INCHIOSTRO } else { OSSO };
        icon(&id.to_string(), x + 3.0 * u, y + 2.0 * u, 26.0 * u, ink);
        if n > 1 { write_raw(&n.to_string(), x + 30.0 * u, y + 22.0 * u, 20.0 * u, ink, Face::Strong); }
        x += w + 4.0 * u;
    }
}

/// Tempo al centro, a sinistra i miei frag, a destra il migliore degli altri.
pub fn clock(time_left: f32, mine: Option<i32>, best: Option<(String, i32)>) {
    let (u, cx) = (u(), screen_width() * 0.5);
    let (y, h) = (12.0 * u, 32.0 * u);
    let half = if time_left >= 0.0 { 40.0 * u } else { 1.0 * u };
    if time_left >= 0.0 {
        let t = time_left.ceil() as u32;
        draw_rectangle(cx - half, y, half * 2.0, h, fade(PIANO, 0.78));
        let text = format!("{}:{:02}", t / 60, t % 60);
        write_raw(&text, cx - width_raw(&text, 26.0 * u, Face::Title) * 0.5, y + 24.5 * u, 26.0 * u, if t <= 30 { MINIO } else { OSSO }, Face::Title);
    }
    let cell = |n: i32, x: f32, fill: Color, ink: Color| {
        draw_rectangle(x, y, 46.0 * u, h, fill);
        let n = n.to_string();
        write_raw(&n, x + (46.0 * u - width_raw(&n, 26.0 * u, Face::Title)) * 0.5, y + 24.5 * u, 26.0 * u, ink, Face::Title);
    };
    if let Some(n) = mine { cell(n, cx - half - 48.0 * u, OSSO, INCHIOSTRO); }
    if let Some((name, n)) = best {
        cell(n, cx + half + 2.0 * u, fade(PIANO, 0.78), OSSO);
        over(&name, cx + half + 56.0 * u, y + 21.5 * u, 17.0 * u, OSSO, Face::Text);
    }
}

/// Colore dei compagni di squadra; gli avversari sono in minio.
pub const AMICI: Color = Color::new(0.50, 0.74, 0.96, 1.0);

/// La bomba: un pacco con due cavi e la spia.
fn bomb_icon(x: f32, y: f32, h: f32, color: Color) {
    let w = h * 1.25;
    draw_rectangle(x - w * 0.5 - 1.5, y - 1.5, w + 3.0, h * 0.8 + 3.0, Color::new(0.0, 0.0, 0.0, 0.5 * color.a));
    draw_rectangle(x - w * 0.5, y, w, h * 0.8, color);
    let dark = Color::new(0.08, 0.09, 0.08, color.a);
    draw_rectangle(x - w * 0.36, y + h * 0.14, w * 0.42, h * 0.26, dark);
    for k in 0..3 { draw_rectangle(x - w * 0.36 + k as f32 * w * 0.16, y + h * 0.52, w * 0.09, h * 0.14, dark); }
    draw_circle(x + w * 0.27, y + h * 0.27, h * 0.11, MINIO);
}

/// Tutto cio' che riguarda il round: punteggio, tempo, siti, bomba, avvisi. `project`: dal mondo allo schermo.
pub fn round(w: &game::World, me: u32, eye: Vec3, project: impl Fn(Vec3) -> Option<Vec2>, key: &str, watching: Option<&str>) {
    use crate::bomb::{Bomb, Job, Reason, ATTACK};
    let (m, u, cx) = (&w.siege, u(), screen_width() * 0.5);
    let Some(my) = w.actors.iter().find(|a| a.id == me) else { return };
    let (mine, attacking) = (my.squad as usize & 1, m.side(my.squad) == ATTACK);
    // siti e bomba nel mondo: solo i segni, ai bordi se sono fuori vista
    let mark = |p: Vec3, draw: &dyn Fn(Vec2, f32)| if let Some(q) = project(p) {
        if q.x > 0.0 && q.x < screen_width() && q.y > 0.0 && q.y < screen_height() {
            // al centro dello schermo quasi spariscono, per non coprire la mira
            let clear = ((q - vec2(cx, screen_height() * 0.5)).length() / (150.0 * u)).clamp(0.25, 1.0);
            draw(q, clear);
        }
    };
    for (i, (lo, hi)) in m.sites.iter().enumerate() {
        let centre = vec3((lo.x + hi.x) * 0.5, lo.y + 70.0, (lo.z + hi.z) * 0.5);
        mark(centre, &|q, k| {
            let s = 24.0 * u;
            draw_rectangle(q.x - s * 0.5, q.y - s * 0.5, s, s, Color::new(0.0, 0.0, 0.0, 0.45 * k));
            draw_rectangle_lines(q.x - s * 0.5, q.y - s * 0.5, s, s, 2.0 * u, fade(OSSO, 0.8 * k));
            let t = ["A", "B"][i.min(1)];
            write_raw(t, q.x - width_raw(t, 20.0 * u, Face::Strong) * 0.5, q.y + 6.5 * u, 20.0 * u, fade(OSSO, k), Face::Strong);
            let d = format!("{:.0} m", centre.distance(eye) / 32.0);
            if centre.distance(eye) > 260.0 { write_raw(&d, q.x - width_raw(&d, 14.0 * u, Face::Text) * 0.5, q.y + s * 0.5 + 14.0 * u, 14.0 * u, fade(OSSO, 0.8 * k), Face::Text); }
        });
    }
    if m.bomb == Bomb::Planted || m.bomb == Bomb::Dropped && attacking {
        let blink = if m.bomb == Bomb::Planted && get_time() % 0.8 < 0.4 { MINIO } else { OSSO };
        mark(m.at + vec3(0.0, 26.0, 0.0), &|q, k| bomb_icon(q.x, q.y - 10.0 * u, 18.0 * u, fade(blink, k)));
    }
    // punteggio e tempo
    let (y, h, half) = (12.0 * u, 34.0 * u, 46.0 * u);
    let planted = m.bomb == Bomb::Planted;
    let seconds = if w.start > 0.0 { w.start } else if planted { m.fuse } else { m.clock }.max(0.0).ceil() as u32;
    draw_rectangle(cx - half, y, half * 2.0, h, if planted { fade(MINIO, 0.9) } else { fade(PIANO, 0.8) });
    let text = format!("{}:{:02}", seconds / 60, seconds % 60);
    write_raw(&text, cx - width_raw(&text, 28.0 * u, Face::Title) * 0.5, y + 26.0 * u, 28.0 * u, if !planted && w.start <= 0.0 && seconds <= 15 { MINIO } else { OSSO }, Face::Title);
    for (squad, left) in [(mine, true), (1 - mine, false)] {
        let (x, fill) = (if left { cx - half - 50.0 * u } else { cx + half + 2.0 * u }, if left { AMICI } else { MINIO });
        draw_rectangle(x, y, 48.0 * u, h, fill);
        let n = m.score[squad].to_string();
        write_raw(&n, x + (48.0 * u - width_raw(&n, 28.0 * u, Face::Title)) * 0.5, y + 26.0 * u, 28.0 * u, INCHIOSTRO, Face::Title);
        // una tacca per giocatore: piena se e' vivo
        for (k, a) in w.actors.iter().filter(|a| a.squad as usize == squad).enumerate() {
            let px = if left { x - (k as f32 + 1.0) * 13.0 * u } else { x + 48.0 * u + 3.0 * u + k as f32 * 13.0 * u };
            draw_rectangle(px, y, 10.0 * u, h, Color::new(0.0, 0.0, 0.0, 0.35));
            if a.hp > 0 { draw_rectangle(px, y, 10.0 * u, h, fade(fill, 0.9)); }
        }
    }
    let label = if m.round > m.rules.rounds { tr("Spareggio").into_owned() } else { trf("Round {} di {}", &[&m.round.to_string(), &m.rules.rounds.to_string()]) };
    over(&label, cx - width_raw(&label, 17.0 * u, Face::Text) * 0.5, y + h + 18.0 * u, 17.0 * u, OSSO, Face::Text);

    // avvisi grandi: preparazione e fine del round
    let big = |title: &str, note: &str, color: Color| {
        over_center(title, screen_height() * 0.27, 64.0 * u, color, Face::Title);
        over_center(note, screen_height() * 0.27 + 32.0 * u, 23.0 * u, OSSO, Face::Text);
    };
    let carrying = m.bomb == Bomb::Carried(me);
    if let (true, Some((squad, why))) = (m.pause > 0.0 || m.winner.is_some(), m.last) {
        let won = squad as usize == mine;
        let note = match why { Reason::Kills => "Squadra eliminata", Reason::Time => "Tempo scaduto", Reason::Blast => "La bomba è esplosa", Reason::Defused => "Bomba disinnescata" };
        big(if won { "Round vinto" } else { "Round perso" }, note, if won { AMICI } else { MINIO });
    } else if w.start > 0.0 {
        if attacking { big("Attacca", if carrying { "Hai tu la bomba: innescala nel sito A o B" } else { "Porta la bomba nel sito A o B" }, OSSO); }
        else { big("Difendi", "Non lasciare innescare la bomba nei siti A e B", OSSO); }
    }
    if my.hp <= 0 {
        if let Some(name) = watching {
            over_center(&trf("Guardi {}", &[name]), screen_height() - 96.0 * u, 22.0 * u, OSSO, Face::Strong);
        }
        return;
    }
    // io e la bomba
    if carrying { bomb_icon(corners().x + 14.0 * u, corners().bottom() - 78.0 * u, 20.0 * u, OSSO); }
    if let Some(job) = m.job(my) {
        let y = screen_height() * 0.62;
        if m.work.is_some_and(|w| w.0 == me) {
            let bar = 260.0 * u;
            over_center(if job == Job::Plant { "Innesco la bomba" } else { "Disinnesco la bomba" }, y - 12.0 * u, 20.0 * u, OSSO, Face::Strong);
            draw_rectangle(cx - bar * 0.5 - 2.0 * u, y - 2.0 * u, bar + 4.0 * u, 12.0 * u, Color::new(0.0, 0.0, 0.0, 0.55));
            draw_rectangle(cx - bar * 0.5, y, bar * m.progress(), 8.0 * u, OSSO);
        } else {
            let key = if ui::pad_active() { "Y" } else { key };
            let text = if ui::touching() { if job == Job::Plant { "Tieni premuto Bomba per innescare".to_string() } else { "Tieni premuto Bomba per disinnescare".to_string() } }
                else { trf(if job == Job::Plant { "Tieni premuto {} per innescare" } else { "Tieni premuto {} per disinnescare" }, &[key]) };
            over_center(&text, y, 21.0 * u, OSSO, Face::Strong);
        }
    }
}

pub fn speed(v: f32) { over_center(&format!("{v:.0} ups"), corners().bottom() - 4.0 * u(), 20.0 * u(), fade(OSSO, 0.8), Face::Text); }

/// Un'uccisione nell'elenco in alto a destra.
pub struct Kill { pub at: f64, pub by: String, pub on: String, pub weapon: usize, pub head: bool, pub flags: u8, pub by_me: bool, pub on_me: bool }

pub fn killfeed(kills: &[Kill]) {
    let (c, u) = (corners(), u());
    let (h, size, k) = (28.0 * u, 18.0 * u, u);
    for (row, kill) in kills.iter().enumerate() {
        let icons: Vec<KillIcon> = [(kill.head, KillIcon::Headshot), (kill.flags & game::AIRSHOT != 0, KillIcon::Airshot), (kill.flags & game::NOSCOPE != 0, KillIcon::Noscope), (kill.flags & game::PIERCED != 0, KillIcon::Pierced)]
            .into_iter().filter_map(|(on, icon)| on.then_some(icon)).collect();
        let (by, on) = (width_raw(&kill.by, size, Face::Strong), width_raw(&kill.on, size, Face::Strong));
        let gun = 50.0 * k;
        let marks: f32 = icons.iter().map(|i| i.width() + 7.0 * k).sum();
        let own = kill.by == kill.on; // caduta o suicidio: un nome solo
        let w = 12.0 * k + if own { 0.0 } else { by + 10.0 * k } + gun + 10.0 * k + marks + on + 12.0 * k;
        let age = (get_time() - kill.at) as f32;
        let (x, y) = (c.right() - w + (1.0 - (age / 0.1).min(1.0)) * 16.0 * k, c.y + if ui::touching() { 74.0 * k } else { 0.0 } + row as f32 * (h + 4.0 * k));
        let alpha = ((5.0 - age) / 0.3).clamp(0.0, 1.0);
        draw_rectangle(x, y, w, h, if kill.on_me { fade(Color::new(0.52, 0.13, 0.08, 0.92), alpha) } else { fade(PIANO, 0.82 * alpha) });
        if kill.by_me && !kill.on_me { draw_rectangle_lines(x, y, w, h, 4.0 * k, fade(OSSO, alpha)); }
        let (ty, mut x) = (y + 20.0 * k, x + 12.0 * k);
        if !own {
            write_raw(&kill.by, x, ty, size, fade(OSSO, alpha), Face::Strong);
            x += by + 10.0 * k;
        }
        let tool = if kill.flags & game::BLASTED != 0 { crate::grenades::FRAG } else if kill.flags & game::BURNED != 0 { crate::grenades::FIRE } else { kill.weapon };
        ui::weapon_icon(tool, x, y + (h - gun * 0.4) * 0.5, gun, fade(OSSO, alpha));
        x += gun + 10.0 * k;
        for i in icons {
            i.draw(x, y + h * 0.5);
            x += i.width() + 7.0 * k;
        }
        write_raw(&kill.on, x, ty, size, fade(OSSO, alpha), Face::Strong);
    }
}

/// Nome sopra la testa di un giocatore, `x` al centro.
pub fn nameplate(name: &str, x: f32, y: f32, mate: Option<bool>) {
    let size = 17.0 * u();
    if let Some(carrier) = mate {
        // compagno di squadra: colore della squadra, e la bomba se la porta lui
        over(name, x - width_raw(name, size, Face::Strong) * 0.5, y, size, AMICI, Face::Strong);
        if carrier { bomb_icon(x, y - 26.0 * u(), 15.0 * u(), OSSO); }
        return;
    }
    over(name, x - width_raw(name, size, Face::Text) * 0.5, y, size, OSSO, Face::Text);
}

/// Da dove arriva il colpo (`left` secondi rimasti su 2).
pub fn damage_arrow(angle: f32, left: f32) {
    let center = vec2(screen_width(), screen_height()) * 0.5;
    let radius = screen_height().min(screen_width()) * 0.24;
    let color = fade(MINIO, (left / 0.8).clamp(0.0, 1.0));
    let at = |a: f32, r: f32| center + vec2(a.sin(), -a.cos()) * r;
    // Un arco stretto che si assottiglia ai lati.
    let point = |i: i32, side: f32| at(angle + i as f32 * 0.045, radius + side * u() * (1.0 - (i as f32 / 6.0).powi(2)));
    for i in -6..6 {
        let (a, b, c, d) = (point(i, 0.0), point(i, 9.0), point(i + 1, 9.0), point(i + 1, 0.0));
        draw_triangle(a, b, c, color);
        draw_triangle(a, c, d, color);
    }
}

/// Bordi rossi quando si viene colpiti (1 = appena colpiti).
pub fn damage_edges(k: f32) {
    let (w, h, d) = (screen_width(), screen_height(), screen_height() * 0.16);
    let (a, b) = (fade(MINIO, 0.34 * k), fade(MINIO, 0.0));
    gradient(Rect::new(0.0, 0.0, d, h), a, b);
    gradient(Rect::new(w - d, 0.0, d, h), b, a);
}

/// Lente del cecchino.
pub fn scope() {
    let (w, h) = (screen_width(), screen_height());
    let (cx, cy, radius) = (w * 0.5, h * 0.5, h.min(w) * 0.49);
    // Corona nera dal bordo della lente fin fuori dallo schermo.
    let ring = |r0: f32, r1: f32, a: Color, b: Color| for i in 0..96 {
        let p = |i: i32, r: f32| { let t = i as f32 / 96.0 * std::f32::consts::TAU; vec2(cx + t.cos() * r, cy + t.sin() * r) };
        let v = |p: Vec2, c: Color| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c);
        draw_mesh(&Mesh { vertices: vec![v(p(i, r0), a), v(p(i + 1, r0), a), v(p(i + 1, r1), b), v(p(i, r1), b)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    };
    ring(radius, w + h, BLACK, BLACK);
    ring(radius * 0.86, radius, Color::new(0.0, 0.0, 0.0, 0.0), BLACK);
    // Aste spesse ai lati, filo sottile al centro.
    let thin = (h / 720.0).max(1.0).round();
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        draw_line(cx, cy, cx + dx * radius, cy + dy * radius, thin, BLACK);
        draw_line(cx + dx * radius * 0.42, cy + dy * radius * 0.42, cx + dx * radius, cy + dy * radius, thin * 5.0, BLACK);
    }
}

/// Segno di colpo andato a segno, `age` in secondi.
pub fn hit_marker(age: f32, kill: bool) {
    if age > 0.2 { return; }
    let (cx, cy) = ((screen_width() * 0.5).round(), (screen_height() * 0.5).round());
    let (near, far) = if kill { (7.0, 17.0) } else { (6.0, 12.0) };
    for (dx, dy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        draw_line(cx + dx * near, cy + dy * near, cx + dx * far, cy + dy * far, 4.0, Color::new(0.0, 0.0, 0.0, 0.4));
        draw_line(cx + dx * near, cy + dy * near, cx + dx * far, cy + dy * far, 2.0, if kill { MINIO } else { WHITE });
    }
}

/// Avviso breve sotto il mirino.
pub fn notice(text: &str) { over_center(text, screen_height() * 0.5 + 96.0 * u(), 22.0 * u(), OSSO, Face::Strong); }

/// Ricarica: una barretta sotto il mirino, o il promemoria del tasto quando il caricatore sta finendo.
pub fn reload(progress: Option<f32>, key: Option<&str>) {
    let (u, cx, y) = (u(), screen_width() * 0.5, screen_height() * 0.5 + 40.0 * u());
    if let Some(p) = progress {
        let w = 92.0 * u;
        draw_rectangle(cx - w * 0.5 - 1.5 * u, y - 1.5 * u, w + 3.0 * u, 8.0 * u, Color::new(0.0, 0.0, 0.0, 0.5));
        draw_rectangle(cx - w * 0.5, y, w * p, 5.0 * u, OSSO);
    } else if let Some(key) = key {
        let text = trf("{} per ricaricare", &[key]);
        over(&text, cx - width_raw(&text, 18.0 * u, Face::Strong) * 0.5, y + 8.0 * u, 18.0 * u, OSSO, Face::Strong);
    }
}

/// Percorsi: cronometro in alto al centro, sotto il punto raggiunto e il record; all'inizio anche i due tasti.
pub fn course(time: f32, stage: usize, total: usize, finished: bool, best: Option<f32>, keys: Option<(String, String)>) {
    let u = u();
    over_center(&crate::course::clock(time), 86.0 * u, 44.0 * u, if finished { SALVIA } else { OSSO }, Face::Title);
    let mut text = trf("Punto {} di {}", &[&stage.to_string(), &total.to_string()]);
    if let Some(b) = best { text += &format!("   {}", trf("Record {}", &[&crate::course::clock(b)])); }
    over_center(&text, 110.0 * u, 19.0 * u, OSSO, Face::Text);
    if let Some((back, again)) = keys {
        let text = if ui::touching() { return } else { trf("{} torna all'ultimo punto, {} ricomincia. Sui blocchi rossi non fermarti", &[&back, &again]) };
        over_center(&text, screen_height() - 60.0 * u, 20.0 * u, OSSO, Face::Text);
    }
}

/// Protezione alla rinascita.
pub fn protected() { over_center("Protetto finché non ti muovi", screen_height() - 92.0 * u(), 20.0 * u(), OSSO, Face::Text); }

/// Conto alla rovescia prima del via.
pub fn countdown(seconds: f32) {
    over_center(&format!("{:.0}", seconds.ceil()), screen_height() * 0.36, 130.0 * u(), OSSO, Face::Title);
}

/// Handicap in corso, sotto il tempo; appena cambia e' scritto grande.
pub fn handicap(id: usize, left: f32, fresh: bool) {
    let (u, name) = (u(), tr(HANDICAP_NAMES.get(id).copied().unwrap_or("Nessuno")));
    let size = if fresh { 40.0 } else { 20.0 } * u;
    let y = if fresh { 98.0 } else { 70.0 } * u;
    let face = if fresh { Face::Title } else { Face::Strong };
    over_center(&name, y, size, OSSO, face);
    // Il filo sotto il nome si accorcia col tempo che resta.
    let w = 140.0 * u;
    let x = (screen_width() - w) * 0.5;
    draw_rectangle(x, y + 9.0 * u, w, 3.0 * u, Color::new(0.0, 0.0, 0.0, 0.4));
    draw_rectangle(x, y + 9.0 * u, w * (left / game::HANDICAP_DURATION).clamp(0.0, 1.0), 3.0 * u, if left < 5.0 { MINIO } else { OSSO });
}

/// Avviso di rete, in alto a sinistra.
pub fn network(lines: &[&str]) {
    let u = u();
    for (i, line) in lines.iter().enumerate() { over(&tr(line), corners().x, corners().y + (20.0 + i as f32 * 26.0) * u, if i == 0 { 22.0 } else { 18.0 } * u, OSSO, if i == 0 { Face::Strong } else { Face::Text }); }
}

/// Codice della stanza per chi ospita, in alto a sinistra.
pub fn room_code(code: &str) { network(&[&trf("Stanza {}", &[&spaced(code)])]); }

/// "ABCDEFGH" -> "ABCD EFGH": piu' facile da dettare.
fn spaced(code: &str) -> String { code.get(..4).map_or(code.to_string(), |a| format!("{a} {}", &code[4..])) }

pub struct Row { pub name: String, pub frags: i32, pub kills: u32, pub deaths: u32, pub headshots: u32, pub ping: Option<u32>, pub me: bool, pub foe: Option<bool> }

/// Classifica dentro `r` (l'altezza la decidono le righe).
fn table(rows: &[Row], r: Rect, ping: bool) {
    let u = u();
    let h = 32.0 * u;
    let mut heads = vec!["Kill", "Morti", "Testa", "K/D"];
    if ping { heads.push("Ping"); }
    let col = |i: usize| r.right() - 16.0 * u - (heads.len() - 1 - i) as f32 * 78.0 * u;
    for (i, name) in heads.iter().enumerate() { right(name, col(i), r.y + 16.0 * u, 16.0 * u, SALVIA, Face::Text); }
    for (i, row) in rows.iter().take(((area().bottom() - 60.0 * u - r.y) / h) as usize).enumerate() {
        let y = r.y + 26.0 * u + i as f32 * h;
        let ink = if row.me { INCHIOSTRO } else { OSSO };
        if row.me { draw_rectangle(r.x, y, r.w, h - 2.0 * u, OSSO); } else { draw_rectangle(r.x, y + h - 2.0 * u, r.w, 1.0, fade(OSSO, 0.12)); }
        if let Some(foe) = row.foe { draw_rectangle(r.x - 6.0 * u, y, 5.0 * u, h - 2.0 * u, if foe { MINIO } else { AMICI }); }
        let ty = y + 21.5 * u;
        right(&(i + 1).to_string(), r.x + 30.0 * u, ty, 18.0 * u, if row.me { INCHIOSTRO } else { SALVIA }, Face::Text);
        let size = fit_face(&row.name, 20.0 * u, col(0) - r.x - 100.0 * u, Face::Strong);
        write_raw(&row.name, r.x + 46.0 * u, ty, size, ink, if row.me { Face::Strong } else { Face::Text });
        let hs = if row.kills > 0 { row.headshots * 100 / row.kills } else { 0 };
        let mut cells = vec![row.kills.to_string(), row.deaths.to_string(), format!("{hs}%"), format!("{:.1}", row.kills as f32 / row.deaths.max(1) as f32)];
        if ping { cells.push(row.ping.map_or(String::new(), |p| p.to_string())); }
        for (i, cell) in cells.iter().enumerate() { right(cell, col(i), ty, 20.0 * u, ink, if i == 0 { Face::Strong } else { Face::Text }); }
    }
}

/// Classifica tenendo premuto Tab.
pub fn scoreboard(rows: &[Row], title: &str, detail: &str, online: bool) {
    let u = u();
    let w = 760.0 * u;
    let h = (rows.len() as f32 * 32.0 + 92.0) * u;
    let (x, y) = ((screen_width() - w) * 0.5, (screen_height() * 0.15).max(70.0 * u));
    ui::panel(x, y, w, h);
    write(title, x + 16.0 * u, y + 38.0 * u, 30.0 * u, OSSO, Face::Title);
    write_raw(detail, x + 28.0 * u + width(title, 30.0 * u, Face::Title), y + 38.0 * u, 18.0 * u, SALVIA, Face::Text);
    table(rows, Rect::new(x, y + 52.0 * u, w, h), online);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Leave { Stay, Menu, Quit }

/// Uscite in fondo alle schermate di fine partita.
fn exits() -> Leave {
    if action("Menu principale", foot(0)) { Leave::Menu } else if action("Esci dal gioco", foot(1)) { Leave::Quit } else { Leave::Stay }
}

/// Fine partita: esito, classifica e secondi che mancano al voto.
/// `outcome`: 0 perso, 1 vinto, 2 pari; `score` = round vinti e persi in CQB.
pub fn results(rows: &[Row], outcome: i32, score: Option<(u32, u32)>, age: f32) -> Leave {
    let won = outcome == 1;
    let show = screen("fine");
    let (a, u) = (area(), u());
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), fade(ui::FONDO, 0.93 * show));
    let title = ["Hai perso", "Hai vinto", "Pareggio"][outcome.clamp(0, 2) as usize];
    write(title, a.x, a.y + 62.0 * u, 84.0 * u, if won { OSSO } else { SALVIA }, Face::Title);
    if let Some((mine, theirs)) = score {
        write_raw(&format!("{mine} : {theirs}"), a.x + width(title, 84.0 * u, Face::Title) + 34.0 * u, a.y + 62.0 * u, 84.0 * u, OSSO, Face::Title);
    } else if let (false, Some(first)) = (won, rows.first()) {
        write(&trf("Primo: {}", &[&first.name]), a.x + 2.0 * u, a.y + 96.0 * u, 20.0 * u, SALVIA, Face::Text);
    }
    table(rows, Rect::new(a.x, a.y + 122.0 * u, 760.0 * u, 0.0), false);
    let left = (5.0 - age).max(0.0);
    right(&trf("Voto mappa tra {}", &[&format!("{:.0}", left.ceil())]), a.right(), a.bottom() - 14.0 * u, 20.0 * u, SALVIA, Face::Text);
    exits()
}

/// Voto della prossima mappa. Ritorna la mappa votata e l'eventuale uscita.
pub fn vote(maps: &mut ui::Browser, cqb: bool, sent: bool) -> (Option<usize>, Leave) {
    screen("voto");
    ui::backdrop();
    ui::heading("Prossima mappa");
    let (a, u) = (area(), u());
    let before = maps.chosen;
    let play = maps.show(if cqb { &["CQB"] } else { &ui::CATEGORIES });
    let leave = exits();
    if sent {
        maps.chosen = before;
        right("Votata, aspetto gli altri", a.right(), a.bottom() - 14.0 * u, 20.0 * u, SALVIA, Face::Text);
        return (None, leave);
    }
    (if primary("Vota", foot_right(), maps.chosen.is_some()) || play { maps.chosen } else { None }, leave)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pause { Stay, Resume, Arsenal, Settings, Menu, Quit }

/// Pausa: elenco a sinistra, la partita resta visibile a destra.
pub fn pause(arsenal: bool, room: Option<&str>) -> Pause {
    let show = screen("pausa");
    let (a, u) = (area(), u());
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.25 * show));
    gradient(Rect::new(0.0, 0.0, a.x + 560.0 * u, screen_height()), fade(ui::FONDO, 0.97 * show), fade(ui::FONDO, 0.0));
    let mut out = if ui::pad_back() { Pause::Resume } else { Pause::Stay };
    let mut y = a.y + 150.0 * u;
    write("Pausa", a.x, a.y + 62.0 * u, 60.0 * u, OSSO, Face::Title);
    for (name, value) in [("Riprendi", Pause::Resume), ("Arsenale", Pause::Arsenal), ("Impostazioni", Pause::Settings), ("Menu principale", Pause::Menu), ("Esci dal gioco", Pause::Quit)] {
        if value == Pause::Arsenal && !arsenal { continue; }
        if value == Pause::Menu { y += 18.0 * u; }
        if entry(name, Rect::new(a.x, y, 330.0 * u, 44.0 * u), 34.0 * u, false, show) { out = value; }
        y += 47.0 * u;
    }
    if let Some(code) = room {
        write("Codice stanza", a.x, a.bottom() - 52.0 * u, 17.0 * u, SALVIA, Face::Text);
        write_raw(&spaced(code), a.x, a.bottom() - 10.0 * u, 40.0 * u, OSSO, Face::Title);
        copy(code, a.x + width_raw(&spaced(code), 40.0 * u, Face::Title) + 18.0 * u, a.bottom() - 42.0 * u);
    }
    out
}

/// Pulsante che copia il codice e lo conferma per un attimo.
fn copy(code: &str, x: f32, y: f32) {
    thread_local!(static DONE: std::cell::Cell<f64> = const { std::cell::Cell::new(-9.0) });
    let done = get_time() - DONE.with(|d| d.get()) < 1.6;
    if action(if done { "Copiato" } else { "Copia" }, Rect::new(x, y, 116.0 * u(), 34.0 * u())) {
        macroquad::miniquad::window::clipboard_set(code);
        DONE.with(|d| d.set(get_time()));
    }
}

pub struct Room<'a> { pub code: &'a str, pub players: Vec<(String, bool, bool, u8)>, pub map: (&'a str, &'a str), pub host: bool, pub searching: bool, pub cqb: bool, pub note: &'a str }
#[derive(Clone, Copy, PartialEq)]
pub enum RoomChoice { Stay, Squad, Map(i32), Start, Settings, Arsenal, Leave }

/// Stanza prima della partita. Giocatori: nome, sono io, ospita, squadra (CQB).
pub fn room(r: &Room) -> RoomChoice {
    screen("stanza");
    ui::backdrop();
    let (a, u) = (area(), u());
    let mut out = RoomChoice::Stay;
    write("Codice stanza", a.x, a.y + 12.0 * u, 18.0 * u, SALVIA, Face::Text);
    let code = spaced(r.code);
    write_raw(&code, a.x - 2.0 * u, a.y + 74.0 * u, 80.0 * u, OSSO, Face::Title);
    copy(r.code, a.x + width_raw(&code, 80.0 * u, Face::Title) + 22.0 * u, a.y + 40.0 * u);
    let top = a.y + 130.0 * u;
    write(&trf("Giocatori: {}", &[&r.players.len().to_string()]), a.x, top, 18.0 * u, SALVIA, Face::Text);
    for (i, (name, me, host, squad)) in r.players.iter().enumerate().take(10) {
        let y = top + 40.0 * u + i as f32 * 34.0 * u;
        if r.cqb {
            let label = if *squad == 0 { "Squadra 1" } else { "Squadra 2" };
            if *me { if action(label, Rect::new(a.x + 330.0 * u, y - 24.0 * u, 150.0 * u, 31.0 * u)) { out = RoomChoice::Squad; } }
            else { write(label, a.x + 342.0 * u, y, 18.0 * u, SALVIA, Face::Text); }
        }
        write_raw(name, a.x, y, 24.0 * u, OSSO, if *me { Face::Strong } else { Face::Text });
        if *host { write("ospita", a.x + width_raw(name, 24.0 * u, Face::Strong) + 12.0 * u, y, 17.0 * u, SALVIA, Face::Text); }
    }
    let x = a.x + 520.0 * u;
    if !r.searching {
        let mut rows = Rows::new(x, a.y + 110.0 * u, a.right() - x);
        if r.host {
            let step = rows.choice("Mappa", r.map.0);
            if step != 0 { out = RoomChoice::Map(step); }
        } else {
            rows.fact("Mappa", r.map.0);
        }
        rows.fact("Regole", if r.cqb { "CQB" } else { "Arena" });
        ui::draw_plan(r.map.1, Rect::new(x, a.y + 206.0 * u, a.right() - x, a.bottom() - 62.0 * u - a.y - 206.0 * u));
    }
    if r.searching { write("Controlla codice, firewall di chi ospita e versione.", x, top, fit_face("Controlla codice, firewall di chi ospita e versione.", 18.0 * u, a.right() - x, Face::Text), SALVIA, Face::Text); }
    if action("Esci dalla stanza", foot(0)) { out = RoomChoice::Leave; }
    if action("Impostazioni", foot(1)) { out = RoomChoice::Settings; }
    if action("Arsenale", foot(2)) { out = RoomChoice::Arsenal; }
    if !r.note.is_empty() { write(r.note, a.x, a.bottom() - 56.0 * u, fit_face(r.note, 18.0 * u, a.right() - a.x, Face::Text), OSSO, Face::Text); }
    if r.host {
        if primary("Avvia", foot_right(), true) { out = RoomChoice::Start; }
    } else {
        right(if r.searching { "Cerco la stanza..." } else { "Aspetto chi ospita" }, a.right(), a.bottom() - 14.0 * u, 20.0 * u, SALVIA, Face::Text);
    }
    out
}

/// Messaggi recenti e riga di scrittura, sopra la vita.
pub fn chat(lines: &[&str], typing: Option<&str>) {
    let (c, u) = (corners(), u());
    let y = c.bottom() - 100.0 * u;
    for (i, line) in lines.iter().enumerate() { over(line, c.x, y - (lines.len() - 1 - i) as f32 * 24.0 * u, 18.0 * u, OSSO, Face::Text); }
    if let Some(text) = typing {
        let w = 460.0 * u;
        draw_rectangle(c.x, y + 14.0 * u, w, 32.0 * u, fade(PIANO, 0.92));
        // Se la frase non ci sta si vede la fine.
        let mut start = 0;
        while width_raw(&text[start..], 18.0 * u, Face::Text) > w - 28.0 * u { start += text[start..].chars().next().map_or(1, char::len_utf8); }
        write_raw(&text[start..], c.x + 10.0 * u, y + 36.0 * u, 18.0 * u, OSSO, Face::Text);
        ui::caret(c.x + 12.0 * u + width_raw(&text[start..], 18.0 * u, Face::Text), y + 36.0 * u, 18.0 * u);
    }
}

/// Dati tecnici (F10).
pub fn debug(lines: &[String]) {
    ui::panel(12.0, 12.0, 380.0, 14.0 + lines.len() as f32 * 22.0);
    for (i, line) in lines.iter().enumerate() { write_raw(line, 24.0, 34.0 + i as f32 * 22.0, 16.0, OSSO, Face::Text); }
}
