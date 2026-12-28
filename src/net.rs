//! UDP. Il movimento è calcolato da ogni client (nessun lag sui comandi);
//! il server decide colpi, vita, punteggi e rinascite.
use crate::game::{Actor, Event, Shot, World};
use macroquad::math::vec3;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

const MAX_DATAGRAM: usize = 16_000;
const MAX_MAP_BYTES: usize = 15_000;
const MAX_PACKETS_PER_TICK: usize = 128;
const MIN_CLIENT_PACKET_INTERVAL: Duration = Duration::from_millis(8);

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

fn valid_client_packet(v: &[f32]) -> bool {
    v.len() == 10
        && v[0] == MAGIC
        && v.iter().all(|n| n.is_finite())
        && v[1] >= 0.0 && v[1] <= u32::MAX as f32 && v[1].fract() == 0.0
        && v[2].abs() <= 100_000.0 && v[3].abs() <= 100_000.0 && v[4].abs() <= 100_000.0
        && v[5].abs() <= 1000.0 && v[6].abs() <= 1000.0
        && (0.0..=3.0).contains(&v[7]) && v[7].fract() == 0.0
        && (0.0..=11.0).contains(&v[8]) && v[8].fract() == 0.0
        && (0.0..=32.0).contains(&v[9]) && v[9].fract() == 0.0
}

fn pack(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_le_bytes()).collect()
}

fn recv(s: &UdpSocket, nat: &mut Nat, messages: &mut Vec<(SocketAddr, String)>) -> Option<(Vec<f32>, SocketAddr)> {
    let mut buf = [0u8; MAX_DATAGRAM + 1];
    for _ in 0..MAX_PACKETS_PER_TICK {
        let (n, from) = s.recv_from(&mut buf).ok()?;
        if n == 0 || n > MAX_DATAGRAM { continue; }
        if nat.reply(&buf[..n]) { continue; }
        if buf[..n].starts_with(b"LOADOUT!") && n == 11 {
            messages.push((from, format!("\\0LOAD:{},{},{}", buf[8], buf[9], buf[10])));
            continue;
        }
        if buf[..n].starts_with(b"CHAT!") && (6..=125).contains(&n) {
            if let Ok(text) = std::str::from_utf8(&buf[5..n]) { messages.push((from, format!("\\0CHAT:{text}"))); }
            continue;
        }
        if buf[..n].starts_with(b"PLAYERNAME!") && (16..=95).contains(&n) {
            if let Ok(name) = std::str::from_utf8(&buf[15..n]) {
                messages.push((from, format!("\\0NAME:{name}")));
            }
            continue;
        }
        if n != 40 { continue; }
        let v: Vec<f32> = buf[..n].chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        if valid_client_packet(&v) { return Some((v, from)); }
    }
    None
}

pub struct Server {
    socket: UdpSocket,
    clients: Vec<(SocketAddr, u32, Instant)>,
    pub nat: Nat,
    pub friends: Vec<SocketAddr>,
    pub names: std::collections::HashMap<u32, String>,
    /// Messaggi di chat in arrivo (id, testo), da mostrare e svuotare.
    pub chat: Vec<(u32, String)>,
    chat_last: std::collections::HashMap<u32, Instant>,
    pub votes: std::collections::HashMap<u32, usize>,
    pub bot_count: usize,
    frame: u32,
}

impl Server {
    pub fn new() -> std::io::Result<Self> {
        let socket = UdpSocket::bind(("0.0.0.0", PORT))?;
        socket.set_nonblocking(true)?;
        Ok(Server { socket, clients: vec![], nat: Nat::new(), friends: vec![], names: Default::default(), chat: vec![], chat_last: Default::default(), votes: Default::default(), bot_count: 3, frame: 0 })
    }

    pub fn receive(&mut self, w: &mut World) {
        let mut incoming = Vec::new();
        let mut processed = 0usize;
        while processed < MAX_PACKETS_PER_TICK {
            let Some((v, from)) = recv(&self.socket, &mut self.nat, &mut incoming) else { break; };
            processed += 1;
            let now = Instant::now();
            let known_index = self.clients.iter().position(|c| c.0 == from);
            let id = match known_index {
                Some(index) => {
                    if self.clients[index].2.elapsed() < MIN_CLIENT_PACKET_INTERVAL { continue; }
                    self.clients[index].2 = now;
                    self.clients[index].1
                },
                // entra solo chi ha il codice (annunciato nella stanza) o è nella stessa rete
                None if self.clients.len() < 7 && (self.friends.iter().any(|f| f.ip() == from.ip())
                    || matches!(from.ip(), std::net::IpAddr::V4(ip) if ip.is_private() || ip.is_loopback())) => {
                    let id = w.add(false);
                    // Finché non comunica un arsenale valido usa quello predefinito della modalità.
                    if crate::game::uses_loadout(w.mode) {
                        let default = crate::game::default_loadout(w.mode);
                        if let Some(a) = w.actors.iter_mut().find(|a| a.id == id) { a.owned = Some(default); }
                    }
                    self.clients.push((from, id, Instant::now()));
                    id
                }
                None => continue,
            };
            if v[9] >= 1.0 { self.votes.insert(id, v[9] as usize - 1); }
            else { self.votes.remove(&id); }
            if let Some(a) = w.actors.iter_mut().find(|a| a.id == id) {
                if v[1] as u32 == a.spawn {
                    a.body.pos = vec3(v[2], v[3], v[4]);
                    a.yaw = v[5];
                    a.pitch = v[6];
                    a.fire = v[7] as u8 & 1 != 0;
                    a.alt = v[7] as u8 & 2 != 0;
                    a.weapon = (v[8].max(0.0) as usize).min(11);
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
        for (from, payload) in incoming {
            if let Some((_, id, _)) = self.clients.iter().find(|c| c.0 == from) {
                if let Some(list) = payload.strip_prefix("\\0LOAD:") {
                    let parts: Vec<usize> = list.split(',').filter_map(|p| p.parse().ok()).collect();
                    if let [a, b, c] = parts[..] {
                        let loadout = [a, b, c];
                        if crate::game::uses_loadout(w.mode) && crate::game::loadout_valid(w.mode, &loadout) {
                            if let Some(actor) = w.actors.iter_mut().find(|x| x.id == *id) { actor.owned = Some(loadout); }
                        }
                    }
                } else if let Some(text) = payload.strip_prefix("\\0CHAT:") {
                    // massimo un messaggio ogni mezzo secondo per giocatore
                    let ok = self.chat_last.get(id).is_none_or(|t| t.elapsed().as_secs_f32() >= 0.5);
                    if ok { self.chat_last.insert(*id, Instant::now()); let id = *id; self.say(id, text); }
                } else if let Some(name) = payload.strip_prefix("\\0NAME:") {
                    let clean: String = name.chars().filter(|c| !c.is_control()).take(20).collect();
                    if !clean.trim().is_empty() { self.names.insert(*id, clean); }
                }
            }
        }
        let active: std::collections::HashSet<u32> = self.clients.iter().map(|c| c.1).collect();
        self.names.retain(|id, _| *id == 0 || active.contains(id));
        // Riempie automaticamente i posti liberi con bot, fino a quattro partecipanti.
        let desired = self.bot_count.min(6).min(7usize.saturating_sub(self.clients.len() + 1));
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

    pub fn set_host_name(&mut self, name: &str) {
        let clean: String = name.chars().filter(|c| !c.is_control()).take(20).collect();
        if !clean.trim().is_empty() { self.names.insert(0, clean); }
    }

    /// Mappa scelta dalla maggioranza dei giocatori umani, se c'è.
    pub fn winner(&mut self) -> Option<usize> {
        let humans = self.clients.len() + 1;
        if self.votes.is_empty() { return None; }
        let mut counts = std::collections::HashMap::<usize, usize>::new();
        for &map in self.votes.values() { *counts.entry(map).or_default() += 1; }
        let highest = counts.values().copied().max().unwrap_or(0);
        let leaders: Vec<usize> = counts.iter().filter_map(|(&map, &count)| (count == highest).then_some(map)).collect();
        let majority = highest * 2 > humans;
        // In caso di parità si decide casualmente solo dopo che tutti i giocatori attivi hanno votato.
        let all_voted = self.votes.len() >= humans;
        let win = if majority {
            leaders.first().copied()
        } else if all_voted && !leaders.is_empty() {
            Some(leaders[macroquad::rand::gen_range(0, leaders.len())])
        } else {
            None
        };
        if win.is_some() { self.votes.clear(); }
        win
    }

    /// Registra un messaggio di chat e lo inoltra a tutti i giocatori collegati.
    pub fn say(&mut self, id: u32, text: &str) {
        let clean: String = text.chars().filter(|c| !c.is_control()).take(100).collect();
        if clean.trim().is_empty() { return; }
        let mut packet = b"CHATM".to_vec();
        packet.extend(id.to_le_bytes());
        packet.extend(clean.as_bytes());
        for &(addr, _, _) in &self.clients {
            let _ = self.socket.send_to(&packet, addr);
        }
        self.chat.push((id, clean));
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
            let mut v = vec![MAGIC, id as f32, w.actors.len() as f32, w.shots.len().min(64) as f32, if w.lobby { -1.0 } else { w.start.max(0.0) }, w.limit as f32, w.time_left, w.items.iter().enumerate().map(|(i, x)| ((x.wait > 0.0) as u32) << i).sum::<u32>() as f32];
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
                v.extend([e.seq as f32, (e.kind + 8 * e.flags) as f32, e.by as f32, e.on as f32, e.pos.x, e.pos.y, e.pos.z]);
            }
            let _ = self.socket.send_to(&pack(&v), addr);
        }
    }
}


#[cfg(test)]
mod security_tests {
    use super::*;

    #[test]
    fn client_packets_require_exact_shape_and_safe_values() {
        let valid = [MAGIC, 2.0, 100.0, 20.0, -50.0, 1.0, 0.5, 3.0, 8.0, 4.0];
        assert!(valid_client_packet(&valid));
        let mut bad = valid;
        bad[2] = f32::NAN;
        assert!(!valid_client_packet(&bad));
        let mut bad = valid;
        bad[7] = 4.0;
        assert!(!valid_client_packet(&bad));
        let mut bad = valid;
        bad[8] = 99.0;
        assert!(!valid_client_packet(&bad));
        let mut bad = valid;
        bad[9] = 1.5;
        assert!(!valid_client_packet(&bad));
        assert!(!valid_client_packet(&valid[..9]));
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
    /// Messaggi di chat ricevuti (id, testo), da mostrare e svuotare.
    pub chat: Vec<(u32, String)>,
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
        Ok(Client { socket, server: addr, nat: Nat::new(), last: Instant::now(), id: u32::MAX, spawn: 0, vote: 0.0, ping_ms: 0, chat: vec![], names: Default::default(), name_sent: Instant::now() - std::time::Duration::from_secs(2), ping_mark: Instant::now(), ping_waiting: false })
    }

    pub fn connect(&mut self, addr: SocketAddr) {
        self.server = addr;
    }

    /// Comunica al server le 3 armi scelte (il server le convalida).
    pub fn send_loadout(&mut self, loadout: [usize; 3]) {
        let mut packet = b"LOADOUT!".to_vec();
        packet.extend(loadout.iter().map(|&w| w.min(255) as u8));
        let _ = self.socket.send_to(&packet, self.server);
    }

    pub fn send_chat(&mut self, text: &str) {
        let clean: String = text.chars().filter(|c| !c.is_control()).take(100).collect();
        if clean.trim().is_empty() { return; }
        let mut packet = b"CHAT!".to_vec();
        packet.extend(clean.as_bytes());
        let _ = self.socket.send_to(&packet, self.server);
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
        let mut buf = [0u8; MAX_DATAGRAM + 1];
        while let Ok((len, from)) = self.socket.recv_from(&mut buf) {
            if self.nat.reply(&buf[..len]) || from != self.server {
                continue;
            }
            if buf[..len].starts_with(b"CHATM") && len > 9 {
                let id = u32::from_le_bytes(buf[5..9].try_into().unwrap());
                let text: String = String::from_utf8_lossy(&buf[9..len]).chars().filter(|c| !c.is_control()).take(100).collect();
                if !text.trim().is_empty() && self.chat.len() < 64 { self.chat.push((id, text)); }
                continue;
            }
            if buf[..len].starts_with(b"PLAYERNAME!") && len > 15 {
                let id = u32::from_le_bytes(buf[11..15].try_into().unwrap());
                let name: String = String::from_utf8_lossy(&buf[15..len]).chars().filter(|c| !c.is_control()).take(20).collect();
                if !name.trim().is_empty() { self.names.insert(id, name); }
                continue;
            }
            if buf[..len].starts_with(b"MAP!") {
                if len - 4 > MAX_MAP_BYTES { continue; }
                let Ok(text) = std::str::from_utf8(&buf[4..len]) else { continue; };
                if !text.is_empty() && !crate::maps::validate(text) { continue; }
                if text != w.text {
                    w.load(&text);
                    self.spawn = 0;
                    self.vote = 0.0;
                }
                continue;
            }
            if len == 0 || len > MAX_DATAGRAM || len % 4 != 0 { continue; }
            let v: Vec<f32> = buf[..len].chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            if v.first() != Some(&MAGIC) || !v.iter().all(|f| f.is_finite()) {
                continue;
            }
            if v.len() < 8 || v[1] < 0.0 || v[1] > u32::MAX as f32 || v[1].fract() != 0.0
                || !(0.0..=12.0).contains(&v[2]) || v[2].fract() != 0.0
                || !(0.0..=64.0).contains(&v[3]) || v[3].fract() != 0.0
                || v[4] < -1.0 || v[4] > 60.0 || v[5] < 0.0 || v[5] > 100_000.0
                || v[6] < -1.0 || v[6] > 86_400.0 || v[7] < 0.0 || v[7] > 65_535.0
                || v.len() < 8 + v[2] as usize * 32 + v[3] as usize * 7
                || (v.len() - (8 + v[2] as usize * 32 + v[3] as usize * 7)) % 7 != 0
                || (v.len() - (8 + v[2] as usize * 32 + v[3] as usize * 7)) / 7 > 256 { continue; }
            self.last = Instant::now();
            if self.ping_waiting { self.ping_ms = self.ping_mark.elapsed().as_millis().min(u32::MAX as u128) as u32; self.ping_waiting = false; }
            self.id = v[1] as u32;
            let mut old = std::mem::take(&mut w.actors);
            w.lobby = v[4] < 0.0;
            w.start = v[4].max(0.0);
            (w.limit, w.time_left) = (v[5] as i32, v[6]);
            for (i, item) in w.items.iter_mut().enumerate() {
                item.wait = ((v[7] as u32 >> i) & 1) as f32;
            }
            let end = 8 + v[2] as usize * 32;
            let shots_end = end + v[3] as usize * 7;
            w.shots = v[end..shots_end].chunks_exact(7).map(|c| Shot { pos: vec3(c[1], c[2], c[3]), vel: vec3(c[4], c[5], c[6]), kind: (c[0] as usize).min(12), owner: 0, life: 0.1 }).collect();
            w.events = v[shots_end..].chunks_exact(7).map(|c| Event { seq: c[0] as u32, kind: c[1] as u8 % 8, flags: c[1] as u8 / 8, by: c[2] as u32, on: c[3] as u32, pos: vec3(c[4], c[5], c[6]), life: 0.5 }).collect();
            for c in v[8..end].chunks_exact(32) {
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
                    a.weapon = (c[10] as usize).min(11);
                }
                a.kick = kick;
                a.shield = c[14] > 0.0;
                a.armor = c[15] as i32;
                for (ammo, value) in a.ammo.iter_mut().zip(&c[16..28]) { *ammo = (*value as i32).max(0); }
                a.kills = c[28] as u32; a.deaths = c[29] as u32; a.headshots = c[30] as u32; a.shots_fired = c[31] as u32;
                w.actors.push(a);
            }
        }
    }
}

#[cfg(test)]
mod loopback {
    use super::*;

    #[test]
    fn chi_si_collega_riceve_stato_e_nomi_senza_limite_di_tempo() {
        let (mut s, mut c) = (Server::new().unwrap(), Client::new(&format!("127.0.0.1:{PORT}")).unwrap());
        s.set_host_name("Simone");
        s.bot_count = 0;
        let mut host = World::new(crate::game::Mode::Host);
        let mut remote = World::new(crate::game::Mode::Host);
        remote.actors.clear();
        for _ in 0..150 {
            c.send_name("Niccolò");
            c.send(None, false);
            std::thread::sleep(std::time::Duration::from_millis(12));
            s.receive(&mut host);
            s.send(&host);
            c.receive(&mut remote);
        }
        assert_eq!(remote.actors.len(), 2);
        // Regressione: a conto alla rovescia finito i dati devono continuare ad arrivare.
        host.lobby = false;
        for _ in 0..260 {
            host.tick(&Default::default());
        }
        host.actors[0].frags = 7;
        for _ in 0..3 {
            s.send(&host);
            std::thread::sleep(std::time::Duration::from_millis(20));
            c.receive(&mut remote);
        }
        assert_eq!((remote.actors[0].frags, remote.start, remote.lobby), (7, 0.0, false));
        // La lobby viene comunicata a chi si collega.
        host.lobby = true;
        s.send(&host);
        std::thread::sleep(std::time::Duration::from_millis(20));
        c.receive(&mut remote);
        assert!(remote.lobby);
        assert_eq!(c.names.get(&0).map(String::as_str), Some("Simone"));
        assert_eq!(s.names.get(&c.id).map(String::as_str), Some("Niccolò"));
        // Chat globale: dal giocatore al server, poi dal server a tutti.
        c.send_chat("ciao a tutti");
        std::thread::sleep(std::time::Duration::from_millis(30));
        s.receive(&mut host);
        assert_eq!(s.chat.last().map(|m| m.1.as_str()), Some("ciao a tutti"));
        s.chat.clear();
        s.say(0, "pronti?");
        std::thread::sleep(std::time::Duration::from_millis(30));
        c.receive(&mut remote);
        assert!(c.chat.iter().any(|m| m.0 == 0 && m.1 == "pronti?"), "il giocatore deve ricevere i messaggi dell'host");
        assert!(c.chat.iter().any(|m| m.1 == "ciao a tutti"), "il messaggio deve tornare anche a chi lo ha scritto");
        // Antispam: un secondo messaggio immediato viene scartato.
        c.send_chat("uno");
        c.send_chat("due");
        std::thread::sleep(std::time::Duration::from_millis(30));
        s.receive(&mut host);
        assert!(s.chat.iter().filter(|m| m.1 == "uno" || m.1 == "due").count() <= 1);
        // Arsenale: un nuovo giocatore parte con quello predefinito, uno valido lo sostituisce,
        // uno non consentito nella modalità viene rifiutato.
        let owned = |w: &World, id: u32| w.actors.iter().find(|a| a.id == id).and_then(|a| a.owned);
        assert_eq!(owned(&host, c.id), Some(crate::game::default_loadout(host.mode)));
        c.send_loadout([3, 4, 6]);
        std::thread::sleep(std::time::Duration::from_millis(30));
        s.receive(&mut host);
        assert_eq!(owned(&host, c.id), Some([3, 4, 6]));
        c.send_loadout([10, 11, 9]);
        std::thread::sleep(std::time::Duration::from_millis(30));
        s.receive(&mut host);
        assert_eq!(owned(&host, c.id), Some([3, 4, 6]), "armi CQB rifiutate fuori da Siege");
    }
}
