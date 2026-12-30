//! Launcher: controlla l'ultima release su GitHub, aggiorna quacher.exe e lo avvia.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use macroquad::prelude::*;
use sha2::{Digest, Sha256};
use std::process::Command;
use std::sync::mpsc::{Sender, channel};

const REPO: &str = "bozzooozzo/QuacherRust";

/// Oltre questa grandezza un download non e' il gioco.
const MAX_BYTES: usize = 400_000_000;

/// curl è incluso in Windows 10 e 11: si usa quello di sistema, non uno trovato nella cartella del gioco.
/// Solo HTTPS, anche dopo un rinvio; `-q` ignora le impostazioni di curl dell'utente.
fn curl(url: &str, max: usize) -> Result<Vec<u8>, String> {
    #[cfg(windows)]
    let program = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32\\curl.exe");
    #[cfg(not(windows))]
    let program = "curl";
    let mut c = Command::new(program);
    c.args(["-q", "-fsSL", "--proto", "=https", "--proto-redir", "=https", "--max-redirs", "5", "--connect-timeout", "8", "--max-time", "300", "-A", "QuacherLauncher"])
        .args(["--max-filesize", &max.to_string(), "--", url]);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // senza finestra nera
    let out = c.output().map_err(|e| e.to_string())?;
    if out.status.success() && out.stdout.len() <= max { Ok(out.stdout) } else { Err("download non riuscito".into()) }
}

/// "v0.4.0" -> [0, 4, 0]. Solo numeri: il nome della versione finisce in un indirizzo e in un file.
fn version(tag: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = tag.strip_prefix('v')?.split('.').map(|p| p.parse().ok().filter(|_| p.bytes().all(|c| c.is_ascii_digit()))).collect::<Option<_>>()?;
    parts.try_into().ok()
}

/// Impronta corretta e vero programma Windows?
fn genuine(exe: &[u8], expected: &str) -> bool {
    let found: String = Sha256::digest(exe).iter().map(|b| format!("{b:02x}")).collect();
    exe.starts_with(b"MZ") && found == expected
}

/// Il file finale viene sostituito in un colpo solo, dopo che quello nuovo e' tutto sul disco.
fn replace(path: &str, data: &[u8]) -> std::io::Result<()> {
    let new = format!("{path}.new");
    let mut f = std::fs::File::create(&new)?;
    std::io::Write::write_all(&mut f, data)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(new, path)
}

fn update(status: &Sender<String>) -> Result<(), String> {
    let _ = status.send("Controllo aggiornamenti...".into());
    let json = curl(&format!("https://api.github.com/repos/{REPO}/releases/latest"), 2_000_000)?;
    let json = String::from_utf8_lossy(&json);
    let tag = json.split_once("\"tag_name\"").and_then(|(_, r)| r.split('"').nth(1)).ok_or("risposta non valida")?;
    let current = std::fs::read_to_string("version.txt").unwrap_or_default();
    // Solo le release "vN.N.N" piu' nuove di quella installata: mai tornare a una versione vecchia.
    let Some(latest) = version(tag) else { return Ok(()) };
    if version(current.trim()).is_some_and(|c| latest <= c) && std::path::Path::new("quacher.exe").exists() { return Ok(()); }
    let _ = status.send(format!("Scarico la versione {tag}..."));
    let base = format!("https://github.com/{REPO}/releases/download/{tag}/quacher.exe");
    let expected = curl(&format!("{base}.sha256"), 4096)?;
    let expected = String::from_utf8_lossy(&expected).split_whitespace().next().unwrap_or("").to_lowercase();
    let exe = curl(&base, MAX_BYTES)?;
    if !genuine(&exe, &expected) { return Err("il file scaricato è danneggiato".into()); }
    replace("quacher.exe", &exe).map_err(|_| "chiudi il gioco e riprova".to_string())?;
    replace("version.txt", tag.as_bytes()).map_err(|e| e.to_string())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versioni_impronte_e_sostituzione() {
        assert_eq!(version("v0.10.2"), Some([0, 10, 2]));
        assert!(version("v0.10.2") > version("v0.9.9"));
        for bad in ["0.1.2", "v1.2", "v1.2.3.4", "v1.2.3/../..", "v1.2.+3", "v1..3", "vecchia", ""] { assert_eq!(version(bad), None, "{bad}"); }
        let hash = |b: &[u8]| Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert!(genuine(b"MZ gioco", &hash(b"MZ gioco")));
        assert!(!genuine(b"MZ gioco", "") && !genuine(b"MZ gioc", &hash(b"MZ gioco")) && !genuine(b"<html>", &hash(b"<html>")));
        let path = std::env::temp_dir().join("quacher-prova-launcher");
        let path = path.to_str().unwrap();
        std::fs::write(path, "vecchio").unwrap();
        std::fs::write(format!("{path}.new"), "resto di un download interrotto, piu' lungo del nuovo").unwrap();
        replace(path, b"nuovo").unwrap();
        assert_eq!(std::fs::read(path).unwrap(), b"nuovo");
        let _ = std::fs::remove_file(path);
        assert!(curl("http://github.com", 1000).is_err(), "solo HTTPS");
    }

    /// Ogni file che il setup raccoglie deve esserci davvero: o e' nel progetto o esce dalla compilazione.
    #[test]
    fn i_file_dell_installer_esistono() {
        let script = include_str!("../../installer/quacher.iss");
        let sources: Vec<&str> = script.lines().filter_map(|l| l.strip_prefix("Source: \"..\\")?.split('"').next()).collect();
        assert!(sources.len() >= 3);
        for s in sources {
            if matches!(s, "target\\release\\quacher.exe" | "target\\release\\launcher.exe") { continue; }
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(s.trim_end_matches("\\*").replace('\\', "/"));
            assert!(path.exists(), "il setup cerca {s}, che non c'e'");
        }
        assert!(script.contains("SaveStringToFile(ExpandConstant('{app}\\version.txt'), 'v{#AppVersion}'"));
    }

    /// Le release 0.3.3 e 0.5.0 non sono mai uscite: un commento `{ ... {app} ... }` finisce alla prima graffa chiusa,
    /// il resto diventava codice e Inno Setup si fermava. Nel codice si usano solo commenti con `//`.
    #[test]
    fn il_codice_dell_installer_non_ha_commenti_con_le_graffe() {
        let script = include_str!("../../installer/quacher.iss");
        let code = script.split("[Code]").nth(1).expect("manca [Code]");
        for (n, line) in code.lines().enumerate() {
            // via le stringhe, dove le graffe vanno bene
            let bare: String = line.split('\'').step_by(2).collect();
            let bare = bare.split("//").next().unwrap_or("");
            assert!(!bare.contains('{') && !bare.contains('}'), "riga {} di [Code]: {line}", n + 1);
        }
    }
}
