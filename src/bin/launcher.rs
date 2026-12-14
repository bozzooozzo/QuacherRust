//! Launcher: controlla l'ultima release su GitHub, aggiorna quacher.exe e lo avvia.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use macroquad::prelude::*;
use sha2::{Digest, Sha256};
use std::process::Command;
use std::sync::mpsc::{Sender, channel};

const REPO: &str = "bozzooozzo/QuacherRust";

/// curl è incluso in Windows 10 e 11.
fn curl(args: &[&str]) -> Result<Vec<u8>, String> {
    let mut c = Command::new("curl");
    c.args(["-fsSL", "--connect-timeout", "8", "--max-time", "300", "-A", "QuacherLauncher"]).args(args);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // senza finestra nera
    let out = c.output().map_err(|e| e.to_string())?;
    if out.status.success() { Ok(out.stdout) } else { Err("download non riuscito".into()) }
}

fn update(status: &Sender<String>) -> Result<(), String> {
    let _ = status.send("Controllo aggiornamenti...".into());
    let json = curl(&[&format!("https://api.github.com/repos/{REPO}/releases/latest")])?;
    let json = String::from_utf8_lossy(&json);
    let tag = json.split_once("\"tag_name\"").and_then(|(_, r)| r.split('"').nth(1)).ok_or("risposta non valida")?;
    let current = std::fs::read_to_string("version.txt").unwrap_or_default();
    // Solo le release con tag "v..." sono aggiornamenti.
    if !tag.starts_with('v') || (tag == current.trim() && std::path::Path::new("quacher.exe").exists()) {
        return Ok(());
    }
    let _ = status.send(format!("Scarico la versione {tag}..."));
    let base = format!("https://github.com/{REPO}/releases/download/{tag}/quacher.exe");
    let expected = curl(&[&format!("{base}.sha256")])?;
    let expected = String::from_utf8_lossy(&expected).split_whitespace().next().unwrap_or("").to_lowercase();
    let exe = curl(&[&base])?;
    let found: String = Sha256::digest(&exe).iter().map(|b| format!("{b:02x}")).collect();
    if found != expected {
        return Err("il file scaricato è danneggiato".into());
    }
    std::fs::write("quacher.new", exe).map_err(|e| e.to_string())?;
    std::fs::rename("quacher.new", "quacher.exe").map_err(|_| "chiudi il gioco e riprova".to_string())?;
    std::fs::write("version.txt", tag).map_err(|e| e.to_string())
}

fn window() -> Conf {
    Conf { window_title: "Quacher Launcher".into(), window_width: 560, window_height: 240, window_resizable: false, ..Default::default() }
}

#[macroquad::main(window)]
async fn main() {
    if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
        let _ = std::env::set_current_dir(dir);
    }
    let (tx, rx) = channel();
    let (done_tx, done) = channel();
    std::thread::spawn(move || {
        let _ = done_tx.send(update(&tx));
    });
    let (mut status, mut error) = (String::new(), None::<String>);
    loop {
        let mut play = false;
        while let Ok(s) = rx.try_recv() {
            status = s;
        }
        match done.try_recv() {
            Ok(Ok(())) => play = true,
            Ok(Err(e)) => error = Some(e),
            Err(_) => {}
        }
        clear_background(Color::new(0.05, 0.06, 0.11, 1.0));
        draw_text("QUACHER", 30.0, 70.0, 64.0, GOLD);
        draw_text(&status, 30.0, 120.0, 26.0, WHITE);
        if let Some(e) = &error {
            draw_text(&format!("Aggiornamento saltato: {e}"), 30.0, 150.0, 22.0, ORANGE);
            draw_rectangle(30.0, 170.0, 240.0, 44.0, ORANGE);
            draw_text("Gioca comunque", 58.0, 200.0, 28.0, BLACK);
            let (x, y) = mouse_position();
            play = is_mouse_button_pressed(MouseButton::Left) && Rect::new(30.0, 170.0, 240.0, 44.0).contains(vec2(x, y));
        }
        if play {
            match Command::new(std::env::current_dir().unwrap_or_default().join("quacher.exe")).spawn() {
                Ok(_) => break,
                Err(_) => error = Some("quacher.exe mancante: reinstalla il gioco".into()),
            }
        }
        next_frame().await;
    }
}
