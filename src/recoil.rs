//! Rinculo della mira: a ogni colpo la vista sale appena, poi torna da sola dov'era.
use crate::chance::gen_range;
use crate::{game::WEAPONS, physics};
use macroquad::prelude::{vec2, Vec2};

/// Gradi per colpo, nell'ordine di `game::WEAPONS`: quanto sale e quanto puo' andare di lato.
const KICK: [(f32, f32); 12] = [(0.0, 0.0), (0.9, 0.15), (1.3, 0.2), (0.1, 0.05), (0.1, 0.05), (0.6, 0.1), (0.7, 0.1), (0.0, 0.0), (0.0, 0.0), (1.2, 0.15), (0.13, 0.06), (0.2, 0.07)];
/// Con le automatiche la mira non sale oltre questi gradi.
const TOP: f32 = 1.6;

/// Angoli in radianti: x = lato (yaw), y = alto (pitch).
#[derive(Default)]
pub struct Recoil { fired: Option<u32>, wait: f32, coming: Vec2, up: Vec2 }

impl Recoil {
    /// Da chiamare a ogni fotogramma. `fired` conta i proiettili sparati finora, `moved` quanto ha mosso la mira il giocatore.
    /// Ritorna di quanto spostare la mira.
    pub fn step(&mut self, weapon: usize, fired: u32, aiming: bool, stance: u8, moved: Vec2, dt: f32) -> Vec2 {
        let dt = dt.min(1.0 / 30.0);
        let pellets = fired.saturating_sub(self.fired.replace(fired).unwrap_or(fired));
        // A pochi fotogrammi al secondo ne partono piu' d'uno per volta.
        for _ in 0..pellets.div_ceil(WEAPONS.get(weapon).map_or(1, |w| w.3)).min(8) {
            let (rise, side) = KICK.get(weapon).copied().unwrap_or_default();
            let steady = if aiming { 0.7 } else { 1.0 } * match stance { physics::CROUCH => 0.8, physics::PRONE => 0.6, _ => 1.0 };
            let room = (1.0 - (self.up.y + self.coming.y).to_degrees() / TOP).clamp(0.0, 1.0);
            self.coming += vec2(gen_range(-side, side), rise * room) * steady * std::f32::consts::PI / 180.0;
            self.wait = 0.13;
        }
        // Chi abbassa il mouse per compensare non deve ritrovarsi piu' in basso di dove mirava.
        if moved.y < 0.0 { self.up.y = (self.up.y + moved.y).max(0.0); }
        if moved.x * self.up.x < 0.0 { self.up.x = if moved.x.abs() >= self.up.x.abs() { 0.0 } else { self.up.x + moved.x }; }
        let kick = self.coming * (1.0 - (-dt * 38.0).exp());
        self.coming -= kick;
        self.up += kick;
        self.wait -= dt;
        let back = if self.wait <= 0.0 { self.up * (1.0 - (-dt * 9.0).exp()) } else { Vec2::ZERO };
        self.up -= back;
        kick - back
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Spara `shots` colpi ogni `wait` secondi: (salita massima in gradi, dove resta la mira dopo due secondi).
    fn fire(weapon: usize, shots: usize, wait: f32, fps: f32, pull: f32) -> (f32, f32) {
        let (mut r, mut at, mut top, mut t) = (Recoil::default(), Vec2::ZERO, 0.0f32, 0.0f32);
        while t < shots as f32 * wait + 2.0 {
            let fired = ((t / wait) as usize + 1).min(shots) as u32 * WEAPONS[weapon].3;
            let fired = if t == 0.0 { 0 } else { fired };
            let moved = vec2(0.0, if t < shots as f32 * wait { -pull / fps } else { 0.0 });
            at += moved + r.step(weapon, fired, false, physics::STAND, moved, 1.0 / fps);
            top = top.max(at.y.to_degrees());
            t += 1.0 / fps;
        }
        (top, at.y.to_degrees())
    }

    #[test]
    fn il_rinculo_e_leggero_e_la_mira_torna_dov_era() {
        for (w, gun) in WEAPONS.iter().enumerate() {
            for fps in [30.0, 60.0, 240.0] {
                let (one, rest) = fire(w, 1, 1.0, fps, 0.0);
                assert!(one <= KICK[w].0 + 0.01 && one >= KICK[w].0 * 0.8 && rest.abs() < 0.02, "{}: {one} {rest}", gun.0);
                let (burst, rest) = fire(w, 25, gun.1.max(0.1), fps, 0.0);
                assert!(burst <= TOP + 0.1 && rest.abs() < 0.02, "{} a raffica: {burst} {rest}", gun.0);
            }
        }
        // l'M4 rincula piu' dell'MP5K, il laser per niente
        assert!(fire(11, 10, 0.125, 144.0, 0.0).0 > fire(10, 10, 0.083, 144.0, 0.0).0);
        assert_eq!(fire(8, 10, 0.1, 144.0, 0.0).0, 0.0);
        // compensando col mouse non si finisce molto sotto il bersaglio
        let (_, rest) = fire(11, 10, 0.125, 144.0, 0.01);
        assert!(rest > -0.75, "{rest}");
    }
}
