//! Avvia il gioco compilato con gli strumenti di sviluppo (`--foto`, `--test-map`, `--entra`...), passandogli gli argomenti.
//! L'editor che stava qui e' diventato un progetto a parte; il nome resta perche' il controllo "Desktop build and tests"
//! su GitHub compila anche `quacher-dev`, e senza questo programma falliva a ogni pubblicazione.
use std::process::{exit, Command};

fn main() {
    let game = std::env::current_exe().unwrap_or_default().with_file_name(if cfg!(windows) { "quacher.exe" } else { "quacher" });
    match Command::new(&game).args(std::env::args().skip(1)).status() {
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => { eprintln!("{}: {e}. Prima: cargo build --release --features workshop --bin quacher", game.display()); exit(1); }
    }
}
