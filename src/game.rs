use crate::grenades::{BotAim, Nade, Zone};
use crate::loadout::Kit;
use crate::hitbox;
use crate::walls::{self, Pierce, Walls};
use crate::physics::{self, trace, Brush, Input, Player, TICK};
use macroquad::math::{vec3, Vec3};
use crate::chance::gen_range;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode { Practice, Deathmatch, HandicapRoulette, Siege, GunGame, Host }

pub const GUN_GAME_WEAPONS: [usize; 5] = [1, 2, 3, 6, 9];
/// Le uccisioni da fare sono divise in parti uguali tra le armi: con 20 si cambia ogni 4.
pub fn gun_game_weapon(frags: i32, limit: i32) -> usize {
    let n = GUN_GAME_WEAPONS.len() as i32;
    GUN_GAME_WEAPONS[(frags.max(0) * n / limit.max(1)).min(n - 1) as usize]
}

pub const HANDICAP_NAMES: [&str; 10] = [
    "Nessuno", "Senza salto", "Movimento lento", "Strafe invertito",
    "Comandi invertiti", "Scatto", "Salto lunare", "Gravità pesante",
    "Gravità leggera", "Fuoco rallentato",
];
pub const HANDICAP_DURATION: f32 = 30.0;

#[derive(Default)]
pub struct Actor {
    pub id: u32,
    /// Armi che il giocatore possiede (None = nessuna restrizione, per bot e modalità speciali).
    pub owned: Option<[usize; 3]>,
    /// Granate della dotazione scelta: `nades` sono quelle rimaste in questa vita.
    pub pouch: [u8; 5],
    pub nades: [u8; 5],
    /// Dotazione da indossare alla prossima rinascita.
    pub next_kit: Option<Kit>,
    /// Granata in mano (20..=24), 0 se impugna l'arma.
    pub holding: usize,
    pub throw_wait: f32,
    /// Secondi di accecamento rimasti.
    pub blind: f32,
    pub bot_aim: BotAim,
    pub brain: crate::bot::Brain,
    pub body: Player,
    pub yaw: f32,
    pub pitch: f32,
    pub hp: i32,
    pub frags: i32,
    pub kills: u32,
    pub deaths: u32,
    pub headshots: u32,
    pub shots_fired: u32,
    pub spawn: u32, // cambia a ogni rinascita
    pub cooldown: f32,
    pub alt_cooldown: f32, // ricarica indipendente del rocket boost
    pub ray_target: Option<u32>,
    pub ray_track: f32,
    pub ray_pulse: f32,
    pub last_hit_by: Option<u32>,
    pub last_hit_timer: f32,
    pub fire: bool,
    pub bot: bool,
    pub handicap: usize,
    pub timer: f32,
    pub goal: Vec3,
    pub weapon: usize,
    pub flash: f32,
    pub kick: Vec3, // somma delle spinte ricevute (per la rete)
    pub walk: f32,
    pub amp: f32,
    pub air: f32,
    pub dead: f32,
    pub lean: f32,
    pub land: f32,
    pub hurt: f32,
    pub last_hp: i32,
    pub jumping: bool,
    pub anim: crate::character::Anim,
    pub armor: i32,
    pub ammo: [i32; 12],
    pub alt: bool,
    pub shield: bool, // invincibile finché non si muove o spara
    pub home: Vec3,
    pub seen: Vec3,
    /// CQB: squadra (0 o 1), tasto della bomba premuto, velocita' a cui si muove davvero.
    pub squad: u8,
    /// CQB: colpi nei caricatori di cecchino, MP5K e M4; secondi alla fine della ricarica; richiesta di ricaricare.
    pub mag: [i32; 3],
    pub reload: f32,
    pub reloading: usize,
    pub want_reload: bool,
    /// CQB: zona di partenza scelta quando si attacca e quando si difende; pronto a cominciare.
    pub zone: [u8; 2],
    pub ready: bool,
    pub using: bool,
    pub run: f32,
    /// Percorsi: punto raggiunto e cronometro.
    pub course: crate::course::Run,
}

impl Actor {
    fn wear(&mut self, kit: Kit) { (self.owned, self.pouch, self.nades, self.next_kit) = (Some(kit.weapons), kit.grenades, kit.grenades, None); }
}

const SPAWNS: [(f32, f32); 6] = [(-900.0, -900.0), (900.0, 700.0), (-900.0, 700.0), (900.0, -900.0), (0.0, -950.0), (-1000.0, 0.0)];
const COVERS: [(f32, f32); 6] = [(-500.0, -400.0), (500.0, -400.0), (0.0, 0.0), (-500.0, 400.0), (500.0, 400.0), (0.0, -700.0)];

/// Loads the default practice arena from the same external map format as every other map.
pub fn map() -> Vec<Brush> {
    let source = crate::maps::load("_default_practice").unwrap_or_else(|| crate::maps::PRACTICE.trim().to_string());
    crate::maps::parse(&source).0
}

/// Booster: lancia chi ci cammina sopra.
pub fn apply_pads(pads: &[(Vec3, Vec3)], p: &mut Player) {
    for &(pos, vel) in pads {
        if p.on_ground && (p.pos - pos).abs().cmplt(vec3(48.0, 24.0, 48.0)).all() {
            p.vel = vel;
            p.on_ground = false;
        }
    }
}

pub fn look(yaw: f32, pitch: f32) -> Vec3 {
    vec3(yaw.cos() * pitch.cos(), pitch.sin(), yaw.sin() * pitch.cos())
}

/// (nome, ricarica, danno, proiettili, dispersione, velocità; 0 = istantaneo).
/// Ogni arma ha un mestiere: fucili a pompa da vicino, automatiche da media distanza, cecchino da lontano, esplosivi un colpo in pieno.
/// Senza armatura si va a terra in 0,3-0,8 secondi (vedi `quanto_ci_mette_ogni_arma`).
pub const WEAPONS: [(&str, f32, i32, u32, f32, f32); 12] = [
    ("Piccozza", 0.5, 55, 1, 0.0, 0.0),
    ("Schioppo", 0.65, 10, 8, 0.05, 0.0),
    ("Doppia canna", 1.0, 11, 14, 0.08, 0.0),
    ("Sparachiodi", 0.1, 14, 1, 0.0, 0.0),
    ("Perforatore", 0.1, 25, 1, 0.0, 1000.0),
    ("Lanciagranate", 0.6, 120, 1, 0.0, 600.0),
    ("Lanciarazzi", 0.8, 110, 1, 0.0, 1000.0),
    ("Folgoratore", 0.12, 17, 1, 0.0, 0.0),
    ("Ray-Gun", 0.0, 10, 1, 0.0, 0.0),
    ("Fucile di precisione", 1.0, 50, 1, 0.0, 0.0),
    ("MP5K", 0.083, 20, 1, 0.034, 0.0),
    ("Carabina M4 CQB", 0.125, 25, 1, 0.014, 0.0),
];
pub const BOOST: usize = 12;
/// Quanto vale un colpo alla testa e quanta parte del danno prende l'armatura.
pub const HEADSHOT: f32 = 2.0;
const ARMOR: f32 = 0.5;

/// CQB, armi 9, 10 e 11: colpi per caricatore e secondi per cambiarlo (se e' vuoto serve anche armare).
pub const MAGS: [i32; 3] = [5, 30, 30];
pub const RELOAD: [f32; 3] = [2.8, 2.0, 2.3];
const EMPTY_RELOAD: f32 = 0.4;
/// Da 0 a 1 mentre si cambia il caricatore.
pub fn reload_progress(a: &Actor) -> Option<f32> {
    let m = mag_slot(a.weapon).filter(|_| a.reload > 0.0 && a.reloading == a.weapon && a.hp > 0)?;
    Some((1.0 - a.reload / (RELOAD[m] + if a.mag[m] <= 0 { EMPTY_RELOAD } else { 0.0 })).clamp(0.0, 1.0))
}
/// Posto dell'arma in `Actor::mag`, se ha un caricatore.
pub fn mag_slot(weapon: usize) -> Option<usize> { weapon.checked_sub(9).filter(|s| *s < 3) }

/// CQB: quota di velocita' tolta da arma in mano, mira e passo lento.
pub fn gait(a: &Actor, walk: bool) -> f32 {
    let gun = if a.holding > 0 { 0.0 } else { match a.weapon { 9 => 0.16, 11 => 0.07, _ => 0.0 } };
    let aim = if a.alt && a.holding == 0 { if a.weapon == 9 { 0.55 } else { 0.4 } } else { 0.0 };
    1.0 - (1.0 - gun) * (1.0 - aim) * if walk { 0.5 } else { 1.0 }
}

/// In CQB sono disponibili solo le due armi dedicate e il cecchino condiviso.
/// Modalità in cui si combatte con le armi scelte nell'arsenale (3 slot).
pub fn uses_loadout(mode: Mode) -> bool {
    matches!(mode, Mode::Practice | Mode::Deathmatch | Mode::Siege | Mode::Host)
}

/// Arsenale iniziale della modalità, usato finché il giocatore non ne comunica uno valido.
pub fn default_loadout(mode: Mode) -> [usize; 3] {
    if mode == Mode::Siege { [10, 11, 9] } else { [6, 3, 8] }
}

/// Un arsenale è valido se ogni arma esiste ed è consentita nella modalità.
pub fn loadout_valid(mode: Mode, loadout: &[usize; 3]) -> bool {
    loadout.iter().all(|&w| w < WEAPONS.len() && weapon_allowed(mode, w))
}

pub fn weapon_allowed(mode: Mode, weapon: usize) -> bool {
    if mode == Mode::Siege { [9, 10, 11].contains(&weapon) } else { ![10, 11].contains(&weapon) }
}
/// (nome, rotazione, probabilità di sparo, errore di mira, danno)
pub const LEVELS: [(&str, f32, f32, f32, f32); 5] = [("Semplice", 1.5, 0.02, 0.12, 0.2), ("Facile", 2.5, 0.04, 0.07, 0.3),
    ("Normale", 4.0, 0.1, 0.04, 0.45), ("Difficile", 8.0, 0.25, 0.015, 0.7), ("Impossibile", 60.0, 1.0, 0.0, 1.0)];

pub struct Item {
    pub pos: Vec3,
    pub shield: bool,
    pub ammo: bool,
    pub wait: f32, // 0 = disponibile
}

pub struct Shot {
    pub pos: Vec3,
    pub vel: Vec3,
    pub kind: usize,
    pub owner: u32,
    pub life: f32,
}

pub const AIRSHOT: u8 = 1;
pub const NOSCOPE: u8 = 2;
pub const BLASTED: u8 = 4;
pub const BURNED: u8 = 8;
/// Colpito attraverso un muro.
pub const PIERCED: u8 = 16;

/// Giocatore raggiunto da un colpo.
struct Hit { actor: usize, zone: hitbox::Zone, at: Vec3, force: f32, walls: usize }

/// kind: 0 esplosione, 1 colpo a segno, 2 alla testa, 3 uccisione, 4 uccisione alla testa, 5 granate (`grenades::E_*` in flags)
#[derive(Clone, Copy)]
pub struct Event {
    pub seq: u32,
    pub kind: u8,
    /// Come e' avvenuta l'uccisione: AIRSHOT, NOSCOPE, BLASTED, BURNED.
    pub flags: u8,
    pub by: u32,
    pub on: u32,
    pub pos: Vec3,
    pub life: f32,
}

pub struct World {
    /// Round, squadre e bomba del CQB.
    pub siege: crate::bomb::Match,
    /// Vetri e tramezzi che si rompono.
    pub walls: Walls,
    /// Percorsi bhop e surf: zone da toccare in ordine (vuoto sulle altre mappe), e i bot mandati via.
    pub course: Vec<crate::course::Zone>,
    away: usize,
    pub half: f32, // mezza larghezza dell'arena in unità di gioco
    pub lobby: bool, // in attesa che l'host avvii la partita
    pub items: Vec<Item>,
    pub pads: Vec<(Vec3, Vec3)>,
    pub limit: i32,
    pub time_left: f32, // secondi; negativo = senza limite
    pub minutes: f32,
    pub level: usize,
    pub start: f32, // conto alla rovescia
    pub events: Vec<Event>,
    pub nades: Vec<Nade>,
    pub zones: Vec<Zone>,
    pub next_zone: u32,
    pub cause: u8, // NOSCOPE, BLASTED o BURNED mentre si risolve quel colpo
    seq: u32,
    over: f32,
    roulette_timer: f32,
    pub text: String,
    pub spawns: Vec<Vec3>,
    pub ai: crate::bot::Ai,
    pub shots: Vec<Shot>,
    pub mode: Mode,
    pub map: Vec<Brush>,
    pub actors: Vec<Actor>,
    next_id: u32,
}

impl World {
    pub fn new(mode: Mode) -> Self {
        let mut w = World { course: vec![], away: 0, walls: Default::default(), siege: Default::default(), half: 1792.0, lobby: false, items: vec![], pads: vec![], limit: if mode == Mode::GunGame { GUN_GAME_WEAPONS.len() as i32 } else { 20 }, time_left: -1.0, minutes: 0.0, level: 2, mode, map: map(), start: if mode == Mode::Practice { 0.0 } else { 3.0 }, events: vec![], nades: vec![], zones: vec![], next_zone: 0, cause: 0, seq: 0, over: 0.0, roulette_timer: 0.0, actors: vec![], next_id: 0, shots: vec![], text: String::new(), spawns: vec![], ai: Default::default() };
        w.siege.read("", &[]);
        w.walls = Walls::new(&w.map);
        w.add(false);
        let bots = match mode { Mode::Practice => 4, Mode::Deathmatch | Mode::HandicapRoulette | Mode::Siege | Mode::GunGame => 5, Mode::Host => 0 };
        for _ in 0..bots {
            w.add(true);
        }
        w.place_items();
        if mode == Mode::HandicapRoulette {
            for actor in &mut w.actors { actor.handicap = gen_range(0, HANDICAP_NAMES.len() as i32) as usize; }
        }
        if w.tactical() { w.limit = 100_000; w.start_match(); }
        w
    }

    pub fn handicap_seconds_left(&self) -> f32 { (HANDICAP_DURATION - self.roulette_timer).clamp(0.0, HANDICAP_DURATION) }

    pub fn over(&self) -> bool {
        if self.tactical() { return self.siege.winner.is_some(); }
        self.mode != Mode::Practice && (self.actors.iter().any(|a| a.frags >= self.limit) || self.time_left == 0.0)
    }

    /// Oggetti nei punti fissi della mappa che hanno un pavimento sotto.
    fn place_items(&mut self) {
        // per ogni tipo, i primi due punti fissi che hanno un pavimento
        let health = [(0.0, -16.0), (0.0, 16.0), (0.0, -4.0), (0.0, 4.0)];
        let shields = [(-16.0, 0.0), (16.0, 0.0), (-4.0, 0.0), (4.0, 0.0)];
        self.items.clear();
        let chosen = crate::maps::scene(&self.text).items;
        if !chosen.is_empty() { // la mappa decide dove stanno gli oggetti (al massimo 24: in rete viaggiano come bit)
            use crate::maps::Pickup::*;
            self.items.extend(chosen.into_iter().take(24).map(|(kind, pos)| Item { pos: pos + vec3(0.0, 1.0, 0.0), shield: kind == Shield, ammo: kind == Ammo, wait: 0.0 }));
            return;
        }
        for (spots, shield) in [(health, false), (shields, true)] {
            let found = spots.iter().filter_map(|&(x, z)| {
                let top = vec3(x * 32.0, 600.0, z * 32.0);
                let (f, _) = trace(top, top - vec3(0.0, 700.0, 0.0), vec3(16.0, 0.0, 16.0), &self.map);
                (f < 1.0).then(|| Item { pos: top - vec3(0.0, 700.0 * f, 0.0), shield, ammo: false, wait: 0.0 })
            });
            self.items.extend(found.take(2));
        }
        // Distribuisce munizioni sulle superfici realmente presenti nella mappa,
        // non su coordinate assolute che funzionano solo con alcune arene.
        let mut ammo_spots = Vec::new();
        if let (Some(_), Some(_)) = (self.map.first(), self.map.last()) {
            let mut min_x = f32::INFINITY;
            let mut max_x = f32::NEG_INFINITY;
            let mut min_z = f32::INFINITY;
            let mut max_z = f32::NEG_INFINITY;
            let mut min_y = f32::INFINITY;
            let mut max_y = f32::NEG_INFINITY;
            for brush in &self.map {
                min_x = min_x.min(brush.min.x);
                max_x = max_x.max(brush.max.x);
                min_z = min_z.min(brush.min.z);
                max_z = max_z.max(brush.max.z);
                min_y = min_y.min(brush.min.y);
                max_y = max_y.max(brush.max.y);
            }
            // Griglia sfalsata: distribuisce i pickup su tutta l'estensione
            // dell'arena e il raycast li appoggia al pavimento o alle piattaforme.
            let fractions: [f32; 5] = [0.12, 0.31, 0.50, 0.69, 0.88];
            for (row, &fz) in fractions.iter().enumerate() {
                for (_col, &fx) in fractions.iter().enumerate() {
                    if ammo_spots.len() >= 12 { break; }
                    let offset = if row % 2 == 0 { 0.0 } else { 0.045 };
                    let x = min_x + (max_x - min_x) * (fx + offset).min(0.94);
                    let z = min_z + (max_z - min_z) * fz;
                    let top = vec3(x, max_y + 500.0, z);
                    let bottom = vec3(x, min_y - 500.0, z);
                    let (f, _) = trace(top, bottom, vec3(16.0, 0.0, 16.0), &self.map);
                    if f < 1.0 {
                        let pos = top.lerp(bottom, f);
                        let clear = !self.items.iter().any(|item| item.pos.distance(pos) < 150.0)
                            && !ammo_spots.iter().any(|other: &Vec3| other.distance(pos) < 190.0);
                        if clear { ammo_spots.push(pos); }
                    }
                }
            }
            // Fallback per mappe strette o con isole separate: campiona il top
            // delle piattaforme orizzontali finché non raggiungiamo una dotazione utile.
            if ammo_spots.len() < 8 {
                for brush in &self.map {
                    if ammo_spots.len() >= 10 { break; }
                    let size = brush.max - brush.min;
                    if brush.ramp || size.x < 120.0 || size.z < 120.0 { continue; }
                    for (fx, fz) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                        if ammo_spots.len() >= 10 { break; }
                        let x = brush.min.x + size.x * fx;
                        let z = brush.min.z + size.z * fz;
                        let top = vec3(x, max_y + 500.0, z);
                        let bottom = vec3(x, min_y - 500.0, z);
                        let (f, _) = trace(top, bottom, vec3(16.0, 0.0, 16.0), &self.map);
                        if f < 1.0 {
                            let pos = top.lerp(bottom, f);
                            if !self.items.iter().any(|item| item.pos.distance(pos) < 150.0)
                                && !ammo_spots.iter().any(|other| other.distance(pos) < 190.0) {
                                ammo_spots.push(pos);
                            }
                        }
                    }
                }
            }
            for pos in ammo_spots {
                self.items.push(Item { pos, shield: false, ammo: true, wait: 0.0 });
            }
        }
    }

    fn pickups(&mut self) {
        for item in &mut self.items {
            item.wait = (item.wait - TICK).max(0.0);
            if item.wait > 0.0 {
                continue;
            }
            let near = |a: &&mut Actor| {
                if a.hp <= 0 || a.body.pos.distance(item.pos) >= 40.0 { return false; }
                if item.ammo {
                    [64, 56, 240, 200, 24, 24, 200, 200, 40, 240, 180].iter().enumerate().any(|(i, max)| a.ammo[i + 1] < *max)
                } else if item.shield { a.armor < 100 } else { a.hp < 100 }
            };
            if let Some(a) = self.actors.iter_mut().find(near) {
                if item.ammo {
                    for (i, (ammo, amount)) in a.ammo[1..].iter_mut().zip([16, 14, 60, 50, 6, 6, 50, 50, 10, 90, 70]).enumerate() {
                        *ammo = (*ammo + amount).min([64, 56, 240, 200, 24, 24, 200, 200, 40, 240, 180][i]);
                    }
                    item.wait = 30.0;
                } else if item.shield {
                    a.armor = (a.armor + 50).min(100);
                    item.wait = 25.0;
                } else {
                    a.hp = (a.hp + 35).min(100);
                    item.wait = 15.0;
                }
            }
        }
    }

    pub fn load(&mut self, text: &str) {
        if self.text != text { self.ai = Default::default(); } // la griglia dei bot vale per questa mappa
        self.text = text.into();
        self.over = 0.0;
        (self.map, self.spawns, self.pads) = if text.is_empty() { (map(), vec![], vec![]) } else { crate::maps::parse(text) };
        let epoch = (self.walls.epoch + 1) % 1024;
        self.walls = Walls::new(&self.map);
        self.walls.epoch = epoch;
        let spawns = std::mem::take(&mut self.spawns);
        self.siege.read(text, &spawns);
        self.spawns = spawns;
        self.half = if text.is_empty() { 1280.0 } else { crate::maps::half(text) * 32.0 };
        self.place_items();
        self.time_left = if self.minutes > 0.0 { self.minutes * 60.0 } else { -1.0 };
        self.shots.clear();
        self.clear_grenades();
        self.start = if self.mode == Mode::Practice { 0.0 } else { 3.0 };
        self.course = crate::course::read(text);
        if self.tactical() { self.course.clear(); return self.start_match(); }
        if !self.course.is_empty() {
            let before = self.actors.len();
            self.actors.retain(|a| !a.bot);
            self.away += before - self.actors.len();
        } else { for _ in 0..std::mem::take(&mut self.away) { self.add(true); } }
        for i in 0..self.actors.len() {
            let mut a = std::mem::take(&mut self.actors[i]);
            self.respawn(&mut a);
            self.actors[i] = a;
        }
    }

    pub fn add(&mut self, bot: bool) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let mut a = Actor { id, bot, squad: self.smaller_squad(), ..Default::default() };
        self.respawn(&mut a);
        self.actors.push(a);
        id
    }

    pub fn clear_grenades(&mut self) { self.nades.clear(); self.zones.clear(); }

    /// Il giocatore chiede una dotazione: vale subito se e' ancora protetto (non si e' mosso) o in
    /// Pratica, altrimenti dalla prossima rinascita. Quelle non consentite sono ignorate.
    pub fn set_kit(&mut self, id: u32, kit: Kit) {
        if !uses_loadout(self.mode) || !kit.valid(self.mode) { return; }
        let practice = self.mode == Mode::Practice;
        let Some(a) = self.actors.iter_mut().find(|a| a.id == id && !a.bot) else { return };
        if a.owned == Some(kit.weapons) && a.pouch == kit.grenades { a.next_kit = None; }
        else if a.owned.is_none() || a.shield || practice { a.wear(kit); }
        else { a.next_kit = Some(kit); }
    }

    pub fn respawn(&self, a: &mut Actor) {
        let target = a.bot && self.mode == Mode::Practice;
        let candidates: Vec<Vec3> = if self.tactical() {
            self.siege.homes[self.siege.side(a.squad) as usize].clone()
        } else if !self.spawns.is_empty() {
            self.spawns.clone()
        } else if target {
            COVERS.iter().map(|&(x, z)| vec3(x, 1.0, z + 64.0)).collect()
        } else if self.mode == Mode::Practice {
            vec![vec3(SPAWNS[4].0, 1.0, SPAWNS[4].1)]
        } else {
            SPAWNS.iter().map(|&(x, z)| vec3(x, 1.0, z)).collect()
        };

        // Sceglie il punto più lontano dagli attori vivi e scoraggia il respawn
        // nello stesso punto della vita precedente: evita pile di bot e spawn-kill.
        let mut chosen = candidates[0];
        let mut best_score = f32::NEG_INFINITY;
        for &candidate in &candidates {
            let nearest = self.actors.iter()
                .filter(|other| other.id != a.id && other.hp > 0)
                .map(|other| vec3(other.body.pos.x - candidate.x, 0.0, other.body.pos.z - candidate.z).length())
                .fold(1800.0f32, f32::min);
            let repeat_penalty = if a.spawn > 0
                && vec3(candidate.x - a.home.x, 0.0, candidate.z - a.home.z).length() < 160.0
            { 900.0 } else { 0.0 };
            let score = nearest - repeat_penalty + gen_range(0.0, 48.0);
            if score > best_score {
                best_score = score;
                chosen = candidate;
            }
        }

        if self.tactical() { if let Some(p) = self.start_point(a) { chosen = p; } }
        a.course = Default::default();
        if let Some(z) = self.course.first() { chosen = crate::course::point(z); }
        a.body = Player { pos: chosen, auto_hop: a.body.auto_hop, ..Default::default() };
        a.hp = 100;
        a.armor = 0;
        a.weapon = if self.mode == Mode::GunGame {
            gun_game_weapon(a.frags, self.limit)
        } else if a.bot {
            if self.mode == Mode::Siege { [10, 11][gen_range(0, 2)] }
            else { [1, 2, 3, 6, 9][gen_range(0, 5)] }
        } else if self.mode == Mode::Siege { 10 } else { 6 };
        a.ammo = [999, 32, 28, 120, 100, 12, 12, 100, 100, 20, 180, 120];
        if self.tactical() { a.ammo[9..12].copy_from_slice(&[20, 150, 150]); }
        (a.mag, a.reload, a.want_reload) = (MAGS, 0.0, false);
        if a.bot && self.mode == Mode::Siege {
            a.pouch = [[1, 1, 0, 1, 0], [1, 1, 1, 0, 0], [0, 2, 0, 1, 1], [1, 2, 0, 0, 0]][gen_range(0, 4)];
        }
        let next = a.next_kit.take().unwrap_or(Kit { weapons: a.owned.unwrap_or_default(), grenades: a.pouch });
        if a.owned.is_some() { a.wear(next); } else { a.nades = a.pouch; }
        (a.holding, a.throw_wait, a.blind, a.bot_aim) = (0, 0.0, 0.0, BotAim::default());
        a.brain = Default::default();
        a.spawn += 1;
        a.shield = !target;
        a.home = a.body.pos;
        a.timer = if target { gen_range(3.0, 5.0) } else { 0.0 };
        a.yaw = gen_range(-std::f32::consts::PI, std::f32::consts::PI);
        a.alt_cooldown = 0.0;
        a.ray_target = None;
        a.ray_track = 0.0;
        a.ray_pulse = 0.0;
        a.last_hit_by = None;
        a.last_hit_timer = 0.0;
        a.goal = vec3(if gen_range(0, 2) == 0 { 1.0 } else { -1.0 }, 0.0, 0.0);
        if let Some(post) = self.ambush().filter(|_| target) {
            (a.brain.post, a.body.pos, a.home) = (Some(post), post.0, post.0);
        }
    }

    pub fn visible(&self, a: Vec3, b: Vec3) -> bool {
        physics::sight(a, b, &self.map)
    }

    /// Colpo istantaneo: primo giocatore toccato, con la forza rimasta dopo i muri attraversati (1 = nessun muro)
    /// e i muri incontrati prima di lui.
    fn bullet(&self, from: Vec3, to: Vec3, owner: u32, weapon: usize) -> (Option<Hit>, Vec<Pierce>) {
        if weapon == 0 {
            // Il corpo a corpo resta generoso: tutto il volume, conta l'altezza.
            let (f, j, _) = self.ray(from, to, owner);
            let zone = |j: usize| if from.lerp(to, f).y - self.actors[j].body.pos.y >= self.actors[j].body.part(44.0).y { hitbox::Zone::Head } else { hitbox::Zone::Torso };
            return (j.map(|j| Hit { actor: j, zone: zone(j), at: from.lerp(to, f), force: 1.0, walls: 0 }), vec![]);
        }
        let mut path = walls::pierce(&self.map, from, to, walls::power(weapon));
        let long = from.distance(to).max(1.0);
        let end = path.last().filter(|p| p.exit.is_none()).map_or(1.0, |p| p.entry.distance(from) / long);
        let mut best = (end, None);
        for (j, o) in self.actors.iter().enumerate().filter(|(_, o)| o.id != owner && o.hp > 0) {
            // prima un volume largo, poi le capsule
            let near = [Brush::block(o.body.pos - vec3(46.0, 4.0, 46.0), o.body.pos + vec3(46.0, 64.0, 46.0))];
            if trace(from, to, Vec3::ZERO, &near).0 >= best.0 { continue; }
            if let Some((f, zone)) = hitbox::hit(from, to, o, physics::airborne(o.body.pos, &self.map)).filter(|h| h.0 < best.0) {
                best = (f, Some((j, zone)));
            }
        }
        path.retain(|p| p.entry.distance(from) / long <= best.0);
        let solid = path.iter().filter(|p| self.map[p.index].material != walls::GLASS).count();
        let force = path.last().map_or(1.0, |p| if solid == 0 { 1.0 } else { p.left });
        (best.1.map(|(actor, zone)| Hit { actor, zone, at: from.lerp(to, best.0), force, walls: solid }), path)
    }

    /// Primo ostacolo lungo il segmento: (frazione, actor colpito, normale del muro).
    fn ray(&self, from: Vec3, to: Vec3, owner: u32) -> (f32, Option<usize>, Vec3) {
        let (f, n) = trace(from, to, Vec3::ZERO, &self.map);
        let mut best = (f, None, n);
        for (j, o) in self.actors.iter().enumerate() {
            if o.id == owner || o.hp <= 0 {
                continue;
            }
            let body = [Brush::block(o.body.pos - vec3(16.0, 0.0, 16.0), o.body.pos + vec3(16.0, o.body.height(), 16.0))];
            let f = trace(from, to, Vec3::ZERO, &body).0;
            if f < best.0 {
                best = (f, Some(j), Vec3::ZERO);
            }
        }
        best
    }

    fn emit(&mut self, kind: u8, by: u32, on: u32, pos: Vec3) {
        self.emit_flags(kind, 0, by, on, pos);
    }

    pub fn emit_flags(&mut self, kind: u8, flags: u8, by: u32, on: u32, pos: Vec3) {
        self.seq += 1;
        self.events.push(Event { seq: self.seq, kind, flags, by, on, pos, life: 0.5 });
    }

    /// `at`: punto d'impatto (None per le esplosioni).
    fn award_kill(&mut self, owner: u32, head: bool) {
        if let Some(k) = self.actors.iter_mut().find(|a| a.id == owner) {
            if self.mode == Mode::GunGame {
                k.frags = (k.frags + 1).min(self.limit);
                k.kills = k.kills.saturating_add(1);
                k.weapon = gun_game_weapon(k.frags, self.limit);
            } else {
                k.frags = (k.frags + 1).min(self.limit);
                k.kills = (k.kills + 1).min(self.limit as u32);
            }
            if head { k.headshots = k.headshots.saturating_add(1); }
        }
    }

    pub fn hurt(&mut self, j: usize, owner: u32, damage: f32, dir: Vec3, at: Option<Vec3>) {
        let head = at.is_some_and(|p| p.y - self.actors[j].body.pos.y >= 44.0);
        self.wound(j, owner, damage, dir, at, head);
    }

    pub fn wound(&mut self, j: usize, owner: u32, mut damage: f32, dir: Vec3, at: Option<Vec3>, head: bool) {
        if self.actors[j].shield || self.actors.iter().any(|a| a.frags >= self.limit) {
            return;
        }
        if self.tactical() && self.actors[j].id != owner && self.allies(self.actors[j].id, owner) { return; }
        // Va controllato prima della spinta del colpo.
        let mut flags = if physics::airborne(self.actors[j].body.pos, &self.map) { AIRSHOT } else { 0 };
        flags |= self.cause;
        if head { damage *= HEADSHOT; }
        let me = self.actors[j].id == owner;
        if me {
            damage *= 0.5;
        }
        let practice = self.mode == Mode::Practice;
        let bot_attack = self.actors.iter().any(|a| a.id == owner && a.bot);
        let a = &mut self.actors[j];
        // Spinta come in Quake: danno * 8. È ciò che permette il rocket jump.
        let push = dir * damage * 8.0;
        a.kick += push;
        a.body.vel += push;
        if push.y > 0.0 {
            a.body.on_ground = false;
        }
        if practice && !a.bot {
            return;
        }
        if practice {
            damage = 1000.0;
        } else if bot_attack {
            damage *= LEVELS[self.level].4;
        }
        if !me && damage > 0.0 {
            a.last_hit_by = Some(owner);
            a.last_hit_timer = 6.0;
        }
        let absorbed = ((damage * ARMOR) as i32).min(a.armor);
        a.armor -= absorbed;
        a.hp -= damage as i32 - absorbed;
        let (dead, on, pos) = (a.hp <= 0, a.id, at.unwrap_or(a.body.pos + a.body.part(30.0)));
        if !me {
            self.emit_flags((if dead { 3 } else { 1 }) + head as u8, flags, owner, on, pos);
        }
        let a = &mut self.actors[j];
        if dead {
            a.timer = 1.5;
            a.deaths += 1;
            if me {
                if let Some(k) = self.actors.iter_mut().find(|a| a.id == owner) {
                    k.frags = (k.frags - 1).max(0);
                }
            } else {
                self.award_kill(owner, head);
            }
        }
    }

    fn ray_fire(&mut self, i: usize) {
        let (from, owner, yaw, pitch) = {
            let a = &self.actors[i];
            (a.body.pos + a.body.eye(), a.id, a.yaw, a.pitch)
        };
        let dir = look(yaw, pitch);
        let (_, hit, _) = self.ray(from, from + dir * 5000.0, owner);
        let Some(j) = hit else {
            let a = &mut self.actors[i];
            a.ray_target = None;
            a.ray_track = 0.0;
            a.ray_pulse = 0.0;
            return;
        };
        let target = self.actors[j].id;
        let a = &mut self.actors[i];
        if a.ray_target != Some(target) {
            a.ray_target = Some(target);
            a.ray_track = 0.0;
            a.ray_pulse = 0.0;
        }
        a.ray_track += TICK;
        a.ray_pulse += TICK;
        a.flash = 0.08;
        let pulse_interval = if self.mode == Mode::HandicapRoulette && a.handicap == 9 { 0.36 } else { 0.2 };
        if a.ray_pulse >= pulse_interval && a.ammo[8] > 0 {
            a.ray_pulse -= pulse_interval;
            a.ammo[8] -= 1;
            a.shots_fired += 1;
            let damage = (10.0 + ((a.ray_track - 0.2).max(0.0) / 0.2).floor() * 10.0).min(100.0);
            let impact = self.actors[j].body.pos + self.actors[j].body.part(30.0);
            self.hurt(j, owner, damage, Vec3::ZERO, Some(impact));
        }
    }

    fn shoot(&mut self, i: usize) {
        let s = &self.actors[i];
        let (w, owner, yaw, pitch) = (s.weapon, s.id, s.yaw, s.pitch);
        let (_, cooldown, damage, count, spread, speed) = WEAPONS[w];
        if w == 8 || s.ammo[w] <= 0 { return; }
        let mag = mag_slot(w).filter(|_| self.tactical());
        if mag.is_some_and(|m| s.mag[m] <= 0) || s.reload > 0.0 { return; }
        let from = s.body.pos + s.body.eye();
        self.actors[i].cooldown = cooldown * if self.mode == Mode::HandicapRoulette && self.actors[i].handicap == 9 { 1.8 } else { 1.0 };
        self.actors[i].ammo[w] -= 1;
        if let Some(m) = mag { self.actors[i].mag[m] -= 1; }
        self.actors[i].shots_fired += count;
        self.actors[i].flash = 0.08;
        if speed > 0.0 {
            let mut vel = look(yaw, pitch) * speed;
            if w == 5 {
                vel.y += 200.0;
            }
            self.shots.push(Shot { pos: from, vel, kind: w, owner, life: if w == 5 { 2.5 } else { 5.0 } });
            return;
        }
        // Armi CQB mirate (tasto destro): rosata molto più stretta.
        let spread = if (w == 10 || w == 11) && self.actors[i].alt { spread * 0.35 } else { spread };
        // Da fermi in basso si spara piu' preciso.
        let mut spread = spread * match self.actors[i].body.stance { physics::CROUCH => 0.75, physics::PRONE => 0.55, _ => 1.0 };
        if self.tactical() && !self.actors[i].bot {
            // In CQB si spara da fermi: correndo la rosata si apre, in aria e' quasi inutile.
            let moving = ((self.actors[i].run / physics::TACTICAL_SPEED - 0.35) / 0.65).clamp(0.0, 1.0);
            spread += 0.03 * moving + if physics::airborne(self.actors[i].body.pos, &self.map) { 0.07 } else { 0.0 };
        }
        let range = match w { 0 => 72.0, 7 => 600.0, _ => 4000.0 };
        // Cecchino senza mirino (i bot non usano il mirino, quindi non contano).
        self.cause = if w == 9 && !self.actors[i].alt && !self.actors[i].bot { NOSCOPE } else { 0 };
        for _ in 0..count {
            let dir = look(yaw + gen_range(-spread, spread), pitch + gen_range(-spread, spread) * 0.6);
            let (hit, path) = self.bullet(from, from + dir * range, owner, w);
            let soft = self.tactical();
            // I resti dei pannelli cambiano posto quando uno si rompe: si parte dall'ultimo.
            if w == 0 {
                // Una picconata rompe il vetro e scava il tramezzo.
                if let Some((f, _, i)) = physics::trace_hit(from, from + dir * range, &self.map) { self.walls.strike(&mut self.map, i, from + dir * range * f, damage as f32, soft); }
            }
            for p in path.iter().rev() { self.walls.strike(&mut self.map, p.index, p.entry, damage as f32 * p.left.max(0.6), soft); }
            if let Some(Hit { actor: j, zone, at: impact, force, walls }) = hit {
                if self.actors[j].hp > 0 {
                    let head = zone == hitbox::Zone::Head;
                    let cause = self.cause;
                    if walls > 0 { self.cause |= PIERCED; }
                    // Attraverso un muro il colpo arriva piu' debole.
                    let force = if walls > 0 { 0.35 + 0.5 * force } else { 1.0 };
                    if w == 9 {
                        // 50 HP fissi al corpo, ignorando l'armatura; headshot letale.
                        let armor = self.actors[j].armor;
                        self.actors[j].armor = 0;
                        self.wound(j, owner, if head { 1000.0 } else { 50.0 } * force, Vec3::ZERO, Some(impact), head);
                        self.actors[j].armor = armor;
                    } else {
                        let factor = if zone == hitbox::Zone::Legs { 0.85 } else { 1.0 };
                        self.wound(j, owner, damage as f32 * factor * force, Vec3::ZERO, Some(impact), head);
                    }
                    self.cause = cause;
                }
            }
        }
        self.cause = 0;
    }

    /// Percorsi: punti, arrivo, cadute e i due tasti per tornare indietro. Niente armi: conta solo il movimento.
    fn tick_course(&mut self, i: usize) {
        let practice = self.mode == Mode::Practice;
        let a = &mut self.actors[i];
        (a.fire, a.alt, a.weapon) = (false, false, 0);
        let (back, again) = (std::mem::take(&mut a.want_reload), a.using);
        let step = a.course.step(&a.body, &self.course, &self.map, TICK);
        if matches!(step, crate::course::Step::Finish(_)) && !practice { a.frags += 1; }
        if a.course.pressed(back || again) { if again { a.course.stage = 0; } } else if step != crate::course::Step::Back { return; }
        let at = crate::course::point(&self.course[a.course.stage]);
        a.body = Player { pos: at, auto_hop: a.body.auto_hop, ..Default::default() };
        (a.hp, a.home) = (100, at);
        a.spawn += 1; // chi gioca in rete accetta la posizione nuova
    }

    /// Un'esplosione apre buchi nei muri che si rompono.
    pub fn shatter(&mut self, pos: Vec3, radius: f32, damage: f32) {
        let soft = self.tactical();
        self.walls.blast(&mut self.map, pos, radius, damage, soft);
    }

    /// Cambio del caricatore: a richiesta, o da solo quando e' vuoto. Cambiare arma o prendere una granata lo annulla.
    fn tick_reload(&mut self, i: usize) {
        let a = &mut self.actors[i];
        let wanted = std::mem::take(&mut a.want_reload);
        let Some(m) = mag_slot(a.weapon).filter(|_| a.holding == 0 && !a.using) else { a.reload = 0.0; a.reloading = 0; return };
        if a.reload > 0.0 && a.reloading == a.weapon {
            (a.alt, a.fire) = (false, false);
            a.reload -= TICK;
            if a.reload <= 0.0 { (a.reload, a.mag[m]) = (0.0, MAGS[m].min(a.ammo[a.weapon])); }
        } else {
            a.reload = 0.0;
            let left = a.mag[m];
            // vuoto: parte da solo, appena finito il colpo
            if left < MAGS[m] && a.ammo[a.weapon] > left && (wanted || left <= 0 && a.cooldown <= 0.0) {
                (a.reload, a.reloading) = (RELOAD[m] + if left <= 0 { EMPTY_RELOAD } else { 0.0 }, a.weapon);
            }
        }
    }

    fn explode(&mut self, pos: Vec3, owner: u32, damage: f32, direct: Option<usize>) {
        self.shatter(pos, damage * 1.1, 160.0);
        for j in 0..self.actors.len() {
            let center = self.actors[j].body.pos + self.actors[j].body.part(28.0);
            // preso in pieno: danno intero, senza contare la distanza dal centro del corpo
            let points = if direct == Some(j) { damage } else { damage - 0.5 * center.distance(pos) };
            if self.actors[j].hp > 0 && points > 0.0 && self.visible(pos, center) {
                self.hurt(j, owner, points, (center - pos).normalize_or_zero(), None);
            }
        }
        self.emit(0, owner, owner, pos);
    }

    fn boost(&mut self, pos: Vec3, owner: u32) {
        for j in 0..self.actors.len() {
            let center = self.actors[j].body.pos + self.actors[j].body.part(28.0);
            let points = 120.0 - 0.5 * center.distance(pos);
            if self.actors[j].hp > 0 && !self.actors[j].shield && points > 0.0 && self.visible(pos, center) {
                let push = (center - pos).normalize_or_zero() * points * 5.2;
                let a = &mut self.actors[j];
                if a.id != owner {
                    a.last_hit_by = Some(owner);
                    a.last_hit_timer = 6.0;
                }
                a.kick += push;
                a.body.vel += push;
                if push.y > 0.0 {
                    a.body.on_ground = false;
                }
            }
        }
        self.emit(0, owner, owner, pos);
    }

    fn fly(&mut self) {
        for mut s in std::mem::take(&mut self.shots) {
            s.life -= TICK;
            if s.kind == 5 {
                s.vel.y -= 800.0 * TICK;
            }
            let to = s.pos + s.vel * TICK;
            // Chiodi e granate sfondano i vetri; i chiodi scavano anche i tramezzi.
            if let Some((f, _, i)) = physics::trace_hit(s.pos, to, &self.map).filter(|h| s.kind < 5 || s.kind == 5 && self.map[h.2].material == walls::GLASS) {
                let soft = self.tactical();
                self.walls.strike(&mut self.map, i, s.pos.lerp(to, f), 14.0, soft);
            }
            let (f, hit, n) = self.ray(s.pos, to, s.owner);
            s.pos = s.pos.lerp(to, f);
            let damage = if s.kind == BOOST { 120.0 } else { WEAPONS[s.kind].2 as f32 };
            if s.kind >= 5 && (hit.is_some() || s.life <= 0.0 || ((s.kind == 6 || s.kind == BOOST) && f < 1.0)) {
                if s.kind == BOOST {
                    self.boost(s.pos, s.owner);
                } else {
                    self.explode(s.pos, s.owner, damage, hit);
                }
                continue;
            }
            if let Some(j) = hit {
                self.hurt(j, s.owner, damage, Vec3::ZERO, Some(s.pos));
                continue;
            }
            if f < 1.0 {
                if s.kind != 5 {
                    continue;
                }
                s.vel -= n * s.vel.dot(n) * 1.5; // rimbalzo
            }
            if s.life > 0.0 {
                self.shots.push(s);
            }
        }
    }

    /// `local` è l'input dell'actor 0; gli altri umani arrivano dalla rete.
    pub fn tick(&mut self, local: &Input) {
        // Fine partita: finestra di 30 secondi per la votazione, poi si ricomincia.
        if self.lobby {
            return;
        }
        if self.over() {
            self.over += TICK;
            self.shots.clear();
            self.clear_grenades();
            self.actors.iter_mut().for_each(|a| (a.flash, a.fire, a.alt) = (0.0, false, false));
            if self.over > 30.0 {
                self.over = 0.0;
                self.actors.iter_mut().for_each(|a| a.frags = 0);
                let text = self.text.clone();
                self.load(&text);
            }
            return;
        }
        if self.time_left > 0.0 {
            self.time_left = (self.time_left - TICK).max(0.0);
        }
        self.pickups();
        // caduta nel vuoto
        let fallen: Vec<(usize, u32, Option<u32>, Vec3)> = self.actors.iter().enumerate()
            .filter(|(_, a)| self.course.is_empty() && a.hp > 0 && a.body.pos.y < -500.0)
            .map(|(i, a)| (i, a.id, a.last_hit_by.filter(|_| a.last_hit_timer > 0.0 && a.last_hit_by != Some(a.id)), a.body.pos))
            .collect();
        for (i, victim, killer, pos) in fallen {
            if self.actors.iter().any(|a| a.frags >= self.limit) { break; }
            self.actors[i].hp = 0;
            self.actors[i].timer = 1.5;
            self.actors[i].deaths += 1;
            self.actors[i].frags = (self.actors[i].frags - 1).max(0);
            if let Some(owner) = killer {
                self.award_kill(owner, false);
                self.emit(3, owner, victim, pos);
            }
        }
        if self.start > 0.0 {
            if self.tactical() { self.tick_prep(); }
            self.start = (self.start - TICK).max(0.0);
            return;
        }
        if self.tactical() && !self.tick_round() { return; }
        self.events.retain_mut(|e| {
            e.life -= TICK;
            e.life > 0.0
        });
        self.fly();
        self.tick_grenades();
        if self.mode == Mode::HandicapRoulette {
            self.roulette_timer += TICK;
            if self.roulette_timer >= HANDICAP_DURATION {
                self.roulette_timer = 0.0;
                for actor in &mut self.actors {
                    let previous = actor.handicap;
                    let mut next = gen_range(0, HANDICAP_NAMES.len() as i32) as usize;
                    if HANDICAP_NAMES.len() > 1 {
                        while next == previous { next = gen_range(0, HANDICAP_NAMES.len() as i32) as usize; }
                    }
                    actor.handicap = next;
                }
            }
        }
        self.plan_paths();
        for i in 0..self.actors.len() {
            if self.mode == Mode::Siege && !weapon_allowed(self.mode, self.actors[i].weapon) {
                self.actors[i].weapon = if self.mode == Mode::Siege { 10 } else { 6 };
            }
            self.actors[i].cooldown -= TICK;
            self.actors[i].alt_cooldown = (self.actors[i].alt_cooldown - TICK).max(0.0);
            self.actors[i].last_hit_timer = (self.actors[i].last_hit_timer - TICK).max(0.0);
            self.actors[i].flash -= TICK;
            if self.actors[i].hp <= 0 {
                if self.tactical() { self.actors[i].using = false; continue; } // si aspetta il prossimo round
                self.actors[i].timer -= TICK;
                if self.actors[i].timer <= 0.0 {
                    let mut a = std::mem::take(&mut self.actors[i]);
                    self.respawn(&mut a);
                    self.actors[i] = a;
                }
                continue;
            }
            if self.mode == Mode::GunGame { self.actors[i].weapon = gun_game_weapon(self.actors[i].frags, self.limit); }
            self.actors[i].body.tactical = self.tactical();
            self.actors[i].body.hop = self.tactical() && self.siege.rules.bhop;
            self.actors[i].body.drag = if self.tactical() { gait(&self.actors[i], i == 0 && local.walk) } else { 0.0 };
            if self.actors[i].bot {
                let mut input = self.think(i);
                if self.mode == Mode::Siege && self.bot_grenade(i) { input = Input { yaw: input.yaw, ..Default::default() }; }
                let handicap = self.actors[i].handicap;
                match handicap {
                    1 => { input.jump_held = false; input.wheel_jump = false; }
                    3 => { input.side *= -1.0; }
                    4 => { input.forward *= -1.0; input.side *= -1.0; }
                    _ => {}
                }
                let grounded_before = self.actors[i].body.on_ground;
                self.actors[i].body.tick(&input, &self.map);
                match handicap {
                    2 => {
                        let v = vec3(self.actors[i].body.vel.x, 0.0, self.actors[i].body.vel.z);
                        if v.length() > 150.0 { let v = v.normalize() * 150.0; self.actors[i].body.vel.x = v.x; self.actors[i].body.vel.z = v.z; }
                    }
                    5 => {
                        let v = vec3(self.actors[i].body.vel.x, 0.0, self.actors[i].body.vel.z) * 1.28;
                        let v = if v.length() > 420.0 { v.normalize() * 420.0 } else { v };
                        self.actors[i].body.vel.x = v.x; self.actors[i].body.vel.z = v.z;
                    }
                    6 if grounded_before && (input.jump_held || input.wheel_jump) => self.actors[i].body.vel.y *= 1.45,
                    7 if !self.actors[i].body.on_ground => self.actors[i].body.vel.y -= 520.0 * TICK,
                    8 if !self.actors[i].body.on_ground => self.actors[i].body.vel.y += 300.0 * TICK,
                    _ => {}
                }
                apply_pads(&self.pads, &mut self.actors[i].body);
                if self.mode == Mode::Practice && self.actors[i].timer <= 0.0 {
                    let mut a = std::mem::take(&mut self.actors[i]);
                    self.respawn(&mut a);
                    self.actors[i] = a;
                }
            } else if i == 0 {
                let mut input = Input { forward: local.forward, side: local.side, jump_held: local.jump_held, wheel_jump: local.wheel_jump, yaw: local.yaw, duck: local.duck, posture: local.posture, walk: local.walk };
                if self.actors[0].using && self.siege.job(&self.actors[0]).is_some() && self.tactical() { input = Input { yaw: local.yaw, posture: local.posture, duck: local.duck, ..Default::default() }; }
                let handicap = if self.mode == Mode::HandicapRoulette { self.actors[0].handicap } else { 0 };
                match handicap {
                    1 => { input.jump_held = false; input.wheel_jump = false; }
                    3 => { input.side *= -1.0; }
                    4 => { input.forward *= -1.0; input.side *= -1.0; }
                    _ => {}
                }
                let grounded_before = self.actors[0].body.on_ground;
                self.actors[0].body.tick(&input, &self.map);
                match handicap {
                    2 => {
                        let v = vec3(self.actors[0].body.vel.x, 0.0, self.actors[0].body.vel.z);
                        if v.length() > 150.0 { let v = v.normalize() * 150.0; self.actors[0].body.vel.x = v.x; self.actors[0].body.vel.z = v.z; }
                    }
                    5 => {
                        let v = vec3(self.actors[0].body.vel.x, 0.0, self.actors[0].body.vel.z) * 1.28;
                        let v = if v.length() > 420.0 { v.normalize() * 420.0 } else { v };
                        self.actors[0].body.vel.x = v.x; self.actors[0].body.vel.z = v.z;
                    }
                    6 if grounded_before && (input.jump_held || input.wheel_jump) => self.actors[0].body.vel.y *= 1.45,
                    7 if !self.actors[0].body.on_ground => self.actors[0].body.vel.y -= 520.0 * TICK,
                    8 if !self.actors[0].body.on_ground => self.actors[0].body.vel.y += 300.0 * TICK,
                    _ => {}
                }
                apply_pads(&self.pads, &mut self.actors[0].body);
            }
            if self.actors[i].bot || i == 0 { self.actors[i].run = self.actors[i].body.vel.x.hypot(self.actors[i].body.vel.z); }
            if self.tactical() && self.actors[i].using && self.siege.job(&self.actors[i]).is_some() { (self.actors[i].fire, self.actors[i].alt) = (false, false); }
            if self.actors[i].holding > 0 { (self.actors[i].fire, self.actors[i].alt) = (false, false); }
            // Si può sparare solo con le armi scelte nell'arsenale.
            if let Some(owned) = self.actors[i].owned {
                if !owned.contains(&self.actors[i].weapon) {
                    self.actors[i].fire = false;
                    self.actors[i].alt = false;
                }
            }
            if self.tactical() { self.tick_reload(i); }
            if !self.course.is_empty() { self.tick_course(i); }
            let a = &mut self.actors[i];
            if a.shield && (a.fire || a.alt || a.body.pos.distance(a.home) > 8.0) {
                a.shield = false;
            }
            if a.alt && a.weapon == 6 && a.alt_cooldown <= 0.0 {
                // Il boost ha una ricarica propria: non blocca il fuoco primario.
                let vel = look(a.yaw, a.pitch) * 1300.0;
                (a.alt_cooldown, a.flash) = (0.12, 0.08);
                let (pos, owner) = (a.body.pos + a.body.eye(), a.id);
                self.shots.push(Shot { pos, vel, kind: BOOST, owner, life: 5.0 });
            }
            if self.actors[i].weapon == 8 {
                if self.actors[i].fire && self.actors[i].ammo[8] > 0 { self.ray_fire(i); }
                else {
                    self.actors[i].ray_target = None;
                    self.actors[i].ray_track = 0.0;
                    self.actors[i].ray_pulse = 0.0;
                }
            } else if self.actors[i].fire && self.actors[i].cooldown <= 0.0 {
                self.actors[i].ray_target = None;
                self.actors[i].ray_track = 0.0;
                self.actors[i].ray_pulse = 0.0;
                self.shoot(i);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_e_surf() {
        let map = map();
        // sale le scale fino alla piattaforma
        let mut p = Player { pos: vec3(-1050.0, 1.0, 450.0), ..Default::default() };
        let i = Input { forward: 1.0, yaw: std::f32::consts::FRAC_PI_2, ..Default::default() };
        for _ in 0..110 {
            p.tick(&i, &map);
        }
        assert!(p.pos.y > 180.0, "scale: {}", p.pos);

        // Surf sulla stessa geometria inclinata usata dalle mappe integrate.
        let (surf_map, _, _) = crate::maps::parse("v;r -40 0 -20 80 14 8 1");
        let mut p = Player { pos: vec3(0.0, 481.0, -640.0), vel: vec3(500.0, 0.0, 0.0), ..Default::default() };
        let i = Input { forward: 1.0, yaw: 0.0, ..Default::default() };
        for _ in 0..36 {
            p.tick(&i, &surf_map);
        }
        assert!(p.pos.x > 100.0 && p.pos.y > 40.0 && !p.on_ground && p.surfing,
            "surf: {} {} grounded={} surfing={}", p.pos, p.vel, p.on_ground, p.surfing);
    }
}

#[cfg(test)]
mod gameplay_regression_tests {
    use super::*;

    #[test]
    fn respawn_distribuisce_i_giocatori() {
        let mut w = World::new(Mode::Deathmatch);
        for a in &mut w.actors {
            a.body.pos = vec3(5000.0, 1.0, 5000.0);
        }
        let text = "v;s -40 -40;s 40 -40;s -40 40;s 40 40;s 0 -40;s 0 40";
        w.load(text);
        for i in 0..w.actors.len() {
            for j in (i + 1)..w.actors.len() {
                let d = vec3(w.actors[i].body.pos.x - w.actors[j].body.pos.x, 0.0,
                    w.actors[i].body.pos.z - w.actors[j].body.pos.z).length();
                assert!(d > 100.0, "respawn sovrapposti: {} e {}, distanza {d}", i, j);
            }
        }
    }

    #[test]
    fn bot_offline_non_condividono_lo_spawn() {
        for mode in [Mode::Practice, Mode::Deathmatch] {
            let w = World::new(mode);
            let bots: Vec<_> = w.actors.iter().filter(|a| a.bot).collect();
            for i in 0..bots.len() {
                for j in (i + 1)..bots.len() {
                    let d = vec3(bots[i].body.pos.x - bots[j].body.pos.x, 0.0,
                        bots[i].body.pos.z - bots[j].body.pos.z).length();
                    assert!(d > 100.0, "bot sovrapposti in {:?}: distanza {d}", mode);
                }
            }
        }
    }

    #[test]
    fn suicidio_e_caduta_non_portano_i_frag_sotto_zero() {
        let mut w = World::new(Mode::Host);
        w.start = 0.0;
        w.actors[0].shield = false;
        w.hurt(0, 0, 500.0, Vec3::ZERO, None);
        assert_eq!(w.actors[0].frags, 0);
        w.actors[0].hp = 100;
        w.actors[0].body.pos.y = -501.0;
        w.actors[0].frags = 0;
        w.tick(&Input::default());
        assert_eq!(w.actors[0].frags, 0);
    }

    #[test]
    fn la_caduta_dopo_un_colpo_assegna_la_kill() {
        let mut w = World::new(Mode::Host);
        w.start = 0.0;
        let victim = w.add(false);
        let i = w.actors.iter().position(|a| a.id == victim).unwrap();
        w.actors[i].body.pos.y = -501.0;
        w.actors[i].last_hit_by = Some(0);
        w.actors[i].last_hit_timer = 3.0;
        w.tick(&Input::default());
        assert_eq!(w.actors.iter().find(|a| a.id == 0).unwrap().frags, 1);
        assert_eq!(w.actors[i].frags, 0);
        assert!(w.events.iter().any(|e| e.by == 0 && e.on == victim && e.kind == 3));
    }

    #[test]
    fn boost_che_spinge_nel_vuoto_assegna_la_kill() {
        let mut w = World::new(Mode::Host);
        w.start = 0.0;
        let victim = w.add(false);
        let i = w.actors.iter().position(|a| a.id == victim).unwrap();
        w.actors[i].shield = false;
        w.actors[i].body.pos = vec3(120.0, 0.0, 0.0);
        w.boost(vec3(0.0, 0.0, 0.0), 0);
        assert_eq!(w.actors[i].last_hit_by, Some(0));
        w.actors[i].body.pos.y = -501.0;
        w.tick(&Input::default());
        assert_eq!(w.actors.iter().find(|a| a.id == 0).unwrap().frags, 1);
    }

    #[test]
    fn ray_gun_danneggia_dopo_tracking_continuo() {
        let mut w = World::new(Mode::Host);
        w.map.clear(); // il test misura il tracking senza ostacoli estranei
        w.start = 0.0;
        let victim = w.add(false);
        let i = w.actors.iter().position(|a| a.id == victim).unwrap();
        w.actors[0].body.pos = vec3(0.0, 0.0, 0.0);
        w.actors[0].body.on_ground = true;
        w.actors[0].yaw = 0.0;
        w.actors[0].pitch = 0.0;
        w.actors[0].weapon = 8;
        w.actors[0].fire = true;
        w.actors[0].shield = false;
        w.actors[i].body.pos = vec3(220.0, 0.0, 0.0);
        w.actors[i].shield = false;
        for _ in 0..30 { w.ray_fire(0); }
        assert!(w.actors[i].hp <= 94, "Ray-Gun non ha aumentato il danno: {}", w.actors[i].hp);
    }

    #[test]
    fn pickup_munizioni_ricarica_anche_le_armi_non_selezionate() {
        let mut w = World::new(Mode::Host);
        let item_pos = w.items.iter().find(|item| item.ammo).expect("pickup ammo mancante").pos;
        let a = &mut w.actors[0];
        a.body.pos = item_pos;
        a.weapon = 6;
        a.ammo = [999, 0, 0, 0, 0, 0, 24, 0, 0, 0, 0, 0];
        w.pickups();
        assert_eq!(w.actors[0].ammo[1], 16);
        assert_eq!(w.actors[0].ammo[2], 14);
        assert_eq!(w.actors[0].ammo[6], 24);
        assert_eq!(w.actors[0].ammo[8], 50);
    }

    #[test]
    fn le_munizioni_vengono_consumate_e_bloccano_il_fuoco_a_zero() {
        let mut w = World::new(Mode::Host);
        w.actors[0].weapon = 3;
        w.actors[0].ammo[3] = 2;
        w.shoot(0);
        assert_eq!(w.actors[0].ammo[3], 1);
        assert_eq!(w.actors[0].shots_fired, 1);
        w.actors[0].ammo[3] = 0;
        w.shoot(0);
        assert_eq!(w.actors[0].shots_fired, 1);
    }

    #[test]
    fn boost_ha_ricarica_indipendente_dal_fuoco_primario() {
        let mut w = World::new(Mode::Host);
        w.start = 0.0;
        w.actors[0].weapon = 6;
        w.actors[0].cooldown = 0.5;
        w.actors[0].alt = true;
        w.tick(&Input::default());
        let shot = w.shots.iter().find(|shot| shot.kind == BOOST).expect("boost non sparato");
        assert!((shot.vel.length() - 1300.0).abs() < 0.1);
        assert!(w.actors[0].cooldown > 0.4, "il boost ha alterato il cooldown primario");

        // Viceversa, il cooldown del boost non deve impedire il lancio del razzo normale.
        w.actors[0].alt = false;
        w.actors[0].fire = true;
        w.actors[0].cooldown = 0.0;
        w.actors[0].alt_cooldown = 0.5;
        w.tick(&Input::default());
        assert!(w.shots.iter().any(|shot| shot.kind == 6), "fuoco primario bloccato dal boost");
        assert!(w.actors[0].alt_cooldown > 0.4, "il fuoco primario ha alterato il cooldown boost");
    }
}

#[cfg(test)]
mod weapon_tests {
    use super::*;

    #[test]
    fn rocket_jump() {
        let mut w = World::new(Mode::Host);
        w.start = 0.0;
        let still = Input::default();
        for _ in 0..30 {
            w.tick(&still);
        }
        let ground = w.actors[0].body.pos.y;
        (w.actors[0].pitch, w.actors[0].fire) = (-1.55, true);
        let mut top = ground;
        for _ in 0..72 {
            w.tick(&still);
            w.actors[0].fire = false;
            top = top.max(w.actors[0].body.pos.y);
        }
        assert!(top - ground > 80.0, "salita {}", top - ground);
    }
}

#[cfg(test)]
mod map_tests {
    use super::*;

    #[test]
    fn pickup_munizioni_rifornisce_le_riserve() {
        let mut w = World::new(Mode::Host);
        assert!(w.items.iter().filter(|item| item.ammo).count() >= 6, "servono almeno sei pickup munizioni");
        assert_eq!(HANDICAP_NAMES.len(), 10, "roulette: tre handicap esistenti più sei nuovi e nessuno");
        let item = w.items.iter().position(|item| item.ammo).expect("pickup munizioni");
        let pos = w.items[item].pos;
        w.actors[0].body.pos = pos;
        w.actors[0].ammo = [999, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        w.start = 0.0;
        w.tick(&Input::default());
        assert!(w.actors[0].ammo[1..].iter().any(|&ammo| ammo > 0));
        assert!(w.items[item].wait > 0.0);
    }

    #[test]
    fn tutte_le_mappe_builtin_hanno_pickup_munizioni() {
        for (name, text) in crate::maps::all() {
            let mut w = World::new(Mode::Host);
            w.load(&text);
            let count = w.items.iter().filter(|item| item.ammo).count();
            assert!(count >= 4, "mappa {name}: solo {count} pickup munizioni");
            assert!(w.items.iter().filter(|item| item.ammo).all(|item| item.wait == 0.0),
                "mappa {name}: i pickup munizioni devono partire disponibili");
        }
    }

    #[test]
    fn booster_porta_a_destinazione() {
        let mut w = World::new(Mode::Host);
        let map_assets = crate::maps::all();
        let text = map_assets.iter().find(|m| m.0 == "Isole (vuoto)").unwrap().1.as_str();
        w.load(text);
        w.start = 0.0;
        assert_eq!(w.items.iter().filter(|item| !item.ammo).count(), 4);
        w.actors[0].body.pos = vec3(768.0, 1.0, 768.0); // sul booster di un'isola
        for _ in 0..200 {
            w.tick(&Input::default());
        }
        let p = w.actors[0].body.pos;
        assert!(p.x.abs() < 256.0 && p.z.abs() < 256.0 && p.y > -1.0, "arrivo {p}");
    }
}


#[cfg(test)]
mod exact_kill_target_tests {
    use super::*;

    #[test]
    fn il_target_di_kill_non_puo_essere_superato_da_kill_simultanee() {
        let mut w = World::new(Mode::Host);
        w.start = 0.0;
        w.actors[0].frags = w.limit - 1;
        w.actors[0].kills = (w.limit - 1) as u32;

        let victim = w.add(false);
        let i = w.actors.iter().position(|a| a.id == victim).unwrap();
        w.actors[i].shield = false;
        w.actors[i].hp = 50;
        let impact = w.actors[i].body.pos + vec3(0.0, 30.0, 0.0);
        w.hurt(i, 0, 1000.0, Vec3::ZERO, Some(impact));

        let killer = w.actors.iter().find(|a| a.id == 0).unwrap();
        assert_eq!(killer.frags, w.limit);
        assert_eq!(killer.kills, w.limit as u32);
        assert!(w.over());

        let second = w.add(false);
        let j = w.actors.iter().position(|a| a.id == second).unwrap();
        w.actors[j].shield = false;
        w.actors[j].hp = 50;
        let impact = w.actors[j].body.pos + vec3(0.0, 30.0, 0.0);
        w.hurt(j, 0, 1000.0, Vec3::ZERO, Some(impact));
        let killer = w.actors.iter().find(|a| a.id == 0).unwrap();
        assert_eq!(killer.frags, w.limit, "il punteggio non deve salire oltre il target");
        assert_eq!(killer.kills, w.limit as u32, "la scoreboard non deve mostrare una kill extra");
    }
}


#[cfg(test)]
mod sniper_tests {
    use super::*;

    /// Secondi per mettere a terra chi e' senza armatura, sparando davvero: al corpo, alla testa e da lontano.
    #[test]
    fn quanto_ci_mette_ogni_arma() {
        let time = |weapon: usize, meters: f32, head: bool, armor: i32| {
            let mut total = 0.0;
            for _ in 0..20 {
                let mut w = World::new(Mode::Host);
                w.map.clear();
                (w.start, w.half) = (0.0, 1e6);
                let id = w.add(false);
                let j = w.actors.iter().position(|a| a.id == id).unwrap();
                (w.actors[0].body.pos, w.actors[0].yaw, w.actors[0].weapon, w.actors[0].shield, w.actors[0].alt) = (Vec3::ZERO, 0.0, weapon, false, weapon >= 10);
                w.actors[0].ammo = [999; 12];
                let far = meters * 32.0;
                let eye = w.actors[0].body.eye().y;
                w.actors[0].pitch = ((if head { 51.0 } else { 34.0 }) - eye).atan2(far);
                (w.actors[j].body.pos, w.actors[j].yaw, w.actors[j].armor, w.actors[j].shield) = (vec3(far, 0.0, 0.0), std::f32::consts::PI, armor, false);
                let mut t = 0.0;
                while w.actors[j].hp > 0 && t < 9.0 {
                    if weapon == 8 { w.actors[0].cooldown = 1.0; w.ray_fire(0); } else if w.actors[0].cooldown <= 0.0 { w.shoot(0); }
                    w.actors[0].cooldown -= TICK;
                    w.fly();
                    w.actors[0].body.vel = Vec3::ZERO;
                    if w.actors[j].hp > 0 { t += TICK; }
                }
                total += t;
            }
            total / 20.0
        };
        // da vicino vince l'MP5K, da lontano la M4; la doppia canna basta un colpo solo a bruciapelo
        assert!(time(10, 5.0, false, 0) < time(11, 5.0, false, 0) && time(11, 30.0, false, 0) < time(10, 30.0, false, 0));
        assert!(time(2, 3.0, false, 0) < 0.3 && time(2, 15.0, false, 0) > 0.9 && time(1, 5.0, false, 0) < 0.9);
        for w in 0..WEAPONS.len() {
            if w != 9 && w != 5 { assert!(time(w, if w == 0 { 1.6 } else { 4.0 }, false, 0) < 0.85, "{}", WEAPONS[w].0); }
            let near = if w == 0 { 1.6 } else { 5.0 };
            println!("{:<22} corpo {:.2}  testa {:.2}  con armatura {:.2}  a 25 m {:.2}", WEAPONS[w].0, time(w, near, false, 0), time(w, near, true, 0), time(w, near, false, 100), if [0, 5, 7].contains(&w) { 0.0 } else { time(w, 25.0, false, 0) });
        }
    }

    #[test]
    fn cecchino_uccide_con_headshot_e_con_due_colpi_al_corpo() {
        let mut w = World::new(Mode::Host);
        w.map.clear();
        w.start = 0.0;
        w.actors[0].body.pos = vec3(0.0, 0.0, 0.0);
        w.actors[0].yaw = 0.0;
        w.actors[0].weapon = 9;
        w.actors[0].ammo[9] = 5;
        w.actors[0].shield = false;

        let body_target = w.add(false);
        let body_i = w.actors.iter().position(|a| a.id == body_target).unwrap();
        w.actors[body_i].body.pos = vec3(220.0, 0.0, 0.0);
        w.actors[body_i].shield = false;
        w.actors[body_i].armor = 100;
        w.actors[0].pitch = -0.073;
        w.shoot(0);
        assert_eq!(w.actors[body_i].hp, 50, "il primo colpo al corpo deve togliere 50 HP");
        assert_eq!(w.actors[body_i].armor, 100, "il colpo al corpo non deve consumare armatura");
        w.shoot(0);
        assert!(w.actors[body_i].hp <= 0, "il secondo colpo al corpo deve essere letale");

        let head_target = w.add(false);
        let head_i = w.actors.iter().position(|a| a.id == head_target).unwrap();
        w.actors[head_i].yaw = std::f32::consts::PI; // guarda chi spara: di lato la testa sporge dal centro
        w.actors[head_i].body.pos = vec3(220.0, 0.0, 0.0);
        w.actors[head_i].shield = false;
        w.actors[head_i].yaw = std::f32::consts::PI; // guarda chi spara: di lato la testa sporge fuori dalla linea
        w.actors[head_i].armor = 100;
        w.actors[0].pitch = 0.0;
        w.shoot(0);
        assert!(w.actors[head_i].hp <= 0, "il colpo alla testa deve uccidere immediatamente");
    }
}



#[cfg(test)]
mod gun_game_tests {
    use super::*;

    #[test]
    fn corsa_alle_armi_si_vince_solo_al_numero_di_kill_scelto() {
        for limit in [5, 20, 23, 3] {
            let mut world = World::new(Mode::GunGame);
            world.limit = limit;
            let player = world.actors[0].id;
            assert_eq!(world.actors[0].weapon, GUN_GAME_WEAPONS[0]);
            let mut used = std::collections::BTreeSet::new();
            for kill in 1..=limit {
                assert!(!world.over(), "finita a {} su {limit}", kill - 1);
                used.insert(world.actors[0].weapon);
                world.award_kill(player, false);
                assert_eq!(world.actors[0].frags, kill);
            }
            assert!(world.over());
            assert_eq!(used.len(), GUN_GAME_WEAPONS.len().min(limit as usize), "con {limit} si usano tutte le armi possibili");
        }
        assert_eq!([0, 3, 4, 8, 12, 16, 19].map(|k| gun_game_weapon(k, 20)), [1, 1, 2, 3, 6, 9, 9]);
    }

    #[test]
    fn corsa_alle_armi_conserva_l_arma_dopo_il_respawn() {
        let mut world = World::new(Mode::GunGame);
        world.limit = 20;
        let mut player = std::mem::take(&mut world.actors[0]);
        (player.frags, player.spawn) = (13, 1);
        world.respawn(&mut player);
        assert_eq!(player.weapon, GUN_GAME_WEAPONS[3]);
    }
}

#[cfg(test)]
mod siege_mode_tests {
    use super::*;

    #[test]
    fn modalita_siege_usa_solo_armi_cqb_per_giocatori_e_bot() {
        let w = World::new(Mode::Siege);
        assert_eq!(w.actors[0].weapon, 10);
        assert_eq!(WEAPONS[10].0, "MP5K");
        assert_eq!(WEAPONS[11].0, "Carabina M4 CQB");
        assert_eq!(WEAPONS[7].2, 17);
        assert_eq!(WEAPONS[8].2, 10, "la Ray-Gun deve partire da 10 danni");
        assert!(weapon_allowed(Mode::Siege, 9));
        assert!(weapon_allowed(Mode::Siege, 10));
        assert!(weapon_allowed(Mode::Siege, 11));
        for weapon in 0..9 { assert!(!weapon_allowed(Mode::Siege, weapon)); }
        assert!(weapon_allowed(Mode::Deathmatch, 7));
        assert!(!weapon_allowed(Mode::Deathmatch, 10));
        assert!(!weapon_allowed(Mode::Deathmatch, 11));
        assert!(!weapon_allowed(Mode::GunGame, 10));
        assert!(!weapon_allowed(Mode::GunGame, 11));
        for bot in w.actors.iter().filter(|a| a.bot) {
            assert!([10, 11].contains(&bot.weapon), "arma non CQB assegnata al bot: {}", bot.weapon);
        }
    }
}

#[cfg(test)]
mod possesso_armi_tests {
    use super::*;

    #[test]
    fn non_si_spara_con_armi_non_possedute() {
        let mut w = World::new(Mode::Host);
        w.start = 0.0;
        w.lobby = false;
        let id = w.add(false);
        let i = w.actors.iter().position(|a| a.id == id).unwrap();
        w.actors[i].owned = Some([6, 3, 8]);
        w.actors[i].shield = false;
        w.actors[i].weapon = 1; // schioppo: non nell'arsenale
        w.items.clear(); // niente munizioni sotto i piedi: renderebbero il test casuale
        w.actors[i].fire = true;
        let before = w.actors[i].ammo[1];
        w.tick(&Input::default());
        assert_eq!(w.actors[i].ammo[1], before, "ha sparato con un'arma non posseduta");
        w.actors[i].weapon = 3; // sparachiodi: posseduta
        let before = w.actors[i].ammo[3];
        w.actors[i].fire = true;
        w.tick(&Input::default());
        assert!(w.actors[i].ammo[3] < before, "con un'arma posseduta deve sparare");
    }

    #[test]
    fn arsenali_validi_per_modalita() {
        assert!(loadout_valid(Mode::Siege, &[10, 11, 9]));
        assert!(!loadout_valid(Mode::Siege, &[6, 3, 8]), "armi standard vietate in Siege");
        assert!(loadout_valid(Mode::Deathmatch, &[6, 3, 8]));
        assert!(!loadout_valid(Mode::Deathmatch, &[10, 3, 8]), "armi CQB vietate fuori da Siege");
        assert!(!loadout_valid(Mode::Deathmatch, &[6, 3, 99]));
        assert!(uses_loadout(Mode::Host) && !uses_loadout(Mode::GunGame) && !uses_loadout(Mode::HandicapRoulette));
    }

    /// Spara contro un muro con qualcuno dietro: quanto danno arriva e com'e' segnata la morte.
    fn through_wall(material: usize, thick: f32, weapon: usize, shots: usize) -> (World, i32) {
        let mut w = World::new(Mode::Siege);
        let mut floor = Brush::block(vec3(-900.0, -32.0, -900.0), vec3(900.0, 0.0, 900.0));
        floor.material = 2;
        let mut wall = Brush::block(vec3(0.0, 0.0, -100.0), vec3(thick, 104.0, 100.0));
        wall.material = material;
        w.map = vec![floor, wall];
        w.walls = Walls::new(&w.map);
        w.actors.truncate(1);
        w.actors.push(Actor { id: 77, bot: true, ..Default::default() });
        let i = 1;
        for (k, x) in [(0, -100.0), (i, 60.0)] {
            let a = &mut w.actors[k];
            (a.body.pos, a.body.vel, a.hp, a.armor, a.squad) = (vec3(x, 0.0, 38.0), Vec3::ZERO, 100, 0, (k > 0) as u8);
            a.shield = false;
        }
        (w.actors[0].yaw, w.actors[0].pitch, w.actors[0].weapon, w.actors[0].alt) = (0.0, -0.08, weapon, true);
        for _ in 0..shots { w.actors[0].cooldown = 0.0; w.actors[0].ammo[weapon] = 90; if let Some(m) = mag_slot(weapon) { w.actors[0].mag[m] = 5; } w.shoot(0); }
        let left = w.actors.iter().find(|a| a.bot).unwrap().hp;
        (w, left)
    }

    #[test]
    fn i_colpi_attraversano_i_muri_con_meno_danno() {
        let clear = 100 - through_wall(walls::GLASS, 2.0, 9, 1).1;
        let soft = 100 - through_wall(walls::SOFT, 9.6, 9, 1).1;
        let plaster = 100 - through_wall(4, 9.6, 9, 1).1;
        assert!(clear >= 50 && soft > 0 && soft < clear && plaster > 0 && plaster < soft, "{clear} {soft} {plaster}");
        assert_eq!(through_wall(1, 32.0, 9, 3).1, 100, "un metro di cemento ferma tutto");
        let (w, hp) = through_wall(4, 9.6, 9, 6);
        assert!(hp <= 0);
        assert!(w.events.iter().any(|e| e.kind >= 3 && e.flags & PIERCED != 0));
        // il vetro non conta come muro, e resta un buco per il colpo dopo
        let (w, _) = through_wall(walls::GLASS, 2.0, 11, 1);
        assert!(w.events.iter().all(|e| e.flags & PIERCED == 0) && !w.walls.fallen.is_empty());
        // il cartongesso si buca, l'intonaco no
        assert!(through_wall(walls::SOFT, 9.6, 11, 8).0.walls.panels[0].damaged());
        assert!(through_wall(4, 9.6, 11, 8).0.walls.panels.is_empty());
    }

    #[test]
    fn a_ogni_round_i_muri_tornano_interi() {
        let mut w = World::new(Mode::Siege);
        w.load(&crate::maps::all().into_iter().find(|m| m.0.starts_with("Uffici")).unwrap().1);
        w.tick(&Default::default());
        let (whole, at) = (w.map.len(), w.walls.panels.iter().find(|p| !p.glass).unwrap().center(0));
        w.shatter(at, 300.0, 500.0);
        assert!(w.map.len() > whole && w.map.iter().any(|b| b.off));
        w.next_round();
        assert!(w.map.len() == whole && w.map.iter().all(|b| !b.off) && w.walls.panels.iter().all(|p| !p.damaged()));
    }

    #[test]
    fn il_killfeed_distingue_noscope_e_vittima_in_volo() {
        for (aiming, height, expected) in [(false, 0.0, NOSCOPE), (true, 0.0, 0), (true, 200.0, AIRSHOT)] {
            let mut w = World::new(Mode::Deathmatch);
            w.load("z 30;s 0 0");
            w.actors.truncate(1);
            w.add(true);
            let (me, foe) = (0, 1);
            w.actors[me].body.pos = vec3(0.0, 0.0, 0.0);
            w.actors[me].weapon = 9;
            w.actors[me].ammo[9] = 5;
            (w.actors[me].yaw, w.actors[me].pitch) = (0.0, (height / 200.0f32).atan());
            w.actors[me].alt = aiming;
            w.actors[foe].body.pos = vec3(200.0, height, 0.0);
            (w.actors[foe].hp, w.actors[foe].shield, w.actors[foe].yaw) = (10, false, std::f32::consts::PI);
            w.shoot(me);
            let kill = w.events.iter().find(|e| e.kind >= 3).expect("nessuna uccisione");
            assert_eq!(kill.flags, expected, "mirino {aiming}, altezza {height}");
        }
    }

}

