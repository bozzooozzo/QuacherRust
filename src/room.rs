//! "Stanze": i due giochi si scambiano gli indirizzi tramite un server MQTT
//! pubblico e gratuito. Chiunque puo' leggere tutto cio' che ci passa: nome della stanza e messaggi
//! (che contengono indirizzi IP) sono quindi protetti con una chiave ricavata dal codice.
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

const LETTERS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Il codice e' l'unico segreto della stanza: viene dal sistema operativo, non dall'orologio.
pub fn new_code() -> String {
    let bits = crate::net::random();
    (0..8).map(|i| LETTERS[(bits >> (i * 5)) as usize % LETTERS.len()] as char).collect()
}

fn sha(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    for p in parts { h.update((p.len() as u32).to_le_bytes()); h.update(p); }
    h.finalize().into()
}

/// Chiave della stanza. I passaggi ripetuti rendono molto caro provare tutti i codici possibili.
fn key(code: &str) -> [u8; 32] { (0..200_000).fold(sha(&[b"quacher stanza", code.as_bytes()]), |k, _| sha(&[&k])) }

fn topic(key: &[u8; 32]) -> String { sha(&[key, b"nome"])[..12].iter().map(|b| format!("{b:02x}")).collect() }

fn cipher(key: &[u8; 32], nonce: &[u8], data: &[u8]) -> Vec<u8> {
    data.chunks(32).enumerate().flat_map(|(i, c)| {
        let pad = sha(&[key, b"testo", nonce, &[i as u8]]);
        c.iter().zip(pad).map(|(a, b)| a ^ b).collect::<Vec<_>>()
    }).collect()
}

/// numero casuale (8) + firma (8) + testo cifrato. `from` ("h" o "g") impedisce di rimandare a uno il suo messaggio.
fn seal(key: &[u8; 32], from: &str, data: &[u8]) -> Vec<u8> {
    let nonce = crate::net::random().to_le_bytes();
    let body = cipher(key, &nonce, data);
    [&nonce[..], &sha(&[key, b"firma", from.as_bytes(), &nonce, &body])[..8], &body].concat()
}

/// None se il messaggio non viene da chi conosce il codice.
fn unseal(key: &[u8; 32], from: &str, p: &[u8]) -> Option<String> {
    let (nonce, rest) = p.split_at_checked(8)?;
    let (mark, body) = rest.split_at_checked(8)?;
    if body.len() > 64 || sha(&[key, b"firma", from.as_bytes(), nonce, body])[..8] != *mark { return None; }
    String::from_utf8(cipher(key, nonce, body)).ok()
}

/// Toglie dal flusso il prossimo pacchetto MQTT: Ok(None) se non e' ancora arrivato tutto.
fn packet(buf: &mut Vec<u8>) -> std::io::Result<Option<(u8, Vec<u8>)>> {
    let (len, head) = match buf[..] {
        [_, a, ..] if a < 128 => (a as usize, 2),
        [_, a, b, ..] if b < 128 => ((a & 127) as usize + b as usize * 128, 3),
        [_, _, _, ..] => return Err(std::io::ErrorKind::InvalidData.into()), // oltre 16 KB: non e' roba nostra
        _ => return Ok(None),
    };
    if buf.len() < head + len { return Ok(None); }
    let p: Vec<u8> = buf.drain(..head + len).collect();
    Ok(Some((p[0], p[head..].to_vec())))
}

/// Contenuto di un messaggio pubblicato (qualita' 0).
fn published((kind, body): &(u8, Vec<u8>)) -> Option<&[u8]> {
    if kind & 0xF0 != 0x30 { return None; }
    body.get(2 + u16::from_be_bytes([*body.first()?, *body.get(1)?]) as usize..)
}

fn text(s: &[u8]) -> Vec<u8> {
    let mut v = (s.len() as u16).to_be_bytes().to_vec();
    v.extend(s);
    v
}

fn send(s: &mut TcpStream, kind: u8, body: &[u8]) -> std::io::Result<()> {
    let mut p = vec![kind, body.len() as u8]; // i nostri pacchetti stanno sotto i 128 byte
    p.extend(body);
    s.write_all(&p)
}

/// `mine`: il mio indirizzo da annunciare. `peers`: quelli ricevuti dagli altri.
pub struct Room {
    pub mine: Sender<String>,
    pub peers: Receiver<String>,
}

pub fn open(code: &str, host: bool) -> Room {
    let (mine, my_rx) = channel::<String>();
    let (peer_tx, peers) = channel();
    let code = code.to_uppercase();
    std::thread::spawn(move || {
        let key = key(&code);
        let broker = std::env::var("QUACHER_BROKER").unwrap_or("broker.hivemq.com:1883".into());
        let base = format!("quacher/{}", topic(&key));
        let (out, sub) = if host { ("h", "g") } else { ("g", "h") };
        let mut addr = String::new();
        // Se la connessione cade, riprova finché la partita è aperta.
        loop {
            let session = || -> std::io::Result<()> {
                let mut s = TcpStream::connect(&broker)?;
                s.set_read_timeout(Some(Duration::from_millis(300)))?;
                s.set_write_timeout(Some(Duration::from_secs(5)))?;
                let mut hello = text(b"MQTT");
                hello.extend([4, 2, 0, 30]);
                hello.extend(text(format!("q{:09x}", crate::net::random() >> 28).as_bytes()));
                send(&mut s, 0x10, &hello)?;
                let mut req = vec![0, 1];
                req.extend(text(format!("{base}/{sub}").as_bytes()));
                req.push(0);
                send(&mut s, 0x82, &req)?;
                let (mut buf, mut last) = (Vec::new(), None::<Instant>);
                loop {
                    loop {
                        match my_rx.try_recv() {
                            Ok(a) => addr = a,
                            Err(TryRecvError::Empty) => break,
                            Err(TryRecvError::Disconnected) => return Ok(()),
                        }
                    }
                    if last.map_or(true, |t| t.elapsed().as_secs() >= 2) {
                        if addr.is_empty() {
                            send(&mut s, 0xC0, &[])?;
                        } else {
                            let mut msg = text(format!("{base}/{out}").as_bytes());
                            msg.extend(seal(&key, out, addr.as_bytes()));
                            send(&mut s, 0x30, &msg)?;
                            last = Some(Instant::now());
                        }
                    }
                    let mut chunk = [0u8; 512];
                    match s.read(&mut chunk) {
                        Ok(0) => return Err(std::io::ErrorKind::ConnectionAborted.into()),
                        Ok(n) => buf.extend(&chunk[..n]),
                        Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                        Err(e) => return Err(e),
                    }
                    while let Some(p) = packet(&mut buf)? {
                        if let Some(peer) = published(&p).and_then(|m| unseal(&key, sub, m)) { let _ = peer_tx.send(peer); }
                    }
                }
            };
            let mut session = session;
            if session().is_ok() {
                return;
            }
            std::thread::sleep(Duration::from_secs(3));
        }
    });
    Room { mine, peers }
}

/// Indirizzo nella rete di casa.
pub fn lan_ip() -> Option<std::net::IpAddr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("8.8.8.8:80").ok()?;
    s.local_addr().ok().map(|a| a.ip())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i_codici_non_si_possono_prevedere() {
        macroquad::rand::srand(7);
        let a = new_code();
        macroquad::rand::srand(7);
        assert_ne!(a, new_code(), "il codice non deve dipendere dall'orologio");
        assert!(a.len() == 8 && a.bytes().all(|c| LETTERS.contains(&c)));
    }

    #[test]
    fn i_messaggi_sono_leggibili_solo_con_il_codice() {
        let (k, other) = (key("ABCDEFGH"), key("ABCDEFGJ"));
        let peer = "203.0.113.255:65535,192.168.100.200:27500";
        let m = seal(&k, "h", peer.as_bytes());
        assert_eq!(unseal(&k, "h", &m).as_deref(), Some(peer));
        assert_eq!((unseal(&other, "h", &m), unseal(&k, "g", &m)), (None, None));
        assert_ne!(topic(&k), topic(&other));
        for i in 0..m.len() { let mut bad = m.clone(); bad[i] ^= 1; assert_eq!(unseal(&k, "h", &bad), None); }
        // tutto deve stare nel pacchetto piccolo che sappiamo scrivere
        assert!(2 + 8 + 24 + 2 + m.len() < 128);
    }

    #[test]
    fn fuzz_del_flusso_mqtt() {
        let rng = macroquad::rand::RandGenerator::new();
        rng.srand(99);
        for _ in 0..20_000 {
            let mut buf: Vec<u8> = (0..rng.gen_range(0, 200)).map(|_| if rng.gen_range(0, 3) == 0 { 0x30 } else { rng.gen_range(0, 256) as u8 }).collect();
            while let Ok(Some(p)) = packet(&mut buf) { if let Some(m) = published(&p) { assert_eq!(unseal(&[0; 32], "h", m), None); } }
        }
        // Un messaggio lungo di un estraneo si salta senza far cadere la stanza.
        let mut buf = [&[0x30, 0x80, 0x02][..], &[0; 256], &[0x30, 3, 0, 1, b'x']].concat();
        assert_eq!(packet(&mut buf).unwrap().unwrap().1.len(), 256);
        assert_eq!(published(&packet(&mut buf).unwrap().unwrap()), Some(&[][..]));
    }

    /// Due giocatori veri attraverso un finto servizio che inoltra i messaggi (con un disturbatore in mezzo).
    #[test]
    fn i_due_giocatori_si_trovano() {
        let service = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        // SAFETY: nessun altro test legge o scrive questa variabile.
        unsafe { std::env::set_var("QUACHER_BROKER", service.local_addr().unwrap().to_string()) };
        let (host, guest) = (open("abcdefgh", true), open("ABCDEFGH", false));
        let (a, b) = (service.accept().unwrap().0, service.accept().unwrap().0);
        for (mut from, mut to) in [(a.try_clone().unwrap(), b.try_clone().unwrap()), (b, a)] {
            std::thread::spawn(move || {
                let (mut buf, mut chunk) = (vec![], [0; 512]);
                while let Ok(n @ 1..) = from.read(&mut chunk) {
                    buf.extend(&chunk[..n]);
                    while let Ok(Some((kind, body))) = packet(&mut buf) {
                        if kind == 0x30 { let _ = send(&mut to, 0x30, b"\0\x01xspazzatura"); let _ = send(&mut to, kind, &body); }
                    }
                }
            });
        }
        host.mine.send("203.0.113.1:1000,10.0.0.1:27500".into()).unwrap();
        guest.mine.send("203.0.113.2:2000,10.0.0.2:27500".into()).unwrap();
        let wait = Duration::from_secs(20);
        assert_eq!(host.peers.recv_timeout(wait).as_deref(), Ok("203.0.113.2:2000,10.0.0.2:27500"));
        assert_eq!(guest.peers.recv_timeout(wait).as_deref(), Ok("203.0.113.1:1000,10.0.0.1:27500"));
    }
}
