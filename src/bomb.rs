//! CQB a squadre: una squadra attacca e porta la bomba in un sito, l'altra lo difende. Decide tutto chi ospita.
//! Le regole sono in `Match`; qui ci sono anche gli ordini dei bot, che dipendono da come va il round.
use crate::game::{Actor, Mode, World, BLASTED};
use crate::nav::Nav;
use crate::physics::{airborne, trace, TICK};
use macroquad::math::{vec3, Vec3};
use crate::chance::gen_range;

pub const PLANT: f32 = 3.2;
pub const DEFUSE: f32 = 5.0;
pub const FUSE: f32 = 40.0;
/// Punti di partenza piu' vicini di cosi' formano una sola zona.
const ZONE: f32 = 260.0;
pub const MAX_ZONES: usize = 6;
/// Preparazione prima del round e pausa dopo.
pub const FREEZE: f32 = 20.0;
/// Quando tutti sono pronti la preparazione finisce in questi secondi.
pub const READY: f32 = 3.0;
pub const PAUSE: f32 = 5.0;
const PICK: f32 = 46.0;
const REACH: f32 = 62.0;
const BLAST: f32 = 1100.0;

pub const ATTACK: u8 = 0;
pub const DEFEND: u8 = 1;
pub const DRAW: u8 = 2;

/// Eventi `game::Event` con kind = EVENT.
pub const EVENT: u8 = 6;
pub const E_WORK: u8 = 0;
pub const E_PLANTED: u8 = 1;
pub const E_DEFUSED: u8 = 2;
pub const E_BLAST: u8 = 3;
pub const E_DROP: u8 = 4;
pub const E_PICK: u8 = 5;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Bomb { #[default] None, Carried(u32), Dropped, Planted, Exploded, Defused }

/// Perche' e' finito il round.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Reason { #[default] Kills, Time, Blast, Defused }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rules { pub rounds: u32, pub overtime: bool, pub seconds: u32, /** Si puo' saltare a ripetizione guadagnando velocita' (bunnyhop). */ pub bhop: bool }
impl Default for Rules { fn default() -> Self { Rules { rounds: 10, overtime: true, seconds: 120, bhop: true } } }

impl Rules {
    /// Squadra (0 o 1) che attacca nel round `r`, da 1: meta' partita per uno, poi a turno negli spareggi.
    pub fn attacker(&self, r: u32) -> u8 { if r <= self.rounds { (r > self.rounds.div_ceil(2)) as u8 } else { ((r - self.rounds) % 2 == 0) as u8 } }

    /// Chi ha vinto la partita dopo `r` round, se e' decisa. Spareggio: vince chi ne prende due su tre.
    pub fn winner(&self, score: [u32; 2], r: u32) -> Option<u8> {
        let need = if r <= self.rounds { self.rounds / 2 + 1 } else { self.rounds / 2 + 2 };
        if let Some(w) = score.iter().position(|&s| s >= need) { return Some(w as u8); }
        (r >= self.rounds && score[0] == score[1] && !self.overtime).then_some(DRAW)
    }
}

#[derive(Default)]
pub struct Match {
    pub rules: Rules,
    pub score: [u32; 2],
    pub round: u32,
    /// Squadra che attacca in questo round.
    pub attack: u8,
    /// Secondi del round, poi secondi alla prossima preparazione.
    pub clock: f32,
    pub pause: f32,
    pub last: Option<(u8, Reason)>,
    pub winner: Option<u8>,
    pub bomb: Bomb,
    pub at: Vec3,
    pub fuse: f32,
    /// Chi sta innescando o disinnescando e da quanto.
    pub work: Option<(u32, f32)>,
    pub sites: Vec<(Vec3, Vec3)>,
    /// Partenze di chi attacca e di chi difende.
    pub homes: [Vec<Vec3>; 2],
    /// Le stesse, divise in zone tra cui si puo' scegliere.
    pub zones: [Vec<Vec<Vec3>>; 2],
    /// Sito scelto dai bot che attaccano.
    plan: usize,
    fielded: [usize; 2],
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Job { Plant, Defuse }

impl Match {
    pub fn side(&self, squad: u8) -> u8 { if squad == self.attack { ATTACK } else { DEFEND } }
    pub fn live(&self) -> bool { self.pause <= 0.0 && self.winner.is_none() }

    /// Siti e partenze dal testo della mappa; per le mappe che non li hanno si ricavano dagli spawn.
    pub fn read(&mut self, text: &str, spawns: &[Vec3]) {
        let plan = crate::maps::teams(text);
        (self.sites, self.homes) = (plan.sites, [plan.attack, plan.defend]);
        if spawns.is_empty() && (self.homes[0].is_empty() || self.homes[1].is_empty()) {
            self.homes = [vec![vec3(-900.0, 1.0, -900.0), vec3(-800.0, 1.0, -900.0), vec3(-900.0, 1.0, -800.0)], vec![vec3(900.0, 1.0, 700.0), vec3(800.0, 1.0, 700.0), vec3(900.0, 1.0, 600.0)]];
        }
        if self.homes[0].is_empty() || self.homes[1].is_empty() {
            // le due partenze piu' lontane, ognuna con le vicine
            let mut far = (0.0, 0, 0);
            for (i, a) in spawns.iter().enumerate() { for (j, b) in spawns.iter().enumerate().skip(i) { let d = a.distance(*b); if d >= far.0 { far = (d, i, j); } } }
            let (a, d) = (spawns[far.1], spawns[far.2]);
            let near = |p: Vec3, q: Vec3| { let mut l: Vec<Vec3> = spawns.iter().copied().filter(|s| s.distance(p) <= s.distance(q)).collect(); l.sort_by(|x, y| x.distance(p).total_cmp(&y.distance(p))); if l.is_empty() { l.push(p); } l };
            self.homes = [near(a, d), near(d, a)];
        }
        self.zones = [zones(&self.homes[0]), zones(&self.homes[1])];
        if self.sites.is_empty() {
            let h = &self.homes[1];
            for p in [h[0], h[h.len() - 1]].into_iter().take(h.len().min(2)) { self.sites.push((p - vec3(110.0, 40.0, 110.0), p + vec3(110.0, 90.0, 110.0))); }
        }
    }

    pub fn site_at(&self, p: Vec3) -> Option<usize> { self.sites.iter().position(|(a, b)| p.x >= a.x && p.x <= b.x && p.z >= a.z && p.z <= b.z && p.y >= a.y - 24.0 && p.y <= b.y) }

    /// Cosa puo' fare qui il giocatore tenendo premuto il tasto.
    pub fn job(&self, a: &Actor) -> Option<Job> {
        if a.hp <= 0 || !self.live() { return None; }
        match self.bomb {
            Bomb::Carried(id) if id == a.id && self.site_at(a.body.pos).is_some() => Some(Job::Plant),
            Bomb::Planted if self.side(a.squad) == DEFEND && a.body.pos.distance(self.at) < REACH => Some(Job::Defuse),
            _ => None,
        }
    }

    /// Da 0 a 1, quanto manca a chi sta lavorando sulla bomba.
    pub fn progress(&self) -> f32 { self.work.map_or(0.0, |(_, t)| (t / if self.bomb == Bomb::Planted { DEFUSE } else { PLANT }).clamp(0.0, 1.0)) }
}

/// Raggruppa i punti vicini tra loro, nell'ordine in cui compaiono.
fn zones(points: &[Vec3]) -> Vec<Vec<Vec3>> {
    let mut out: Vec<Vec<Vec3>> = vec![];
    for &p in points {
        let near: Vec<usize> = (0..out.len()).filter(|&i| out[i].iter().any(|q| q.distance(p) < ZONE)).collect();
        let Some((&first, rest)) = near.split_first() else { out.push(vec![p]); continue };
        out[first].push(p);
        for &i in rest.iter().rev() { let more = out.remove(i); out[first].extend(more); }
    }
    out.truncate(MAX_ZONES);
    out
}

impl World {
    /// Un posto libero nella zona di partenza scelta dal giocatore.
    pub fn start_point(&self, a: &Actor) -> Option<Vec3> {
        let side = self.siege.side(a.squad) as usize;
        let list = &self.siege.zones[side];
        let zone = list.get(a.zone[side] as usize).or(list.first())?;
        let free = |p: &Vec3| self.actors.iter().filter(|o| o.id != a.id && o.hp > 0).map(|o| o.body.pos.distance(*p)).fold(9000.0f32, f32::min);
        // a parita' di spazio il primo della lista
        zone.iter().copied().rev().max_by(|p, q| free(p).min(60.0).total_cmp(&free(q).min(60.0)))
    }

    /// Cambia zona di partenza durante la preparazione.
    pub fn choose_zone(&mut self, id: u32, zone: u8) {
        if !self.tactical() || self.lobby || self.start <= 0.0 || !self.siege.live() { return; }
        let Some(i) = self.actors.iter().position(|a| a.id == id && a.hp > 0) else { return };
        let side = self.siege.side(self.actors[i].squad) as usize;
        if zone as usize >= self.siege.zones[side].len() || self.actors[i].zone[side] == zone { return; }
        self.actors[i].zone[side] = zone;
        if let Some(p) = self.start_point(&self.actors[i]) {
            let a = &mut self.actors[i];
            (a.body.pos, a.body.vel, a.home) = (p, Vec3::ZERO, p);
            a.spawn += 1; // chi gioca in rete riprende la posizione da qui
        }
    }

    /// Se tutte le persone sono pronte non si aspetta oltre.
    pub fn tick_prep(&mut self) { if self.actors.iter().all(|a| a.bot || a.ready || a.hp <= 0) { self.start = self.start.min(READY); } }

    pub fn tactical(&self) -> bool { self.mode == Mode::Siege }

    /// Compagni di squadra (o se stessi) in CQB.
    pub fn allies(&self, a: u32, b: u32) -> bool {
        let squad = |id: u32| self.actors.iter().find(|x| x.id == id).map(|x| x.squad);
        self.tactical() && (a == b || squad(a).is_some() && squad(a) == squad(b))
    }

    /// La squadra con meno giocatori, per chi arriva.
    pub fn smaller_squad(&self) -> u8 { (self.actors.iter().filter(|a| a.squad == 1).count() < self.actors.iter().filter(|a| a.squad == 0).count()) as u8 }

    /// Chi arriva a round iniziato aspetta il prossimo; se di la' non c'era nessuno si ricomincia subito.
    pub fn join(&mut self, id: u32) {
        if !self.tactical() || self.lobby || self.over() { return; }
        if self.siege.fielded.contains(&0) { return self.start_match(); }
        if self.start <= 0.0 { if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) { a.hp = 0; } }
    }

    pub fn start_match(&mut self) {
        let m = &mut self.siege;
        (m.score, m.round, m.last, m.winner, m.pause) = ([0, 0], 0, None, None, 0.0);
        self.next_round();
    }

    pub fn next_round(&mut self) {
        // i bot riempiono la squadra piu' piccola; le persone restano dove sono
        let mut count = [0usize; 2];
        for a in self.actors.iter().filter(|a| !a.bot) { count[a.squad as usize & 1] += 1; }
        for a in self.actors.iter_mut().filter(|a| a.bot) {
            // a parita' di numero resta dov'era
            let s = if count[0] == count[1] { a.squad as usize & 1 } else { (count[1] < count[0]) as usize };
            a.squad = s as u8;
            count[s] += 1;
        }
        let m = &mut self.siege;
        m.round += 1;
        m.attack = m.rules.attacker(m.round);
        (m.clock, m.pause, m.fuse, m.work, m.bomb) = (m.rules.seconds as f32, 0.0, 0.0, None, Bomb::None);
        m.plan = gen_range(0, m.sites.len().max(1) as i32) as usize;
        m.fielded = count;
        let attack = m.attack;
        self.shots.clear();
        self.clear_grenades();
        self.walls.repair(&mut self.map);
        // i bot che attaccano partono quasi sempre insieme, chi difende si sparpaglia
        let count = [0, 1].map(|s| self.siege.zones[s].len().max(1) as i32);
        let together = gen_range(0, count[0]);
        for a in &mut self.actors {
            (a.hp, a.using, a.ready) = (0, false, false);
            if a.bot { a.zone = [if gen_range(0, 4) > 0 { together } else { gen_range(0, count[0]) }, gen_range(0, count[1])].map(|z| z as u8); }
        }
        for i in 0..self.actors.len() {
            let mut a = std::mem::take(&mut self.actors[i]);
            self.respawn(&mut a);
            self.actors[i] = a;
        }
        for item in self.items.iter_mut() { item.wait = if item.ammo { 0.0 } else { f32::INFINITY }; } // in CQB ci si rifornisce solo di munizioni
        let team: Vec<u32> = self.actors.iter().filter(|a| a.squad == attack).map(|a| a.id).collect();
        if !team.is_empty() { self.siege.bomb = Bomb::Carried(team[gen_range(0, team.len() as i32) as usize]); }
        self.start = FREEZE;
    }

    fn bomb_event(&mut self, flags: u8, by: u32) { let at = self.siege.at; self.emit_flags(EVENT, flags, by, by, at); }

    fn end_round(&mut self, side: u8, reason: Reason) {
        let m = &mut self.siege;
        let squad = if side == ATTACK { m.attack } else { 1 - m.attack };
        m.score[squad as usize] += 1;
        (m.last, m.pause, m.work) = (Some((squad, reason)), PAUSE, None);
        for a in &mut self.actors { a.using = false; }
    }

    /// Un passo del round. Falso se il round e' appena ricominciato.
    pub fn tick_round(&mut self) -> bool {
        for a in &mut self.actors { a.shield = false; } // la protezione vale solo durante la preparazione
        // chi portava la bomba non c'e' piu': resta a terra
        if let Bomb::Carried(id) = self.siege.bomb {
            let holder = self.actors.iter().find(|a| a.id == id);
            if holder.is_none_or(|a| a.hp <= 0) {
                let from = holder.map_or(self.siege.homes[0][0], |a| a.body.pos) + vec3(0.0, 10.0, 0.0);
                let down = from - vec3(0.0, 800.0, 0.0);
                let f = trace(from, down, vec3(6.0, 1.0, 6.0), &self.map).0;
                self.siege.at = if f < 1.0 { from.lerp(down, f) } else { self.siege.homes[0][0] };
                self.siege.bomb = Bomb::Dropped;
                self.bomb_event(E_DROP, id);
            }
        }
        if self.siege.pause > 0.0 {
            self.siege.pause -= TICK;
            if self.siege.pause > 0.0 { return true; }
            let m = &mut self.siege;
            m.winner = m.rules.winner(m.score, m.round);
            if m.winner.is_none() { self.next_round(); }
            return false;
        }
        let alive = |side: u8| self.actors.iter().filter(|a| a.hp > 0 && self.siege.side(a.squad) == side).count();
        let (attackers, defenders) = (alive(ATTACK), alive(DEFEND));
        let had = |side: u8| self.siege.fielded[if side == ATTACK { self.siege.attack } else { 1 - self.siege.attack } as usize] > 0;
        let (had_attack, had_defend) = (had(ATTACK), had(DEFEND));
        if self.siege.bomb == Bomb::Dropped {
            let at = self.siege.at;
            let taker = self.actors.iter().find(|a| a.hp > 0 && self.siege.side(a.squad) == ATTACK && a.body.pos.distance(at) < PICK).map(|a| a.id);
            if let Some(id) = taker { self.siege.bomb = Bomb::Carried(id); self.bomb_event(E_PICK, id); }
        }
        self.work();
        let planted = self.siege.bomb == Bomb::Planted;
        if self.siege.bomb == Bomb::Defused { self.end_round(DEFEND, Reason::Defused); }
        else if planted {
            self.siege.fuse -= TICK;
            if self.siege.fuse <= 0.0 { self.blast(); self.end_round(ATTACK, Reason::Blast); }
            else if defenders == 0 && had_defend { self.end_round(ATTACK, Reason::Kills); }
        } else {
            self.siege.clock = (self.siege.clock - TICK).max(0.0);
            if attackers == 0 && had_attack { self.end_round(DEFEND, Reason::Kills); }
            else if defenders == 0 && had_defend { self.end_round(ATTACK, Reason::Kills); }
            else if self.siege.clock <= 0.0 { self.end_round(DEFEND, Reason::Time); }
        }
        true
    }

    /// Innesco e disinnesco: uno alla volta, a terra, senza lasciare il tasto.
    fn work(&mut self) {
        let able = |a: &Actor| a.using && self.siege.job(a).is_some() && !airborne(a.body.pos, &self.map);
        let now = self.siege.work.filter(|(id, _)| self.actors.iter().any(|a| a.id == *id && able(a)));
        let Some((id, time)) = now.or_else(|| self.actors.iter().find(|a| able(a)).map(|a| (a.id, 0.0))) else { self.siege.work = None; return };
        let Some((pos, job)) = self.actors.iter().find(|a| a.id == id).and_then(|a| Some((a.body.pos, self.siege.job(a)?))) else { return };
        if now.is_none() { if job == Job::Plant { self.siege.at = pos; } self.bomb_event(E_WORK, id); }
        let time = time + TICK;
        self.siege.work = Some((id, time));
        match job {
            Job::Plant if time >= PLANT => {
                (self.siege.bomb, self.siege.at, self.siege.fuse, self.siege.work) = (Bomb::Planted, pos, FUSE, None);
                self.bomb_event(E_PLANTED, id);
            }
            Job::Defuse if time >= DEFUSE => {
                (self.siege.bomb, self.siege.work) = (Bomb::Defused, None);
                self.bomb_event(E_DEFUSED, id);
            }
            _ => {}
        }
    }

    /// L'esplosione uccide chi e' vicino, anche dietro un muro ma con meno forza.
    fn blast(&mut self) {
        self.siege.bomb = Bomb::Exploded;
        let at = self.siege.at + vec3(0.0, 24.0, 0.0);
        self.bomb_event(E_BLAST, u32::MAX);
        self.shatter(at, 620.0, 260.0);
        let mut dead = vec![];
        for i in 0..self.actors.len() {
            let chest = self.actors[i].body.pos + vec3(0.0, 28.0, 0.0);
            let damage = 420.0 * (1.0 - chest.distance(at) / BLAST) * if self.visible(at, chest) { 1.0 } else { 0.6 };
            let a = &mut self.actors[i];
            if a.hp <= 0 || damage < 1.0 { continue; }
            a.hp -= damage as i32;
            if a.hp <= 0 { a.deaths += 1; dead.push((a.id, chest)); }
        }
        for (id, pos) in dead { self.emit_flags(3, BLASTED, id, id, pos); }
    }

    // ------------------------------------------------------------ bot
    /// Vero se il bot deve fermarsi a lavorare sulla bomba.
    pub fn bot_works(&self, i: usize) -> bool { self.tactical() && self.siege.job(&self.actors[i]).is_some() && self.siege.work.is_none_or(|w| w.0 == self.actors[i].id) }

    /// Cambia quando cambia la situazione: i bot rivedono i loro piani.
    pub fn round_phase(&self) -> u32 { self.siege.round * 8 + match self.siege.bomb { Bomb::None => 0, Bomb::Carried(_) => 1, Bomb::Dropped => 2, Bomb::Planted => 3, _ => 4 } }

    /// Siti lontani: quando un compagno vede gli attaccanti vicino a un sito, chi difende l'altro accorre.
    /// Il primo di ogni sito resta di guardia. Ritorna il sito da soccorrere.
    pub fn called(&self, i: usize) -> Option<usize> {
        let (m, a) = (&self.siege, &self.actors[i]);
        if m.side(a.squad) != DEFEND || m.bomb == Bomb::Planted || m.sites.len() != 2 { return None; }
        let middle = |s: usize| (m.sites[s].0 + m.sites[s].1) * 0.5;
        if middle(0).distance(middle(1)) < 1500.0 { return None; } // nelle mappe piccole ci si arriva comunque
        let rank = self.actors.iter().filter(|o| o.squad == a.squad && o.hp > 0).position(|o| o.id == a.id)?;
        if rank < 2 { return None; }
        let mut seen = [0; 2];
        for (foe, age) in self.actors.iter().filter(|o| o.squad == a.squad && o.hp > 0).filter_map(|o| o.brain.last) {
            if age > 6.0 { continue; }
            for (s, n) in seen.iter_mut().enumerate() { if foe.distance(middle(s)) < 1100.0 { *n += 1; } }
        }
        let s = (seen[1] > seen[0]) as usize;
        (seen[s] > 0 && s != rank % 2).then_some(s)
    }

    /// Dove deve andare il bot, quanto restarci e se puo' lasciar perdere per inseguire qualcuno.
    pub fn orders(&self, i: usize, nav: &Nav) -> Option<(Vec3, f32)> {
        let (m, a) = (&self.siege, &self.actors[i]);
        let side = m.side(a.squad);
        // posto tra i compagni vivi: ognuno prende un compito diverso
        let mates: Vec<&Actor> = self.actors.iter().filter(|o| o.squad == a.squad && o.hp > 0).collect();
        let rank = mates.iter().position(|o| o.id == a.id).unwrap_or(0);
        let nearest = |p: Vec3| mates.iter().filter(|o| o.bot).min_by(|x, y| x.body.pos.distance(p).total_cmp(&y.body.pos.distance(p))).is_some_and(|o| o.id == a.id);
        let middle = |s: usize| { let (lo, hi) = m.sites[s % m.sites.len()]; vec3((lo.x + hi.x) * 0.5, lo.y + 2.0, (lo.z + hi.z) * 0.5) };
        let spot = |s: usize| {
            // un punto a terra dentro il sito
            let (lo, hi) = m.sites[s % m.sites.len()];
            (0..24).find_map(|_| { let p = vec3(gen_range(lo.x, hi.x), lo.y + 2.0, gen_range(lo.z, hi.z)); nav.nearest(p).filter(|n| nav.in_main(*n)).map(|n| nav.pos(n)).filter(|q| m.site_at(*q).is_some()) })
        };
        let around = |c: Vec3, near: f32, far: f32| {
            let ring: Vec<Vec3> = nav.spots.iter().filter(|n| nav.in_main(**n)).map(|n| nav.pos(*n)).filter(|p| (near..far).contains(&p.distance(c)) && (p.y - c.y).abs() < 220.0).collect();
            (!ring.is_empty()).then(|| ring[gen_range(0, ring.len() as i32) as usize])
        };
        match (side, m.bomb) {
            (ATTACK, Bomb::Carried(id)) if id == a.id => spot(m.plan).map(|p| (p, 0.0)),
            (ATTACK, Bomb::Dropped) if nearest(m.at) => Some((m.at, 0.0)),
            (ATTACK, Bomb::Dropped) => around(m.at, 0.0, 500.0).map(|p| (p, 3.0)),
            (ATTACK, Bomb::Planted) => around(m.at, 90.0, 560.0).map(|p| (p, gen_range(4.0, 9.0))),
            // chi accompagna entra nel sito per primo o copre un accesso
            (ATTACK, _) => (if rank % 2 == 0 { spot(m.plan) } else { around(middle(m.plan), 120.0, 640.0) }).map(|p| (p, gen_range(2.0, 4.0))),
            (_, Bomb::Planted) => Some((m.at, 0.0)),
            (_, _) if self.called(i).is_some() => {
                let s = self.called(i).unwrap_or(0);
                around(middle(s), 40.0, 620.0).or_else(|| spot(s)).map(|p| (p, gen_range(2.0, 5.0)))
            }
            (_, _) => around(middle(rank), 40.0, if rank < 4 { 420.0 } else { 700.0 }).or_else(|| spot(rank)).map(|p| (p, gen_range(6.0, 14.0))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::Input;

    /// Sito A al centro, chi attacca parte a sinistra e chi difende a destra.
    const MAP: &str = "z 30;S -2 0 -2 4 3 4;S 10 0 10 4 3 4;T -20 0;T -20 3;T -20 -3;D 20 0;D 20 3;D 20 -3";

    fn duel(rounds: u32, overtime: bool) -> World {
        let mut w = World::new(Mode::Siege);
        w.actors.truncate(2);
        w.actors[1].bot = false;
        w.siege.rules = Rules { rounds, overtime, seconds: 60, ..Default::default() };
        w.load(MAP);
        w
    }
    fn run(w: &mut World, seconds: f32) { for _ in 0..(seconds / TICK) as usize { w.tick(&Input::default()); } }
    /// Fa vincere il round alla squadra `s` e arriva al successivo.
    fn give(w: &mut World, s: u8) {
        run(w, FREEZE + 0.1);
        for a in w.actors.iter_mut().filter(|a| a.squad != s) { a.hp = 0; }
        run(w, PAUSE + 0.2);
    }

    #[test]
    fn i_siti_e_le_partenze_vengono_dalla_mappa() {
        let w = duel(10, true);
        assert_eq!(w.siege.sites.len(), 2);
        assert!(w.actors.iter().all(|a| (a.body.pos.x < 0.0) == (w.siege.side(a.squad) == ATTACK)), "ognuno parte dalla sua parte");
        assert_ne!(w.actors[0].squad, w.actors[1].squad);
        assert_eq!(w.siege.bomb, Bomb::Carried(w.actors.iter().find(|a| a.squad == 0).unwrap().id));
        // una mappa senza siti si gioca lo stesso
        let mut w = World::new(Mode::Siege);
        w.load("z 30;s -20 0;s 20 0;s 20 5;s -20 5");
        assert!(!w.siege.sites.is_empty() && w.siege.homes.iter().all(|h| !h.is_empty()));
    }

    #[test]
    fn innesco_disinnesco_ed_esplosione() {
        for defuse in [true, false] {
            let mut w = duel(10, true);
            run(&mut w, FREEZE + 0.1);
            let (t, d) = if w.actors[0].squad == 0 { (0, 1) } else { (1, 0) };
            w.actors[t].using = true;
            run(&mut w, PLANT + 0.5);
            assert!(matches!(w.siege.bomb, Bomb::Carried(_)), "fuori dal sito non si innesca");
            w.actors[t].body.pos = vec3(0.0, 0.1, 0.0);
            run(&mut w, 1.0);
            w.actors[t].using = false;
            run(&mut w, 0.1);
            assert!(w.siege.work.is_none(), "lasciando il tasto si ricomincia");
            w.actors[t].using = true;
            run(&mut w, PLANT + 0.1);
            assert_eq!(w.siege.bomb, Bomb::Planted);
            assert!(w.siege.live());
            // morto chi ha innescato, il round continua finche' la bomba non e' disinnescata
            w.actors[t].hp = 0;
            run(&mut w, 0.5);
            assert!(w.siege.live());
            if defuse {
                w.actors[d].body.pos = vec3(30.0, 0.1, 0.0);
                w.actors[d].using = true;
                run(&mut w, DEFUSE + 0.1);
                assert_eq!((w.siege.last, w.siege.score), (Some((1, Reason::Defused)), [0, 1]));
            } else {
                w.actors[d].body.pos = vec3(100.0, 0.1, 0.0);
                run(&mut w, FUSE);
                assert_eq!((w.siege.last, w.siege.score), (Some((0, Reason::Blast)), [1, 0]));
                assert!(w.actors[d].hp <= 0, "vicino alla bomba non si sopravvive");
            }
        }
    }

    #[test]
    fn la_bomba_cade_e_si_raccoglie() {
        let mut w = World::new(Mode::Siege);
        w.load(MAP);
        for a in &mut w.actors { a.bot = false; }
        run(&mut w, FREEZE + 0.1);
        let Bomb::Carried(id) = w.siege.bomb else { panic!() };
        let i = w.actors.iter().position(|a| a.id == id).unwrap();
        w.actors[i].hp = 0;
        run(&mut w, 0.05);
        assert_eq!(w.siege.bomb, Bomb::Dropped);
        let at = w.siege.at;
        let foe = w.actors.iter().position(|a| a.squad == 1).unwrap();
        w.actors[foe].body.pos = at;
        run(&mut w, 0.05);
        assert_eq!(w.siege.bomb, Bomb::Dropped, "chi difende non la prende");
        let mate = w.actors.iter().position(|a| a.squad == 0 && a.hp > 0).unwrap();
        w.actors[mate].body.pos = at;
        run(&mut w, 0.05);
        assert_eq!(w.siege.bomb, Bomb::Carried(w.actors[mate].id));
    }

    #[test]
    fn dieci_round_cambio_campo_spareggio_e_pareggio() {
        let r = Rules::default();
        assert_eq!((r.rounds, r.overtime), (10, true));
        assert_eq!((1..=13).map(|n| r.attacker(n)).collect::<Vec<_>>(), [0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 1, 0]);
        assert_eq!((r.winner([5, 4], 9), r.winner([6, 3], 9), r.winner([5, 5], 10)), (None, Some(0), None));
        assert_eq!((r.winner([6, 5], 11), r.winner([7, 5], 12), r.winner([6, 6], 12), r.winner([6, 7], 13)), (None, Some(0), None, Some(1)));
        assert_eq!(Rules { overtime: false, ..r }.winner([5, 5], 10), Some(DRAW));
        // una partita intera da due round, pari, poi spareggio
        let mut w = duel(2, true);
        for s in [0, 1, 0] { give(&mut w, s); assert!(!w.over()); }
        assert_eq!((w.siege.round, w.siege.score), (4, [2, 1]));
        give(&mut w, 0);
        assert!(w.over() && w.siege.winner == Some(0));
        let mut w = duel(2, false);
        give(&mut w, 0); give(&mut w, 1);
        assert!(w.over() && w.siege.winner == Some(DRAW));
    }

    #[test]
    fn chi_muore_aspetta_il_round_dopo_e_i_compagni_non_si_feriscono() {
        let mut w = World::new(Mode::Siege);
        w.siege.rules.seconds = 60;
        w.load(MAP);
        for a in &mut w.actors { a.bot = false; }
        run(&mut w, FREEZE + 0.1);
        let mine = w.actors[0].squad;
        let (mate, foe) = (w.actors.iter().skip(1).position(|a| a.squad == mine).unwrap() + 1, w.actors.iter().position(|a| a.squad != mine).unwrap());
        w.wound(mate, 0, 50.0, Vec3::ZERO, None, false);
        assert_eq!(w.actors[mate].hp, 100);
        w.wound(foe, 0, 500.0, Vec3::ZERO, None, false);
        assert!(w.actors[foe].hp <= 0 && w.actors[0].kills == 1);
        run(&mut w, 8.0);
        assert!(w.actors[foe].hp <= 0, "niente rinascita durante il round");
        run(&mut w, 60.0 + PAUSE);
        assert_eq!((w.siege.round, w.siege.score[1 - w.siege.attack as usize]), (2, 1), "scaduto il tempo vince chi difende");
        assert_eq!(w.actors[foe].hp, 100);
    }

    #[test]
    fn si_sceglie_la_zona_di_partenza_e_quando_tutti_sono_pronti_si_comincia() {
        for (name, text) in crate::maps::all().iter().filter(|m| crate::maps::category(&m.0) == "CQB") {
            let mut w = World::new(Mode::Siege);
            while w.actors.len() < 10 { w.add(true); }
            w.load(text);
            for side in 0..2 { assert!((3..=MAX_ZONES).contains(&w.siege.zones[side].len()) && w.siege.zones[side].iter().all(|z| z.len() >= 5), "{name}: {:?}", w.siege.zones[side].iter().map(Vec::len).collect::<Vec<_>>()); }
            // tutta la squadra nella stessa zona: nessuno sopra un altro
            for a in &mut w.actors { a.bot = false; }
            let side = w.siege.side(0) as usize;
            for z in (0..w.siege.zones[side].len() as u8).rev() {
                for id in w.actors.iter().filter(|a| a.squad == 0).map(|a| a.id).collect::<Vec<_>>() { w.choose_zone(id, z); }
                let team: Vec<Vec3> = w.actors.iter().filter(|a| a.squad == 0).map(|a| a.body.pos).collect();
                for (i, p) in team.iter().enumerate() {
                    assert!(w.siege.zones[side][z as usize].contains(p));
                    assert!(team[i + 1..].iter().all(|q| q.distance(*p) > 40.0), "{name}: uno sull'altro");
                }
            }
            let before = w.actors[0].body.pos;
            w.choose_zone(0, 99);
            assert_eq!(w.actors[0].body.pos, before);
            run(&mut w, 1.0);
            assert!(w.start > READY + 5.0, "si aspetta chi sceglie");
            w.actors.iter_mut().for_each(|a| a.ready = true);
            run(&mut w, READY + 0.1);
            assert_eq!(w.start, 0.0);
            w.choose_zone(0, 1);
            assert!(w.actors[0].body.pos.distance(before) < 40.0, "a round iniziato non si cambia piu'");
        }
    }

    #[test]
    fn la_ricarica() {
        use crate::game::{MAGS, RELOAD};
        let mut w = duel(10, true);
        run(&mut w, FREEZE + 0.1);
        let all = w.actors[0].ammo[10];
        assert_eq!((w.actors[0].weapon, w.actors[0].mag), (10, MAGS));
        // si svuota il caricatore, poi si ricarica da soli
        w.actors[0].fire = true;
        for _ in 0..600 { w.tick(&Input::default()); w.actors[0].fire = true; if w.actors[0].mag[1] == 0 { break; } }
        assert_eq!((w.actors[0].mag[1], w.actors[0].ammo[10]), (0, all - 30));
        run(&mut w, 0.2);
        assert!(w.actors[0].reload > 0.0);
        w.actors[0].fire = true;
        run(&mut w, 1.0);
        assert_eq!(w.actors[0].ammo[10], all - 30, "ricaricando non si spara");
        run(&mut w, RELOAD[1]);
        assert_eq!(w.actors[0].mag[1], 30);
        // a richiesta, e cambiare arma la annulla
        w.actors[0].mag[1] = 12;
        w.actors[0].want_reload = true;
        run(&mut w, 1.0);
        assert!(w.actors[0].reload > 0.0);
        w.actors[0].weapon = 11;
        run(&mut w, 3.0);
        assert_eq!((w.actors[0].mag, w.actors[0].reload), ([5, 12, 30], 0.0));
        // gli ultimi colpi non riempiono il caricatore; a secco non si ricarica
        w.actors[0].weapon = 10;
        (w.actors[0].ammo[10], w.actors[0].want_reload) = (17, true);
        run(&mut w, 3.0);
        assert_eq!(w.actors[0].mag[1], 17);
        (w.actors[0].ammo[10], w.actors[0].mag[1], w.actors[0].want_reload) = (0, 0, true);
        run(&mut w, 0.1);
        assert_eq!(w.actors[0].reload, 0.0);
        // nell'arena non esiste
        let mut w = World::new(Mode::Host);
        w.start = 0.0;
        (w.actors[0].weapon, w.actors[0].want_reload, w.actors[0].mag) = (9, true, [0; 3]);
        w.actors[0].fire = true;
        w.items.clear(); // nascere sopra delle munizioni falserebbe il conto
        let before = w.actors[0].ammo[9];
        w.tick(&Input::default());
        assert_eq!((w.actors[0].ammo[9], w.actors[0].reload), (before - 1, 0.0));
    }
}
