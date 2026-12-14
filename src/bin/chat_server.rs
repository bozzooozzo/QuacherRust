use std::{collections::HashMap, io::{BufRead, BufReader, Write}, net::{TcpListener, TcpStream}, sync::{Arc, Mutex}, thread, time::{Duration, Instant}};

const MAX_MESSAGE: usize = 180;
const MAX_NAME: usize = 20;
type Clients = Arc<Mutex<HashMap<usize, TcpStream>>>;
type History = Arc<Mutex<Vec<String>>>;

fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control() && *c != '\t').take(max).collect()
}

fn main() -> std::io::Result<()> {
    let addr = std::env::var("QUACHER_CHAT_BIND").unwrap_or_else(|_| "0.0.0.0:27501".into());
    let listener = TcpListener::bind(&addr)?;
    let clients: Clients = Arc::new(Mutex::new(HashMap::new()));
    let history: History = Arc::new(Mutex::new(Vec::new()));
    let next_id = Arc::new(std::sync::atomic::AtomicUsize::new(1));
    println!("Quacher global chat listening on {addr}");
    for incoming in listener.incoming() {
        let stream = incoming?;
        let _ = stream.set_nodelay(true);
        let id = next_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let clients = Arc::clone(&clients);
        let history = Arc::clone(&history);
        thread::spawn(move || {
            let Ok(write_stream) = stream.try_clone() else { return; };
            let _ = write_stream.set_write_timeout(Some(Duration::from_millis(500)));
            if let Ok(mut map) = clients.lock() { map.insert(id, write_stream); }
            if let Ok(saved) = history.lock() {
                if let Ok(mut map) = clients.lock() {
                    if let Some(out) = map.get_mut(&id) {
                        for line in saved.iter() { let _ = writeln!(out, "{line}"); }
                    }
                }
            }
            let mut reader = BufReader::new(stream);
            let mut name = "Player".to_string();
            let mut last_message = Instant::now() - Duration::from_secs(2);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let line = line.trim_end_matches(['\r', '\n']);
                        if let Some(raw) = line.strip_prefix("JOIN\t") {
                            name = clean(raw, MAX_NAME);
                            if name.trim().is_empty() { name = "Player".into(); }
                        } else if let Some(raw) = line.strip_prefix("SAY\t") {
                            let body = clean(raw, MAX_MESSAGE);
                            if body.trim().is_empty() || last_message.elapsed() < Duration::from_millis(800) { continue; }
                            last_message = Instant::now();
                            let packet = format!("MSG\t{}\t{}", name, body);
                            if let Ok(mut saved) = history.lock() {
                                saved.push(packet.clone());
                                if saved.len() > 30 { saved.remove(0); }
                            }
                            if let Ok(mut peers) = clients.lock() {
                                peers.retain(|_, peer| writeln!(peer, "{packet}").is_ok());
                            }
                        } else if line == "PING" { /* keepalive */ }
                    }
                }
            }
            if let Ok(mut peers) = clients.lock() { peers.remove(&id); }
        });
    }
    Ok(())
}
