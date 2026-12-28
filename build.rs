//! Mette dentro l'eseguibile le mappe di assets/maps e i suoni di assets/audio.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=assets/maps");
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let mut files: Vec<_> = fs::read_dir(Path::new(&root).join("assets/maps")).unwrap()
        .filter_map(Result::ok).map(|e| e.path()).collect();
    files.sort();
    let mut out = String::new();
    for (name, ext) in [("EMBEDDED", "map"), ("EMBEDDED_OBJ", "obj")] {
        out += &format!("pub const {name}: &[(&str, &str)] = &[\n");
        for path in &files {
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("_");
            if path.extension().is_some_and(|x| x == ext) && !stem.starts_with('_') {
                out += &format!("    ({stem:?}, include_str!({:?})),\n", path.to_str().unwrap());
            }
        }
        out += "];\n";
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("maps_embedded.rs"), out).unwrap();
    audio(&root);
}

/// Stessa cosa per i suoni di assets/audio.
fn audio(root: &str) {
    println!("cargo:rerun-if-changed=assets/audio");
    let mut files: Vec<_> = fs::read_dir(Path::new(root).join("assets/audio")).unwrap()
        .filter_map(Result::ok).map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "wav" || x == "ogg")).collect();
    files.sort();
    let mut out = String::from("const EMBEDDED_AUDIO: &[(&str, &[u8])] = &[\n");
    for path in files {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap();
        out += &format!("    ({name:?}, include_bytes!({:?})),\n", path.to_str().unwrap());
    }
    out += "];\n";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("audio_embedded.rs"), out).unwrap();
}
