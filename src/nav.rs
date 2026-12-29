//! Navigazione dei bot: griglia a piu' livelli costruita dalla geometria di collisione, A* a rate e inseguimento del percorso.
use crate::physics::{trace, triangle_planes, Brush, Player, TICK};
use macroquad::math::{vec3, Vec3};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::sync::{mpsc, Arc};

const EXT: Vec3 = vec3(16.0, 28.0, 16.0);
const CELL: f32 = 16.0;
/// Celle per lato: oltre, la mappa e' troppo grande e i bot usano solo la parte vicina agli spawn.
const MAX_SIDE: f32 = 420.0;
pub const STEP: f32 = 18.0;
/// Altezza che un salto da fermo raggiunge con sicurezza.
pub const JUMP: f32 = 43.0;
const NONE: u32 = u32::MAX;

const WALL: u8 = 1; // un muro accanto
const VOID: u8 = 2; // il vuoto a meno di tre celle
const PAD: u8 = 4; // sopra un booster
const EDGE: u8 = 16; // sul ciglio di una caduta alta
const TIGHT: u8 = 8; // passaggio stretto: punto spostato dal centro della cella

/// Punto calpestabile: i piedi possono stare tra `pos.y` e `top`.
#[derive(Clone, Copy)]
struct Node { pos: Vec3, top: f32, flags: u8, solid: bool, area: u32 }

/// Le otto direzioni: prima i lati, poi gli angoli.
const AROUND: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

pub struct Nav {
    origin: (f32, f32),
    size: (i32, i32),
    first: Vec<u32>, // primo punto di ogni colonna
    nodes: Vec<Node>,
    next: Vec<[u32; 8]>,
    pads: Vec<(u32, u32)>, // punto sul booster -> punto di arrivo
    main: u32, // zona collegata in cui si gioca
    /// C'e' del vuoto attorno alla zona di gioco.
    pub hanging: bool,
    /// Luoghi da pattugliare, sparsi su tutti i piani.
    pub spots: Vec<u32>,
}

/// Tratto verticale occupato per i piedi in (x, z), con le stesse regole di `physics::trace`.
fn span(planes: &[(Vec3, f32)], x: f32, z: f32) -> Option<(f32, f32, bool)> {
    let (mut low, mut high, mut flat) = (f32::NEG_INFINITY, f32::INFINITY, false);
    for &(n, d) in planes {
        let left = d + n.abs().dot(EXT) - n.x * x - n.z * z;
        if n.y.abs() < 1e-4 {
            if left < -0.05 { return None; }
        } else {
            let y = left / n.y - EXT.y;
            if n.y < 0.0 { low = low.max(y); }
            else if y < high { (high, flat) = (y, n.y >= crate::physics::WALKABLE); }
        }
    }
    (high > low).then_some((low, high, flat))
}

/// Spazi liberi di una colonna, dal basso: (pavimento, soffitto, calpestabile).
fn gaps(spans: &mut [(f32, f32, bool)]) -> Vec<(f32, f32, bool)> {
    spans.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = vec![(f32::NEG_INFINITY, f32::INFINITY, false)];
    for &(low, high, flat) in spans.iter() {
        let last = out.last_mut().unwrap();
        if low <= last.0 + 0.2 {
            if high > last.0 { (last.0, last.2) = (high, flat); }
        } else {
            last.1 = low;
            out.push((high, f32::INFINITY, flat));
        }
    }
    out
}

impl Nav {
    pub fn build(map: &[Brush], pads: &[(Vec3, Vec3)], spawns: &[Vec3], items: &[Vec3]) -> Nav {
        // Confini: tutta la geometria, ma non oltre MAX_SIDE celle attorno agli spawn.
        let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for b in map { (low, high) = (low.min(b.min), high.max(b.max)); }
        let middle = spawns.iter().copied().sum::<Vec3>() / spawns.len().max(1) as f32;
        let reach = Vec3::splat(MAX_SIDE * CELL / 2.0);
        (low, high) = (low.max(middle - reach) - EXT, high.min(middle + reach) + EXT);
        let origin = ((low.x / CELL).floor() * CELL, (low.z / CELL).floor() * CELL);
        let count = |a: f32, b: f32| (((b - a) / CELL).ceil() as i32).clamp(1, MAX_SIDE as i32 + 4);
        let size = if map.is_empty() { (1, 1) } else { (count(origin.0, high.x), count(origin.1, high.z)) };
        let columns = (size.0 * size.1) as usize;
        let center = |c: usize| ((c as i32 % size.0) as f32 * CELL + origin.0 + CELL / 2.0, (c as i32 / size.0) as f32 * CELL + origin.1 + CELL / 2.0);

        // troppi solidi uno sull'altro (mappa malfatta o ricevuta da altri): niente griglia, i bot vanno a caso
        let crowded = {
            let side = |a: f32, b: f32, n: i32| (((b - a + 48.0) / CELL) as i64 + 1).clamp(1, n as i64);
            map.iter().map(|b| side(b.min.x, b.max.x, size.0) * side(b.min.z, b.max.z, size.1)).sum::<i64>() > 8_000_000
        };
        // le mappe private hanno un solido solo, fatto di triangoli: ognuno conta come un solido
        let triangles: Vec<[Vec3; 3]> = map.iter().filter_map(|b| b.soup.as_ref()).flat_map(|s| (0..s.len()).map(|i| s.triangle(i))).filter(|t| {
            let (a, b) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
            b.x > low.x && a.x < high.x && b.z > low.z && a.z < high.z
        }).collect();
        if crowded { return Nav { origin, size, first: vec![0; columns + 1], nodes: vec![], next: vec![], pads: vec![], main: 0, hanging: false, spots: vec![] }; }

        // I solidi che toccano ogni colonna, con un margine per i punti spostati.
        let mut touching: Vec<Vec<u32>> = vec![vec![]; columns];
        for b in map.iter().map(|b| (b.min, b.max)).chain(triangles.iter().map(|t| (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2])))).enumerate() {
            if map.get(b.0).is_some_and(|b| b.planes.is_empty()) { continue; }
            let (k, (min, max)) = b;
            let side = |v: f32, o: f32, n: i32| (((v - o) / CELL).floor() as i32).clamp(0, n - 1);
            for j in side(min.z - 24.0, origin.1, size.1)..=side(max.z + 24.0, origin.1, size.1) {
                for i in side(min.x - 24.0, origin.0, size.0)..=side(max.x + 24.0, origin.0, size.0) {
                    touching[(j * size.0 + i) as usize].push(k as u32);
                }
            }
        }
        let mut nav = Nav { origin, size, first: Vec::with_capacity(columns + 1), nodes: vec![], next: vec![], pads: vec![], main: 0, hanging: false, spots: vec![] };
        let rows = crate::bake::parallel(size.1 as usize, |j| {
            let mut spans = vec![];
            let mut planes = [(Vec3::ZERO, 0.0); 26];
            (0..size.0 as usize).map(|i| {
                let c = j * size.0 as usize + i;
                let (x, z) = center(c);
                let mut nodes: Vec<Node> = vec![];
                for (dx, dz) in [(0.0, 0.0), (6.0, 0.0), (-6.0, 0.0), (0.0, 6.0), (0.0, -6.0)] {
                    spans.clear();
                    spans.extend(touching[c].iter().filter_map(|&k| match map.get(k as usize) {
                        Some(b) => span(&b.planes, x + dx, z + dz),
                        None => {
                            let t = &triangles[k as usize - map.len()];
                            let far = |v: [f32; 3], c: f32| v[0].min(v[1]).min(v[2]) > c + EXT.x || v[0].max(v[1]).max(v[2]) < c - EXT.x;
                            if far(t.map(|p| p.x), x + dx) || far(t.map(|p| p.z), z + dz) { return None; }
                            let n = triangle_planes(t, Vec3::ZERO, &mut planes);
                            span(&planes[..n], x + dx, z + dz)
                        }
                    }));
                    let moved = dx != 0.0 || dz != 0.0;
                    for (floor, top, solid) in gaps(&mut spans) {
                        let solid = solid && floor > -450.0;
                        // un punto spostato serve solo dove il centro della cella e' murato
                        if moved && (!solid || nodes.iter().any(|n| n.pos.y < top && floor < n.top)) { continue; }
                        nodes.push(Node { pos: vec3(x + dx, floor, z + dz), top, flags: if moved { TIGHT } else { 0 }, solid, area: 0 });
                    }
                    if spans.is_empty() { break; }
                }
                nodes
            }).collect::<Vec<_>>()
        });
        for nodes in rows.into_iter().flatten() {
            nav.first.push(nav.nodes.len() as u32);
            nav.nodes.extend(nodes);
        }
        nav.first.push(nav.nodes.len() as u32);
        nav.connect(map);
        nav.launch(map, pads);
        nav.areas();
        // la zona di gioco e' quella con piu' spawn, non per forza la piu' estesa (tetti, dintorni)
        let homes: Vec<u32> = spawns.iter().filter_map(|p| nav.nearest(*p)).map(|n| nav.nodes[n as usize].area).collect();
        if let Some(&area) = homes.iter().max_by_key(|&a| homes.iter().filter(|b| *b == a).count()) { nav.main = area; }
        nav.hanging = nav.nodes.iter().any(|n| n.area == nav.main && n.flags & VOID != 0);
        nav.choose_spots(spawns, items);
        nav
    }

    fn column(&self, x: f32, z: f32) -> Option<usize> {
        let (i, j) = (((x - self.origin.0) / CELL).floor() as i32, ((z - self.origin.1) / CELL).floor() as i32);
        (i >= 0 && j >= 0 && i < self.size.0 && j < self.size.1).then(|| (j * self.size.0 + i) as usize)
    }
    fn of(&self, column: usize) -> std::ops::Range<usize> { self.first[column] as usize..self.first[column + 1] as usize }

    /// Collega ogni punto ai vicini: passi, gradini, salti in alto e cadute.
    fn connect(&mut self, map: &[Brush]) {
        self.next = vec![[NONE; 8]; self.nodes.len()];
        for c in 0..self.first.len() - 1 {
            let (i, j) = (c as i32 % self.size.0, c as i32 / self.size.0);
            for a in self.of(c) {
                let from = self.nodes[a];
                if !from.solid { continue; }
                for (k, (di, dj)) in AROUND.into_iter().enumerate() {
                    let (x, z) = (i + di, j + dj);
                    if x < 0 || z < 0 || x >= self.size.0 || z >= self.size.1 { self.nodes[a].flags |= WALL; continue; }
                    let mut found = None;
                    for b in self.of((z * self.size.0 + x) as usize) {
                        let to = self.nodes[b];
                        let y = from.pos.y;
                        let level = to.pos.y <= y + 0.1 && to.top >= y + 0.1;
                        let climb = to.solid && to.pos.y > y && to.pos.y <= y + JUMP && from.top >= to.pos.y + 0.4;
                        if level || climb { found = Some(b); break; }
                    }
                    let Some(b) = found else { self.nodes[a].flags |= WALL; continue };
                    let to = self.nodes[b];
                    if !to.solid { self.nodes[a].flags |= VOID; continue; }
                    let up = to.pos.y - from.pos.y;
                    if up.abs() > STEP { self.nodes[a].flags |= if up < -50.0 { WALL | EDGE } else { WALL }; }
                    if k >= 4 {
                        // in diagonale solo camminando, e con i due lati liberi
                        let sides = if di > 0 { 0 } else { 1 };
                        let other = if dj > 0 { 2 } else { 3 };
                        let walk = |n: u32| n != NONE && (self.nodes[n as usize].pos.y - from.pos.y).abs() <= STEP;
                        if up.abs() > STEP || !walk(self.next[a][sides]) || !walk(self.next[a][other]) { continue; }
                    }
                    if (from.flags | to.flags) & TIGHT != 0 {
                        let y = vec3(0.0, from.pos.y.max(to.pos.y) + 0.3 + EXT.y, 0.0);
                        if trace(from.pos.with_y(0.0) + y, to.pos.with_y(0.0) + y, EXT, map).0 < 1.0 { continue; }
                    }
                    self.next[a][k] = b as u32;
                }
            }
        }
        // il pericolo del vuoto si allarga di due celle
        for _ in 0..2 {
            let risky: Vec<u32> = (0..self.nodes.len()).filter(|&a| self.nodes[a].flags & VOID != 0).flat_map(|a| self.next[a]).filter(|&b| b != NONE).collect();
            for b in risky { self.nodes[b as usize].flags |= VOID; }
        }
    }

    /// Booster: chi ci sale parte per forza; il punto di arrivo si trova simulando il volo.
    fn launch(&mut self, map: &[Brush], pads: &[(Vec3, Vec3)]) {
        for &(pos, vel) in pads.iter().take(64) {
            let mut p = Player { pos: pos + vec3(0.0, 1.0, 0.0), vel, ..Default::default() };
            for _ in 0..500 {
                p.tick(&Default::default(), map);
                if p.on_ground || p.pos.y < -450.0 { break; }
            }
            let land = self.nearest(p.pos).filter(|_| p.on_ground);
            for a in 0..self.nodes.len() {
                let n = &mut self.nodes[a];
                if !n.solid || !(n.pos - pos).abs().cmplt(vec3(48.0, 24.0, 48.0)).all() { continue; }
                n.flags |= PAD;
                self.next[a] = [NONE; 8];
                if let Some(b) = land { self.pads.push((a as u32, b)); }
            }
        }
        self.pads.sort_unstable();
    }

    fn exits(&self, a: u32) -> impl Iterator<Item = u32> + '_ {
        self.next[a as usize].into_iter().filter(|&b| b != NONE).chain(self.exits_by_pad(a))
    }
    fn exits_by_pad(&self, a: u32) -> Option<u32> {
        if self.nodes[a as usize].flags & PAD == 0 { return None; }
        self.pads.binary_search_by_key(&a, |p| p.0).ok().map(|i| self.pads[i].1)
    }

    /// Zone da cui si va e si torna (componenti fortemente connesse, Tarjan senza ricorsione).
    fn areas(&mut self) {
        let n = self.nodes.len();
        let (mut index, mut low, mut stack) = (vec![0u32; n], vec![0u32; n], vec![]);
        let (mut counter, mut area, mut best) = (0, 0, 0);
        for root in 0..n as u32 {
            if index[root as usize] != 0 || !self.nodes[root as usize].solid { continue; }
            let mut work: Vec<(u32, usize)> = vec![(root, 0)];
            while let Some(&mut (a, ref mut at)) = work.last_mut() {
                let ai = a as usize;
                if *at == 0 { counter += 1; (index[ai], low[ai]) = (counter, counter); stack.push(a); }
                let exit = self.exits(a).nth(*at);
                *at += 1;
                if let Some(b) = exit {
                    let bi = b as usize;
                    if index[bi] == 0 { work.push((b, 0)); }
                    else if self.nodes[bi].area == 0 { low[ai] = low[ai].min(index[bi]); }
                    continue;
                }
                work.pop();
                if let Some(&(parent, _)) = work.last() { low[parent as usize] = low[parent as usize].min(low[ai]); }
                if low[ai] == index[ai] {
                    area += 1;
                    let mut size = 0;
                    while let Some(b) = stack.pop() {
                        self.nodes[b as usize].area = area;
                        size += 1;
                        if b == a { break; }
                    }
                    if size > best { (best, self.main) = (size, area); }
                }
            }
        }
    }

    fn choose_spots(&mut self, spawns: &[Vec3], items: &[Vec3]) {
        let mut spots: Vec<u32> = spawns.iter().chain(items).filter_map(|p| self.nearest(*p)).collect();
        let tile = 12;
        for tz in 0..self.size.1 / tile + 1 {
            for tx in 0..self.size.0 / tile + 1 {
                let mut levels: Vec<(f32, u32)> = vec![]; // un punto aperto per piano
                for j in (tz * tile + 2..(tz * tile + tile).min(self.size.1)).step_by(3) {
                    for i in (tx * tile + 2..(tx * tile + tile).min(self.size.0)).step_by(3) {
                        for a in self.of((j * self.size.0 + i) as usize) {
                            let n = &self.nodes[a];
                            if n.solid && n.flags == 0 && !levels.iter().any(|l| (l.0 - n.pos.y).abs() < 60.0) { levels.push((n.pos.y, a as u32)); }
                        }
                    }
                }
                spots.extend(levels.into_iter().map(|l| l.1));
            }
        }
        self.spots = spots;
    }

    pub fn pos(&self, n: u32) -> Vec3 { self.nodes[n as usize].pos }
    pub fn same_area(&self, a: u32, b: u32) -> bool { self.nodes[a as usize].area == self.nodes[b as usize].area }
    pub fn in_main(&self, a: u32) -> bool { self.nodes[a as usize].area == self.main }
    #[cfg(test)]
    pub fn len(&self) -> usize { self.nodes.len() }

    /// Il punto e' su terreno largo, lontano dal vuoto.
    pub fn solid_ground(&self, p: Vec3) -> bool { self.nearest(p).is_some_and(|n| self.nodes[n as usize].flags & VOID == 0) }

    /// Sotto `p` non c'e' pavimento, nemmeno parecchio piu' in basso.
    pub fn over_void(&self, p: Vec3) -> bool { self.below(p + vec3(0.0, 20.0, 0.0)).is_none() }

    /// Il pavimento piu' alto sotto `p`, nella sua colonna.
    pub fn below(&self, p: Vec3) -> Option<u32> {
        self.of(self.column(p.x, p.z)?).rev().find(|&a| self.nodes[a].solid && self.nodes[a].pos.y <= p.y).map(|a| a as u32)
    }

    /// Punto calpestabile sotto o accanto a `p` (piedi).
    pub fn nearest(&self, p: Vec3) -> Option<u32> {
        let mut best: Option<(f32, u32)> = None;
        for ring in 0..3 {
            let r = ring as f32 * CELL;
            for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let Some(c) = self.column(p.x + dx as f32 * r, p.z + dz as f32 * r) else { continue };
                for a in self.of(c) {
                    let n = &self.nodes[a];
                    let up = n.pos.y - p.y;
                    if !n.solid || up > STEP + 4.0 || p.y > n.top + 1.0 { continue; }
                    let score = n.pos.with_y(0.0).distance(p.with_y(0.0)) + up.abs();
                    if best.is_none_or(|b| score < b.0) { best = Some((score, a as u32)); }
                }
                if ring == 0 { break; }
            }
            if best.is_some() { break; }
        }
        best.map(|b| b.1)
    }

    /// Si puo' camminare in linea retta da `from` a `to` senza muri, salti, cadute o vuoto?
    /// Ogni campione controlla le quattro celle attorno: nessun ostacolo puo' passare tra l'una e l'altra.
    pub fn straight(&self, from: Vec3, to: Vec3) -> bool {
        let flat = (to - from).with_y(0.0);
        let steps = (flat.length() / 8.0).ceil().max(1.0);
        let mut y = from.y;
        for s in 1..=steps as i32 {
            let p = from + flat * (s as f32 / steps);
            let (mut lowest, mut highest, mut roof) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY);
            for (dx, dz) in [(-8.0, -8.0), (7.9, -8.0), (-8.0, 7.9), (7.9, 7.9)] {
                let Some(c) = self.column(p.x + dx, p.z + dz) else { return false };
                let Some(n) = self.of(c).map(|a| &self.nodes[a]).find(|n| n.solid && (n.pos.y - y).abs() <= STEP + 1.0) else { return false };
                if n.flags & (VOID | PAD | TIGHT) != 0 { return false; }
                (lowest, highest, roof) = (lowest.min(n.pos.y), highest.max(n.pos.y), roof.min(n.top));
            }
            if roof < highest + 0.3 { return false; } // gradino sotto un soffitto basso: non ci si passa
            y = lowest.max(y - STEP);
        }
        (y - to.y).abs() < 2.0 * STEP
    }
}

/// Richiesta di percorso di un bot.
pub struct Ask { pub id: u32, pub from: Vec3, pub to: Vec3, pub jump: f32, pub pads: bool, pub avoid: Option<Vec3> }

#[derive(Default)]
struct Search { id: u32, from: u32, goal: u32, jump: f32, pads: bool, avoid: Option<Vec3>, spent: usize, heap: BinaryHeap<(Reverse<u32>, u32)> }

/// A* a rate, una ricerca alla volta per tutti i bot: la memoria e' condivisa e ogni tick costa poco.
#[derive(Default)]
pub struct Planner { queue: VecDeque<Ask>, now: Option<Search>, round: u32, stamp: Vec<u32>, cost: Vec<f32>, back: Vec<u32> }

impl Planner {
    pub fn ask(&mut self, ask: Ask) {
        self.queue.retain(|a| a.id != ask.id);
        if self.now.as_ref().is_some_and(|s| s.id == ask.id) { self.now = None; }
        self.queue.push_back(ask);
    }

    /// Avanza di al massimo `budget` punti. Ritorna il percorso trovato (vuoto = impossibile) e di chi e'.
    pub fn work(&mut self, nav: &Nav, budget: usize) -> Option<(u32, Vec<u32>)> {
        if self.now.is_none() {
            let ask = self.queue.pop_front()?;
            let (Some(from), Some(goal)) = (nav.nearest(ask.from), nav.nearest(ask.to)) else { return Some((ask.id, vec![])) };
            if self.stamp.len() != nav.nodes.len() {
                let n = nav.nodes.len();
                (self.stamp, self.cost, self.back, self.round) = (vec![0; n], vec![0.0; n], vec![NONE; n], 0);
            }
            self.round += 1;
            (self.stamp[from as usize], self.cost[from as usize], self.back[from as usize]) = (self.round, 0.0, NONE);
            let mut s = Search { id: ask.id, from, goal, jump: ask.jump, pads: ask.pads, avoid: ask.avoid, ..Default::default() };
            s.heap.push((Reverse(0), from));
            self.now = Some(s);
        }
        let s = self.now.as_mut()?;
        // mappe grandi (quelle private): strade piu' lunghe da cercare, nello stesso tempo
        let scale = (nav.nodes.len() / 60_000).clamp(1, 8);
        let (budget, limit) = (budget * scale, 60_000 * scale);
        let target = nav.pos(s.goal);
        let guess = |p: Vec3| p.distance(target) * 1.15;
        for _ in 0..budget {
            let top = s.heap.pop();
            s.spent += 1;
            let Some((Reverse(key), a)) = top.filter(|_| s.spent < limit) else {
                let id = s.id;
                self.now = None;
                return Some((id, vec![]));
            };
            if a == s.goal {
                let (id, mut path, mut at) = (s.id, vec![a], a);
                while at != s.from { at = self.back[at as usize]; path.push(at); }
                path.reverse();
                self.now = None;
                return Some((id, path));
            }
            let (here, so_far) = (nav.pos(a), self.cost[a as usize]);
            if key as f32 > (so_far + guess(here)) * 8.0 + 1.0 { continue; } // voce superata da una migliore
            let pad = nav.nodes[a as usize].flags & PAD != 0;
            for b in nav.exits(a) {
                let n = &nav.nodes[b as usize];
                let up = n.pos.y - here.y;
                if up > s.jump && !pad { continue; }
                if n.flags & PAD != 0 && !s.pads { continue; }
                let mut cost = n.pos.with_y(0.0).distance(here.with_y(0.0));
                if pad { cost = cost * 0.4 + 60.0; }
                else if up > STEP { cost += 50.0; }
                else if up < -STEP { cost += 20.0 - up * 0.1; }
                if n.flags & WALL != 0 { cost += 7.0; }
                if n.flags & EDGE != 0 { cost += 20.0; }
                if n.flags & VOID != 0 { cost += 30.0; }
                if s.avoid.is_some_and(|v| v.distance(n.pos) < 30.0) { cost += 300.0; }
                let total = so_far + cost;
                let k = b as usize;
                if self.stamp[k] == self.round && self.cost[k] <= total { continue; }
                (self.stamp[k], self.cost[k], self.back[k]) = (self.round, total, a);
                s.heap.push((Reverse(((total + guess(n.pos)) * 8.0) as u32), b));
            }
        }
        None
    }
}

/// Chi segue un percorso: punta al nodo piu' lontano raggiungibile in linea retta.
#[derive(Default)]
pub struct Walk { path: Vec<u32>, at: usize, carrot: usize, wait: u32, best: f32, stall: f32, 
    /// In volo da un booster: dove atterrare.
    land: Option<Vec3>,
    /// Dopo il punto mirato c'e' una caduta con una svolta: arrivarci piano.
    slow: bool }

pub enum Go { Done, Stuck, To { point: Vec3, jump: bool } }

impl Walk {
    pub fn new(path: Vec<u32>) -> Self { Walk { path, best: f32::INFINITY, ..Default::default() } }
    pub fn active(&self) -> bool { self.at < self.path.len() }
    pub fn stop(&mut self) { self.path.clear(); self.at = 0; }

    /// Il punto del percorso a circa `reach` unita' da qui: serve per guardare avanti.
    pub fn ahead(&self, nav: &Nav, from: Vec3, reach: f32) -> Option<Vec3> {
        let rest = self.path.get(self.at..)?;
        rest.iter().map(|&n| nav.pos(n)).find(|p| p.distance(from) > reach).or(rest.last().map(|&n| nav.pos(n)))
    }

    /// Lanciato da un booster e non ancora atterrato. Al lancio salta alla parte di percorso dopo il volo.
    pub fn flying(&mut self, nav: &Nav, body: &Player) -> bool {
        if body.on_ground { self.land = None; }
        else if self.land.is_none() && body.vel.y > 560.0 {
            self.land = nav.nearest(body.pos).and_then(|n| nav.exits_by_pad(n)).map(|n| nav.pos(n));
            if self.active() && self.land.is_some() {
                let next = (self.at..self.path.len()).take(60).find(|&k| self.pad(nav, k)).map_or(self.path.len(), |k| k + 1);
                (self.at, self.carrot, self.wait, self.best, self.stall) = (next, next, 0, f32::INFINITY, 0.0);
            }
        }
        self.land.is_some()
    }

    /// Direzione da tenere verso `point`: in volo da un booster corregge la velocita' per atterrare li'.
    pub fn steer(&self, body: &Player, point: Vec3, gravity: f32) -> Vec3 {
        let way = (point - body.pos).with_y(0.0);
        let vel = body.vel.with_y(0.0);
        if self.land.is_some() && !body.on_ground {
            let up = body.vel.y;
            let time = (up + (up * up + 2.0 * gravity * (body.pos.y - point.y)).max(0.0).sqrt()) / gravity;
            let fix = way / time.max(TICK) - vel;
            return if fix.length() > 12.0 { fix.normalize() } else { Vec3::ZERO };
        }
        let dir = way.normalize_or_zero();
        let near = way.length();
        // in aria e vicino al punto, o prima di una svolta su un bordo: misura la velocita'
        if (!body.on_ground && near < 50.0 && body.vel.y < 0.0 && body.pos.y > point.y - 2.0) || (self.slow && near < 80.0 && vel.length() > 60.0) {
            let fix = way * 5.0 + dir * if body.on_ground { 40.0 } else { 0.0 } - vel;
            return if fix.length() > 12.0 { fix.normalize() } else { Vec3::ZERO };
        }
        // troppo veloce (atterraggi, esplosioni): prima frena
        if body.on_ground && vel.length() > 340.0 && vel.normalize().dot(dir) < 0.95 { (dir * 320.0 - vel).normalize_or_zero() } else { dir }
    }

    /// Prossimo punto a cui sta puntando.
    pub fn next(&self, nav: &Nav) -> Option<Vec3> { self.path.get(self.carrot.max(self.at)).map(|&n| nav.pos(n)) }

    fn climb(&self, nav: &Nav, k: usize) -> f32 { if k == 0 || k >= self.path.len() { 0.0 } else { nav.pos(self.path[k]).y - nav.pos(self.path[k - 1]).y } }
    fn pad(&self, nav: &Nav, k: usize) -> bool { nav.nodes[self.path[k] as usize].flags & PAD != 0 }

    pub fn follow(&mut self, nav: &Nav, body: &Player) -> Go {
        let pos = body.pos;
        let flat = |p: Vec3| (p - pos).with_y(0.0).length();
        if self.flying(nav, body) { return Go::To { point: self.land.unwrap_or(pos), jump: false }; }
        // arrivato al punto mirato (o gia' oltre): avanti
        while self.active() {
            let k = self.carrot.max(self.at).min(self.path.len() - 1);
            let p = nav.pos(self.path[k]);
            let near = if self.pad(nav, k) { -1.0 } else if k + 1 == self.path.len() { 20.0 } else if self.climb(nav, k + 1) > STEP { 9.0 } else { 14.0 };
            // prima di un salto bisogna essere davvero all'altezza giusta
            let level = if self.climb(nav, k + 1) > STEP { 4.0 } else { 30.0 };
            if flat(p) < near && (p.y - pos.y).abs() < level && body.on_ground {
                (self.at, self.carrot, self.wait, self.best, self.stall) = (k + 1, k + 1, 0, f32::INFINITY, 0.0);
            } else { break; }
        }
        if !self.active() { return Go::Done; }
        if self.wait == 0 && body.on_ground {
            self.wait = 6;
            self.carrot = self.carrot.max(self.at);
            let before = self.carrot;
            let mut misses = 0;
            for k in self.carrot + 1..self.path.len().min(self.carrot + 45) {
                if self.climb(nav, k) > STEP || self.climb(nav, k) < -STEP || self.pad(nav, k - 1) { break; }
                if nav.straight(pos, nav.pos(self.path[k])) { self.carrot = k; misses = 0; } else { misses += 1; if misses > 3 { break; } }
            }
            // punto piu' lontano: i progressi si misurano da qui, o sembrerebbe fermo
            if self.carrot != before { self.best = flat(nav.pos(self.path[self.carrot.min(self.path.len() - 1)])); }
        }
        self.wait = self.wait.saturating_sub(1);
        let k = self.carrot.max(self.at);
        let point = nav.pos(self.path[k]);
        let left = flat(point);
        // fermo: il punto non si avvicina
        if left < self.best - 6.0 { (self.best, self.stall) = (left, 0.0); } else if body.on_ground { self.stall += TICK; } else { self.stall += TICK * 0.3; }
        let lost = body.on_ground && point.y - pos.y > JUMP + 8.0 && left < 24.0;
        if self.stall > 1.8 || lost { return Go::Stuck; }
        let up = self.climb(nav, k);
        self.slow = self.climb(nav, k + 1) < -STEP && {
            let turn = (nav.pos(self.path[k + 1]) - point).with_y(0.0).normalize_or_zero();
            turn.dot((point - pos).with_y(0.0).normalize_or_zero()) < 0.8
        };
        let mut jump = body.on_ground && self.stall > 0.8;
        if up > STEP { jump |= body.on_ground && point.y - pos.y > STEP; }
        else if self.path.get(k + 1).is_some() && self.climb(nav, k + 1) > 34.0 && body.on_ground {
            // gradone alto: si stacca in corsa, cosi' lo slancio porta sopra
            let to = nav.pos(self.path[k + 1]);
            let speed = body.vel.with_y(0.0).length();
            let rise = (270.0 - (72900.0 - 1600.0 * (to.y - pos.y).clamp(0.0, 45.0)).max(0.0).sqrt()) / 800.0;
            let way = (to - pos).with_y(0.0);
            if speed > 180.0 && way.length() < speed * rise + 26.0 && body.vel.with_y(0.0).normalize_or_zero().dot(way.normalize_or_zero()) > 0.97 {
                (self.at, self.carrot, self.best, self.stall) = (k + 1, k + 1, f32::INFINITY, 0.0);
                return Go::To { point: to, jump: true };
            }
        }
        Go::To { point, jump }
    }
}

/// La griglia della mappa corrente: si costruisce in un thread la prima volta che serve a un bot.
#[derive(Default)]
pub enum Slot { #[default] Empty, Building(mpsc::Receiver<Nav>), Ready(Arc<Nav>), Failed }

impl Slot {
    pub fn get(&mut self, map: &[Brush], pads: &[(Vec3, Vec3)], spawns: &[Vec3], items: &[Vec3]) -> Option<Arc<Nav>> {
        if let Slot::Empty = self {
            let solids: Vec<Brush> = map.iter().map(|b| Brush { planes: b.planes.clone(), mesh: vec![], soup: b.soup.clone(), ..*b }).collect();
            let (pads, spawns, items) = (pads.to_vec(), spawns.to_vec(), items.to_vec());
            let (send, receive) = mpsc::channel();
            std::thread::spawn(move || { let _ = send.send(Nav::build(&solids, &pads, &spawns, &items)); });
            *self = Slot::Building(receive);
        }
        if let Slot::Building(receive) = self {
            // nelle prove si aspetta, cosi' il risultato non dipende dalla macchina
            let done = if cfg!(test) { receive.recv().map_err(|_| mpsc::TryRecvError::Disconnected) } else { receive.try_recv() };
            match done {
                Ok(nav) => *self = Slot::Ready(Arc::new(nav)),
                Err(mpsc::TryRecvError::Disconnected) => *self = Slot::Failed,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Slot::Ready(nav) = self { Some(nav.clone()) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(text: &str) -> (Nav, Vec<Brush>, Vec<Vec3>, Vec<(Vec3, Vec3)>) {
        let (map, spawns, pads) = crate::maps::parse(text);
        let items: Vec<Vec3> = crate::maps::scene(text).items.iter().map(|i| i.1).collect();
        (Nav::build(&map, &pads, &spawns, &items), map, spawns, pads)
    }

    /// Un corpo solo va da `from` a `to`: secondi impiegati, o dove si e' fermato.
    fn travel(nav: &Nav, map: &[Brush], pads: &[(Vec3, Vec3)], from: Vec3, to: Vec3) -> Result<f32, Vec3> {
        let mut plan = Planner::default();
        let mut p = Player { pos: from, ..Default::default() };
        let (mut walk, mut avoid, mut asked) = (Walk::default(), None, false);
        for t in 0..(60.0 / TICK) as usize {
            if p.pos.y < -450.0 { return Err(p.pos); }
            if let Some((_, path)) = plan.work(nav, 2000) {
                if path.is_empty() { return Err(p.pos); }
                (walk, asked) = (Walk::new(path), false);
            }
            let mut input = crate::physics::Input::default();
            match walk.follow(nav, &p) {
                Go::To { point, jump } => {
                    let d = walk.steer(&p, point, 800.0);
                    (input.forward, input.yaw, input.wheel_jump) = (d.length(), d.z.atan2(d.x), jump);
                }
                Go::Done if p.pos.distance(to) < 60.0 => return Ok(t as f32 * TICK),
                state => {
                    if matches!(state, Go::Stuck) { avoid = Some(p.pos); }
                    walk.stop();
                    if !asked && p.on_ground { plan.ask(Ask { id: 0, from: p.pos, to, jump: JUMP, pads: true, avoid }); asked = true; }
                }
            }
            if std::env::var("DBG").is_ok() && t % 24 == 0 { println!("{t} pos {} vel {} terra {} at {}/{} punta {:?} fermo {}", p.pos / 32.0, p.vel, p.on_ground, walk.at, walk.path.len(), walk.next(nav).map(|p| p / 32.0), walk.stall); }
            p.tick(&input, map);
            crate::game::apply_pads(pads, &mut p);
        }
        Err(p.pos)
    }

    /// VIA="x y z gradi" (metri): un corpo che va dritto, passo per passo.
    #[test]
    #[ignore]
    fn passo_per_passo() {
        let stem = std::env::var("MAPPA").unwrap();
        let (map, ..) = crate::maps::parse(&crate::maps::load(&stem).unwrap());
        for way in std::env::var("VIA").unwrap().split(',') {
            let v: Vec<f32> = way.split_whitespace().map(|x| x.parse().unwrap()).collect();
            let mut p = Player { pos: vec3(v[0], v[1], v[2]) * 32.0 + vec3(0.0, 4.0, 0.0), tactical: true, ..Default::default() };
            println!("-- {way}");
            for t in 0..100 {
                let old = p.pos;
                p.tick(&crate::physics::Input { forward: 1.0, yaw: v[3].to_radians(), ..Default::default() }, &map);
                let d = p.pos - old;
                if t % 3 == 0 || std::env::var("TUTTI").is_ok() { println!("{t:3} {:.2} {:.2} {:.2} passo {:.2} su {:.2} vel {:.0} terra {} pav {:.2}", p.pos.x / 32.0, p.pos.y / 32.0, p.pos.z / 32.0, d.with_y(0.0).length(), d.y, p.vel, p.on_ground, p.floor); }
            }
        }
    }

    fn look2(yaw: f32) -> Vec3 { vec3(yaw.cos(), 0.0, yaw.sin()) }

    /// Con QUACHER_PRIVATE=<cartella>: percorsi a caso, velocita' in piano e in pendenza, punti dove ci si impunta.
    #[test]
    #[ignore]
    fn si_cammina_bene_nelle_mappe_private() {
        for stem in crate::privata::stems() {
            let (nav, map, _, _) = build(&crate::maps::load(&stem).unwrap());
            let spots: Vec<Vec3> = nav.spots.iter().filter(|n| nav.in_main(**n)).map(|n| nav.pos(*n)).collect();
            // in linea retta, come fa una persona: da ogni punto in pendenza verso otto direzioni
            {
                let (mut good, mut bad) = (0, std::collections::BTreeMap::<[i32; 3], (usize, String)>::new());
                for (i, n) in nav.nodes.iter().enumerate().step_by(5) {
                    if n.area != nav.main || !n.solid || n.flags & TIGHT != 0 { continue; }
                    let mut p = Player { pos: n.pos + vec3(0.0, 0.5, 0.0), tactical: true, ..Default::default() };
                    let yaw = (i % 8) as f32 * 0.785;
                    let mut last = p.pos;
                    for t in 0..90 {
                        p.tick(&crate::physics::Input { forward: 1.0, yaw, ..Default::default() }, &map);
                        if t % 9 != 8 { continue; }
                        let (d, up) = ((p.pos - last).with_y(0.0).length() / (9.0 * TICK) / crate::physics::TACTICAL_SPEED, p.pos.y - last.y);
                        last = p.pos;
                        if t < 30 || up.abs() < 4.0 || up.abs() > 40.0 { continue; }
                        // strada libera davanti anche dopo?
                        if d > 0.9 { good += 1; } else if nav.nearest(p.pos + look2(yaw) * 40.0).is_some_and(|m| nav.nodes[m as usize].area == nav.main && (nav.pos(m).y - p.pos.y).abs() < 60.0 && nav.straight(p.pos, nav.pos(m))) {
                            let e = bad.entry((p.pos / 48.0).round().as_ivec3().to_array()).or_insert((0, format!("{:.1} {:.1} {:.1} yaw {:.0} velocita' {:.0}% dislivello {:.0} pavimento {:.2} terra {} vel {:.0}", p.pos.x / 32.0, p.pos.y / 32.0, p.pos.z / 32.0, yaw.to_degrees(), d * 100.0, up, p.floor, p.on_ground, p.vel)));
                            e.0 += 1;
                        }
                    }
                }
                let n: usize = bad.values().map(|b| b.0).sum();
                println!("{stem} dritto in pendenza: bene {good}, lento {n}");
                let mut l: Vec<_> = bad.into_values().collect();
                l.sort_by_key(|b| std::cmp::Reverse(b.0));
                for b in l.iter().take(14) { println!("   lento x{} {}", b.0, b.1); }
            }
            for tactical in [true, false] {
                if std::env::var("SOLO").is_ok() { break; }
                let top = if tactical { crate::physics::TACTICAL_SPEED } else { 320.0 };
                let mut sum = [[0.0f32; 2]; 3]; // salita, piano, discesa: strada e tempo
                let mut air = [0.0f32; 3];
                let mut slow: std::collections::BTreeMap<[i32; 3], (f32, Vec3, String)> = Default::default();
                let (mut done, mut lost) = (0, vec![]);
                for r in 0..160usize {
                    let (from, to) = (spots[r * 7919 % spots.len()], spots[(r * 104_729 + 31) % spots.len()]);
                    let mut plan = Planner::default();
                    let mut p = Player { pos: from + vec3(0.0, 1.0, 0.0), tactical, ..Default::default() };
                    plan.ask(Ask { id: 0, from, to, jump: JUMP, pads: true, avoid: None });
                    let path = loop { if let Some((_, path)) = plan.work(&nav, 50_000) { break path; } };
                    if path.is_empty() { continue; }
                    let (mut walk, mut old) = (Walk::new(path), p.pos);
                    let mut ok = false;
                    for t in 0..(60.0 / TICK) as usize {
                        let mut input = crate::physics::Input::default();
                        match walk.follow(&nav, &p) {
                            Go::To { point, jump } => { let d = walk.steer(&p, point, 800.0); (input.forward, input.yaw, input.wheel_jump) = (d.length(), d.z.atan2(d.x), jump); }
                            Go::Done => { ok = true; break; }
                            Go::Stuck => break,
                        }
                        p.tick(&input, &map);
                        if t % 18 == 17 {
                            let (d, up) = ((p.pos - old).with_y(0.0).length(), p.pos.y - old.y);
                            old = p.pos;
                            if t < 40 || walk.slow { continue; }
                            let k = if up > 5.0 { 0 } else if up < -5.0 { 2 } else { 1 };
                            (sum[k][0], sum[k][1]) = (sum[k][0] + d, sum[k][1] + 18.0 * TICK);
                            if !p.on_ground { air[k] += 18.0 * TICK; }
                            if d < top * 18.0 * TICK * 0.55 && k != 1 {
                                let (_, n) = crate::physics::trace(p.pos + vec3(0.0, 29.0, 0.0), p.pos - vec3(0.0, 10.0, 0.0), EXT, &map);
                                let e = slow.entry((p.pos / 64.0).round().as_ivec3().to_array()).or_insert((0.0, p.pos / 32.0, format!("{} n.y {:.2} terra {}", ["su", "piano", "giu"][k], n.y, p.on_ground)));
                                e.0 += 0.25;
                            }
                        }
                    }
                    if ok { done += 1; } else { lost.push(p.pos / 32.0); if lost.len() < 12 && std::env::var("DBG").is_ok() { let k = walk.at; println!("  perso: piedi {:.2} vel {:.0} terra {} pavimento {:.2} punto {}/{} stallo {:.1} carota {} passi {:?} punto {:?}", p.pos / 32.0, p.vel, p.on_ground, p.floor, k, walk.path.len(), walk.stall, walk.carrot, (k..(k + 6).min(walk.path.len())).map(|k| (walk.climb(&nav, k) as i32, nav.nodes[walk.path[k] as usize].flags)).collect::<Vec<_>>(), walk.next(&nav).map(|q| (q - p.pos).to_array().map(|v| v as i32))); } }
                }
                let v = |k: usize| (sum[k][0] / sum[k][1].max(0.01) / top * 100.0) as i32;
                println!("{stem} {}: arrivati {done}, persi {}; velocita' salita {}% piano {}% discesa {}%; in aria {:.0}% {:.0}% {:.0}%", if tactical { "CQB" } else { "arena" }, lost.len(), v(0), v(1), v(2), air[0] / sum[0][1] * 100.0, air[1] / sum[1][1] * 100.0, air[2] / sum[2][1] * 100.0);
                let mut l: Vec<_> = slow.into_values().collect();
                l.sort_by(|a, b| b.0.total_cmp(&a.0));
                for (t, p, what) in l.iter().take(8) { println!("   lento {t:.1}s a {:.1} {:.1} {:.1} {what}", p.x, p.y, p.z); }
                for p in lost.iter().take(6) { println!("   perso a {:.1} {:.1} {:.1}", p.x, p.y, p.z); }
            }
        }
    }

    #[test]
    fn da_ogni_spawn_si_arriva_agli_altri() {
        let mut bad = vec![];
        for (name, text) in crate::maps::all().iter().filter(|m| crate::maps::category(&m.0) != "Surf") {
            let clock = std::time::Instant::now();
            let (nav, map, spawns, pads) = build(text);
            let built = clock.elapsed().as_millis();
            let sealed = spawns.iter().filter(|s| !nav.nearest(**s).is_some_and(|n| nav.in_main(n))).count();
            let goods: Vec<Vec3> = crate::maps::scene(text).items.iter().map(|i| i.1).collect();
            let items: Vec<Vec3> = goods.iter().copied().filter(|p| !nav.nearest(*p).is_some_and(|n| nav.in_main(n))).map(|p| p / 32.0).collect();
            let (mut slow, mut lost) = (0.0f32, 0);
            for i in 0..spawns.len() {
                for hop in [1, spawns.len() / 2] {
                    let to = spawns[(i + hop) % spawns.len()];
                    match travel(&nav, &map, &pads, spawns[i], to) {
                        Ok(t) => slow = slow.max(t),
                        Err(p) => { lost += 1; println!("  {name}: da {} a {} perso in {}", spawns[i] / 32.0, to / 32.0, p / 32.0); }
                    }
                }
            }
            // e a ogni oggetto da raccogliere
            for (i, to) in goods.iter().enumerate() {
                if let Err(p) = travel(&nav, &map, &pads, spawns[i % spawns.len()], *to) { lost += 1; println!("  {name}: oggetto {} perso in {}", *to / 32.0, p / 32.0); }
            }
            println!("{name:28} {built:4} ms {:6} punti {:3} luoghi, spawn isolati {sealed}, oggetti isolati {items:?}, piu' lento {slow:.1} s, persi {lost}", nav.len(), nav.spots.len());
            if sealed + items.len() + lost > 0 || slow > 40.0 { bad.push(name.clone()); }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    #[ignore]
    fn guarda() {
        let v: Vec<f32> = std::env::var("QUI").unwrap().split(',').map(|v| v.parse().unwrap()).collect();
        let name = std::env::var("MAPPA").unwrap();
        let (_, text) = crate::maps::all().into_iter().find(|m| m.0.starts_with(&name)).unwrap();
        let (nav, ..) = build(&text);
        let p = vec3(v[0], v[1], v[2]) * 32.0;
        println!("vicino: {:?}", nav.nearest(p).map(|n| (nav.pos(n) / 32.0, nav.nodes[n as usize].top / 32.0, nav.nodes[n as usize].area, nav.main, nav.next[n as usize].map(|b| if b == NONE { Vec3::ZERO } else { nav.pos(b) / 32.0 }))));
        for dz in -6..=6 {
            let row: Vec<String> = (-7..=7).map(|dx| {
                let c = nav.column(p.x + dx as f32 * 16.0, p.z + dz as f32 * 16.0).unwrap();
                nav.of(c).map(|a| nav.nodes[a]).filter(|n| (n.pos.y - p.y).abs() < 70.0).map(|n| format!("{}{:.0}^{:.0}", if n.solid { "" } else { "x" }, n.pos.y - p.y, (n.top - p.y).min(999.0))).collect::<Vec<_>>().join("/")
            }).collect();
            println!("{:6.1} {}", (p.z + dz as f32 * 16.0) / 32.0, row.iter().map(|r| format!("{r:>16}")).collect::<String>());
        }
    }

    #[test]
    fn mappe_vuote_o_enormi_non_bloccano() {
        let piled = format!("v{};s 0 0", ";b -100 0 -100 200 1 200".repeat(690));
        for text in [piled.as_str(), "v;b 0 0 0 0 0 0", "v;s 0 0", "v;b -100 0 -100 200 1 200;s 0 0"] {
            let clock = std::time::Instant::now();
            let (nav, ..) = build(text);
            println!("{} punti in {} ms", nav.len(), clock.elapsed().as_millis());
            assert!(clock.elapsed().as_secs_f32() < 15.0);
        }
    }
}
