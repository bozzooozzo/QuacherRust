//! UDP. Il movimento è calcolato da ogni client (nessun lag sui comandi);
//! il server decide colpi, vita, punteggi e rinascite.
use crate::game::{Actor, Event, Mode, Shot, World};
use crate::bomb::{Bomb, Match, Reason};
use crate::grenades::{Nade, Zone, FRAG, MAX_NADES, MAX_ZONES};
use crate::guard::{Guard, Verdict};
use crate::loadout::Kit;
use macroquad::math::vec3;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

const MAX_DATAGRAM: usize = 16_000;
/// Datagrammi letti a ogni passo (chi ospita) o fotogramma (chi si collega): il resto aspetta.
const MAX_PACKETS_PER_TICK: usize = 512;
/// Coda di ogni pacchetto del giocatore: gettone di sessione (8 byte) e numero progressivo (4).
const TRAILER: usize = 12;
/// Chi ospita manda il gettone a chi si presenta: e' piu' corto della richiesta e arriva solo al vero indirizzo.
const HELLO: &[u8] = b"HELLO!";
/// Giocatori ammessi dallo stesso indirizzo internet (una casa con piu' computer).
const MAX_PER_IP: usize = 4;
const MIN_CLIENT_PACKET_INTERVAL: Duration = Duration::from_millis(8);

pub const PORT: u16 = 27500;
/// Primo valore di ogni pacchetto di stato: va aumentato ogni volta che cambia il formato.
/// 1234 = fino alla 0.3.3, 1235 = granate e regole CQB.
/// 1236 = posizioni del corpo, 1237 = squadre, round e bomba, 1238 = ricarica e zone di partenza.
const MAGIC: f32 = 1241.0;
/// Risposta a chi usa un'altra versione, e saluto verso gli amici non ancora entrati.
const VERSION: &[u8] = b"VERSION!1241";
/// Celle cadute di vetri e tramezzi.
const WALLS: &[u8] = b"WALLS!!!";
const PUNCH: &[u8] = b"PUNCH1241";
/// Valori per giocatore e intestazione del pacchetto di stato.
const ACTOR: usize = 36;
const HEAD: usize = 38;
/// Dove comincia lo stato del round CQB nell'intestazione.
const ROUND: usize = 20;

fn is_grenade(v: f32) -> bool { v == 0.0 || v.fract() == 0.0 && (20.0..=24.0).contains(&v) }

/// STUN: chiede a un server pubblico con quale indirizzo ci vede internet.
/// Serve a "bucare" il NAT: i due giocatori si scambiano i codici.
#[derive(Default)]
pub struct Nat {
    stun: Option<SocketAddr>,
    /// Numero casuale della domanda: la risposta deve riportarlo.
    ticket: [u8; 12],
    asked: Option<Instant>,
    pub code: String,
}

const COOKIE: [u8; 4] = [0x21, 0x12, 0xA4, 0x42];

impl Nat {
    fn new() -> Self {
        let stun = std::net::ToSocketAddrs::to_socket_addrs("stun.l.google.com:19302").ok().and_then(|mut a| a.find(SocketAddr::is_ipv4));
        let mut ticket = [0; 12];
        for part in ticket.chunks_mut(8) { part.copy_from_slice(&random().to_le_bytes()[..part.len()]); }
        Nat { stun, ticket, ..Default::default() }
    }
    /// Ripetuta ogni 10 secondi: tiene anche aperto il passaggio nel router.
    fn ask(&mut self, s: &UdpSocket) {
        let wait = if self.code.is_empty() { 1 } else { 10 };
        if let Some(to) = self.stun.filter(|_| self.asked.map_or(true, |t| t.elapsed().as_secs() >= wait)) {
            let mut q = vec![0, 1, 0, 0];
            q.extend(COOKIE);
            q.extend(self.ticket);
            let _ = s.send_to(&q, to);
            self.asked = Some(Instant::now());
        }
    }
    /// true se il pacchetto era la risposta STUN. Vale solo dal server interrogato e con il nostro numero:
    /// altrimenti chiunque potrebbe farci annunciare agli amici un indirizzo suo.
    fn reply(&mut self, p: &[u8], from: SocketAddr) -> bool {
        if self.stun != Some(from) { return false; }
        if p.len() < 20 || p[0] != 1 || p[1] != 1 || p[4..8] != COOKIE || p[8..20] != self.ticket { return true; }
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
    v.len() == 15
        && v[0] == MAGIC
        && v.iter().all(|n| n.is_finite())
        && v[1] >= 0.0 && v[1] <= u32::MAX as f32 && v[1].fract() == 0.0
        && v[2].abs() <= 100_000.0 && v[3].abs() <= 100_000.0 && v[4].abs() <= 100_000.0
        && v[5].abs() <= 1000.0 && v[6].abs() <= 1000.0
        && (0.0..=63.0).contains(&v[7]) && v[7].fract() == 0.0
        && (0.0..=11.0).contains(&v[8]) && v[8].fract() == 0.0
        && (0.0..=32.0).contains(&v[9]) && v[9].fract() == 0.0
        && is_grenade(v[10])
        // lancio: contatore che gira tra 0 e 255, granata * 2 + 1 se lungo
        && (0.0..=255.0).contains(&v[11]) && v[11].fract() == 0.0
        && (0.0..=2.0).contains(&v[13]) && v[13].fract() == 0.0
        // zona di partenza + 1 (0 = nessuna richiesta), 16 se pronto
        && (0.0..=31.0).contains(&v[14]) && v[14].fract() == 0.0
        && (v[12] == 0.0 || (40.0..=49.0).contains(&v[12]) && v[12].fract() == 0.0)
}

fn pack(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_le_bytes()).collect()
}

fn unpack(p: &[u8]) -> Vec<f32> { p.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect() }

/// Numero imprevedibile: le chiavi di RandomState vengono dal sistema operativo.
pub fn random() -> u64 { std::hash::BuildHasher::hash_one(&std::collections::hash_map::RandomState::new(), 0u8) }

/// Testo scritto da altri: via i caratteri di controllo e quelli invisibili o che invertono la scrittura.
pub fn clean(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control() && !matches!(*c, '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}'))
        .take(max).collect::<String>().trim().to_string()
}

#[derive(Debug, PartialEq)]
enum Message { State(Vec<f32>), Loadout([u8; 8]), Chat(String), Name(String) }

/// Pacchetto di un giocatore: (messaggio, gettone, numero progressivo).
fn client_message(p: &[u8]) -> Option<(Message, u64, u32)> {
    let (body, tail) = p.split_at_checked(p.len().checked_sub(TRAILER)?)?;
    let (token, seq) = (u64::from_le_bytes(tail[..8].try_into().ok()?), u32::from_le_bytes(tail[8..].try_into().ok()?));
    let text = |p: &[u8], bytes: usize, max: usize| std::str::from_utf8(p).ok().filter(|_| p.len() <= bytes).map(|t| clean(t, max)).filter(|t| !t.is_empty());
    let message = if let Some(kit) = body.strip_prefix(b"LOADOUT!") { Message::Loadout(kit.try_into().ok()?) }
        else if let Some(t) = body.strip_prefix(b"CHAT!") { Message::Chat(text(t, 400, 100)?) }
        else if let Some(t) = body.strip_prefix(b"PLAYERNAME!") { Message::Name(text(t.get(4..)?, 80, 20)?) }
        else {
            if body.len() != 15 * 4 { return None; }
            Message::State(Some(unpack(body)).filter(|v| valid_client_packet(v))?)
        };
    Some((message, token, seq))
}

/// Stesso gioco, altra versione: il primo valore e' un MAGIC diverso.
fn other_version(p: &[u8]) -> bool {
    if p.len() < 40 || p.len() % 4 != 0 { return false; }
    let first = f32::from_le_bytes([p[0], p[1], p[2], p[3]]);
    first != MAGIC && (1000.0..2000.0).contains(&first) && first.fract() == 0.0
}

fn home(ip: std::net::IpAddr) -> bool { matches!(ip, std::net::IpAddr::V4(ip) if ip.is_private() || ip.is_loopback()) }

struct Peer { addr: SocketAddr, id: u32, last: Instant, seq: u32, guard: Guard }

/// Controlla lo stato mandato da chi ospita e ritorna dove finiscono giocatori, colpi, granate e zone.
fn server_state(v: &[f32]) -> Option<[usize; 4]> {
    let count = |x: f32, max: usize| (x.fract() == 0.0 && (0.0..=max as f32).contains(&x)).then_some(x as usize);
    if v.len() < HEAD || v[0] != MAGIC || !v.iter().all(|f| f.is_finite()) { return None; }
    if !(0.0..=u32::MAX as f32).contains(&v[1]) || v[1].fract() != 0.0 || !(-1.0..=60.0).contains(&v[4]) || !(0.0..=100_000.0).contains(&v[5])
        || !(-1.0..=86_400.0).contains(&v[6]) || !(0.0..16_777_216.0).contains(&v[7]) || ![0.0, 1.0].contains(&v[8]) || !(0.0..=10.0).contains(&v[11])
        || v[12..15].iter().any(|n| count(*n, 11).is_none()) || v[15..ROUND].iter().any(|n| count(*n, 4).is_none())
        || !v[ROUND..HEAD].iter().all(|n| n.abs() <= 100_000.0) { return None; }
    let end = HEAD + count(v[2], 12)? * ACTOR;
    let shots_end = end + count(v[3], 64)? * 7;
    let nades_end = shots_end + count(v[9], MAX_NADES)? * 7;
    let zones_end = nades_end + count(v[10], MAX_ZONES)? * 6;
    let events = v.len().checked_sub(zones_end)?;
    // posizioni e velocita' lontane dal mondo manderebbero in tilt fisica e disegno
    let near = |c: &[f32]| c.iter().all(|n| n.abs() <= 100_000.0);
    let good = events % 7 == 0 && events / 7 <= 256
        && v[HEAD..end].chunks_exact(ACTOR).all(|c| near(&c[1..6]) && c[11..14].iter().all(|n| n.abs() <= 1e9))
        && v[end..nades_end].chunks_exact(7).all(near) && v[nades_end..zones_end].chunks_exact(6).all(|c| near(&c[2..6]))
        && v[zones_end..].chunks_exact(7).all(|c| near(&c[4..]));
    good.then_some([end, shots_end, nades_end, zones_end])
}

pub struct Server {
    socket: UdpSocket,
    clients: Vec<Peer>,
    /// Chiave dei gettoni di sessione: cambia a ogni partita ospitata.
    key: std::collections::hash_map::RandomState,
    /// Ultimo contatore di lancio visto per giocatore.
    throws: std::collections::HashMap<u32, u8>,
    /// Quando si e' presentato qualcuno con un'altra versione.
    pub stranger: Option<Instant>,
    pub nat: Nat,
    pub friends: Vec<SocketAddr>,
    pub names: std::collections::HashMap<u32, String>,
    /// Messaggi di chat in arrivo (id, testo), da mostrare e svuotare.
    pub chat: Vec<(u32, String)>,
    chat_last: std::collections::HashMap<u32, Instant>,
    pub votes: std::collections::HashMap<u32, usize>,
    pub bot_count: usize,
    /// Mappa e la sua forma compressa, per non rifarla a ogni invio.
    packed: (String, Vec<u8>),
    frame: u32,
}

impl Server {
    pub fn new() -> std::io::Result<Self> {
        let socket = UdpSocket::bind(("0.0.0.0", PORT))?;
        socket.set_nonblocking(true)?;
        Ok(Server { socket, clients: vec![], key: Default::default(), throws: Default::default(), stranger: None, nat: Nat::new(), friends: vec![], names: Default::default(), chat: vec![], chat_last: Default::default(), votes: Default::default(), bot_count: 3, packed: Default::default(), frame: 0 })
    }

    /// Gettone legato all'indirizzo: chi falsifica il mittente non lo riceve e non puo' ne' entrare ne' comandare un altro.
    fn token(&self, addr: SocketAddr) -> u64 { std::hash::BuildHasher::hash_one(&self.key, addr) }

    pub fn receive(&mut self, w: &mut World) {
        let mut buf = [0u8; 1024]; // i pacchetti buoni sono molto piu' corti: gli altri si scartano
        let mut replies = 32;
        for _ in 0..MAX_PACKETS_PER_TICK {
            let (n, from) = match self.socket.recv_from(&mut buf) {
                Ok(x) => x,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => continue, // su Windows: datagramma troppo lungo o porta chiusa dall'altra parte
            };
            let p = &buf[..n];
            if self.nat.reply(p, from) || !self.welcome(from) { continue; }
            if other_version(p) {
                if replies > 0 { replies -= 1; let _ = self.socket.send_to(VERSION, from); }
                self.stranger = Some(Instant::now());
                continue;
            }
            let Some((message, token, seq)) = client_message(p) else { continue };
            let good = self.token(from);
            if token != good {
                if replies > 0 && matches!(message, Message::State(_)) {
                    replies -= 1;
                    let _ = self.socket.send_to(&[HELLO, &good.to_le_bytes()].concat(), from);
                }
                continue;
            }
            match message {
                Message::State(v) => self.state(w, from, &v, seq),
                other => if let Some(id) = self.clients.iter().find(|c| c.addr == from).map(|c| c.id) { self.order(w, id, other); },
            }
        }
        let votes = &mut self.votes;
        self.clients.retain(|c| {
            let alive = c.last.elapsed().as_secs() < 5;
            if !alive {
                w.actors.retain(|a| a.id != c.id);
                votes.remove(&c.id);
            }
            alive
        });
        let active: std::collections::HashSet<u32> = self.clients.iter().map(|c| c.id).collect();
        self.chat_last.retain(|id, _| active.contains(id));
        self.names.retain(|id, _| *id == 0 || active.contains(id));
        self.throws.retain(|id, _| active.contains(id));
        // Riempie automaticamente i posti liberi con bot, fino a quattro partecipanti.
        let (most, seats) = if w.tactical() { (9, 10usize) } else { (6, 7) };
        let bots = if w.course.is_empty() { self.bot_count } else { 0 };
        let desired = bots.min(most).min(seats.saturating_sub(self.clients.len() + 1));
        let current = w.actors.iter().filter(|a| a.bot).count();
        if current < desired {
            for _ in 0..(desired - current) { let id = w.add(true); w.join(id); }
        } else if current > desired {
            let mut remove = current - desired;
            w.actors.retain(|a| {
                if a.bot && remove > 0 { remove -= 1; false } else { true }
            });
        }
    }

    /// Posizione, mira e comandi di un giocatore.
    fn state(&mut self, w: &mut World, from: SocketAddr, v: &[f32], seq: u32) {
        let i = match self.clients.iter().position(|c| c.addr == from) {
            Some(i) => i,
            None => {
                let same = self.clients.iter().filter(|c| c.addr.ip() == from.ip()).count();
                if self.clients.len() >= 7 || !home(from.ip()) && same >= MAX_PER_IP { return; }
                let id = w.add(false);
                // Finché non comunica un arsenale valido usa quello predefinito della modalità.
                w.set_kit(id, Kit::default_for(w.mode));
                w.join(id);
                self.throws.insert(id, v[11] as u8);
                let guard = w.actors.iter().find(|a| a.id == id).map(Guard::new).unwrap_or_else(|| Guard::new(&Actor::default()));
                self.clients.push(Peer { addr: from, id, last: Instant::now() - MIN_CLIENT_PACKET_INTERVAL, seq: seq.wrapping_sub(1), guard });
                self.clients.len() - 1
            }
        };
        let c = &mut self.clients[i];
        let (id, waited) = (c.id, c.last.elapsed());
        // Ripetuti, in ritardo o troppo fitti: ignorati.
        if waited < MIN_CLIENT_PACKET_INTERVAL || seq.wrapping_sub(c.seq) as i32 <= 0 { return; }
        (c.last, c.seq) = (Instant::now(), seq);
        if v[9] >= 1.0 { self.votes.insert(id, v[9] as usize - 1); } else { self.votes.remove(&id); }
        let playing = !w.lobby && w.start <= 0.0 && !w.over();
        let Some(a) = w.actors.iter_mut().find(|a| a.id == id && a.spawn == v[1] as u32) else { return };
        a.body.stance = v[7] as u8 / 4 % 4;
        a.using = v[7] as u8 & 16 != 0;
        a.want_reload |= v[7] as u8 & 32 != 0;
        let (zone, prep) = (v[14] as u8 % 16, w.start > 0.0);
        if prep { a.ready = v[14] >= 16.0; }
        if w.lobby && v[13] >= 1.0 { a.squad = v[13] as u8 - 1; }
        let step = vec3(v[2] - a.body.pos.x, 0.0, v[4] - a.body.pos.z).length() / waited.as_secs_f32().max(0.008);
        a.run += (step.min(1000.0) - a.run) * 0.35;
        if playing && a.hp > 0 {
            let to = vec3(v[2], v[3], v[4]);
            match c.guard.check(a, to, waited.as_secs_f32(), &w.map, &w.pads) {
                Verdict::Ok => a.body.pos = to,
                Verdict::Hold => {}
                // Cambiare `spawn` fa riprendere al giocatore la posizione di chi ospita.
                Verdict::Back(p) => { a.body.pos = p; a.spawn += 1; }
            }
        }
        a.yaw = v[5];
        a.pitch = v[6].clamp(-1.6, 1.6);
        a.fire = v[7] as u8 & 1 != 0;
        a.alt = v[7] as u8 & 2 != 0;
        a.weapon = (v[8].max(0.0) as usize).min(11);
        let slot = (v[10] as usize).wrapping_sub(FRAG);
        a.holding = if a.nades.get(slot).is_some_and(|&n| n > 0) { v[10] as usize } else { 0 };
        if zone > 0 { w.choose_zone(id, zone - 1); }
        // Un lancio vale una volta sola; possesso, cadenza e modalita' li controlla il mondo.
        if self.throws.insert(id, v[11] as u8) != Some(v[11] as u8) && v[12] >= 40.0 {
            w.throw_grenade(id, v[12] as usize / 2, v[12] as usize % 2 == 1);
        }
    }

    fn order(&mut self, w: &mut World, id: u32, message: Message) {
        match message {
            Message::Loadout([a, b, c, grenades @ ..]) => w.set_kit(id, Kit { weapons: [a, b, c].map(usize::from), grenades }),
            // massimo un messaggio ogni mezzo secondo per giocatore
            Message::Chat(text) => if self.chat_last.get(&id).is_none_or(|t| t.elapsed().as_secs_f32() >= 0.5) {
                self.chat_last.insert(id, Instant::now());
                self.say(id, &text);
            },
            // Nessuno puo' usare il nome di un altro (o di chi ospita).
            Message::Name(name) => {
                let taken = self.names.iter().any(|(other, n)| *other != id && n.to_lowercase() == name.to_lowercase());
                self.names.insert(id, if taken { format!("{} ({id})", clean(&name, 12)) } else { name });
            }
            Message::State(_) => {}
        }
    }

    /// Indirizzo annunciato nella stanza; i piu' vecchi lasciano il posto.
    pub fn add_friend(&mut self, a: SocketAddr) {
        let std::net::IpAddr::V4(ip) = a.ip() else { return };
        if a.port() == 0 || ip.is_unspecified() || ip.is_loopback() || ip.is_multicast() || ip.is_broadcast() || self.friends.contains(&a) { return; }
        if self.friends.len() >= 16 { self.friends.remove(0); }
        self.friends.push(a);
    }

    /// Entra solo chi ha il codice (annunciato nella stanza) o e' nella stessa rete.
    fn welcome(&self, from: SocketAddr) -> bool {
        home(from.ip()) || self.friends.iter().any(|f| f.ip() == from.ip())
    }

    pub fn set_host_name(&mut self, name: &str) {
        let name = clean(name, 20);
        if !name.is_empty() { self.names.insert(0, name); }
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
            Some(leaders[crate::chance::gen_range(0, leaders.len())])
        } else {
            None
        };
        if win.is_some() { self.votes.clear(); }
        win
    }

    /// Registra un messaggio di chat e lo inoltra a tutti i giocatori collegati.
    pub fn say(&mut self, id: u32, text: &str) {
        let clean = clean(text, 100);
        if clean.is_empty() { return; }
        let mut packet = b"CHATM".to_vec();
        packet.extend(id.to_le_bytes());
        packet.extend(clean.as_bytes());
        for &Peer { addr, .. } in &self.clients {
            let _ = self.socket.send_to(&packet, addr);
        }
        self.chat.push((id, clean));
    }

    pub fn send(&mut self, w: &World) {
        self.frame += 1;
        self.nat.ask(&self.socket);
        if self.frame % 36 == 0 {
            // Pacchetti verso gli amici non ancora entrati: aprono il passaggio.
            for f in self.friends.iter().filter(|f| !self.clients.iter().any(|c| c.addr == **f)) {
                let _ = self.socket.send_to(PUNCH, f);
            }
        }
        if self.frame % 36 == 0 {
            if self.packed.0 != w.text { self.packed = (w.text.clone(), crate::maps::packed(&w.text)); }
            let mut p = b"MAP!".to_vec();
            p.extend(&self.packed.1);
            for c in &self.clients {
                let _ = self.socket.send_to(&p, c.addr);
            }
        }
        if self.frame % 36 == 0 {
            for &Peer { addr, .. } in &self.clients {
                for (id, name) in &self.names {
                    let mut packet = b"PLAYERNAME!".to_vec();
                    packet.extend(id.to_le_bytes());
                    packet.extend(name.as_bytes());
                    let _ = self.socket.send_to(&packet, addr);
                }
            }
        }
        for &Peer { addr, id, .. } in &self.clients {
            let mut v = vec![MAGIC, id as f32, w.actors.len() as f32, w.shots.len().min(64) as f32, if w.lobby { -1.0 } else { w.start.max(0.0) }, w.limit as f32, w.time_left, w.items.iter().enumerate().map(|(i, x)| ((x.wait > 0.0) as u32) << i).sum::<u32>() as f32];
            let me = w.actors.iter().find(|a| a.id == id);
            let kit = me.and_then(|a| a.owned).unwrap_or([0; 3]);
            v.extend([(w.mode == Mode::Siege) as u8 as f32, w.nades.len().min(MAX_NADES) as f32, w.zones.len().min(MAX_ZONES) as f32, me.map_or(0.0, |a| a.blind)]);
            v.extend(kit.map(|n| n as f32));
            v.extend(me.map_or([0; 5], |a| a.nades).map(|n| n as f32));
            v.extend(round_state(&w.siege));
            for a in &w.actors {
                let (p, k) = (a.body.pos, a.kick);
                v.extend([a.id as f32, p.x, p.y, p.z, a.yaw, a.pitch, a.hp as f32, a.frags as f32, a.spawn as f32, a.flash, a.weapon as f32, k.x, k.y, k.z, (a.shield as u8 + 2 * a.body.stance) as f32, a.armor as f32]);
                v.extend(a.ammo.map(|n| n as f32));
                v.extend([a.kills as f32, a.deaths as f32, a.headshots as f32, a.shots_fired as f32, a.holding as f32, (a.squad + 2 * a.using as u8 + 4 * a.ready as u8 + 8 * a.zone[w.siege.side(a.squad) as usize]) as f32,
                    (a.mag[0] + 64 * a.mag[1] + 4096 * a.mag[2]) as f32, a.reload]);
            }
            for s in w.shots.iter().take(64) {
                v.extend([s.kind as f32, s.pos.x, s.pos.y, s.pos.z, s.vel.x, s.vel.y, s.vel.z]);
            }
            for n in w.nades.iter().take(MAX_NADES) {
                v.extend([n.kind as f32, n.pos.x, n.pos.y, n.pos.z, n.vel.x, n.vel.y, n.vel.z]);
            }
            for z in w.zones.iter().take(MAX_ZONES) {
                v.extend([z.id as f32, z.kind as f32, z.pos.x, z.pos.y, z.pos.z, z.age]);
            }
            // i piu' recenti: il pacchetto non deve superare il limite
            for e in &w.events[w.events.len().saturating_sub(200)..] {
                v.extend([e.seq as f32, (e.kind + 8 * e.flags) as f32, e.by as f32, e.on as f32, e.pos.x, e.pos.y, e.pos.z]);
            }
            let _ = self.socket.send_to(&pack(&v), addr);
            // Muri e vetri rotti; con tutto intero basta ogni tanto, per chi e' rimasto indietro.
            let holes = w.walls.pack(self.frame as usize);
            if holes[0] > 0.0 || self.frame % 8 == 0 {
                let mut packet = WALLS.to_vec();
                packet.extend(pack(&holes));
                let _ = self.socket.send_to(&packet, addr);
            }
        }
    }
}


#[cfg(test)]
mod security_tests {
    use super::*;

    #[test]
    fn client_packets_require_exact_shape_and_safe_values() {
        let valid = [MAGIC, 2.0, 100.0, 20.0, -50.0, 1.0, 0.5, 63.0, 8.0, 4.0, 21.0, 255.0, 43.0, 2.0, 22.0];
        assert!(valid_client_packet(&valid));
        let mut bad = valid;
        bad[2] = f32::NAN;
        assert!(!valid_client_packet(&bad));
        let mut bad = valid;
        bad[7] = 64.0;
        assert!(!valid_client_packet(&bad));
        let mut bad = valid;
        bad[8] = 99.0;
        assert!(!valid_client_packet(&bad));
        let mut bad = valid;
        bad[9] = 1.5;
        assert!(!valid_client_packet(&bad));
        for (i, v) in [(10, 19.0), (10, 25.0), (10, 20.5), (11, 256.0), (11, -1.0), (12, 39.0), (12, 50.0), (12, f32::INFINITY), (13, 3.0), (13, 0.5), (14, 32.0), (14, 0.5)] {
            let mut bad = valid;
            bad[i] = v;
            assert!(!valid_client_packet(&bad), "{i} = {v}");
        }
        assert!(!valid_client_packet(&valid[..14]));
    }
}

pub struct Client {
    socket: UdpSocket,
    server: SocketAddr,
    token: u64,
    seq: u32,
    /// Ultima mappa caricata: costruirne una costa, chi ospita non puo' imporne una dietro l'altra.
    loaded: Option<Instant>,
    pub nat: Nat,
    pub last: Instant,
    pub id: u32,
    pub spawn: u32,
    pub vote: f32,
    /// Squadra chiesta in stanza: 0 = decide chi ospita, altrimenti squadra + 1.
    pub squad: u8,
    /// Preparazione del round: zona di partenza chiesta + 1 (0 = nessuna) e pronto a cominciare.
    pub zone: u8,
    pub ready: bool,
    pub ping_ms: u32,
    /// Chi ospita usa un'altra versione del gioco.
    pub mismatch: bool,
    /// Chi ospita gioca una mappa privata che qui non c'e' (o e' diversa).
    pub absent: bool,
    throw: (u8, u8), // contatore, granata * 2 + 1 se lungo
    pub names: std::collections::HashMap<u32, String>,
    /// Messaggi di chat ricevuti (id, testo), da mostrare e svuotare.
    pub chat: Vec<(u32, String)>,
    name_sent: Instant,
    ping_mark: Instant,
    ping_waiting: bool,
}

/// Stato del round in 18 numeri, e ritorno.
fn round_state(m: &Match) -> [f32; HEAD - ROUND] {
    let (bomb, holder) = match m.bomb { Bomb::None => (0, 0), Bomb::Carried(id) => (1, id), Bomb::Dropped => (2, 0), Bomb::Planted => (3, 0), Bomb::Exploded => (4, 0), Bomb::Defused => (5, 0) };
    let last = m.last.map_or(0, |(s, why)| 1 + s + 2 * match why { Reason::Kills => 0, Reason::Time => 1, Reason::Blast => 2, Reason::Defused => 3 });
    let work = m.work.unwrap_or((0, -1.0));
    [m.round as f32, m.rules.rounds as f32, (m.rules.overtime as u8 + 2 * m.rules.bhop as u8) as f32, m.score[0] as f32, m.score[1] as f32, m.attack as f32, m.clock, m.pause, last as f32,
        m.winner.map_or(0, |w| w + 1) as f32, bomb as f32, holder as f32, m.at.x, m.at.y, m.at.z, m.fuse, work.0 as f32, work.1]
}

fn read_round(m: &mut Match, v: &[f32]) {
    let n = |i: usize| v[i].max(0.0) as u32;
    (m.round, m.rules.rounds, m.rules.overtime, m.rules.bhop, m.score, m.attack) = (n(0), n(1).clamp(1, 60), n(2) & 1 == 1, n(2) & 2 == 2, [n(3), n(4)], n(5).min(1) as u8);
    (m.clock, m.pause, m.fuse, m.at) = (v[6], v[7], v[15], vec3(v[12], v[13], v[14]));
    m.last = n(8).checked_sub(1).filter(|k| *k < 8).map(|k| ((k % 2) as u8, [Reason::Kills, Reason::Time, Reason::Blast, Reason::Defused][k as usize / 2]));
    m.winner = n(9).checked_sub(1).map(|w| w.min(2) as u8);
    m.bomb = match n(10) { 1 => Bomb::Carried(n(11)), 2 => Bomb::Dropped, 3 => Bomb::Planted, 4 => Bomb::Exploded, 5 => Bomb::Defused, _ => Bomb::None };
    m.work = (v[17] >= 0.0).then_some((n(16), v[17]));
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
        Ok(Client { socket, server: addr, token: 0, seq: 0, loaded: None, nat: Nat::new(), last: Instant::now(), id: u32::MAX, spawn: 0, vote: 0.0, squad: 0, zone: 0, ready: false, ping_ms: 0, mismatch: false, absent: false, throw: (0, 0), chat: vec![], names: Default::default(), name_sent: Instant::now() - std::time::Duration::from_secs(2), ping_mark: Instant::now(), ping_waiting: false })
    }

    pub fn connect(&mut self, addr: SocketAddr) {
        self.server = addr;
    }

    /// Chiede un lancio: resta in ogni pacchetto finche' non ne arriva un altro, quindi non si perde.
    pub fn throw(&mut self, id: usize, long: bool) { self.throw = (self.throw.0.wrapping_add(1), id as u8 * 2 + long as u8); }

    /// Comunica al server la dotazione scelta (il server la convalida).
    pub fn send_loadout(&mut self, kit: Kit) {
        self.post([&b"LOADOUT!"[..], &kit.weapons.map(|w| w.min(255) as u8), &kit.grenades].concat());
    }

    pub fn send_chat(&mut self, text: &str) {
        self.post([b"CHAT!", clean(text, 100).as_bytes()].concat());
    }

    pub fn send_name(&mut self, name: &str) {
        if self.name_sent.elapsed().as_secs_f32() >= 1.0 {
            self.post([&b"PLAYERNAME!"[..], &self.id.to_le_bytes(), clean(name, 20).as_bytes()].concat());
            self.name_sent = Instant::now();
        }
    }

    pub fn send(&mut self, a: Option<&Actor>, fire: bool) {
        self.nat.ask(&self.socket);
        if self.ping_mark.elapsed().as_millis() >= 1000 { self.ping_mark = Instant::now(); self.ping_waiting = true; }
        let mut v = vec![MAGIC, self.spawn as f32, 0.0, 0.0, 0.0, 0.0, 0.0, (fire as u8 + 2 * a.is_some_and(|a| a.alt) as u8 + 4 * a.map_or(0, |a| a.body.stance) + 16 * a.is_some_and(|a| a.using) as u8 + 32 * a.is_some_and(|a| a.want_reload) as u8) as f32, 6.0, self.vote, 0.0, self.throw.0 as f32, self.throw.1 as f32, self.squad as f32, (self.zone + 16 * self.ready as u8) as f32];
        if let Some(a) = a {
            let p = a.body.pos;
            v[8] = a.weapon as f32;
            v[10] = a.holding as f32;
            v[2..7].copy_from_slice(&[p.x, p.y, p.z, a.yaw, a.pitch]);
        }
        self.post(pack(&v));
    }

    /// Aggiunge gettone e numero progressivo, poi spedisce.
    fn post(&mut self, mut packet: Vec<u8>) {
        self.seq = self.seq.wrapping_add(1);
        packet.extend(self.token.to_le_bytes());
        packet.extend(self.seq.to_le_bytes());
        let _ = self.socket.send_to(&packet, self.server);
    }

    /// Aggiorna il mondo locale con lo stato del server.
    pub fn receive(&mut self, w: &mut World) {
        let mut buf = [0u8; MAX_DATAGRAM + 1];
        let mut fresh = 4; // nubi e fuochi nuovi da calcolare in questo fotogramma
        for _ in 0..MAX_PACKETS_PER_TICK {
            let (len, from) = match self.socket.recv_from(&mut buf) {
                Ok(x) => x,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => continue,
            };
            if self.nat.reply(&buf[..len], from) || from != self.server { continue; }
            if let Some(token) = buf[..len].strip_prefix(HELLO).and_then(|t| t.try_into().ok()) { self.token = u64::from_le_bytes(token); continue; }
            if buf[..len].starts_with(b"CHATM") && len > 9 {
                let id = u32::from_le_bytes(buf[5..9].try_into().unwrap());
                let text = clean(&String::from_utf8_lossy(&buf[9..len]), 100);
                if !text.is_empty() && self.chat.len() < 64 { self.chat.push((id, text)); }
                continue;
            }
            if buf[..len].starts_with(b"PLAYERNAME!") && len > 15 {
                let id = u32::from_le_bytes(buf[11..15].try_into().unwrap());
                let name = clean(&String::from_utf8_lossy(&buf[15..len]), 24);
                if self.names.len() >= 64 && !self.names.contains_key(&id) { self.names.clear(); }
                if !name.is_empty() { self.names.insert(id, name); }
                continue;
            }
            if let Some(holes) = buf[..len].strip_prefix(WALLS) {
                if holes.len() % 4 == 0 && holes.len() < 1024 && !w.lobby { w.walls.unpack(&mut w.map, &unpack(holes)); }
                continue;
            }
            if buf[..len].starts_with(b"MAP!") {
                let Some(text) = crate::maps::unpacked(&buf[4..len]) else { continue; };
                let text = text.as_str();
                self.absent = crate::privata::missing(text);
                if self.absent { continue; }
                if text != w.text && self.loaded.is_none_or(|t| t.elapsed().as_secs() >= 2) && (text.is_empty() || crate::maps::validate(text)) {
                    w.load(text);
                    self.loaded = Some(Instant::now());
                    self.spawn = 0;
                    self.vote = 0.0;
                }
                continue;
            }
            // Le versioni fino alla 0.3.3 salutano con un semplice "PUNCH".
            if buf[..len].starts_with(b"VERSION!") && &buf[..len] != VERSION || &buf[..len] == b"PUNCH" { self.mismatch = true; continue; }
            if len == 0 || len > MAX_DATAGRAM || len % 4 != 0 { continue; }
            let v = unpack(&buf[..len]);
            if v.first() != Some(&MAGIC) || !v.iter().all(|f| f.is_finite()) {
                self.mismatch |= v.first().is_some_and(|m| *m != MAGIC && (1000.0..2000.0).contains(m)) && self.id == u32::MAX;
                continue;
            }
            let Some([end, shots_end, nades_end, zones_end]) = server_state(&v) else { continue };
            self.mismatch = false;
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
            w.mode = if v[8] > 0.0 { Mode::Siege } else { Mode::Host };
            read_round(&mut w.siege, &v[ROUND..HEAD]);
            w.nades = v[shots_end..nades_end].chunks_exact(7).filter(|c| is_grenade(c[0]) && c[0] > 0.0)
                .map(|c| Nade::new(c[0] as usize, vec3(c[1], c[2], c[3]), vec3(c[4], c[5], c[6]), 0)).collect();
            let mut zones = std::mem::take(&mut w.zones);
            for c in v[nades_end..zones_end].chunks_exact(6).filter(|c| (22.0..=24.0).contains(&c[1]) && c[2..5].iter().all(|n| n.abs() < 20_000.0)) {
                // Le celle si calcolano una volta sola, quando la zona compare.
                let (id, kind, pos) = (c[0] as u32, c[1] as usize, vec3(c[2], c[3], c[4]));
                let mut z = match zones.iter().position(|z| z.id == id && z.kind == kind && z.pos == pos) {
                    Some(i) => zones.swap_remove(i),
                    None if fresh == 0 => continue, // al prossimo pacchetto
                    None => { fresh -= 1; Zone::new(id, kind, pos, 0, &w.map) }
                };
                z.age = c[5];
                w.zones.push(z);
            }
            w.shots = v[end..shots_end].chunks_exact(7).map(|c| Shot { pos: vec3(c[1], c[2], c[3]), vel: vec3(c[4], c[5], c[6]), kind: (c[0] as usize).min(12), owner: 0, life: 0.1 }).collect();
            w.events = v[zones_end..].chunks_exact(7).map(|c| Event { seq: c[0] as u32, kind: c[1] as u8 % 8, flags: c[1] as u8 / 8, by: c[2] as u32, on: c[3] as u32, pos: vec3(c[4], c[5], c[6]), life: 0.5 }).collect();
            for c in v[HEAD..end].chunks_exact(ACTOR) {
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
                    let push = (kick - a.kick).clamp_length_max(5000.0);
                    a.body.vel += push;
                    if push.y > 0.0 {
                        a.body.on_ground = false;
                    }
                } else {
                    a.weapon = (c[10] as usize).min(11);
                    a.holding = if is_grenade(c[32]) { c[32] as usize } else { 0 };
                }
                if mine {
                    a.blind = v[11];
                    a.owned = Some([v[12] as usize, v[13] as usize, v[14] as usize]);
                    a.nades = [v[15], v[16], v[17], v[18], v[19]].map(|n| n as u8);
                }
                a.squad = c[33] as u8 & 1;
                a.ready = c[33] as u8 & 4 != 0;
                a.zone = [(c[33].max(0.0) as u8 / 8).min(5); 2];
                let mags = c[34].max(0.0) as i32;
                a.mag = [mags % 64, mags / 64 % 64, mags / 4096 % 64];
                a.reload = c[35].clamp(0.0, 9.0);
                a.reloading = if a.reload > 0.0 { a.weapon } else { 0 };
                if !mine { a.using = c[33] as u8 & 2 != 0; }
                a.kick = kick;
                a.shield = c[14] as u8 & 1 != 0;
                if !mine { a.body.stance = c[14] as u8 / 2 % 4; }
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

    /// I buchi arrivano a chi si collega (anche dopo), e a round nuovo spariscono.
    #[test]
    fn i_muri_rotti_arrivano_a_tutti() {
        let (mut s, mut c) = local();
        s.bot_count = 0;
        let text = crate::maps::all().into_iter().find(|m| m.0.starts_with("Uffici")).unwrap().1;
        let mut host = World::new(crate::game::Mode::Siege);
        let mut remote = World::new(crate::game::Mode::Host);
        host.load(&text);
        host.lobby = false;
        let mut talk = |host: &mut World, remote: &mut World, n: usize| for _ in 0..n {
            c.send(None, false);
            std::thread::sleep(std::time::Duration::from_millis(8));
            s.receive(host);
            s.send(host);
            std::thread::sleep(std::time::Duration::from_millis(3));
            c.receive(remote);
        };
        for k in [2, 30, 45, 60, 80] { let at = host.walls.panels[k].center(1); host.shatter(at, 90.0, 400.0); }
        talk(&mut host, &mut remote, 160);
        assert_eq!(remote.text, host.text);
        assert!(host.walls.panels.iter().filter(|p| p.damaged()).count() >= 5);
        assert!(host.walls.panels.iter().zip(&remote.walls.panels).all(|(a, b)| a.gone == b.gone) && remote.map.len() == host.map.len());
        host.next_round();
        talk(&mut host, &mut remote, 20);
        assert!(remote.walls.panels.iter().all(|p| !p.damaged()) && remote.map.iter().all(|b| !b.off));
    }

    #[test]
    fn chi_si_collega_riceve_stato_e_nomi_senza_limite_di_tempo() {
        let (mut s, mut c) = local();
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
        // (chi si e' gia' mosso la indossa alla rinascita)
        let owned = |w: &World, id: u32| w.actors.iter().find(|a| a.id == id).and_then(|a| a.next_kit.map(|k| k.weapons).or(a.owned));
        assert_eq!(owned(&host, c.id), Some(crate::game::default_loadout(host.mode)));
        let arena = |weapons| Kit { weapons, grenades: [0; 5] };
        c.send_loadout(arena([3, 4, 6]));
        std::thread::sleep(std::time::Duration::from_millis(30));
        s.receive(&mut host);
        assert_eq!(owned(&host, c.id), Some([3, 4, 6]));
        c.send_loadout(arena([10, 11, 9]));
        std::thread::sleep(std::time::Duration::from_millis(30));
        s.receive(&mut host);
        assert_eq!(owned(&host, c.id), Some([3, 4, 6]), "armi CQB rifiutate fuori da Siege");
    }

    /// Mondo CQB aperto e un giocatore gia' collegato. I test si dividono la porta: uno alla volta.
    fn cqb(c: &mut Client, s: &mut Server) -> (World, World) {
        s.bot_count = 0;
        let mut host = World::new(Mode::Siege);
        host.load("z 30;s 0 0;s 20 20");
        host.start = 0.0;
        host.actors.truncate(1);
        host.start_match();
        let mut remote = World::new(Mode::Host);
        remote.actors.clear();
        for _ in 0..80 { step(s, c, &mut host, &mut remote); }
        host.start = 0.0; // fine della preparazione
        for _ in 0..3 { step(s, c, &mut host, &mut remote); }
        assert_ne!(c.id, u32::MAX);
        (host, remote)
    }

    fn step(s: &mut Server, c: &mut Client, host: &mut World, remote: &mut World) {
        c.send(remote.actors.iter().find(|a| a.id == c.id), false);
        std::thread::sleep(Duration::from_millis(10));
        s.receive(host);
        host.tick(&Default::default());
        s.send(host);
        std::thread::sleep(Duration::from_millis(1));
        c.receive(remote);
    }

    fn local() -> (Server, Client) {
        // la porta e' unica: gli altri test la liberano appena finiti
        let server = loop { if let Ok(s) = Server::new() { break s; } std::thread::sleep(Duration::from_millis(50)); };
        (server, Client::new(&format!("127.0.0.1:{PORT}")).unwrap())
    }

    #[test]
    fn granate_in_rete_lancio_zone_e_accecamento() {
        let (mut s, mut c) = local();
        let (mut host, mut remote) = cqb(&mut c, &mut s);
        assert_eq!(remote.mode, Mode::Siege, "il giocatore riceve le regole di chi ospita");
        let me = c.id;
        let actor = |w: &World| w.actors.iter().position(|a| a.id == me).unwrap();
        // durante la preparazione la dotazione si cambia subito
        host.start = 5.0;
        host.actors.iter_mut().for_each(|a| a.shield = true);
        c.send_loadout(Kit { weapons: [11, 10, 10], grenades: [0, 1, 1, 1, 0] });
        for _ in 0..10 { step(&mut s, &mut c, &mut host, &mut remote); }
        host.start = 0.0;
        step(&mut s, &mut c, &mut host, &mut remote);
        let a = &remote.actors[actor(&remote)];
        assert_eq!((a.owned, a.nades), (Some([11, 10, 10]), [0, 1, 1, 1, 0]));

        let i = actor(&remote);
        (remote.actors[i].yaw, remote.actors[i].pitch, remote.actors[i].holding) = (0.0, -1.4, 21);
        step(&mut s, &mut c, &mut host, &mut remote);
        assert_eq!(host.actors[actor(&host)].holding, 21);
        // Anche la posizione del corpo viaggia, nei due versi.
        let other = host.actors.iter().find(|a| a.id != me).unwrap().id;
        remote.actors[i].body.stance = 2;
        for _ in 0..4 { step(&mut s, &mut c, &mut host, &mut remote); }
        assert_eq!(host.actors[actor(&host)].body.stance, 2);
        // Chi ospita qui non preme nulla e si rialzerebbe al passo dopo: la si imposta subito prima dell'invio.
        for (stance, shield) in [(1, false), (3, true), (2, false)] {
            for _ in 0..4 {
                let h = host.actors.iter_mut().find(|a| a.id == other).unwrap();
                (h.body.stance, h.shield) = (stance, shield);
                s.send(&host);
                std::thread::sleep(Duration::from_millis(10));
                c.receive(&mut remote);
            }
            let seen = remote.actors.iter().find(|a| a.id == other).unwrap();
            assert_eq!((seen.body.stance, seen.shield), (stance, shield));
        }
        let i = actor(&remote);
        remote.actors[i].body.stance = 0;
        c.throw(21, true);
        let mut flying = false;
        for _ in 0..150 { step(&mut s, &mut c, &mut host, &mut remote); flying |= remote.nades.iter().any(|n| n.kind == 21); }
        assert!(flying);
        let a = &remote.actors[actor(&remote)];
        assert_eq!(a.nades, [0, 0, 1, 1, 0], "un solo lancio anche se la richiesta si ripete");
        assert!(a.blind > 0.5, "accecato: {}", a.blind);

        c.throw(22, false);
        for _ in 0..200 { step(&mut s, &mut c, &mut host, &mut remote); }
        assert_eq!((remote.zones.len(), remote.zones[0].cells.clone()), (1, host.zones[0].cells.clone()), "stessa nuvola da entrambe le parti");
        assert!((remote.zones[0].age - host.zones[0].age).abs() < 0.2);
    }

    #[test]
    fn round_squadre_e_bomba_in_rete() {
        use crate::bomb::{Bomb, Reason, PLANT};
        let (mut s, mut c) = local();
        let (mut host, mut remote) = cqb(&mut c, &mut s);
        let me = c.id;
        let same = |a: &World, b: &World| {
            let (x, y) = (&a.siege, &b.siege);
            assert_eq!((x.round, x.score, x.attack, x.bomb, x.last, x.winner, x.rules.rounds), (y.round, y.score, y.attack, y.bomb, y.last, y.winner, y.rules.rounds));
            assert!((x.clock - y.clock).abs() < 0.1 && x.at.distance(y.at) < 0.1);
            for p in &a.actors { assert_eq!(p.squad, b.actors.iter().find(|q| q.id == p.id).unwrap().squad); }
        };
        same(&host, &remote);
        assert_ne!(host.actors[0].squad, host.actors.iter().find(|a| a.id == me).unwrap().squad, "chi entra va nella squadra vuota");
        assert_eq!(host.siege.sites, remote.siege.sites);
        // chi si collega innesca tenendo premuto il tasto
        host.siege.attack = host.actors.iter().find(|a| a.id == me).unwrap().squad;
        host.siege.bomb = Bomb::Carried(me);
        let (lo, hi) = host.siege.sites[0];
        let spot = vec3((lo.x + hi.x) * 0.5, 0.1, (lo.z + hi.z) * 0.5);
        host.actors.iter_mut().find(|a| a.id == me).unwrap().spawn += 1;
        host.actors.iter_mut().find(|a| a.id == me).unwrap().body.pos = spot;
        for _ in 0..3 { step(&mut s, &mut c, &mut host, &mut remote); }
        remote.actors.iter_mut().find(|a| a.id == me).unwrap().using = true;
        for _ in 0..(PLANT / crate::physics::TICK) as usize + 8 { step(&mut s, &mut c, &mut host, &mut remote); }
        assert_eq!(host.siege.bomb, Bomb::Planted);
        same(&host, &remote);
        host.siege.fuse = 0.01;
        for _ in 0..4 { step(&mut s, &mut c, &mut host, &mut remote); }
        same(&host, &remote);
        assert_eq!(remote.siege.last.unwrap().1, Reason::Blast);
        // in stanza si puo' chiedere l'altra squadra
        host.lobby = true;
        let now = host.actors.iter().find(|a| a.id == me).unwrap().squad;
        c.squad = 2 - now;
        for _ in 0..3 { step(&mut s, &mut c, &mut host, &mut remote); }
        assert_eq!(remote.actors.iter().find(|a| a.id == me).unwrap().squad, 1 - now);
    }

    #[test]
    fn ricarica_zona_e_pronto_in_rete() {
        let (mut s, mut c) = local();
        let (mut host, mut remote) = cqb(&mut c, &mut s);
        let me = c.id;
        let text = crate::maps::all().into_iter().find(|m| m.0.starts_with("Magazzino")).unwrap().1;
        std::thread::sleep(Duration::from_secs(2)); // chi gioca non accetta mappe una dietro l'altra
        host.load(&text);
        for _ in 0..80 { step(&mut s, &mut c, &mut host, &mut remote); }
        assert_eq!(remote.text, text);
        let find = |w: &World| w.actors.iter().position(|a| a.id == me).unwrap();
        let side = host.siege.side(host.actors[find(&host)].squad) as usize;
        assert_eq!(remote.siege.zones[side], host.siege.zones[side]);
        // zona: chi ospita sposta il giocatore, che riprende la posizione
        c.zone = 3;
        for _ in 0..6 { step(&mut s, &mut c, &mut host, &mut remote); }
        let (a, b) = (&host.actors[find(&host)], &remote.actors[find(&remote)]);
        assert!(host.siege.zones[side][2].contains(&a.body.pos) && a.body.pos.distance(b.body.pos) < 1.0, "{} {}", a.body.pos, b.body.pos);
        assert_eq!(b.zone[side], 2);
        // pronti tutti e due: si comincia
        host.actors[0].ready = true;
        assert!(host.start > 10.0);
        c.ready = true;
        for _ in 0..4 { step(&mut s, &mut c, &mut host, &mut remote); }
        assert!(host.start <= crate::bomb::READY && remote.actors[find(&remote)].ready);
        host.start = 0.0;
        // caricatore: colpi, richiesta e fine della ricarica
        let i = find(&host);
        host.actors[i].mag = [2, 7, 30];
        step(&mut s, &mut c, &mut host, &mut remote);
        let k = find(&remote);
        remote.actors[k].weapon = 10;
        remote.actors[k].want_reload = true;
        for _ in 0..3 { step(&mut s, &mut c, &mut host, &mut remote); }
        assert_eq!(remote.actors[find(&remote)].mag, [2, 7, 30]);
        assert!(remote.actors[find(&remote)].reload > 1.0);
        let k = find(&remote);
        remote.actors[k].want_reload = false;
        for _ in 0..160 { step(&mut s, &mut c, &mut host, &mut remote); }
        assert_eq!((remote.actors[find(&remote)].mag, remote.actors[find(&remote)].reload), ([2, 30, 30], 0.0));
    }

    #[test]
    fn un_client_modificato_non_ottiene_nulla() {
        let (mut s, mut c) = local();
        let (mut host, mut remote) = cqb(&mut c, &mut s);
        let me = c.id;
        let grab = |w: &World| { let a = w.actors.iter().find(|a| a.id == me).unwrap(); (a.owned, a.pouch, a.nades) };
        let good = grab(&host);
        for (weapons, grenades) in [([6, 3, 8], [0; 5]), ([10, 11, 9], [4, 0, 0, 0, 0]), ([10, 11, 9], [1, 2, 1, 1, 1]), ([255, 0, 0], [0; 5]), ([10, 11, 9], [255; 5])] {
            c.send_loadout(Kit { weapons, grenades });
            step(&mut s, &mut c, &mut host, &mut remote);
            assert_eq!(grab(&host), good, "{weapons:?} {grenades:?}");
        }
        // Granata mai avuta, raffica di richieste, valori assurdi, pacchetti troncati o enormi.
        c.throw(24, true);
        step(&mut s, &mut c, &mut host, &mut remote);
        assert!(host.nades.is_empty());
        for _ in 0..20 { c.throw(21, true); step(&mut s, &mut c, &mut host, &mut remote); }
        assert_eq!((host.nades.len(), grab(&host).2[1]), (1, 1), "la cadenza la decide chi ospita");
        let spawn = c.spawn as f32;
        for bad in [vec![MAGIC, spawn, f32::NAN, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 99.0, 41.0, 0.0, 0.0], vec![MAGIC, spawn, 0.0, 0.0, 0.0, f32::INFINITY, 0.0, 0.0, 10.0, 0.0, 20.0, 99.0, 41.0, 0.0, 0.0],
            vec![MAGIC, spawn, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 20.0, 99.0, 1e9, 0.0, 0.0], vec![MAGIC; 14], vec![MAGIC; 16], vec![MAGIC; 3900]] {
            let before = (grab(&host), host.nades.len());
            c.post(pack(&bad));
            std::thread::sleep(Duration::from_millis(10));
            s.receive(&mut host);
            assert_eq!((grab(&host), host.nades.len()), before);
        }
        for raw in [&b"LOADOUT!"[..], b"LOADOUT!\x0a\x0b\x09", b"LOADOUT!\x0a\x0b\x09\x01\x01\x01\x01\x01\x01", b"\0LOAD:10,11,9,1,1,1,1,1"] {
            c.post(raw.to_vec());
        }
        std::thread::sleep(Duration::from_millis(10));
        s.receive(&mut host);
        assert_eq!(grab(&host).0, good.0);
        // Fuori dal CQB nessuna granata, nemmeno se richiesta.
        host.mode = Mode::Host;
        c.send_loadout(Kit { weapons: [6, 3, 8], grenades: [1, 0, 0, 0, 0] });
        c.throw(21, true);
        let flying = host.nades.len();
        step(&mut s, &mut c, &mut host, &mut remote);
        assert!(host.nades.len() <= flying);
        assert_eq!(remote.mode, Mode::Host);
    }

    #[test]
    fn versioni_diverse_ricevono_un_avviso() {
        let (mut s, mut c) = local();
        let mut host = World::new(Mode::Host);
        // Vecchio giocatore verso nuovo host: non entra e riceve la risposta.
        let _ = c.socket.send_to(&pack(&[1234.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 6.0, 0.0]), c.server);
        std::thread::sleep(Duration::from_millis(20));
        s.receive(&mut host);
        assert!(s.clients.is_empty() && s.stranger.is_some());
        let mut buf = [0u8; 64];
        std::thread::sleep(Duration::from_millis(10));
        assert_eq!(c.socket.recv(&mut buf).map(|n| buf[..n].to_vec()).unwrap(), VERSION);
        // Nuovo giocatore verso host di un'altra versione.
        for reply in [&b"PUNCH"[..], b"VERSION!9999"] {
            c.mismatch = false;
            let _ = s.socket.send_to(reply, ("127.0.0.1", c.socket.local_addr().unwrap().port()));
            std::thread::sleep(Duration::from_millis(10));
            c.receive(&mut host);
            assert!(c.mismatch);
        }
        // Pacchetto di stato con conteggi falsi: ignorato senza errori.
        let mut v = vec![0.0; HEAD];
        (v[0], v[9], v[10]) = (MAGIC, 32.0, 16.0);
        let _ = s.socket.send_to(&pack(&v), ("127.0.0.1", c.socket.local_addr().unwrap().port()));
        std::thread::sleep(Duration::from_millis(10));
        c.receive(&mut host);
        assert_eq!(c.id, u32::MAX);
    }

    fn wait() { std::thread::sleep(Duration::from_millis(12)); }
    fn state_of(spawn: u32, pos: [f32; 3]) -> Vec<u8> { pack(&[MAGIC, spawn as f32, pos[0], pos[1], pos[2], 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]) }

    #[test]
    fn senza_gettone_non_si_entra_e_la_risposta_e_piu_corta() {
        let (mut s, mut c) = local();
        let mut host = World::new(Mode::Host);
        // Mittente falsificato: non vede la risposta, quindi manda sempre un gettone sbagliato.
        for _ in 0..5 { c.token = 77; c.post(state_of(0, [0.0; 3])); wait(); s.receive(&mut host); s.send(&host); }
        assert!(s.clients.is_empty());
        let (mut buf, mut got) = ([0u8; 2000], 0);
        while let Ok(n) = c.socket.recv(&mut buf) { got += n; }
        assert!(got > 0 && got < 5 * 64, "risposti {got} byte a 5 richieste da 64");
        // Con il gettone vero si entra.
        let mut remote = World::new(Mode::Host);
        for _ in 0..4 { c.send(None, false); wait(); s.receive(&mut host); s.send(&host); c.receive(&mut remote); }
        assert_eq!(s.clients.len(), 1);
        // Un vecchio pacchetto registrato e rimandato non vale piu'.
        let yaw = |w: &World| w.actors.iter().find(|a| a.id == c.id).unwrap().yaw;
        let before = yaw(&host);
        let mut old = pack(&[MAGIC, c.spawn as f32, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        old.extend(c.token.to_le_bytes());
        old.extend((c.seq - 1).to_le_bytes());
        let _ = c.socket.send_to(&old, c.server);
        wait();
        s.receive(&mut host);
        assert_eq!(yaw(&host), before);
    }

    #[test]
    fn stun_falso_nomi_rubati_e_amici_assurdi() {
        let (mut s, mut c) = local();
        let mut host = World::new(Mode::Host);
        let mut fake = vec![1, 1, 0, 12];
        fake.extend(COOKIE);
        fake.extend(*b"quakelike123");
        fake.extend([0, 0x20, 0, 8, 0, 1, 1, 2, 3, 4, 5, 6]);
        let _ = c.socket.send_to(&fake, c.server);
        wait();
        s.receive(&mut host);
        assert_eq!(s.nat.code, "", "solo il server STUN interrogato puo' dire il nostro indirizzo");
        s.nat.stun = Some("9.9.9.9:19302".parse().unwrap());
        assert!(s.nat.reply(&fake, "9.9.9.9:19302".parse().unwrap()) && s.nat.code.is_empty(), "numero della domanda sbagliato");
        fake[8..20].copy_from_slice(&s.nat.ticket);
        assert!(s.nat.reply(&fake, "9.9.9.9:19302".parse().unwrap()) && !s.nat.code.is_empty());

        s.set_host_name("Simone");
        s.order(&mut host, 5, Message::Name("sIMONE".into()));
        s.order(&mut host, 6, Message::Name("Ada".into()));
        assert_eq!((s.names[&5].as_str(), s.names[&6].as_str()), ("sIMONE (5)", "Ada"));
        assert_eq!(clean("a\u{202e}b\n\u{200b}c ", 20), "abc");
        c.post([b"CHAT!".as_slice(), &[b'x'; 401]].concat());

        for bad in ["0.0.0.0:5", "127.0.0.1:5", "224.0.0.1:5", "255.255.255.255:5", "8.8.8.8:0", "[::1]:5"] { s.add_friend(bad.parse().unwrap()); }
        assert!(s.friends.is_empty());
        for i in 1..60 { s.add_friend(format!("8.8.8.{i}:5000").parse().unwrap()); }
        assert_eq!(s.friends.len(), 16);
    }

    /// Chi e' collegato cade nel percorso e si ritrova alla partenza; senza armi e senza bot.
    #[test]
    fn caduta_nel_percorso_in_rete() {
        let (mut s, mut c) = local();
        s.bot_count = 4;
        let mut host = World::new(Mode::Host);
        host.load(&crate::maps::load("canyon-surf").unwrap());
        host.start = 0.0;
        let mut remote = World::new(Mode::Host);
        remote.actors.clear();
        for _ in 0..80 { step(&mut s, &mut c, &mut host, &mut remote); }
        let me = c.id;
        assert!(me != u32::MAX && !remote.course.is_empty() && host.actors.iter().all(|a| !a.bot));
        let home = crate::course::point(&host.course[0]);
        let near = |w: &World| w.actors.iter().find(|a| a.id == me).unwrap().body.pos.distance(home) < 100.0;
        assert!(near(&host) && near(&remote));
        let (mut fallen, mut back) = (false, false);
        for _ in 0..300 {
            let map = remote.map.clone();
            let a = remote.actors.iter_mut().find(|a| a.id == me).unwrap();
            a.body.tick(&crate::physics::Input { forward: if fallen { 0.0 } else { 1.0 }, yaw: 0.6, ..Default::default() }, &map);
            fallen |= a.body.pos.y < home.y - 150.0;
            step(&mut s, &mut c, &mut host, &mut remote);
            back |= fallen && near(&remote);
        }
        assert!(fallen && back, "{fallen} {back}");
    }

    #[test]
    fn chi_si_teletrasporta_viene_riportato_indietro() {
        let (mut s, mut c) = local();
        let (mut host, mut remote) = cqb(&mut c, &mut s);
        let me = c.id;
        let at = |w: &World| w.actors.iter().find(|a| a.id == me).unwrap().body.pos;
        let home = at(&host);
        let mut back = false;
        for _ in 0..70 {
            remote.actors.iter_mut().find(|a| a.id == me).unwrap().body.pos = vec3(-700.0, 0.1, 700.0);
            step(&mut s, &mut c, &mut host, &mut remote);
            assert!(at(&host).distance(home) < 60.0, "{}", at(&host));
            back |= at(&remote).distance(home) < 60.0;
        }
        assert!(back, "anche il giocatore torna al suo posto");
    }

    /// Pacchetti casuali e pacchetti buoni rovinati: nessun panic, nessun valore fuori dai limiti.
    #[test]
    fn fuzz_dei_pacchetti() {
        let rng = macroquad::rand::RandGenerator::new();
        rng.srand(20260727);
        let mut state = vec![0.0; HEAD + ACTOR + 7 + 7 + 6 + 7];
        (state[0], state[2], state[3], state[9], state[10]) = (MAGIC, 1.0, 1.0, 1.0, 1.0);
        (state[HEAD + ACTOR + 7], state[HEAD + ACTOR + 14 + 1]) = (21.0, 23.0);
        assert!(server_state(&state).is_some());
        let tail = [0u8; TRAILER];
        let seeds: Vec<Vec<u8>> = vec![[&state_of(1, [0.0; 3])[..], &tail].concat(), [&b"LOADOUT!\x0a\x0b\x09\0\0\0\0\0"[..], &tail].concat(),
            [&b"CHAT!ciao"[..], &tail].concat(), [&b"PLAYERNAME!1234Ada"[..], &tail].concat(), pack(&state)];
        let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.0, 1e30, -1e30, 0.5, 65535.0, 4294967296.0, f32::MIN_POSITIVE];
        let mut nat = Nat { stun: Some("9.9.9.9:1".parse().unwrap()), ..Default::default() };
        let (mut accepted, mut states) = (0, 0);
        for i in 0..200_000 {
            let mut p = seeds[i % seeds.len()].clone();
            for _ in 0..rng.gen_range(0, 4) {
                let k = rng.gen_range(0, p.len());
                match rng.gen_range(0, 4) {
                    0 => p[k] = rng.gen_range(0, 256) as u8,
                    1 if p.len() >= 8 => { let k = k.min(p.len() - 4) / 4 * 4; p[k..k + 4].copy_from_slice(&odd[rng.gen_range(0, odd.len())].to_le_bytes()); }
                    2 => p.truncate(k.max(1)),
                    _ => p.extend((0..rng.gen_range(1, 40)).map(|_| rng.gen_range(0, 256) as u8)),
                }
            }
            if let Some((message, ..)) = client_message(&p) {
                accepted += 1;
                match message {
                    Message::State(v) => assert!(v.iter().all(|x| x.is_finite()) && v[2..5].iter().all(|x| x.abs() <= 100_000.0)),
                    Message::Chat(t) => assert!(t.chars().count() <= 100 && !t.chars().any(char::is_control)),
                    Message::Name(t) => assert!(t.chars().count() <= 20 && !t.is_empty()),
                    Message::Loadout(_) => {}
                }
            }
            let v = unpack(&p);
            if let Some([a, b, c, d]) = server_state(&v) { states += 1; assert!(HEAD <= a && a <= b && b <= c && c <= d && d <= v.len()); }
            other_version(&p);
            let mut stun = [&[1u8, 1, 0, 0][..], &COOKIE, &[0; 12]].concat();
            stun.extend(&p);
            nat.reply(&stun, "9.9.9.9:1".parse().unwrap());
        }
        assert!(accepted > 10_000 && states > 1_000, "{accepted} {states}: il fuzz deve toccare anche i pacchetti validi");
    }
}
