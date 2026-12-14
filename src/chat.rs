use macroquad::prelude::*;
use std::{
    collections::VecDeque,
    io::{Read, Write},
    net::{TcpStream, ToSocketAddrs},
    time::{Duration, Instant},
};

const MAX_MESSAGE: usize = 180;
const MAX_HISTORY: usize = 8;

pub struct ChatClient {
    endpoint: String,
    stream: Option<TcpStream>,
    retry_at: Instant,
    last_keepalive: Instant,
    messages: VecDeque<(String, f64)>,
    input: String,
    pub open: bool,
    focused: bool,
    keyboard: bool,
    pub status: String,
    buffer: Vec<u8>,
}

impl ChatClient {
    pub fn new() -> Self {
        let configured = std::fs::read_to_string("quacher.chat").unwrap_or_default();
        let endpoint = configured.trim();
        let endpoint = if endpoint.is_empty() {
            option_env!("QUACHER_CHAT_SERVER").unwrap_or("127.0.0.1:27501").to_string()
        } else {
            endpoint.to_string()
        };
        Self {
            endpoint,
            stream: None,
            retry_at: Instant::now(),
            last_keepalive: Instant::now(),
            messages: VecDeque::new(),
            input: String::new(),
            open: false,
            focused: false,
            keyboard: false,
            status: "Chat non configurata".into(),
            buffer: Vec::new(),
        }
    }

    fn connect(&mut self, name: &str) {
        if self.endpoint.is_empty() || Instant::now() < self.retry_at { return; }
        self.retry_at = Instant::now() + Duration::from_secs(5);
        let addr = self.endpoint.to_socket_addrs().ok().and_then(|mut a| a.next());
        let Some(addr) = addr else {
            self.status = "Indirizzo chat non valido".into();
            return;
        };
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
                    Ok(0) => {
                        self.stream = None;
                        self.status = "Disconnesso".into();
                        break;
                    }
                    Ok(n) => {
                        self.buffer.extend_from_slice(&bytes[..n]);
                        while let Some(end) = self.buffer.iter().position(|b| *b == b'\n') {
                            let line = String::from_utf8_lossy(&self.buffer[..end]).to_string();
                            self.buffer.drain(..=end);
                            if let Some(msg) = line.strip_prefix("MSG\t") {
                                let mut p = msg.splitn(2, '\t');
                                let who = clean(p.next().unwrap_or("?"), 20);
                                let body = clean(p.next().unwrap_or(""), MAX_MESSAGE);
                                self.messages.push_back((format!("{who}: {body}"), get_time()));
                                while self.messages.len() > MAX_HISTORY { self.messages.pop_front(); }
                            }
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(_) => {
                        self.stream = None;
                        self.status = "Disconnesso".into();
                        break;
                    }
                }
            }
        }
    }

    pub fn toggle(&mut self) {
        if self.open {
            self.close();
        } else {
            self.open = true;
            self.focused = !cfg!(target_os = "android");
        }
    }

    pub fn close(&mut self) {
        self.open = false;
        self.focused = false;
        self.hide_keyboard();
    }

    fn hide_keyboard(&mut self) {
        if self.keyboard {
            #[cfg(target_os = "android")]
            miniquad::window::show_keyboard(false);
            self.keyboard = false;
        }
    }

    fn send(&mut self) {
        let message = clean(&self.input, MAX_MESSAGE);
        if !message.trim().is_empty() {
            if self.stream.is_some() {
                self.send_line(&format!("SAY\t{message}"));
                self.input.clear();
            } else {
                self.status = "Chat non connessa".into();
            }
        }
        self.focused = false;
        self.hide_keyboard();
    }

    // Gestisce il pulsante touch, il campo di testo e i comandi di invio.
    // Restituisce true quando ESC è stato usato per chiudere la chat.
    pub fn frame(&mut self, name: &str) -> bool {
        let (mx, my) = mouse_position();
        let pressed = is_mouse_button_pressed(MouseButton::Left);

        #[cfg(target_os = "android")]
        {
            if !self.open {
                let x = screen_width() - 88.0;
                if pressed && mx >= x && mx <= x + 76.0 && my >= 10.0 && my <= 46.0 {
                    self.open = true;
                    self.focused = false;
                }
            } else {
                let (x, y, w, h) = self.panel_rect();
                if pressed && mx >= x + w - 34.0 && mx <= x + w && my >= y && my <= y + 34.0 {
                    self.close();
                } else if pressed && mx >= x + 10.0 && mx <= x + w - 78.0
                    && my >= y + h - 48.0 && my <= y + h - 8.0 {
                    self.focused = true;
                    if !self.keyboard {
                        miniquad::window::show_keyboard(true);
                        self.keyboard = true;
                    }
                } else if pressed && mx >= x + w - 70.0 && mx <= x + w - 8.0
                    && my >= y + h - 48.0 && my <= y + h - 8.0 {
                    self.send();
                }
            }
        }

        #[cfg(not(target_os = "android"))]
        {
            if self.open && pressed {
                let (x, y, w, h) = self.panel_rect();
                if mx >= x + w - 34.0 && mx <= x + w && my >= y && my <= y + 34.0 {
                    self.close();
                } else if mx >= x + 10.0 && mx <= x + w - 78.0
                    && my >= y + h - 48.0 && my <= y + h - 8.0 {
                    self.focused = true;
                } else if mx >= x + w - 70.0 && mx <= x + w - 8.0
                    && my >= y + h - 48.0 && my <= y + h - 8.0 {
                    self.send();
                }
            }
        }

        let mut consumed_escape = false;
        if self.open && self.focused {
            if is_key_pressed(KeyCode::Escape) {
                self.close();
                consumed_escape = true;
            } else {
                while let Some(c) = get_char_pressed() {
                    if !c.is_control() && self.input.chars().count() < MAX_MESSAGE {
                        self.input.push(c);
                    }
                }
                if is_key_pressed(KeyCode::Backspace) { self.input.pop(); }
                if is_key_pressed(KeyCode::Enter) { self.send(); }
            }
        }
        self.update(name);
        consumed_escape
    }

    fn panel_rect(&self) -> (f32, f32, f32, f32) {
        #[cfg(target_os = "android")]
        {
            let w = 300.0f32.min(screen_width() - 20.0).max(220.0);
            let h = 190.0f32.min(screen_height() - 60.0).max(150.0);
            (screen_width() - w - 10.0, 54.0, w, h)
        }
        #[cfg(not(target_os = "android"))]
        {
            let w = 480.0f32.min(screen_width() - 32.0).max(260.0);
            let h = 260.0f32.min(screen_height() - 32.0).max(180.0);
            ((screen_width() - w) * 0.5, 28.0, w, h)
        }
    }

    pub fn draw_button(&self) {
        #[cfg(target_os = "android")]
        if !self.open {
            let x = screen_width() - 88.0;
            draw_rectangle(x, 10.0, 76.0, 36.0, Color::new(0.02, 0.08, 0.13, 0.88));
            draw_rectangle_lines(x, 10.0, 76.0, 36.0, 1.5, SKYBLUE);
            draw_text("CHAT", x + 14.0, 34.0, 18.0, WHITE);
        }
    }

    pub fn draw(&self) {
        if !self.open { return; }
        let (x, y, w, h) = self.panel_rect();
        draw_rectangle(x, y, w, h, Color::new(0.015, 0.02, 0.035, 0.94));
        draw_rectangle_lines(x, y, w, h, 1.5, SKYBLUE);
        draw_text("CHAT GLOBALE", x + 12.0, y + 24.0, 20.0, GOLD);
        draw_text("×", x + w - 27.0, y + 24.0, 22.0, WHITE);
        draw_text(&self.status, x + 12.0, y + 44.0, 13.0,
            if self.stream.is_some() { GREEN } else { LIGHTGRAY });
        let line_height = 20.0;
        let available = ((h - 108.0) / line_height).floor().max(1.0) as usize;
        for (i, (msg, _)) in self.messages.iter().rev().take(available).collect::<Vec<_>>().into_iter().rev().enumerate() {
            let shown: String = msg.chars().take(if w < 340.0 { 34 } else { 58 }).collect();
            draw_text(&shown, x + 12.0, y + 70.0 + i as f32 * line_height, 15.0, WHITE);
        }
        let iy = y + h - 48.0;
        draw_rectangle(x + 8.0, iy, w - 78.0, 40.0, Color::new(0.08, 0.1, 0.14, 1.0));
        let shown: String = self.input.chars().rev().take(30).collect::<String>().chars().rev().collect();
        draw_text(&format!("{}{}", shown, if self.focused { "|" } else { "…" }), x + 15.0, iy + 25.0, 17.0, WHITE);
        draw_rectangle(x + w - 68.0, iy, 60.0, 40.0, Color::new(0.04, 0.22, 0.28, 1.0));
        draw_text("INVIA", x + w - 61.0, iy + 25.0, 15.0, WHITE);
    }

    pub fn draw_recent(&self) {
        for (i, (msg, at)) in self.messages.iter().rev().take(3).collect::<Vec<_>>().into_iter().rev().enumerate() {
            let age = get_time() - *at;
            if age > 6.0 { continue; }
            let alpha = (1.0 - age / 6.0).clamp(0.0, 1.0) as f32;
            let y = 52.0 + i as f32 * 21.0;
            draw_rectangle(12.0, y - 16.0, 310.0, 21.0, Color::new(0.01, 0.02, 0.035, alpha * 0.62));
            draw_text(&msg.chars().take(38).collect::<String>(), 18.0, y, 16.0,
                Color::new(1.0, 1.0, 1.0, alpha));
        }
    }
}

fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control() && *c != '\t').take(max).collect()
}
