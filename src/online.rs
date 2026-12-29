//! Mappe nuove dal ramo `mappe` del progetto su GitHub, senza aggiornare il gioco. L'indice ha una riga per mappa:
//! `nome revisione sha256`; il testo sta in `nome.revisione.map`. Ogni mappa passa gli stessi controlli di quelle ricevute in rete.
#![cfg_attr(target_os = "android", allow(dead_code))]
use std::collections::BTreeMap;
use std::path::Path;

const DIR: &str = "mappe-online";
const MAX_MAPS: usize = 64;
/// Revisioni delle mappe dentro l'eseguibile (le aggiorna l'editor quando pubblica).
const EMBEDDED: &str = include_str!("../assets/maps/_revisioni.txt");

#[derive(Clone, Debug, PartialEq)]
pub struct Entry { pub revision: u32, pub sha: String }

pub fn good_name(s: &str) -> bool { (1..=40).contains(&s.len()) && !s.starts_with('-') && s.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-') }

pub fn index(text: &str) -> BTreeMap<String, Entry> {
    text.lines().filter_map(|l| {
        let w: Vec<&str> = l.split_whitespace().collect();
        let [name, revision, sha] = w[..] else { return None };
        let sha_ok = sha.len() == 64 && sha.bytes().all(|c| c.is_ascii_hexdigit());
        (good_name(name) && sha_ok).then_some(())?;
        Some((name.to_string(), Entry { revision: revision.parse().ok().filter(|r| (1..1_000_000).contains(r))?, sha: sha.to_ascii_lowercase() }))
    }).take(MAX_MAPS).collect()
}

pub fn sha(text: &str) -> String { use sha2::Digest; sha2::Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect() }

fn embedded(stem: &str) -> u32 { revisions(EMBEDDED).get(stem).copied().unwrap_or(0) }
pub fn revisions(text: &str) -> BTreeMap<String, u32> { text.lines().filter_map(|l| { let (n, r) = l.split_once(' ')?; Some((n.to_string(), r.trim().parse().ok()?)) }).collect() }

/// Mappe scaricate e piu' nuove di quelle dentro il gioco.
pub fn stems() -> Vec<String> { stems_in(DIR.as_ref()) }
fn stems_in(dir: &Path) -> Vec<String> {
    let list = std::fs::read_to_string(dir.join("indice.txt")).map(|t| index(&t)).unwrap_or_default();
    list.into_iter().filter(|(n, e)| e.revision > embedded(n) && dir.join(format!("{n}.{}.map", e.revision)).exists()).map(|x| x.0).collect()
}
/// Testo di una mappa scaricata, se vale piu' di quella interna.
pub fn load(stem: &str) -> Option<String> { load_in(DIR.as_ref(), stem) }
fn load_in(dir: &Path, stem: &str) -> Option<String> {
    let e = index(&std::fs::read_to_string(dir.join("indice.txt")).ok()?).remove(stem).filter(|e| e.revision > embedded(stem))?;
    let path = dir.join(format!("{stem}.{}.map", e.revision));
    if std::fs::metadata(&path).ok()?.len() > crate::maps::MAX_BYTES as u64 { return None; }
    let text = std::fs::read_to_string(path).ok()?;
    genuine(&text, &e).then(|| text.trim().to_string())
}
fn genuine(text: &str, e: &Entry) -> bool { sha(text) == e.sha && crate::maps::validate(text.trim()) }

/// Allinea `dir` con l'indice: `get(nome del file, massimo)` scarica. Ritorna quante mappe nuove sono arrivate.
fn sync(dir: &Path, get: impl Fn(&str, usize) -> Option<Vec<u8>>) -> Option<usize> {
    let text = String::from_utf8(get("indice.txt", 16_000)?).ok()?;
    let list = index(&text);
    std::fs::create_dir_all(dir).ok()?;
    let (mut fresh, mut ready) = (0, String::new());
    for (name, e) in list.iter().filter(|(n, e)| e.revision > embedded(n)) {
        let path = dir.join(format!("{name}.{}.map", e.revision));
        if !std::fs::read_to_string(&path).is_ok_and(|t| genuine(&t, e)) {
            let Some(map) = get(&format!("{name}.{}.map", e.revision), crate::maps::MAX_BYTES).and_then(|b| String::from_utf8(b).ok()).filter(|t| genuine(t, e)) else { continue };
            write(&path, &map)?;
            fresh += 1;
        }
        ready += &format!("{name} {} {}\n", e.revision, e.sha);
    }
    write(&dir.join("indice.txt"), &ready)?;
    // via le revisioni vecchie e le mappe ritirate
    let keep: Vec<String> = index(&ready).iter().map(|(n, e)| format!("{n}.{}.map", e.revision)).collect();
    for f in std::fs::read_dir(dir).ok()?.flatten() {
        let n = f.file_name().to_string_lossy().to_string();
        if n.ends_with(".map") && !keep.contains(&n) { let _ = std::fs::remove_file(f.path()); }
    }
    Some(fresh)
}
fn write(path: &Path, text: &str) -> Option<()> {
    let new = path.with_extension("nuovo");
    std::fs::write(&new, text).ok()?;
    std::fs::rename(new, path).ok()
}

/// Controlla GitHub all'avvio, senza far aspettare: le mappe compaiono la prossima volta che si apre un elenco.
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
pub fn start() {
    std::thread::spawn(|| sync(DIR.as_ref(), |file, max| curl(&format!("https://raw.githubusercontent.com/bozzooozzo/QuacherRust/mappe/{file}"), max)));
}
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn start() {}

/// curl di sistema, solo HTTPS (come il launcher).
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn curl(url: &str, max: usize) -> Option<Vec<u8>> {
    #[cfg(windows)]
    let program = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32\\curl.exe");
    #[cfg(not(windows))]
    let program = "curl";
    let mut c = std::process::Command::new(program);
    c.args(["-q", "-fsSL", "--proto", "=https", "--proto-redir", "=https", "--max-redirs", "3", "--connect-timeout", "8", "--max-time", "30", "-A", "Quacher", "--max-filesize", &max.to_string(), "--", url]);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    let out = c.output().ok()?;
    (out.status.success() && out.stdout.len() <= max).then_some(out.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scarica_controlla_e_ritira_le_mappe() {
        let dir = std::env::temp_dir().join(format!("quacher-online-{}", std::process::id()));
        let good = "v;z 20;b -5 -1 -5 10 1 10 3;s 0 0\n";
        let files = std::cell::RefCell::new(BTreeMap::from([
            ("prova-nuova.1.map".to_string(), good.to_string()), ("falsa.1.map".into(), good.into()), ("rotta.1.map".into(), "b 1 2".into()),
            ("indice.txt".into(), format!("prova-nuova 1 {}\nfalsa 1 {}\nrotta 1 {}\n../fuori 1 {}\nzero 0 {}\n", sha(good), "0".repeat(64), sha("b 1 2"), sha(good), sha(good)))]));
        let get = |f: &str, max: usize| files.borrow().get(f).filter(|t| t.len() <= max).map(|t| t.clone().into_bytes());
        assert_eq!(sync(&dir, get), Some(1));
        assert_eq!(stems_in(&dir), ["prova-nuova"]);
        assert_eq!(load_in(&dir, "prova-nuova").as_deref(), Some(good.trim()));
        assert!(load_in(&dir, "falsa").is_none() && load_in(&dir, "rotta").is_none());
        assert_eq!(sync(&dir, get), Some(0), "gia' scaricata");
        // manomessa sul disco: non si usa e si riscarica
        std::fs::write(dir.join("prova-nuova.1.map"), "b 0 0 0 1 1 1").unwrap();
        assert!(load_in(&dir, "prova-nuova").is_none());
        assert_eq!(sync(&dir, get), Some(1));
        // senza rete resta tutto com'e'
        assert_eq!(sync(&dir, |_, _| None), None);
        assert_eq!(stems_in(&dir).len(), 1);
        files.borrow_mut().insert("indice.txt".into(), String::new());
        assert_eq!(sync(&dir, get), Some(0));
        assert!(stems_in(&dir).is_empty() && !dir.join("prova-nuova.1.map").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
