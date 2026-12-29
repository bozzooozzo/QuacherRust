//! Comportamento dei bot: cosa vogliono fare, dove guardano e come si muovono. Il percorso lo trova `nav`.
use crate::game::{look, Mode, World, LEVELS};
use crate::grenades::{DECOY, FIRE};
use crate::nav::{Ask, Go, Nav, Planner, Slot, Walk, JUMP, STEP};
use crate::physics::{trace, Input, TICK};
use macroquad::math::{vec3, Vec3};
use crate::chance::gen_range;
use std::sync::Arc;

/// Punti esplorati per tick, in tutto e per tutti i bot.
const BUDGET: usize = 1200;
/// Distanza preferita per arma.
const RANGE: [f32; 12] = [30.0, 170.0, 120.0, 320.0, 380.0, 380.0, 380.0, 380.0, 320.0, 800.0, 230.0, 380.0];
const EYE: Vec3 = vec3(0.0, 40.0, 0.0);

/// Navigazione della mappa corrente, condivisa da tutti i bot.
#[derive(Default)]
pub struct Ai { slot: Slot, nav: Option<Arc<Nav>>, plan: Planner }

#[derive(Clone, Copy, PartialEq, Default)]
enum Errand { #[default] None, Patrol, Hunt, Item(usize) }

/// Memoria di un bot: si azzera a ogni rinascita.
#[derive(Default)]
pub struct Brain {
    errand: Errand,
    goal: Vec3,
    walk: Walk,
    asked: bool,
    failed: bool,
    avoid: Option<Vec3>,
    stuck: u32,
    /// Secondi prima di poter cambiare idea o richiedere un percorso.
    wait: f32,
    /// Ultima posizione nota di un avversario e quanti secondi fa.
    pub last: Option<(Vec3, f32)>,
    side: f32,
    side_time: f32,
    /// Sguardo di lato a un'apertura: direzione e secondi rimasti.
    glance: (f32, f32),
    open: [f32; 2],
    bad_item: Option<usize>,
    handicap: usize,
    safe: Vec3,
    /// CQB: situazione del round gia' vista, se sta presidiando un punto, da quanto e' senza guardarsi attorno.
    phase: u32,
    holding: bool,
    scan: (f32, f32),
    /// Pratica: nascondiglio e punto da cui spuntare.
    pub post: Option<(Vec3, Vec3)>,
}

fn yaw_to(d: Vec3) -> f32 { d.z.atan2(d.x) }
fn gap(a: f32, b: f32) -> f32 { let d = a - b; d.sin().atan2(d.cos()) }

/// Comandi per muoversi in direzione `dir` guardando altrove.
fn push(dir: Vec3, yaw: f32, jump: bool) -> Input {
    if dir.with_y(0.0).length_squared() < 1e-4 { return Input { yaw, wheel_jump: jump, ..Default::default() }; }
    let rel = yaw_to(dir) - yaw;
    Input { forward: rel.cos(), side: rel.sin(), yaw, wheel_jump: jump, ..Default::default() }
}

#[cfg(test)]
impl Ai {
    /// Aspetta la griglia: nelle prove il tempo della partita corre molto piu' veloce di quello vero.
    fn wait(&mut self, map: &[crate::physics::Brush], pads: &[(Vec3, Vec3)], spawns: &[Vec3], items: &[Vec3]) {
        while self.nav.is_none() { self.nav = self.slot.get(map, pads, spawns, items); std::thread::sleep(std::time::Duration::from_millis(2)); }
    }
}

impl World {
    /// Una volta per tick: prepara la griglia e porta avanti la ricerca dei percorsi.
    pub fn plan_paths(&mut self) {
        if !self.actors.iter().any(|a| a.bot) { return; }
        if self.ai.nav.is_none() {
            let items: Vec<Vec3> = self.items.iter().map(|i| i.pos).collect();
            self.ai.nav = self.ai.slot.get(&self.map, &self.pads, &self.spawns, &items);
        }
        let Some(nav) = self.ai.nav.clone() else { return };
        if let Some((id, path)) = self.ai.plan.work(&nav, BUDGET) {
            let Some(a) = self.actors.iter_mut().find(|a| a.id == id && a.brain.asked) else { return };
            (a.brain.asked, a.brain.failed) = (false, path.is_empty());
            a.brain.walk = Walk::new(path);
        }
    }

    pub fn think(&mut self, i: usize) -> Input {
        if self.mode == Mode::Practice { return self.pop_out(i); }
        let level = LEVELS[self.level];
        let (at, me, blind, my_yaw) = { let a = &self.actors[i]; (a.body.pos, a.body.pos + EYE, a.blind, a.yaw) };
        // Si accorge di chi ha davanti, di chi e' vicino e di chi sta gia' combattendo.
        let (siege, squad) = (self.mode == Mode::Siege, self.actors[i].squad);
        self.actors[i].using = false;
        let alert = { let a = &self.actors[i]; a.last_hit_timer > 0.0 || a.brain.last.is_some_and(|l| l.1 < 2.0) || self.level == 4 };
        let target = self.actors.iter().enumerate()
            .filter(|(j, o)| *j != i && o.hp > 0 && blind <= 0.6 && !(siege && o.squad == squad))
            .map(|(_, o)| o.body.pos + o.body.part(EYE.y))
            .filter(|t| alert || t.distance(me) < 260.0 || (*t - me).normalize_or_zero().dot(look(my_yaw, 0.0)) > -0.1)
            .filter(|t| self.sees(me, *t))
            .min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
        let burning = self.zones.iter().find(|z| z.kind == FIRE && z.cells.iter().any(|c| c.distance(at) < 50.0)).map(|z| z.pos);
        let a = &mut self.actors[i];
        let b = &mut a.brain;
        if let Some(l) = &mut b.last { l.1 += TICK; }
        (b.wait, b.side_time, b.glance.1) = (b.wait - TICK, b.side_time - TICK, b.glance.1 - TICK);
        if let Some(t) = target {
            b.last = Some((t - EYE, 0.0));
            a.bot_aim.foe = b.last;
        }
        // ricarica nei momenti tranquilli
        if siege && target.is_none() && a.brain.last.is_none_or(|l| l.1 > 1.5) {
            if let Some(m) = crate::game::mag_slot(a.weapon) { a.want_reload = a.mag[m] * 2 < crate::game::MAGS[m]; }
        }
        // senza colpi: un'altra arma, alla peggio la piccozza
        if a.ammo[a.weapon] <= 0 && a.weapon > 0 {
            let others: &[usize] = match self.mode { Mode::GunGame => &[], Mode::Siege => &[11, 10], _ => &[3, 2, 1, 6, 9, 0] };
            if let Some(&w) = others.iter().find(|&&w| w == 0 || a.ammo[w] > 0) { a.weapon = w; }
        }
        // la bomba prima di tutto, ma con un nemico davanti si combatte (se non si e' quasi finito)
        if self.bot_works(i) && self.actors[i].body.on_ground && (target.is_none() || self.siege.progress() > 0.7) {
            let bomb = self.siege.at - at;
            let a = &mut self.actors[i];
            (a.using, a.fire, a.pitch) = (true, false, -0.9);
            if bomb.length() > 8.0 && bomb.length() < 100.0 { a.yaw += gap(yaw_to(bomb), a.yaw) * 0.1; }
            a.brain.walk.stop();
            a.brain.errand = Errand::None;
            return Input { yaw: a.yaw, posture: crate::physics::CROUCH, ..Default::default() };
        }
        let (dir, jump) = self.choose_move(i, target, burning);

        let a = &mut self.actors[i];
        (a.fire, a.pitch) = (false, 0.0);
        if let Some(t) = target {
            let d = t - me;
            let diff = gap(yaw_to(d), a.yaw);
            a.yaw += diff.clamp(-level.1 * TICK, level.1 * TICK); // riflessi
            a.pitch = (d.y / d.length().max(1.0)).clamp(-1.0, 1.0).asin();
            a.fire = diff.abs() < 0.1 && (a.weapon > 0 || d.length() < 90.0) && gen_range(0.0, 1.0) < level.2;
            if a.fire && level.3 > 0.0 && a.cooldown <= 0.0 {
                a.yaw += gen_range(-level.3, level.3);
                a.pitch += gen_range(-level.3, level.3);
            }
        } else {
            // guarda dove va, dove ha visto qualcuno, e nelle aperture che gli si aprono di lato
            let last = a.brain.last.filter(|l| l.1 < 1.5).map(|l| l.0 - at);
            let ahead = self.ai.nav.as_ref().and_then(|n| a.brain.walk.ahead(n, at, 170.0)).map(|p| p - at);
            let facing = last.or(ahead).unwrap_or(dir).with_y(0.0);
            let mut want = if facing.length() > 20.0 { yaw_to(facing) } else { a.yaw };
            if siege && a.brain.glance.1 <= -0.5 && dir != Vec3::ZERO {
                let way = yaw_to(dir);
                for (k, turn) in [-1.2f32, 1.2].into_iter().enumerate() {
                    let far = 400.0 * trace(me, me + look(way + turn, 0.0) * 400.0, Vec3::ZERO, &self.map).0;
                    let before = std::mem::replace(&mut a.brain.open[k], far);
                    if before < 130.0 && far > 260.0 { a.brain.glance = (way + turn, 0.45); }
                }
            }
            if siege && dir == Vec3::ZERO && last.is_none() {
                // fermo di guardia: guarda verso le direzioni piu' aperte, cambiando ogni tanto
                a.brain.scan.1 -= TICK;
                if a.brain.scan.1 <= 0.0 {
                    let best = (0..8).map(|_| gen_range(-3.14f32, 3.14)).map(|w| (w, trace(me, me + look(w, 0.0) * 900.0, Vec3::ZERO, &self.map).0)).max_by(|x, y| x.1.total_cmp(&y.1));
                    a.brain.scan = (best.map_or(a.yaw, |b| b.0), gen_range(1.2, 3.0));
                }
                want = a.brain.scan.0;
            }
            if a.brain.glance.1 > 0.0 { want = a.brain.glance.0; }
            let speed = (level.1 * 1.5).clamp(4.0, 12.0) * TICK;
            a.yaw += gap(want, a.yaw).clamp(-speed, speed);
        }
        // accecato: avanza a tratti
        if blind > 0.6 && (blind * 2.0) as i32 % 2 == 0 { return Input { yaw: a.yaw, ..Default::default() }; }
        let mut input = push(dir, a.yaw, jump);
        // di guardia ci si abbassa, ogni tanto
        if siege && dir == Vec3::ZERO && a.brain.holding && a.id % 2 == 0 { input.posture = crate::physics::CROUCH; }
        // comandi scambiati: il bot, come una persona, impara a compensare
        if matches!(a.handicap, 3 | 4) { input.side *= -1.0; }
        if a.handicap == 4 { input.forward *= -1.0; }
        input
    }

    /// Direzione del movimento e salto.
    fn choose_move(&mut self, i: usize, target: Option<Vec3>, burning: Option<Vec3>) -> (Vec3, bool) {
        let at = self.actors[i].body.pos;
        let nav = match &self.ai.nav { Some(n) if !self.actors[i].body.on_ground || n.nearest(at).is_some() => n.clone(), _ => return self.wander(i) };
        let handicap = if self.mode == Mode::HandicapRoulette { self.actors[i].handicap } else { 0 };
        let a = &mut self.actors[i];
        if a.brain.handicap != handicap { a.brain.walk.stop(); a.brain.handicap = handicap; }
        let gravity = match handicap { 7 => 1320.0, 8 => 500.0, _ => 800.0 };
        if a.body.on_ground { if nav.solid_ground(at) { a.brain.safe = at; } }
        if a.brain.walk.flying(&nav, &a.body) {
            let Go::To { point, .. } = a.brain.walk.follow(&nav, &a.body) else { return (Vec3::ZERO, false) };
            return (a.brain.walk.steer(&a.body, point, gravity), false);
        }
        // "Velocita' impazzita" sospesi nel vuoto: non ci si ferma piu', meglio sparare da fermi
        if handicap == 5 && nav.hanging { return (Vec3::ZERO, false); }
        // sta per finire nel vuoto, a piedi o spinto: frena e torna verso il sicuro
        let vel = a.body.vel.with_y(0.0);
        if a.brain.safe != Vec3::ZERO && vel.length() > 60.0 && [0.12, 0.25, 0.4].iter().any(|t| nav.over_void(at + vel * *t)) {
            let back = (a.brain.safe - at).with_y(0.0);
            let along = a.brain.walk.next(&nav).is_some_and(|p| (p - at).with_y(0.0).normalize_or_zero().dot(vel.normalize()) > 0.9);
            if !(a.body.on_ground && target.is_none() && along) { return ((back.clamp_length_max(80.0) * 3.0 - vel).normalize_or_zero(), false); }
        }
        if let Some(fire) = burning {
            let away = (at - fire).with_y(0.0).normalize_or(Vec3::X);
            let out = (0..8).map(|k| look(yaw_to(away) + [0.0, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6, 3.1][k], 0.0)).find(|d| nav.straight(at, at + *d * 70.0));
            if let Some(d) = out { return (d, false); }
        }

        self.choose_errand(i, &nav, target, handicap);
        let level = self.level;
        let a = &mut self.actors[i];
        // in combattimento: di lato, tenendo la distanza dell'arma
        let mut dodge = Vec3::ZERO;
        if let Some(t) = target {
            let d = (t - EYE - at).with_y(0.0);
            let (dist, to) = (d.length(), d.normalize_or(Vec3::X));
            if a.brain.side_time <= 0.0 {
                // i livelli bassi restano spesso fermi
                a.brain.side = if gen_range(0.0, 1.0) > 0.35 + 0.17 * level as f32 { 0.0 } else if gen_range(0, 2) == 0 { 1.0 } else { -1.0 };
                a.brain.side_time = gen_range(0.35, 1.1);
            }
            let want = RANGE[a.weapon];
            let near = if dist < want * 0.65 { -1.0 } else if dist > want * 1.3 { 0.9 } else { 0.0 };
            let across = vec3(-to.z, 0.0, to.x) * a.brain.side;
            dodge = [across + to * near, across, to * near, -across].into_iter().map(|v| v.normalize_or_zero())
                .find(|v| *v != Vec3::ZERO && nav.straight(at, at + *v * 60.0) && !nav.over_void(at + *v * 120.0)).unwrap_or(Vec3::ZERO);
            if dist <= want * 1.3 && a.body.on_ground {
                let hop = level >= 3 && dodge != Vec3::ZERO && gen_range(0.0, 1.0) < 0.012 * (level - 2) as f32 && nav.straight(at, at + dodge * 230.0);
                return (dodge, hop);
            }
        }
        match a.brain.walk.follow(&nav, &a.body) {
            Go::Done => (dodge, false),
            Go::Stuck => {
                (a.brain.avoid, a.brain.stuck, a.brain.wait) = (Some(at), a.brain.stuck + 1, 0.0);
                a.brain.walk.stop();
                if a.brain.stuck % 3 == 0 {
                    if let Errand::Item(k) = a.brain.errand { a.brain.bad_item = Some(k); }
                    a.brain.errand = Errand::None;
                }
                let any = look(gen_range(-3.14, 3.14), 0.0);
                (if nav.over_void(at + any * 100.0) { dodge } else { any }, true)
            }
            Go::To { point, jump } => {
                let mut dir = a.brain.walk.steer(&a.body, point, gravity);
                let run = (point - at).with_y(0.0);
                let speed = a.body.vel.with_y(0.0).length();
                // schivata mentre si avvicina, solo se resta sul percorso
                if dodge != Vec3::ZERO && a.body.on_ground && !jump && run.length() > 90.0 { dir = (dir + dodge * 0.7).normalize_or_zero(); }
                // salti in corsa sui tratti lunghi e dritti, ai livelli alti
                let run_up = level >= 3 && self.mode != Mode::Siege && handicap == 0 && target.is_none() && speed > 270.0;
                if run_up && !a.body.on_ground && run.length() > 120.0 && speed < 350.0 + 40.0 * level as f32 {
                    let turn = (25.0 / speed).acos() * if gap(yaw_to(run), yaw_to(a.body.vel)) > 0.0 { 1.0 } else { -1.0 };
                    dir = look(yaw_to(a.body.vel) + turn, 0.0);
                }
                let hop = run_up && run.length() > 330.0 && (point.y - at.y).abs() < 4.0;
                (dir, jump || (hop && a.body.on_ground))
            }
        }
    }

    /// Decide la prossima meta e chiede il percorso.
    fn choose_errand(&mut self, i: usize, nav: &Nav, target: Option<Vec3>, handicap: usize) {
        let phase = if self.mode == Mode::Siege { self.round_phase() + self.called(i).map_or(0, |s| (s as u32 + 1) << 24) } else { 0 };
        {
            let b = &mut self.actors[i].brain;
            if b.phase != phase {
                // bomba caduta, raccolta o innescata: si cambia programma
                (b.phase, b.holding, b.wait) = (phase, false, 0.0);
                b.walk.stop();
                b.errand = Errand::None;
            }
        }
        let a = &self.actors[i];
        let b = &a.brain;
        if b.asked || !a.body.on_ground { return; }
        let at = a.body.pos;
        let Some(here) = nav.nearest(at) else { return };
        let ok = |p: Vec3| nav.nearest(p).is_some_and(|n| nav.in_main(n) || nav.same_area(here, n));
        // chi porta la bomba, o deve disinnescarla, non si distrae a inseguire
        let duty = self.mode == Mode::Siege && match self.siege.bomb { crate::bomb::Bomb::Carried(id) => id == a.id, crate::bomb::Bomb::Planted => true, _ => false };
        // chi attacca pensa al sito piu' che a inseguire
        let push = self.mode == Mode::Siege && self.siege.side(a.squad) == crate::bomb::ATTACK;
        let memory = if duty { 0.4 } else if push { 1.5 } else { 3.0 + 1.5 * self.level as f32 };
        let done = !b.walk.active();
        let mut next = None;
        // bisogni: solo se non sta gia' andando li' e non ha un nemico davanti (a meno di essere messo male)
        let busy = matches!(b.errand, Errand::Item(k) if !b.failed && !done && self.items.get(k).is_some_and(|i| i.wait <= 0.0));
        if !busy && b.wait <= 0.0 && (target.is_none() || a.hp < 30 || a.ammo[a.weapon] <= 0) {
            let ammo = a.ammo[a.weapon] < [0, 8, 6, 30, 25, 3, 3, 25, 25, 5, 40, 30][a.weapon] || a.weapon == 0;
            next = self.items.iter().enumerate().filter(|(k, it)| it.wait <= 2.0 && b.bad_item != Some(*k) && ok(it.pos))
                .filter_map(|(k, it)| {
                    let reach = if it.ammo { if ammo { 4000.0 } else { 0.0 } }
                        else if it.shield { if a.armor < 40 { 700.0 } else { 0.0 } }
                        else if a.hp < 45 { 4000.0 } else if a.hp < 75 { 600.0 } else { 0.0 };
                    let d = it.pos.distance(at);
                    (d < reach && d > 40.0).then_some((d, k))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, k)| (Errand::Item(k), self.items[k].pos));
        }
        if next.is_none() && !busy {
            let chase = b.last.filter(|l| l.1 < memory && ok(l.0) && !b.failed);
            if let Some((foe, age)) = chase {
                // insegue: rifa' il percorso se l'avversario si e' spostato
                let moved = b.errand != Errand::Hunt || (foe.distance(b.goal) > 130.0) || (done && target.is_some());
                if moved && (b.wait <= 0.0 || b.errand != Errand::Hunt) { next = Some((Errand::Hunt, foe)); }
                else if done && age > 0.5 { self.actors[i].brain.last = None; }
            }
            let b = &self.actors[i].brain;
            if self.mode == Mode::Siege && next.is_none() && done && b.wait <= 0.0 {
                let arrived = b.errand == Errand::Patrol && !b.holding && b.goal.distance(at) < 90.0;
                if arrived {
                    let hold = self.orders(i, nav).map_or(1.0, |o| o.1);
                    let b = &mut self.actors[i].brain;
                    (b.holding, b.wait, b.stuck) = (true, hold, 0);
                    return;
                }
                next = if b.stuck > 0 && b.stuck % 3 != 0 && b.errand == Errand::Patrol && !b.failed && b.goal.distance(at) > 60.0 { Some((Errand::Patrol, b.goal)) }
                    else { self.orders(i, nav).map(|o| (Errand::Patrol, o.0)).or_else(|| self.patrol(i, nav, here).map(|g| (Errand::Patrol, g))) };
                self.actors[i].brain.holding = false;
            }
            let b = &self.actors[i].brain;
            if next.is_none() && done && b.wait <= 0.0 {
                let decoy = self.zones.iter().find(|z| z.kind == DECOY && z.pos.distance(at) < 1300.0 && ok(z.pos)).map(|z| z.pos);
                let goal = if b.stuck > 0 && b.errand != Errand::None && !b.failed && b.goal.distance(at) > 60.0 { Some(b.goal) }
                    else { decoy.filter(|_| gen_range(0, 2) == 0).or_else(|| self.patrol(i, nav, here)) };
                next = goal.map(|g| (Errand::Patrol, g));
            }
        }
        let b = &mut self.actors[i].brain;
        if let (true, Errand::Item(k)) = (b.failed, b.errand) { b.bad_item = Some(k); }
        b.failed = false;
        if let Some((errand, goal)) = next {
            if b.errand != errand || (errand != Errand::Hunt && b.goal != goal) { b.stuck = 0; }
            (b.errand, b.goal, b.wait, b.asked) = (errand, goal, 0.7, true);
            let jump = match handicap { 1 => STEP, 7 => 25.0, _ => JUMP };
            let ask = Ask { id: self.actors[i].id, from: at, to: goal, jump, pads: !matches!(handicap, 2 | 5 | 7), avoid: self.actors[i].brain.avoid.take() };
            self.ai.plan.ask(ask);
        }
    }

    /// Un luogo della mappa da controllare; a volte dalle parti di qualcuno, come se lo avesse sentito.
    fn patrol(&self, i: usize, nav: &Nav, here: u32) -> Option<Vec3> {
        if nav.spots.is_empty() { return None; }
        let at = self.actors[i].body.pos;
        let near = if gen_range(0.0, 1.0) < 0.5 {
            let others: Vec<Vec3> = self.actors.iter().enumerate().filter(|(j, o)| *j != i && o.hp > 0).map(|(_, o)| o.body.pos).collect();
            (!others.is_empty()).then(|| others[gen_range(0, others.len() as i32) as usize])
        } else { None };
        (0..14).map(|_| nav.spots[gen_range(0, nav.spots.len() as i32) as usize])
            .filter(|&n| nav.in_main(n) || nav.same_area(here, n)).map(|n| nav.pos(n))
            .filter(|p| p.distance(at) > 150.0)
            .min_by(|a, b| { let v = |p: &Vec3| near.map_or((p.distance(at) - 1000.0).abs(), |o| p.distance(o)); v(a).total_cmp(&v(b)) })
    }

    /// Senza griglia (ancora in costruzione, o fuori dalle zone note): va a caso senza buttarsi di sotto.
    fn wander(&mut self, i: usize) -> (Vec3, bool) {
        let half = (self.half - 140.0).max(200.0);
        let a = &mut self.actors[i];
        a.timer -= TICK;
        if a.timer <= 0.0 { (a.timer, a.goal) = (gen_range(1.0, 3.0), vec3(gen_range(-half, half), 0.0, gen_range(-half, half))); }
        if !a.body.on_ground { return (Vec3::ZERO, false); }
        let dir = (a.goal - a.body.pos).with_y(0.0).normalize_or_zero();
        let ahead = a.body.pos + dir * 70.0 + vec3(0.0, 20.0, 0.0);
        if trace(ahead, ahead - vec3(0.0, 300.0, 0.0), Vec3::ZERO, &self.map).0 >= 1.0 { a.timer = 0.0; return (Vec3::ZERO, false); }
        let stuck = a.body.vel.with_y(0.0).length() < 40.0 && gen_range(0.0, 1.0) < 0.05;
        if stuck { a.timer = a.timer.min(0.3); }
        (dir, stuck)
    }

    /// Pratica: (nascondiglio, punto scoperto) vicino al giocatore, o niente se non se ne trovano.
    pub fn ambush(&self) -> Option<(Vec3, Vec3)> {
        let nav = self.ai.nav.as_ref()?;
        let eye = self.actors.first().filter(|a| !a.bot)?.body.pos + vec3(0.0, 46.0, 0.0);
        let free = |p: Vec3| self.actors.iter().all(|a| a.hp <= 0 || a.body.pos.distance(p) > 150.0);
        for reach in [700.0f32, 1500.0, 2600.0] {
            for _ in 0..150 {
                let (turn, d) = (gen_range(-3.14f32, 3.14), gen_range(200.0f32, reach));
                let spot = eye + look(turn, 0.0) * d + vec3(0.0, if gen_range(0, 3) > 0 { 0.0 } else { gen_range(-150.0f32, 200.0) }, 0.0);
                let Some(n) = nav.below(spot) else { continue };
                let peek = nav.pos(n);
                if !nav.in_main(n) || !free(peek) || peek.distance(eye) < 200.0 || !self.visible(eye, peek + EYE) { continue; }
                // coperto a pochi passi, raggiungibile in linea retta; meglio se di lato
                let across = look(turn + std::f32::consts::FRAC_PI_2, 0.0);
                for k in 0..18 {
                    let away = look(turn + [1.571, -1.571, 0.785, -0.785, 2.356, -2.356][k % 6], 0.0);
                    let Some(hide) = nav.nearest(peek + away * [70.0, 110.0, 150.0][k / 6]).map(|n| nav.pos(n)) else { continue };
                    let hidden = [vec3(0.0, 4.0, 0.0), EYE, vec3(0.0, 54.0, 0.0)].iter()
                        .all(|h| [-14.0, 14.0].iter().all(|s| !self.visible(eye, hide + *h + across * *s)));
                    if hidden && hide.distance(peek) > 50.0 && nav.straight(hide, peek) { return Some((hide + Vec3::Y, peek)); }
                }
            }
        }
        None
    }

    /// Pratica: aspetta nascosto, si affaccia, torna al riparo.
    fn pop_out(&mut self, i: usize) -> Input {
        let player = self.actors[0].body.pos;
        let a = &mut self.actors[i];
        a.timer -= TICK;
        let Some((hide, peek)) = a.brain.post else {
            if a.spawn == 1 && self.ai.nav.is_some() { a.timer = 0.0; } // griglia pronta: si nasconde
            // nessun riparo: si sposta di lato da dove e' nato
            let out = a.timer < 3.5 && a.timer > 1.5;
            return Input { side: if out { a.goal.x } else { 0.0 }, yaw: a.yaw, ..Default::default() };
        };
        a.yaw = yaw_to(player - a.body.pos);
        let to = if a.timer < 3.4 && a.timer > 0.9 { peek } else { hide };
        let d = (to - a.body.pos).with_y(0.0);
        push(if d.length() > 12.0 { d } else { Vec3::ZERO }, a.yaw, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Report { kills: u32, falls: u32, still: u32, windows: u32, places: Vec<Vec3>, mean: f32, worst: f32, deaths: u32 }

    /// Partita di soli bot, senza grafica.
    fn play(text: &str, mode: Mode, level: usize, seconds: f32) -> Report {
        let mut w = World::new(mode);
        (w.level, w.limit) = (level, 100_000);
        w.actors[0].bot = mode != Mode::Practice;
        w.load(text);
        w.start = 0.0;
        let mut r = Report::default();
        let mut from: Vec<(u32, Vec3, f32, u32)> = w.actors.iter().map(|a| (a.spawn, a.body.pos, 0.0, 0)).collect();
        let clock = std::time::Instant::now();
        let ticks = (seconds / TICK) as usize;
        let (mut fast, mut looks) = (0, 0);
        for t in 0..ticks {
            let now = std::time::Instant::now();
            w.tick(&Input::default());
            if t > 72 { r.worst = r.worst.max(now.elapsed().as_secs_f32() * 1000.0); }
            r.falls += w.actors.iter().filter(|a| a.hp > 0 && a.body.pos.y < -500.0).count() as u32;
            fast += w.actors.iter().filter(|a| a.hp > 0 && a.body.vel.with_y(0.0).length() > 335.0).count();
            looks += w.actors.iter().filter(|a| a.brain.glance.1 > 0.43).count();
            for i in 0..w.actors.len() {
                let (a, f) = (&w.actors[i], &mut from[i]);
                // chi ha un avversario davanti o e' appena nato non conta come fermo
                if a.brain.last.is_some_and(|l| l.1 < 0.1) { continue; }
                if a.spawn != f.0 || a.hp <= 0 || w.over() { *f = (a.spawn, a.body.pos, 0.0, 0); continue; }
                (f.2, f.3) = (f.2.max(a.body.pos.distance(f.1)), f.3 + 1);
                if f.3 == 288 {
                    r.windows += 1;
                    if f.2 < 40.0 { r.still += 1; r.places.push((a.body.pos / 32.0 * 10.0).round() / 10.0); }
                    if f.2 < 40.0 && std::env::var("DBG").is_ok() {
                        let b = &a.brain;
                        println!("   fermo {} hp {} arma {} attivo {} chiesto {} fallito {} meta {} attesa {:.1} blocchi {} handicap {} terra {}", a.body.pos / 32.0, a.hp, a.weapon, b.walk.active(), b.asked, b.failed, b.goal / 32.0, b.wait, b.stuck, a.handicap, a.body.on_ground);
                    }
                    (f.1, f.2, f.3) = (a.body.pos, 0.0, 0);
                }
            }
            for a in w.actors.iter().filter(|a| a.hp > 0 && a.body.pos.y < -500.0 && std::env::var("DBG").is_ok()) {
                let b = &a.brain;
                println!("   caduto {} da {} vel {} colpito {:.1} percorso {} meta {} visto {:?} handicap {}", a.body.pos / 32.0, b.safe / 32.0, a.body.vel, a.last_hit_timer, b.walk.active(), b.goal / 32.0, b.last.map(|l| l.1), a.handicap);
            }
        }
        if std::env::var("DBG").is_ok() { println!("   veloci {fast} su {ticks}, occhiate {looks}"); }
        r.mean = clock.elapsed().as_secs_f32() * 1000.0 / ticks as f32;
        r.kills = w.actors.iter().map(|a| a.kills).sum();
        r.deaths = w.actors.iter().map(|a| a.deaths).sum();
        r
    }

    fn chosen(name: &str) -> bool { std::env::var("MAPPA").map_or(true, |m| m.split(',').any(|m| name.starts_with(m))) }

    /// Lungo: `cargo test ... tre_minuti -- --ignored --nocapture` (MAPPA=nome, SECONDI=n, LIVELLO=n).
    #[test]
    #[ignore]
    fn tre_minuti_per_mappa_e_modalita() {
        let var = |n: &str, d: f32| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        for (name, text) in crate::maps::all().iter().filter(|m| chosen(&m.0)) {
            for mode in [Mode::Deathmatch, Mode::GunGame, Mode::HandicapRoulette] {
                let r = play(text, mode, var("LIVELLO", 2.0) as usize, var("SECONDI", 180.0));
                println!("{name:24} {:16} uccisioni {:3} morti {:3} nel vuoto {:2} fermi {:3}/{:3}  tick {:.2} ms, massimo {:.1}  {:?}", format!("{mode:?}"),
                    r.kills, r.deaths, r.falls, r.still, r.windows, r.mean, r.worst, r.places.iter().take(4).map(|p| (p.x, p.y, p.z)).collect::<Vec<_>>());
            }
        }
    }

    /// Partite CQB di soli bot: (round, vittorie di chi attacca, bombe innescate, disinnescate, esplose, fuori tempo, finestre ferme di chi porta la bomba).
    fn rounds(text: &str, seed: u64, level: usize, bots: usize) -> [u32; 7] {
        use crate::bomb::{Bomb, Reason};
        crate::chance::srand(seed);
        let mut w = World::new(Mode::Siege);
        w.level = level;
        w.actors[0].bot = true;
        while w.actors.len() < bots { w.add(true); }
        w.load(text);
        w.ai.wait(&w.map, &w.pads, &w.spawns, &w.items.iter().map(|i| i.pos).collect::<Vec<_>>());
        let mut r = [0u32; 7];
        let (mut seen, mut before, mut lazy) = (0, Bomb::None, (Vec3::ZERO, 0));
        for _ in 0..(3600.0 / TICK) as usize {
            w.tick(&Input::default());
            let m = &w.siege;
            if m.bomb != before && m.bomb == Bomb::Planted { r[2] += 1; }
            before = m.bomb;
            if let (Bomb::Carried(id), true, true) = (m.bomb, w.start <= 0.0, m.live()) {
                let a = w.actors.iter().find(|a| a.id == id).unwrap();
                if a.body.pos.distance(lazy.0) > 60.0 || a.using || a.brain.last.is_some_and(|l| l.1 < 1.0) { lazy = (a.body.pos, 0); } else { lazy.1 += 1; }
                if lazy.1 == 72 * 8 {
                    r[6] += 1;
                    if std::env::var("DBG").is_ok() { let b = &a.brain; println!("   portatore fermo {} meta {} attivo {} fallito {} attesa {:.1} blocchi {}", a.body.pos / 32.0, b.goal / 32.0, b.walk.active(), b.failed, b.wait, b.stuck); }
                }
            }
            if m.pause > 0.0 && m.round != seen {
                seen = m.round;
                let (squad, why) = m.last.unwrap();
                r[0] += 1;
                r[1] += (squad == m.attack) as u32;
                match why { Reason::Defused => r[3] += 1, Reason::Blast => r[4] += 1, Reason::Time => r[5] += 1, _ => {} }
            }
            if w.over() { break; }
        }
        assert!(w.over(), "partita mai finita");
        r
    }

    #[test]
    fn i_bot_giocano_la_bomba_su_tutte_le_mappe_cqb() {
        let games = std::env::var("PARTITE").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
        let (mut all, mut bad) = ([0u32; 7], vec![]);
        for (name, text) in crate::maps::all().iter().filter(|m| crate::maps::category(&m.0) == "CQB" && chosen(&m.0)) {
            let mut t = [0u32; 7];
            for g in 0..games { let r = rounds(text, 40 + g, 2, 10); for k in 0..7 { t[k] += r[k]; all[k] += r[k]; } }
            println!("{name:24} round {:3}, vinti attaccando {:3}, innescate {:3}, disinnescate {:2}, esplose {:2}, a tempo {:2}, portatore fermo {}", t[0], t[1], t[2], t[3], t[4], t[5], t[6]);
            // Il caso e' condiviso con le altre prove: qui si controlla solo cio' che non dipende dalla fortuna.
            if t[6] * 3 > t[0] || t[5] * 2 > t[0] || t[1] == 0 || t[1] == t[0] { bad.push(name.clone()); }
        }
        assert!(bad.is_empty(), "bot fuori gioco in {bad:?}");
        assert!(all[2] * 10 >= all[0], "innescate solo {} bombe in {} round", all[2], all[0]);
        if games >= 8 { assert!(all[1] * 10 > all[0] * 3 && all[1] * 10 < all[0] * 7, "attacco e difesa sbilanciati: {} su {}", all[1], all[0]); }
    }

    /// Con QUACHER_PRIVATE=<cartella>: griglia, tempi e round sulle mappe convertite.
    #[test]
    #[ignore]
    fn i_bot_giocano_le_mappe_private() {
        for stem in crate::privata::stems() {
            let text = crate::maps::load(&stem).unwrap();
            let clock = std::time::Instant::now();
            let (map, spawns, pads) = crate::maps::parse(&text);
            let read = clock.elapsed();
            let nav = crate::nav::Nav::build(&map, &pads, &spawns, &[]);
            let teams = crate::maps::teams(&text);
            let home = |p: &Vec3| nav.nearest(*p).is_some_and(|n| nav.in_main(n));
            println!("{stem}: lettura {read:?}, griglia {:?}, {} punti, {} luoghi; spawn collegati {}/{}, T {}/{}, D {}/{}, siti {:?}", clock.elapsed() - read, nav.len(), nav.spots.len(), spawns.iter().filter(|p| home(p)).count(), spawns.len(),
                teams.attack.iter().filter(|p| home(p)).count(), teams.attack.len(), teams.defend.iter().filter(|p| home(p)).count(), teams.defend.len(), teams.sites.iter().map(|s| home(&((s.0 + s.1) * 0.5))).collect::<Vec<_>>());
            let clock = std::time::Instant::now();
            let mut r = [0; 7];
            for g in 0..std::env::var("PARTITE").ok().and_then(|v| v.parse().ok()).unwrap_or(1) { let x = rounds(&text, 40 + g, 2, 10); for k in 0..7 { r[k] += x[k]; } }
            println!("round {}, vinti attaccando {}, innescate {}, disinnescate {}, esplose {}, a tempo {}, portatore fermo {} in {:?}", r[0], r[1], r[2], r[3], r[4], r[5], r[6], clock.elapsed());
            let clock = std::time::Instant::now();
            let r = play(&text, Mode::Deathmatch, 3, 60.0);
            println!("deathmatch: uccisioni {} vuoto {} fermi {}/{} in {:?}", r.kills, r.falls, r.still, r.windows, clock.elapsed());
        }
    }

    #[test]
    fn i_bot_si_muovono_e_combattono() {
        crate::chance::srand(7);
        for (name, text) in crate::maps::all().iter().filter(|m| m.0.starts_with("Bazar") || m.0.starts_with("Uffici") || m.0.starts_with("Isole")) {
            let r = play(text, Mode::Deathmatch, 3, 60.0);
            println!("{name}: uccisioni {} vuoto {} fermi {}/{}", r.kills, r.falls, r.still, r.windows);
            assert!(r.kills > 0, "{name}: nessuna uccisione");
            assert!(r.still * 5 <= r.windows, "{name}: fermi {}/{}", r.still, r.windows);
            assert!(r.falls < 6, "{name}: {} cadute", r.falls);
        }
    }

    #[test]
    fn saltano_in_corsa_solo_ai_livelli_alti() {
        let text = crate::maps::all().into_iter().find(|m| m.0.starts_with("Anello")).unwrap().1;
        // quanti tick oltre la velocita' di corsa, in 90 secondi
        let fast: Vec<usize> = [2, 4].into_iter().map(|level| {
            let mut w = World::new(Mode::Host);
            (w.level, w.actors[0].bot) = (level, true);
            w.load(&text);
            w.start = 0.0;
            (0..(90.0 / TICK) as usize).filter(|_| { w.tick(&Input::default()); w.actors[0].body.vel.with_y(0.0).length() > 380.0 }).count()
        }).collect();
        println!("tick oltre la corsa {fast:?}");
        assert!(fast[1] > 40 && fast[0] * 4 < fast[1], "{fast:?}");
    }

    #[test]
    fn in_pratica_spuntano_dai_nascondigli() {
        crate::chance::srand(3);
        for (name, text) in crate::maps::all().iter().filter(|m| crate::maps::category(&m.0) != "Surf" && !m.0.contains("vuoto")) {
            let mut w = World::new(Mode::Practice);
            w.load(text);
            w.ai.wait(&w.map, &w.pads, &w.spawns, &w.items.iter().map(|i| i.pos).collect::<Vec<_>>());
            let (mut posts, mut shown, mut lives, mut last) = (0, 0, 0, vec![(0u32, false); 8]);
            for _ in 0..(40.0 / TICK) as usize {
                w.tick(&Input::default());
                let eye = w.actors[0].body.pos + vec3(0.0, 46.0, 0.0);
                for (k, a) in w.actors.iter().enumerate().skip(1) {
                    if a.spawn != last[k].0 { lives += 1; posts += a.brain.post.is_some() as u32; last[k] = (a.spawn, false); }
                    if a.brain.post.is_some() && !last[k].1 && w.visible(eye, a.body.pos + EYE) { last[k].1 = true; shown += 1; }
                }
            }
            println!("{name:28} apparizioni {lives}, da nascondiglio {posts}, visti {shown}");
            // nelle stanze chiuse del CQB ci sono meno punti da cui spuntare
            let share = if crate::maps::category(name) == "CQB" { 3 } else { 5 };
            assert!(posts * 10 >= lives * share && shown * 10 >= posts * 7, "{name}: {posts} nascondigli su {lives}, visti {shown}");
        }
    }
}
