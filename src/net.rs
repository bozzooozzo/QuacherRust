//! UDP. Il movimento è calcolato da ogni client (nessun lag sui comandi);
//! il server decide colpi, vita, punteggi e rinascite.
use crate::game::{Actor, Event, Shot, World};
use macroquad::math::vec3;
use std::net::{SocketAddr, UdpSocket};
use std::time::Instant;

pub const PORT: u16 = 27500;
const MAGIC: f32 = 1234.0;

/// STUN: chiede a un server pubblico con quale indirizzo ci vede internet.
/// Serve a "bucare" il NAT: i due giocatori si scambiano i codici.
#[derive(Default)]
pub struct Nat {
    stun: Option<SocketAddr>,
    asked: Option<Instant>,
    pub code: String,
}

const COOKIE: [u8; 4] = [0x21, 0x12, 0xA4, 0x42];

impl Nat {
    fn new() -> Self {
        let stun = std::net::ToSocketAddrs::to_socket_addrs("stun.l.google.com:19302").ok().and_then(|mut a| a.find(SocketAddr::is_ipv4));
        Nat { stun, ..Default::default() }
    }
    /// Ripetuta ogni 10 secondi: tiene anche aperto il passaggio nel router.
    fn ask(&mut self, s: &UdpSocket) {
        let wait = if self.code.is_empty() { 1 } else { 10 };
        if let Some(to) = self.stun.filter(|_| self.asked.map_or(true, |t| t.elapsed().as_secs() >= wait)) {
            let mut q = vec![0, 1, 0, 0];
            q.extend(COOKIE);
            q.extend(*b"quakelike123");
            let _ = s.send_to(&q, to);
            self.asked = Some(Instant::now());
        }
    }
    /// true se il pacchetto era la risposta STUN.
    fn reply(&mut self, p: &[u8]) -> bool {
        if p.len() < 20 || p[0] != 1 || p[1] != 1 || p[4..8] != COOKIE {
            return false;
        }
        let mut i = 20;
        while i + 4 <= p.len() {
            let len = u16::from_be_bytes([p[i + 2], p[i + 3]]) as usize;
            if p[i..i + 2] == [0, 0x20] && len >= 8 && i + 12 <= p.len() {
                let port = u16::from_be_bytes([p[i + 6] ^ COOKIE[0], p[i + 7] ^ COOKIE[1]]);
                let ip: Vec<String> = (0..4).map(|k| (p[i + 8 + k] ^ COOKIE[k]).to_string()).collect();
                self.code = format!("{}:{port}", ip.join("."));
            }
            i += 4 + len.div_ceil(4) * 4;
        }
        true
    }
}

fn pack(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_le_bytes()).collect()
}

fn recv(s: &UdpSocket, nat: &mut Nat, drafts: &mut Vec<(SocketAddr, String)>) -> Option<(Vec<f32>, SocketAddr)> {
    let mut buf = [0u8; 16000];
    loop {
        let (n, from) = s.recv_from(&mut buf).ok()?;
        if nat.reply(&buf[..n]) { continue; }
        if buf[..n].starts_with(b"MAPDRAFT!") {
            drafts.push((from, String::from_utf8_lossy(&buf[9..n]).into_owned()));
            continue;
        }
        if buf[..n].starts_with(b"PLAYERNAME!") && n > 15 {
            drafts.push((from, format!("\\0NAME:{}", String::from_utf8_lossy(&buf[15..n]))));
            continue;
        }
        let v: Vec<f32> = buf[..n].chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        if v.first() == Some(&MAGIC) && v.iter().all(|f| f.is_finite()) {
            return Some((v, from));
        }
    }
}

pub struct Server {
    socket: UdpSocket,
    clients: Vec<(SocketAddr, u32, Instant)>,
    pub nat: Nat,
    pub friends: Vec<SocketAddr>,
    pub names: std::collections::HashMap<u32, String>,
    pub votes: std::collections::HashMap<u32, usize>,
    pub fill_bots: bool,
    pub draft_mode: bool,
    draft_submissions: std::collections::HashMap<u32, String>,
    draft_order: Vec<String>,
    draft_index: usize,
    draft_ready: bool,
    draft_end: Option<Instant>,
    frame: u32,
}

impl Server {
    pub fn new() -> std::io::Result<Self> {
        let socket = UdpSocket::bind(("0.0.0.0", PORT))?;
        socket.set_nonblocking(true)?;
        Ok(Server { socket, clients: vec![], nat: Nat::new(), friends: vec![], names: Default::default(), votes: Default::default(), fill_bots: true, draft_mode: false, draft_submissions: Default::default(), draft_order: vec![], draft_index: 0, draft_ready: false, draft_end: None, frame: 0 })
    }

    pub fn receive(&mut self, w: &mut World) {
        let mut incoming_drafts = Vec::new();
        while let Some((v, from)) = recv(&self.socket, &mut self.nat, &mut incoming_drafts) {
            if v.len() != 10 {
                continue;
            }
            let known = self.clients.iter_mut().find(|c| c.0 == from).map(|c| {
                c.2 = Instant::now();
                c.1
            });
            let id = match known {
                Some(id) => id,
                // entra solo chi ha il codice (annunciato nella stanza) o è nella stessa rete
                None if self.clients.len() < 7 && (self.friends.iter().any(|f| f.ip() == from.ip())
                    || matches!(from.ip(), std::net::IpAddr::V4(ip) if ip.is_private() || ip.is_loopback())) => {
                    let id = w.add(false);
                    if self.clients.is_empty() {
                        // primo amico: la partita ricomincia con il conto alla rovescia
                        w.start = 3.0;
                        w.actors.iter_mut().for_each(|a| a.frags = 0);
                    }
                    self.clients.push((from, id, Instant::now()));
                    id
                }
                None => continue,
            };
            if v[9] >= 1.0 {
                self.votes.insert(id, v[9] as usize - 1);
            }
            if let Some(a) = w.actors.iter_mut().find(|a| a.id == id) {
                if v[1] as u32 == a.spawn {
                    a.body.pos = vec3(v[2], v[3], v[4]);
                    a.yaw = v[5];
                    a.pitch = v[6];
                    a.fire = v[7] as u8 & 1 != 0;
                    a.alt = v[7] as u8 & 2 != 0;
                    a.weapon = (v[8].max(0.0) as usize).min(8);
                }
            }
        }
        let votes = &mut self.votes;
        self.clients.retain(|c| {
            let alive = c.2.elapsed().as_secs() < 5;
            if !alive {
                w.actors.retain(|a| a.id != c.1);
                votes.remove(&c.1);
            }
            alive
        });
        for (from, payload) in incoming_drafts {
            if let Some((_, id, _)) = self.clients.iter().find(|c| c.0 == from) {
                if let Some(name) = payload.strip_prefix("\\0NAME:") {
                    let clean: String = name.chars().filter(|c| !c.is_control()).take(20).collect();
                    if !clean.trim().is_empty() { self.names.insert(*id, clean); }
                } else if !payload.trim().is_empty() {
                    self.draft_submissions.insert(*id, payload);
                }
            }
        }
        let active: std::collections::HashSet<u32> = self.clients.iter().map(|c| c.1).collect();
        self.draft_submissions.retain(|id, _| *id == 0 || active.contains(id));
        self.names.retain(|id, _| *id == 0 || active.contains(id));
        // In modalità Map Draft ogni partecipante invia la propria Custom 1.
        // Si attende la fine del countdown per raccogliere le mappe di chi è entrato.
        if self.draft_mode && !self.draft_ready && w.start <= 0.0 {
            let all_submitted = self.clients.iter().all(|c| self.draft_submissions.contains_key(&c.1));
            if !all_submitted { w.start = 0.1; }
            else {
            let mut maps: Vec<String> = self.draft_submissions.values().filter(|m| !m.trim().is_empty()).cloned().collect();
            if maps.is_empty() { maps.push(w.text.clone()); }
            for i in (1..maps.len()).rev() {
                let j = macroquad::rand::gen_range(0, i + 1);
                maps.swap(i, j);
            }
            self.draft_order = maps;
            self.draft_index = 0;
            self.draft_ready = true;
            w.actors.iter_mut().for_each(|a| a.frags = 0);
            let first = self.draft_order[0].clone();
            w.load(&first);
            }
        }
        if self.draft_mode && self.draft_ready && w.over() {
            let since = self.draft_end.get_or_insert_with(Instant::now);
            if since.elapsed().as_secs_f32() >= 5.0 {
                self.draft_index += 1;
                self.draft_end = None;
                w.actors.iter_mut().for_each(|a| a.frags = 0);
                if let Some(next) = self.draft_order.get(self.draft_index).cloned() {
                    w.load(&next);
                } else {
                    self.draft_mode = false;
                    let current = w.text.clone();
                    w.load(&current);
                }
            }
        } else if !w.over() {
            self.draft_end = None;
        }
        // Riempie automaticamente i posti liberi con bot, fino a quattro partecipanti.
        if self.fill_bots {
            let desired = 4usize.saturating_sub(self.clients.len() + 1);
            let current = w.actors.iter().filter(|a| a.bot).count();
            if current < desired {
                for _ in 0..(desired - current) { w.add(true); }
            } else if current > desired {
                let mut remove = current - desired;
                w.actors.retain(|a| {
                    if a.bot && remove > 0 { remove -= 1; false } else { true }
                });
            }
        }
    }

    pub fn set_host_name(&mut self, name: &str) {
        let clean: String = name.chars().filter(|c| !c.is_control()).take(20).collect();
        if !clean.trim().is_empty() { self.names.insert(0, clean); }
    }

    pub fn set_host_draft(&mut self, map: &str) {
        if !map.trim().is_empty() { self.draft_submissions.insert(0, map.to_string()); }
    }

    /// Mappa scelta dalla maggioranza dei giocatori umani, se c'è.
    pub fn winner(&mut self) -> Option<usize> {
        let humans = self.clients.len() + 1;
        let win = self.votes.values().copied().find(|m| self.votes.values().filter(|v| *v == m).count() * 2 > humans)?;
        self.votes.clear();
        Some(win)
    }

    pub fn send(&mut self, w: &World) {
        self.frame += 1;
        self.nat.ask(&self.socket);
        if self.frame % 36 == 0 {
            // Pacchetti verso gli amici non ancora entrati: aprono il passaggio.
            for f in self.friends.iter().filter(|f| !self.clients.iter().any(|c| c.0 == **f)) {
                let _ = self.socket.send_to(b"PUNCH", f);
            }
        }
        if self.frame % 36 == 0 {
            let mut p = b"MAP!".to_vec();
            p.extend(w.text.bytes());
            for c in &self.clients {
                let _ = self.socket.send_to(&p, c.0);
            }
        }
        if self.frame % 36 == 0 {
            for &(addr, _, _) in &self.clients {
                for (id, name) in &self.names {
                    let mut packet = b"PLAYERNAME!".to_vec();
                    packet.extend(id.to_le_bytes());
                    packet.extend(name.as_bytes());
                    let _ = self.socket.send_to(&packet, addr);
                }
            }
        }
        for &(addr, id, _) in &self.clients {
            let mut v = vec![MAGIC, id as f32, w.actors.len() as f32, w.shots.len().min(64) as f32, w.start, w.limit as f32, w.time_left, w.items.iter().enumerate().map(|(i, x)| ((x.wait > 0.0) as u32) << i).sum::<u32>() as f32];
            for a in &w.actors {
                let (p, k) = (a.body.pos, a.kick);
                v.extend([a.id as f32, p.x, p.y, p.z, a.yaw, a.pitch, a.hp as f32, a.frags as f32, a.spawn as f32, a.flash, a.weapon as f32, k.x, k.y, k.z, a.shield as u8 as f32, a.armor as f32]);
                v.extend(a.ammo.map(|n| n as f32));
                v.extend([a.kills as f32, a.deaths as f32, a.headshots as f32, a.shots_fired as f32]);
            }
            for s in w.shots.iter().take(64) {
                v.extend([s.kind as f32, s.pos.x, s.pos.y, s.pos.z, s.vel.x, s.vel.y, s.vel.z]);
            }
            for e in &w.events {
                v.extend([e.seq as f32, e.kind as f32, e.by as f32, e.on as f32, e.pos.x, e.pos.y, e.pos.z]);
            }
            let _ = self.socket.send_to(&pack(&v), addr);
        }
    }
}

pub struct Client {
    socket: UdpSocket,
    server: SocketAddr,
    pub nat: Nat,
    pub last: Instant,
    pub id: u32,
    pub spawn: u32,
    pub vote: f32,
    pub ping_ms: u32,
    pub names: std::collections::HashMap<u32, String>,
    name_sent: Instant,
    ping_mark: Instant,
    ping_waiting: bool,
}

impl Client {
    pub fn new(ip: &str) -> std::io::Result<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        // Accetta "indirizzo" oppure "indirizzo:porta" (utile con i tunnel).
        let ip = ip.trim();
        let (host, port) = match ip.rsplit_once(':') {
            Some((h, p)) => (h, p.parse().map_err(|_| std::io::Error::other("porta non valida"))?),
            None => (ip, PORT),
        };
        let addr = std::net::ToSocketAddrs::to_socket_addrs(&(host, port))?
            .find(SocketAddr::is_ipv4)
            .ok_or_else(|| std::io::Error::other("indirizzo IPv4 non trovato"))?;
        socket.set_nonblocking(true)?;
        Ok(Client { socket, server: addr, nat: Nat::new(), last: Instant::now(), id: u32::MAX, spawn: 0, vote: 0.0, ping_ms: 0, names: Default::default(), name_sent: Instant::now() - std::time::Duration::from_secs(2), ping_mark: Instant::now(), ping_waiting: false })
    }

    pub fn connect(&mut self, addr: SocketAddr) {
        self.server = addr;
    }

    pub fn send_map_submission(&self, map: &str) {
        if map.len() > 15000 { return; }
        let mut packet = b"MAPDRAFT!".to_vec();
        packet.extend(map.as_bytes());
        for _ in 0..3 { let _ = self.socket.send_to(&packet, self.server); }
    }

    pub fn send_name(&mut self, name: &str) {
        if self.name_sent.elapsed().as_secs_f32() >= 1.0 {
            let clean: String = name.chars().filter(|c| !c.is_control()).take(20).collect();
            let mut packet = b"PLAYERNAME!".to_vec();
            packet.extend(self.id.to_le_bytes());
            packet.extend(clean.as_bytes());
            let _ = self.socket.send_to(&packet, self.server);
            self.name_sent = Instant::now();
        }
    }

    pub fn send(&mut self, a: Option<&Actor>, fire: bool) {
        self.nat.ask(&self.socket);
        if self.ping_mark.elapsed().as_millis() >= 1000 { self.ping_mark = Instant::now(); self.ping_waiting = true; }
        let mut v = vec![MAGIC, self.spawn as f32, 0.0, 0.0, 0.0, 0.0, 0.0, (fire as u8 + 2 * a.is_some_and(|a| a.alt) as u8) as f32, 6.0, self.vote];
        if let Some(a) = a {
            let p = a.body.pos;
            v[8] = a.weapon as f32;
            v[2..7].copy_from_slice(&[p.x, p.y, p.z, a.yaw, a.pitch]);
        }
        let _ = self.socket.send_to(&pack(&v), self.server);
    }

    /// Aggiorna il mondo locale con lo stato del server.
    pub fn receive(&mut self, w: &mut World) {
        let mut buf = [0u8; 16000];
        while let Ok((len, from)) = self.socket.recv_from(&mut buf) {
            if self.nat.reply(&buf[..len]) || from != self.server {
                continue;
            }
            if buf[..len].starts_with(b"PLAYERNAME!") && len > 15 {
                let id = u32::from_le_bytes(buf[11..15].try_into().unwrap());
                let name: String = String::from_utf8_lossy(&buf[15..len]).chars().filter(|c| !c.is_control()).take(20).collect();
                if !name.trim().is_empty() { self.names.insert(id, name); }
                continue;
            }
            if buf[..len].starts_with(b"MAP!") {
                let text = String::from_utf8_lossy(&buf[4..len]);
                if text != w.text {
                    w.load(&text);
                    self.spawn = 0;
                }
                continue;
            }
            let v: Vec<f32> = buf[..len].chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            if v.first() != Some(&MAGIC) || !v.iter().all(|f| f.is_finite()) {
                continue;
            }
            if v.len() < 8 || v.len() < 8 + v[2] as usize * 29 + v[3] as usize * 7 {
                continue;
            }
            self.last = Instant::now();
            if self.ping_waiting { self.ping_ms = self.ping_mark.elapsed().as_millis().min(u32::MAX as u128) as u32; self.ping_waiting = false; }
            self.id = v[1] as u32;
            let mut old = std::mem::take(&mut w.actors);
            w.start = v[4];
            (w.limit, w.time_left) = (v[5] as i32, v[6]);
            for (i, item) in w.items.iter_mut().enumerate() {
                item.wait = ((v[7] as u32 >> i) & 1) as f32;
            }
            let end = 8 + v[2] as usize * 29;
            let shots_end = end + v[3] as usize * 7;
            w.shots = v[end..shots_end].chunks_exact(7).map(|c| Shot { pos: vec3(c[1], c[2], c[3]), vel: vec3(c[4], c[5], c[6]), kind: (c[0] as usize).min(9), owner: 0, life: 0.1 }).collect();
            w.events = v[shots_end..].chunks_exact(7).map(|c| Event { seq: c[0] as u32, kind: c[1] as u8, by: c[2] as u32, on: c[3] as u32, pos: vec3(c[4], c[5], c[6]), life: 0.5 }).collect();
            for c in v[8..end].chunks_exact(29) {
                let id = c[0] as u32;
                let mut a = match old.iter().position(|a| a.id == id) {
                    Some(i) => old.swap_remove(i),
                    None => Actor { id, ..Default::default() },
                };
                let mine = id == self.id;
                if !mine || self.spawn != c[8] as u32 {
                    a.body.pos = vec3(c[1], c[2], c[3]);
                    if mine {
                        a.body.vel = vec3(0.0, 0.0, 0.0);
                        self.spawn = c[8] as u32;
                    } else {
                        a.yaw = c[4];
                        a.pitch = c[5];
                    }
                }
                (a.hp, a.frags, a.flash) = (c[6] as i32, c[7] as i32, c[9]);
                let kick = vec3(c[11], c[12], c[13]);
                if mine {
                    // applica solo le spinte nuove al nostro movimento
                    let push = kick - a.kick;
                    a.body.vel += push;
                    if push.y > 0.0 {
                        a.body.on_ground = false;
                    }
                } else {
                    a.weapon = (c[10] as usize).min(8);
                }
                a.kick = kick;
                a.shield = c[14] > 0.0;
                a.armor = c[15] as i32;
                for (ammo, value) in a.ammo.iter_mut().zip(&c[16..25]) { *ammo = (*value as i32).max(0); }
                a.kills = c[25] as u32; a.deaths = c[26] as u32; a.headshots = c[27] as u32; a.shots_fired = c[28] as u32;
                w.actors.push(a);
            }
        }
    }
}
