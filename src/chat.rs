use macroquad::prelude::*;
use std::{collections::VecDeque, io::{Read, Write}, net::{SocketAddr, TcpStream, ToSocketAddrs}, time::{Duration, Instant}};

const MAX_MESSAGE: usize = 180;
const MAX_HISTORY: usize = 8;

pub struct ChatClient {
    endpoint: String,
    stream: Option<TcpStream>,
    retry_at: Instant,
    last_keepalive: Instant,
    messages: VecDeque<String>,
    input: String,
    pub open: bool,
    keyboard: bool,
    pub status: String,
    buffer: Vec<u8>,
}

impl ChatClient {
    pub fn new() -> Self {
        let endpoint = std::fs::read_to_string("quacher.chat").unwrap_or_default().trim().to_string();
        let endpoint = if endpoint.is_empty() { option_env!("QUACHER_CHAT_SERVER").unwrap_or("127.0.0.1:27501").to_string() } else { endpoint };
        Self { endpoint, stream: None, retry_at: Instant::now(), last_keepalive: Instant::now(), messages: VecDeque::new(), input: String::new(), open: false, keyboard: false, status: "Chat non configurata".into(), buffer: Vec::new() }
    }

    fn connect(&mut self, name: &str) {
        if self.endpoint.is_empty() || Instant::now() < self.retry_at { return; }
        self.retry_at = Instant::now() + Duration::from_secs(5);
        let addr = self.endpoint.to_socket_addrs().ok().and_then(|mut a| a.next());
        let Some(addr) = addr else { self.status = "Indirizzo chat non valido".into(); return; };
        match TcpStream::connect_timeout(&addr, Duration::from_millis(350)) {
            Ok(stream) => {
                let _ = stream.set_nonblocking(true);
                let _ = stream.set_nodelay(true);
                self.stream = Some(stream);
                self.status = "Connesso".into();
                self.send_line(&format!("JOIN\t{}", clean(name, 20)));
                self.last_keepalive = Instant::now();
            }
            Err(_) => self.status = "Chat offline".into(),
        }
    }

    fn send_line(&mut self, line: &str) {
        if let Some(stream) = self.stream.as_mut() {
            let mut data = line.as_bytes().to_vec();
            data.push(b'\n');
            if stream.write_all(&data).is_err() {
                self.stream = None;
                self.status = "Disconnesso".into();
            }
        }
    }

    pub fn update(&mut self, name: &str) {
        if self.stream.is_none() { self.connect(name); }
        if self.last_keepalive.elapsed() >= Duration::from_secs(15) {
            self.send_line("PING");
            self.last_keepalive = Instant::now();
        }
        let mut bytes = [0u8; 2048];
        if let Some(stream) = self.stream.as_mut() {
            loop {
                match stream.read(&mut bytes) {
                    Ok(0) => { self.stream = None; self.status = "Disconnesso".into(); break; }
                    Ok(n) => {
                        self.buffer.extend_from_slice(&bytes[..n]);
                        while let Some(end) = self.buffer.iter().position(|b| *b == b'\n') {
                            let line = String::from_utf8_lossy(&self.buffer[..end]).to_string();
                            self.buffer.drain(..=end);
                            if let Some(msg) = line.strip_prefix("MSG\t") {
                                let mut p = msg.splitn(2, '\t');
                                let who = p.next().unwrap_or("?");
                                let body = p.next().unwrap_or("");
                                self.messages.push_back(format!("{who}: {body}"));
                                while self.messages.len() > MAX_HISTORY { self.messages.pop_front(); }
                            }
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(_) => { self.stream = None; self.status = "Disconnesso".into(); break; }
                }
            }
        }
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open {
            self.keyboard = true;
            #[cfg(target_os = "android")]
            miniquad::window::show_keyboard(true);
        } else {
            self.hide_keyboard();
        }
    }

    fn hide_keyboard(&mut self) {
        if self.keyboard {
            #[cfg(target_os = "android")]
            miniquad::window::show_keyboard(false);
            self.keyboard = false;
        }
    }

    pub fn input(&mut self, name: &str) {
        if is_key_pressed(KeyCode::Escape) {
            self.open = false;
            self.hide_keyboard();
            return;
        }
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && self.input.chars().count() < MAX_MESSAGE { self.input.push(c); }
        }
        if is_key_pressed(KeyCode::Backspace) { self.input.pop(); }
        if is_key_pressed(KeyCode::Enter) {
            let message = clean(&self.input, MAX_MESSAGE);
            if !message.trim().is_empty() && self.stream.is_some() {
                self.send_line(&format!("SAY\t{message}"));
                self.input.clear();
            }
        }
        self.update(name);
    }

    pub fn draw(&self) {
        let w = (screen_width() * 0.62).clamp(360.0, 680.0).min(screen_width() - 24.0);
        let h = 330.0f32.min(screen_height() - 24.0);
        let x = 18.0;
        let y = 18.0;
        draw_rectangle(x, y, w, h, Color::new(0.015, 0.02, 0.035, 0.94));
        draw_rectangle_lines(x, y, w, h, 2.0, SKYBLUE);
        draw_text("CHAT GLOBALE", x + 16.0, y + 30.0, 24.0, GOLD);
        draw_text(&self.status, x + w - 180.0, y + 28.0, 16.0, LIGHTGRAY);
        for (i, msg) in self.messages.iter().rev().take(8).collect::<Vec<_>>().into_iter().rev().enumerate() {
            draw_text(msg, x + 16.0, y + 66.0 + i as f32 * 25.0, 19.0, WHITE);
        }
        draw_rectangle(x + 12.0, y + h - 54.0, w - 24.0, 40.0, Color::new(0.08, 0.1, 0.14, 1.0));
        draw_text(&format!("{}_", self.input), x + 22.0, y + h - 27.0, 20.0, WHITE);
        draw_text("INVIO: invia   ESC: chiudi", x + 16.0, y + h - 64.0, 14.0, LIGHTGRAY);
    }

    pub fn draw_recent(&self) {
        for (i, msg) in self.messages.iter().rev().take(3).collect::<Vec<_>>().into_iter().rev().enumerate() {
            draw_text(msg, 22.0, 42.0 + i as f32 * 22.0, 18.0, WHITE);
        }
    }
}

fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control() && *c != '\t').take(max).collect()
}
