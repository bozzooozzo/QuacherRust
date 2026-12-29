//! Motore audio di Quacher (libreria kira).
//!
//! Ogni suono e' un file in assets/audio: il nome del file decide quando viene suonato.
//! `passo.wav`, `passo_1.wav`, `passo_2.wav`... sono varianti dello stesso suono, scelte a caso.
//! I file sono anche copiati dentro l'eseguibile (build.rs), cosi' arrivano con l'aggiornamento.

use kira::effect::compressor::CompressorBuilder;
use kira::effect::filter::{FilterBuilder, FilterHandle};
use kira::effect::reverb::{ReverbBuilder, ReverbHandle};
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::track::{MainTrackBuilder, TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Mix as Wet, Panning, StartTime, Tween};
use macroquad::prelude::{Vec3, vec3};
use macroquad::rand::gen_range;
use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;
use std::time::Duration;

include!(concat!(env!("OUT_DIR"), "/audio_embedded.rs"));

const DIR: &str = "assets/audio";

/// Nomi dei suoni delle armi, nello stesso ordine di `game::WEAPONS`.
pub const WEAPON_SOUNDS: [&str; 12] = [
    "sparo_piccozza", "sparo_schioppo", "sparo_doppiacanna", "sparo_sparachiodi", "sparo_perforatore",
    "sparo_lanciagranate", "sparo_lanciarazzi", "sparo_folgoratore", "sparo_raygun", "sparo_cecchino",
    "sparo_mp5k", "sparo_m4",
];

/// Canali di volume regolabili dalle impostazioni.
#[derive(Clone, Copy, PartialEq)]
pub enum Channel { Weapons, Effects, Signals, Music }

#[derive(Clone, Copy)]
pub struct Mix { pub master: f32, pub weapons: f32, pub effects: f32, pub signals: f32, pub music: f32 }

impl Mix {
    fn gain(&self, c: Channel) -> f32 {
        self.master * match c {
            Channel::Weapons => self.weapons,
            Channel::Effects => self.effects,
            Channel::Signals => self.signals,
            Channel::Music => self.music,
        }
    }
}

fn channel(name: &str) -> Channel {
    if name.starts_with("sparo_") { Channel::Weapons }
    else if matches!(name, "colpito" | "headshot" | "uccisione" | "danno" | "conto" | "via" | "vittoria" | "sconfitta" | "menu_click") { Channel::Signals }
    else if name == "musica_menu" || name.starts_with("ambiente") { Channel::Music }
    else { Channel::Effects }
}

/// Variazione casuale d'intonazione: evita che colpi e passi ripetuti suonino meccanici.
fn pitch_range(name: &str) -> f32 {
    match channel(name) {
        Channel::Weapons => 0.02,
        Channel::Effects => 0.05,
        _ => 0.0,
    }
}

/// `passo_2` -> `passo`.
fn pool_name(stem: &str) -> &str {
    match stem.rsplit_once('_') {
        Some((base, n)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => base,
        _ => stem,
    }
}

/// Suono del passo sul materiale della mappa (numeri in docs/GRAFICA.md); `passo` = cemento, pietra, piastrelle.
pub fn step_sound(material: usize) -> &'static str {
    match material {
        14 | 15 | 35 => "passo_legno",
        16..=21 => "passo_metallo",
        23 | 24 => "passo_terra",
        25 => "passo_ghiaia",
        26 => "passo_erba",
        27 => "passo_neve",
        31 | 36 => "passo_moquette",
        _ => "passo",
    }
}

/// Suono di un colpo che si pianta in quel materiale.
pub fn hit_sound(material: usize) -> &'static str {
    match material {
        14 | 15 | 35 => "impatto_legno",
        16..=22 => "impatto_metallo",
        23..=27 | 31 | 36 => "impatto_terra",
        _ => "impatto_muro",
    }
}

/// Quanto e' ovattato un suono: 0 nitido, poi l'aria e i muri si mangiano gli acuti. In unita' di gioco (32 = 1 m).
fn dullness(distance: f32, blocked: bool) -> usize {
    (if distance < 900.0 { 0 } else if distance < 2200.0 { 1 } else { 2 } + if blocked { if distance < 250.0 { 1 } else { 2 } } else { 0 }).min(DULL.len())
}
/// Taglio degli acuti (Hz) dei livelli 1, 2 e 3.
const DULL: [f64; 3] = [6500.0, 2600.0, 1000.0];

fn decibels(gain: f32) -> Decibels {
    if gain <= 0.001 { Decibels::SILENCE } else { Decibels(20.0 * gain.log10()) }
}

/// Volume e posizione stereo di un suono in `pos` per chi ascolta da `ear` guardando verso `yaw`.
pub fn spatial(ear: Vec3, yaw: f32, pos: Vec3, range: f32) -> (f32, f32) {
    let d = pos - ear;
    let gain = (1.0 - d.length() / range).clamp(0.0, 1.0).powf(1.5);
    let flat = vec3(d.x, 0.0, d.z);
    let pan = if flat.length_squared() < 1.0 { 0.0 } else { flat.normalize().dot(vec3(-yaw.sin(), 0.0, yaw.cos())) * 0.8 };
    (gain, pan)
}

/// Tutto cio' che si sente nel mondo: eco del luogo, poi l'udito che si ovatta dopo un lampo.
struct World { track: TrackHandle, ears: FilterHandle, echo: ReverbHandle, dull: Vec<TrackHandle> }

pub struct Audio {
    manager: Option<AudioManager>, // None: nessun dispositivo audio, il gioco va avanti muto
    bank: HashMap<String, Vec<StaticSoundData>>,
    last: HashMap<String, usize>,
    looping: Option<(String, StaticSoundHandle)>,
    world: Option<World>,
    place: String,
    deaf: f32,
    pub mix: Mix,
}

impl Audio {
    pub fn new(mix: Mix) -> Self {
        // Il compressore abbassa per un attimo il resto quando qualcosa di forte copre tutto, e impedisce la distorsione.
        let guard = CompressorBuilder::new().threshold(-13.0).ratio(5.0).attack_duration(Duration::from_millis(4)).release_duration(Duration::from_millis(140));
        let settings = AudioManagerSettings { main_track_builder: MainTrackBuilder::new().with_effect(guard), ..Default::default() };
        let mut manager = AudioManager::<DefaultBackend>::new(settings).ok();
        let mut builder = TrackBuilder::new().sound_capacity(256).sub_track_capacity(DULL.len());
        let echo = builder.add_effect(ReverbBuilder::new().feedback(0.72).damping(0.55).mix(0.05));
        let ears = builder.add_effect(FilterBuilder::new().cutoff(20_000.0));
        let world = manager.as_mut().and_then(|m| m.add_sub_track(builder).ok()).map(|mut track| {
            let dull = DULL.iter().filter_map(|hz| track.add_sub_track(TrackBuilder::new().sound_capacity(128).with_effect(FilterBuilder::new().cutoff(*hz))).ok()).collect();
            World { track, ears, echo, dull }
        });
        let mut audio = Audio { world, place: String::new(), deaf: 0.0, manager, bank: HashMap::new(), last: HashMap::new(), looping: None, mix };
        audio.reload();
        audio
    }

    /// Rilegge tutti i file (tasto F9): quelli su disco sostituiscono le copie interne.
    pub fn reload(&mut self) {
        let mut files: BTreeMap<String, Vec<u8>> = EMBEDDED_AUDIO.iter().map(|(n, b)| (n.to_string(), b.to_vec())).collect();
        if let Ok(entries) = std::fs::read_dir(DIR) {
            for path in entries.filter_map(Result::ok).map(|e| e.path()) {
                if !path.extension().is_some_and(|x| x == "wav" || x == "ogg") { continue; }
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
                if let Ok(bytes) = std::fs::read(&path) { files.insert(name.to_string(), bytes); }
            }
        }
        if let Some((_, mut handle)) = self.looping.take() { handle.stop(Tween::default()); }
        self.bank.clear();
        let mut errors = String::new();
        for (file, bytes) in files {
            let stem = file.rsplit_once('.').map_or(file.as_str(), |(s, _)| s);
            match StaticSoundData::from_cursor(Cursor::new(bytes)) {
                Ok(data) => self.bank.entry(pool_name(stem).to_string()).or_default().push(data),
                Err(e) => errors += &format!("{file}: {e}\n"),
            }
        }
        // Il motivo di un file illeggibile resta scritto accanto ai suoni.
        let log = format!("{DIR}/errori.txt");
        if errors.is_empty() { let _ = std::fs::remove_file(log); } else { let _ = std::fs::write(log, errors); }
    }


    /// Variante a caso, diversa dalla precedente.
    fn pick(&mut self, name: &str) -> Option<StaticSoundData> {
        let pool = self.bank.get(name)?;
        let mut i = gen_range(0, pool.len());
        if pool.len() > 1 && self.last.get(name) == Some(&i) { i = (i + 1) % pool.len(); }
        self.last.insert(name.to_string(), i);
        pool.get(i).cloned()
    }

    fn start(&mut self, name: &str, gain: f32, pan: f32, dull: usize, delay: f32) {
        let gain = gain * self.mix.gain(channel(name));
        if gain <= 0.001 { return; }
        let Some(data) = self.pick(name) else { return };
        let spread = pitch_range(name);
        let rate = if spread > 0.0 { gen_range(1.0 - spread, 1.0 + spread) } else { 1.0 };
        let data = data.volume(decibels(gain)).panning(Panning(pan)).playback_rate(rate as f64);
        let data = if delay > 0.0 { data.start_time(StartTime::Delayed(Duration::from_secs_f32(delay))) } else { data };
        // il fischio e' nelle orecchie, i segnali non sono nel mondo: restano nitidi
        match (self.world.as_mut(), self.manager.as_mut()) {
            (Some(w), _) if name != "fischio" && channel(name) != Channel::Signals => { let _ = match dull.checked_sub(1).and_then(|i| w.dull.get_mut(i)) { Some(t) => t.play(data), None => w.track.play(data) }; }
            (_, Some(m)) => { let _ = m.play(data); }
            _ => {}
        }
    }

    /// Udito ovattato, da 0 (normale) a 1 (appena accecato).
    pub fn muffle(&mut self, deaf: f32) {
        if (deaf - self.deaf).abs() < 0.01 && deaf > 0.0 || deaf == self.deaf { return; }
        self.deaf = deaf;
        if let Some(World { track, ears, .. }) = self.world.as_mut() {
            ears.set_cutoff(20_000.0 * (350.0f64 / 20_000.0).powf(deaf as f64), Tween::default());
            track.set_volume(decibels(1.0 - 0.6 * deaf), Tween::default());
        }
    }

    /// Luogo della partita (`e` della mappa): al chiuso i suoni rimbombano.
    pub fn place(&mut self, environment: &str) {
        if self.place == environment { return; }
        self.place = environment.into();
        if let Some(w) = self.world.as_mut() { w.echo.set_mix(Wet(if environment == "interno" { 0.17 } else { 0.05 }), Tween::default()); }
    }

    /// Suono del giocatore o dell'interfaccia: al centro.
    pub fn play(&mut self, name: &str, gain: f32) { self.start(name, gain, 0.0, 0, 0.0); }

    /// Come `play_at`, ma tra `delay` secondi (il bossolo che tocca terra).
    #[allow(clippy::too_many_arguments)]
    pub fn play_later(&mut self, name: &str, level: f32, ear: Vec3, yaw: f32, pos: Vec3, range: f32, delay: f32) {
        let (gain, pan) = spatial(ear, yaw, pos, range);
        self.start(name, level * gain, pan, 0, delay);
    }

    /// Suono nel mondo: piu' lontano = piu' piano, a destra o a sinistra secondo dove si guarda.
    /// Lontano o dietro un muro arriva ovattato.
    #[allow(clippy::too_many_arguments)]
    pub fn play_at(&mut self, name: &str, level: f32, ear: Vec3, yaw: f32, pos: Vec3, range: f32, blocked: bool) {
        let (gain, pan) = spatial(ear, yaw, pos, range);
        self.start(name, level * if blocked { gain * 0.6 } else { gain }, pan, dullness(ear.distance(pos), blocked), 0.0);
    }

    /// Musica del menu o ambiente di partita, in ripetizione (solo se il file esiste).
    pub fn background(&mut self, name: &str) {
        let name = if self.bank.contains_key(name) { name } else if name == "musica_menu" { "ambiente_tramonto" } else { "ambiente" };
        let db = decibels(self.mix.gain(Channel::Music));
        if let Some((current, handle)) = self.looping.as_mut() {
            if *current == name { handle.set_volume(db, Tween::default()); return; }
            handle.stop(Tween::default());
            self.looping = None;
        }
        let Some(data) = self.pick(name) else { return };
        if let Some(m) = self.manager.as_mut() {
            if let Ok(handle) = m.play(data.volume(db).loop_region(..)) { self.looping = Some((name.to_string(), handle)); }
        }
    }
}

/// Stato di ogni giocatore, per capire dal movimento quando suonare passi, salti e spari.
#[derive(Default)]
pub struct Tracker { slide: bool, reload: bool, step: f32, flash: f32, air: bool, fall: f32, ray: f32 }

pub struct Moves { pub shot: bool, pub step: bool, pub jump: bool, pub land: bool }

impl Tracker {
    /// Vero quando comincia una scivolata.
    pub fn slides(&mut self, now: bool) -> bool { let began = now && !self.slide; self.slide = now; began }

    /// Vero quando comincia una ricarica.
    pub fn reloads(&mut self, now: bool) -> bool { let began = now && !self.reload; self.reload = now; began }

    /// `speed` in unita' al secondo, `rise` velocita' verticale, `walking` falso in pausa o fuori partita.
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, dt: f32, weapon: usize, flash: f32, speed: f32, rise: f32, ground: bool, walking: bool) -> Moves {
        // Un nuovo colpo riporta il lampo al massimo; il raggio continuo (Ray-Gun) si ripete a tempo.
        self.ray = (self.ray - dt).max(0.0);
        let mut shot = flash > self.flash + 0.001 && flash > 0.0;
        if weapon == 8 {
            shot = flash > 0.0 && self.ray <= 0.0;
            if shot { self.ray = 0.12; }
        }
        self.flash = flash;
        let jump = walking && !ground && !self.air && rise > 200.0;
        let land = walking && ground && self.air && self.fall < -300.0;
        self.fall = if ground { 0.0 } else { self.fall.min(rise) };
        self.air = !ground;
        self.step = (self.step - dt).max(0.0);
        let mut step = false;
        if walking && ground && speed > 75.0 {
            if self.step <= 0.0 {
                step = true;
                self.step = (0.48 - speed / 1800.0).clamp(0.24, 0.46);
            }
        } else {
            self.step = self.step.min(0.12);
        }
        Moves { shot, step, jump, land }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tutti_i_suoni_del_gioco_hanno_un_file_valido() {
        let names: Vec<&str> = EMBEDDED_AUDIO.iter().map(|(n, _)| pool_name(n.rsplit_once('.').unwrap().0)).collect();
        for n in WEAPON_SOUNDS.iter().chain(&["passo", "passo_legno", "passo_metallo", "passo_terra", "passo_ghiaia", "passo_erba", "passo_neve", "passo_moquette", "impatto_muro", "impatto_metallo", "impatto_legno", "impatto_terra", "bossolo", "caduta", "salto", "atterraggio", "scivolata", "esplosione", "cambio_arma", "raccolta", "colpito", "headshot", "uccisione", "danno", "menu_click", "conto", "via", "vittoria", "sconfitta",
            "vetro_rotto", "muro_rotto", "ricarica_cecchino", "ricarica_mp5k", "ricarica_m4", "bomba_tasti", "bomba_innescata", "bomba_bip", "bomba_disinnescata", "bomba_esplosione", "round_vinto", "round_perso", "granata_rimbalzo", "granata_esplosione", "flash", "fischio", "fumo", "fuoco", "esca", "spoletta"]) {
            assert!(names.contains(n), "manca il suono {n}");
        }
        for (file, bytes) in EMBEDDED_AUDIO {
            assert!(StaticSoundData::from_cursor(Cursor::new(*bytes)).is_ok(), "{file} illeggibile");
        }
    }

    #[test]
    fn ogni_materiale_e_ogni_luogo_hanno_il_loro_suono() {
        let names: Vec<&str> = EMBEDDED_AUDIO.iter().map(|(n, _)| pool_name(n.rsplit_once('.').unwrap().0)).collect();
        for m in 0..=60 { assert!(names.contains(&step_sound(m)) && names.contains(&hit_sound(m)), "materiale {m}"); }
        for e in crate::maps::ENVIRONMENTS { assert!(names.contains(&format!("ambiente_{e}").as_str()), "{e}"); }
        assert_eq!((dullness(100.0, false), dullness(100.0, true), dullness(3000.0, true)), (0, 1, 3));
    }

    #[test]
    fn distanza_e_direzione_dei_suoni() {
        // yaw 0 = si guarda verso +x, quindi la destra e' +z
        let (near, pan) = spatial(Vec3::ZERO, 0.0, vec3(0.0, 0.0, 100.0), 1000.0);
        let (far, left) = spatial(Vec3::ZERO, 0.0, vec3(0.0, 0.0, -600.0), 1000.0);
        assert!(pan > 0.7 && left < -0.7 && near > far);
        assert_eq!(spatial(Vec3::ZERO, 0.0, vec3(2000.0, 0.0, 0.0), 1000.0).0, 0.0);
    }

    #[test]
    fn niente_passi_da_fermi_o_in_pausa() {
        let mut t = Tracker::default();
        let mut steps = |speed: f32, walking: bool| (0..120).filter(|_| t.update(1.0 / 60.0, 1, 0.0, speed, 0.0, true, walking).step).count();
        assert_eq!(steps(0.0, true), 0);
        assert_eq!(steps(320.0, false), 0);
        assert!((4..=9).contains(&steps(320.0, true)));
    }
}
