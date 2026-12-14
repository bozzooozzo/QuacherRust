//! "Stanze": i due giochi si scambiano gli indirizzi tramite un server MQTT
//! pubblico e gratuito. Il contenuto è solo offuscato con il codice, non cifrato forte.
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

const LETTERS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

pub fn new_code() -> String {
    (0..8).map(|_| LETTERS[macroquad::rand::gen_range(0, LETTERS.len())] as char).collect()
}

fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

fn scramble(data: &[u8], code: &str) -> Vec<u8> {
    data.iter().enumerate().map(|(i, b)| b ^ (hash(&format!("{code}{i}")) >> 24) as u8).collect()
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
        let broker = std::env::var("QUACHER_BROKER").unwrap_or("broker.hivemq.com:1883".into());
        let base = format!("quacher/{:016x}", hash(&code));
        let (out, sub) = if host { ("h", "g") } else { ("g", "h") };
        let mut addr = String::new();
        // Se la connessione cade, riprova finché la partita è aperta.
        loop {
            let session = || -> std::io::Result<()> {
                let mut s = TcpStream::connect(&broker)?;
                s.set_read_timeout(Some(Duration::from_millis(300)))?;
                let mut hello = text(b"MQTT");
                hello.extend([4, 2, 0, 30]);
                hello.extend(text(format!("q{:016x}", hash(&format!("{code}{host}{:?}", Instant::now())))[..10].as_bytes()));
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
                            msg.extend(scramble(addr.as_bytes(), &code));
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
                    while buf.len() >= 2 && buf.len() >= 2 + (buf[1] & 127) as usize {
                        if buf[1] >= 128 {
                            return Err(std::io::ErrorKind::InvalidData.into());
                        }
                        let p: Vec<u8> = buf.drain(..2 + buf[1] as usize).collect();
                        if p[0] & 0xF0 == 0x30 && p.len() >= 4 {
                            let start = 4 + u16::from_be_bytes([p[2], p[3]]) as usize;
                            if let Some(data) = p.get(start..) {
                                let _ = peer_tx.send(String::from_utf8_lossy(&scramble(data, &code)).into_owned());
                            }
                        }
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
