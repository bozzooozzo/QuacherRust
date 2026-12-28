//! Motore audio di Quacher (libreria kira).
//!
//! Ogni suono e' un file in assets/audio: il nome del file decide quando viene suonato.
//! `passo.wav`, `passo_1.wav`, `passo_2.wav`... sono varianti dello stesso suono, scelte a caso.
//! I file sono anche copiati dentro l'eseguibile (build.rs), cosi' arrivano con l'aggiornamento.

use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Panning, Tween};
use macroquad::prelude::{Vec3, vec3};
use macroquad::rand::gen_range;
use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;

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
    else if matches!(name, "musica_menu" | "ambiente") { Channel::Music }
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

pub struct Audio {
    manager: Option<AudioManager>, // None: nessun dispositivo audio, il gioco va avanti muto
    bank: HashMap<String, Vec<StaticSoundData>>,
    last: HashMap<String, usize>,
    looping: Option<(&'static str, StaticSoundHandle)>,
    pub mix: Mix,
}

impl Audio {
    pub fn new(mix: Mix) -> Self {
        let manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).ok();
        let mut audio = Audio { manager, bank: HashMap::new(), last: HashMap::new(), looping: None, mix };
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

    fn start(&mut self, name: &str, gain: f32, pan: f32) {
        let gain = gain * self.mix.gain(channel(name));
        if gain <= 0.001 { return; }
        let Some(data) = self.pick(name) else { return };
        let spread = pitch_range(name);
        let rate = if spread > 0.0 { gen_range(1.0 - spread, 1.0 + spread) } else { 1.0 };
        if let Some(m) = self.manager.as_mut() {
            let _ = m.play(data.volume(decibels(gain)).panning(Panning(pan)).playback_rate(rate as f64));
        }
    }

    /// Suono del giocatore o dell'interfaccia: al centro.
    pub fn play(&mut self, name: &str, gain: f32) { self.start(name, gain, 0.0); }

    /// Suono nel mondo: piu' lontano = piu' piano, a destra o a sinistra secondo dove si guarda.
    /// Dietro un muro arriva dimezzato.
    #[allow(clippy::too_many_arguments)]
    pub fn play_at(&mut self, name: &str, level: f32, ear: Vec3, yaw: f32, pos: Vec3, range: f32, blocked: bool) {
        let (gain, pan) = spatial(ear, yaw, pos, range);
        self.start(name, level * if blocked { gain * 0.5 } else { gain }, pan);
    }

    /// Musica del menu o ambiente di partita, in ripetizione (solo se il file esiste).
    pub fn background(&mut self, name: &'static str) {
        let db = decibels(self.mix.gain(Channel::Music));
        if let Some((current, handle)) = self.looping.as_mut() {
            if *current == name { handle.set_volume(db, Tween::default()); return; }
            handle.stop(Tween::default());
            self.looping = None;
        }
        let Some(data) = self.pick(name) else { return };
        if let Some(m) = self.manager.as_mut() {
            if let Ok(handle) = m.play(data.volume(db).loop_region(..)) { self.looping = Some((name, handle)); }
        }
    }
}

/// Stato di ogni giocatore, per capire dal movimento quando suonare passi, salti e spari.
#[derive(Default)]
pub struct Tracker { step: f32, flash: f32, air: bool, fall: f32, ray: f32 }

pub struct Moves { pub shot: bool, pub step: bool, pub jump: bool, pub land: bool }

impl Tracker {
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
        for n in WEAPON_SOUNDS.iter().chain(&["passo", "salto", "atterraggio", "esplosione", "cambio_arma", "raccolta", "colpito", "headshot", "uccisione", "danno", "menu_click", "conto", "via", "vittoria", "sconfitta"]) {
            assert!(names.contains(n), "manca il suono {n}");
        }
        for (file, bytes) in EMBEDDED_AUDIO {
            assert!(StaticSoundData::from_cursor(Cursor::new(*bytes)).is_ok(), "{file} illeggibile");
        }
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
