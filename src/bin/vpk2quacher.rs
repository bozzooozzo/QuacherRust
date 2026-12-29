//! Importatore VPK/BSP per le mappe a griglia di Quacher.
//! Un BSP è geometria compilata, non una sorgente modificabile: l'importatore estrae
//! i file dall'archivio e crea un'arena vuota in scala (pavimento, pareti e punti di
//! partenza) a partire dalle dimensioni del BSP. Non ricostruisce la geometria interna.
/// Le prove qui sotto non hanno gli arredi veri: basta una scatola qualsiasi.
#[cfg(test)]
mod props {
    use macroquad::prelude::{vec3, Vec3};
    pub fn boxes(_name: &str) -> Vec<(Vec3, Vec3)> { vec![(Vec3::ZERO, vec3(8.0, 8.0, 8.0))] }
}
#[cfg(test)]
#[path = "../physics.rs"]
mod physics;
#[cfg(test)]
#[path = "../maps.rs"]
#[allow(dead_code)]
mod maps;
/// Il convertitore non usa le mappe scaricate.
#[cfg(test)]
mod online { pub fn stems() -> Vec<String> { vec![] } pub fn load(_: &str) -> Option<String> { None } }
#[cfg(test)]
mod privata { pub fn stems() -> Vec<String> { vec![] } pub fn load(_: &str) -> Option<String> { None } pub fn valid(_: &str) -> bool { false } pub fn solid(_: &str) -> Option<crate::physics::Brush> { None } }
#[cfg(test)]
#[path = "../objmap.rs"]
#[allow(dead_code)]
mod objmap;

use std::{collections::HashMap, env, fs::{self, File}, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}};

const VPK_MAGIC: u32 = 0x55aa1234;
const DIRECTORY_ARCHIVE: u16 = 0x7fff;
const MAX_FILE: u64 = 512 * 1024 * 1024;
const MAX_SPAWNS: usize = 24;

fn u16le(b: &[u8], p: usize) -> Result<u16, String> {
    let s = b.get(p..p + 2).ok_or("File troncato")?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}
fn u32le(b: &[u8], p: usize) -> Result<u32, String> {
    let s = b.get(p..p + 4).ok_or("File troncato")?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn cstr(b: &[u8], p: &mut usize) -> Result<String, String> {
    let start = *p;
    while *p < b.len() && b[*p] != 0 { *p += 1; }
    if *p >= b.len() { return Err("Stringa VPK non terminata".into()); }
    let out = String::from_utf8_lossy(&b[start..*p]).to_string();
    *p += 1;
    Ok(out)
}

fn archive_path(dir_vpk: &Path, index: u16) -> PathBuf {
    let name = dir_vpk.file_name().unwrap_or_default().to_string_lossy();
    let stem = name.strip_suffix("_dir.vpk").unwrap_or(name.as_ref());
    dir_vpk.with_file_name(format!("{stem}_{index:03}.vpk"))
}

fn read_range(file: &mut File, start: u64, len: usize) -> Result<Vec<u8>, String> {
    let mut out = vec![0u8; len];
    file.seek(SeekFrom::Start(start)).map_err(|e| e.to_string())?;
    file.read_exact(&mut out).map_err(|_| "Voce VPK fuori dai limiti dell'archivio".to_string())?;
    Ok(out)
}

/// Estrae i file dal VPK (v1 o v2). Senza `all` estrae solo le mappe (.bsp).
fn extract_vpk(path: &Path, out: &Path, all: bool) -> Result<usize, String> {
    let mut dir = File::open(path).map_err(|e| format!("Lettura VPK: {e}"))?;
    let mut head = [0u8; 12];
    dir.read_exact(&mut head).map_err(|_| "VPK troncato".to_string())?;
    if u32le(&head, 0)? != VPK_MAGIC { return Err("Firma VPK non valida".into()); }
    let version = u32le(&head, 4)?;
    if version != 1 && version != 2 { return Err(format!("Versione VPK {version} non supportata")); }
    let tree_size = u32le(&head, 8)? as u64;
    let header: u64 = if version == 1 { 12 } else { 28 };
    let total = dir.metadata().map_err(|e| e.to_string())?.len();
    if header + tree_size > total { return Err("Directory VPK incompleta".into()); }
    let tree = read_range(&mut dir, header, tree_size as usize)?;
    let data_base = header + tree_size;
    let mut archives: HashMap<u16, File> = HashMap::new();
    let (mut p, mut count) = (0usize, 0usize);
    loop {
        let ext = cstr(&tree, &mut p)?;
        if ext.is_empty() { break; }
        loop {
            let folder = cstr(&tree, &mut p)?;
            if folder.is_empty() { break; }
            loop {
                let name = cstr(&tree, &mut p)?;
                if name.is_empty() { break; }
                // CRC32, byte di preload, indice archivio, offset, lunghezza, terminatore (18 byte)
                let entry_end = p.checked_add(18).filter(|e| *e <= tree.len()).ok_or("Voce VPK troncata")?;
                let preload = u16le(&tree, p + 4)? as usize;
                let archive = u16le(&tree, p + 6)?;
                let offset = u32le(&tree, p + 8)? as u64;
                let length = u32le(&tree, p + 12)? as u64;
                if u16le(&tree, p + 16)? != 0xffff { return Err("Terminatore voce VPK non valido".into()); }
                p = entry_end;
                let preload_end = p.checked_add(preload).filter(|e| *e <= tree.len()).ok_or("Preload VPK troncato")?;
                let pre = tree[p..preload_end].to_vec();
                p = preload_end;
                let blank = |s: &str| s.trim().is_empty() || s == ".";
                let filename = if blank(&ext) { name.clone() } else { format!("{name}.{ext}") };
                if !all && !ext.eq_ignore_ascii_case("bsp") { continue; }
                if length + preload as u64 > MAX_FILE { return Err("File VPK oltre il limite di sicurezza".into()); }
                let mut bytes = pre;
                if length > 0 {
                    let chunk = if archive == DIRECTORY_ARCHIVE {
                        read_range(&mut dir, data_base + offset, length as usize)?
                    } else {
                        if !archives.contains_key(&archive) {
                            let ap = archive_path(path, archive);
                            archives.insert(archive, File::open(&ap).map_err(|e| format!("Archivio {}: {e}", ap.display()))?);
                        }
                        read_range(archives.get_mut(&archive).unwrap(), offset, length as usize)?
                    };
                    bytes.extend(chunk);
                }
                let relative = if blank(&folder) { PathBuf::from(filename) } else { PathBuf::from(&folder).join(filename) };
                if relative.is_absolute() || relative.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))) {
                    return Err("Percorso file non sicuro nell'indice VPK".into());
                }
                let target = out.join(relative);
                if let Some(parent) = target.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
                fs::write(target, bytes).map_err(|e| e.to_string())?;
                count += 1;
            }
        }
    }
    Ok(count)
}

/// Legge le entità del BSP: una lista di blocchi { "chiave" "valore" ... }.
fn entities(text: &str) -> Vec<HashMap<String, String>> {
    let mut list = Vec::new();
    for block in text.trim_end_matches('\0').split('}') {
        let Some(start) = block.find('{') else { continue };
        let mut map = HashMap::new();
        for line in block[start + 1..].lines() {
            let parts: Vec<&str> = line.split('"').collect();
            if parts.len() >= 4 { map.insert(parts[1].to_ascii_lowercase(), parts[3].to_string()); }
        }
        list.push(map);
    }
    list
}

fn bsp_to_map(path: &Path, out: &Path) -> Result<String, String> {
    let b = fs::read(path).map_err(|e| format!("Lettura BSP: {e}"))?;
    if b.len() < 1036 || &b[0..4] != b"VBSP" { return Err("BSP Source non valido (firma VBSP assente)".into()); }
    let version = u32le(&b, 4)?;
    let mut lumps = [(0usize, 0usize, 0u32); 64];
    for (i, l) in lumps.iter_mut().enumerate() {
        let at = 8 + i * 16;
        let (off, len, packed) = (u32le(&b, at)? as usize, u32le(&b, at + 4)? as usize, u32le(&b, at + 12)?);
        if off.checked_add(len).filter(|e| *e <= b.len()).is_none() { return Err(format!("Lump BSP {i} fuori dai limiti")); }
        *l = (off, len, packed);
    }
    let (vo, vl, packed) = lumps[3];
    if packed != 0 { return Err("Lump dei vertici compresso: formato non supportato".into()); }
    if vl < 12 || vl % 12 != 0 { return Err("Lump vertici BSP assente o malformato".into()); }
    let mut axes: [Vec<f32>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for p in (vo..vo + vl).step_by(12) {
        for (axis, values) in axes.iter_mut().enumerate() {
            let v = f32::from_le_bytes(b[p + axis * 4..p + axis * 4 + 4].try_into().unwrap());
            if !v.is_finite() || v.abs() > 1_000_000.0 { return Err("Coordinate BSP non valide".into()); }
            values.push(v);
        }
    }
    // Si scartano l'1% estremo per lato: così il cielo lontano non gonfia l'arena.
    let trimmed = |values: &mut Vec<f32>| {
        values.sort_by(|a, b| a.total_cmp(b));
        let cut = values.len() / 100;
        (values[cut], values[values.len() - 1 - cut])
    };
    let [mut vx, mut vy, mut vz] = axes;
    let (min_x, max_x) = trimmed(&mut vx);
    let (min_y, max_y) = trimmed(&mut vy);
    let (min_z, max_z) = trimmed(&mut vz);

    let (eo, el, _) = lumps[0];
    let mut spawn_points: Vec<[f32; 3]> = Vec::new();
    for ent in entities(&String::from_utf8_lossy(&b[eo..eo + el])) {
        if !ent.get("classname").is_some_and(|c| c.starts_with("info_player")) { continue; }
        let nums: Vec<f32> = ent.get("origin").map(|o| o.split_whitespace().filter_map(|s| s.parse().ok()).collect()).unwrap_or_default();
        if nums.len() == 3 && nums.iter().all(|v| v.is_finite()) { spawn_points.push([nums[0], nums[1], nums[2]]); }
    }
    // L'arena deve contenere anche i punti di partenza.
    let (mut lo, mut hi) = ([min_x, min_y], [max_x, max_y]);
    for s in &spawn_points {
        lo = [lo[0].min(s[0] - 64.0), lo[1].min(s[1] - 64.0)];
        hi = [hi[0].max(s[0] + 64.0), hi[1].max(s[1] + 64.0)];
    }
    // Source: Z in alto, Quacher: Y in alto. Source X -> X, Source Y -> Z.
    let (center_x, center_y) = ((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0);
    let widest = ((hi[0] - lo[0]).max(hi[1] - lo[1]) / 32.0).max(1.0);
    let scale = if widest > 100.0 { 100.0 / widest } else { 1.0 }; // l'arena sta in 100x100 celle
    let cells = |units: f32| units / 32.0 * scale;
    let hx = cells((hi[0] - lo[0]) / 2.0).ceil().clamp(8.0, 50.0) as i32;
    let hz = cells((hi[1] - lo[1]) / 2.0).ceil().clamp(8.0, 50.0) as i32;
    let wall = cells(max_z - min_z).ceil().clamp(6.0, 16.0) as i32;
    let (w, d) = (hx * 2, hz * 2);
    let mut records = vec![
        "v".to_string(),
        format!("b {} -1 {} {w} 1 {d} 3", -hx, -hz),
        format!("b {} 0 {} 1 {wall} {d} 3", -hx - 1, -hz),
        format!("b {hx} 0 {} 1 {wall} {d} 3", -hz),
        format!("b {} 0 {} {w} {wall} 1 3", -hx, -hz - 1),
        format!("b {} 0 {hz} {w} {wall} 1 3", -hx),
    ];
    let mut seen: Vec<(i32, i32)> = Vec::new();
    for s in &spawn_points {
        let cell = (
            (cells(s[0] - center_x).round() as i32).clamp(-hx + 2, hx - 2),
            (cells(s[1] - center_y).round() as i32).clamp(-hz + 2, hz - 2),
        );
        if seen.contains(&cell) || seen.len() >= MAX_SPAWNS { continue; }
        seen.push(cell);
        records.push(format!("s {} {}", cell.0, cell.1));
    }
    if seen.is_empty() {
        for (x, z) in [(-hx + 3, -hz + 3), (hx - 3, hz - 3), (-hx + 3, hz - 3), (hx - 3, -hz + 3)] { records.push(format!("s {x} {z}")); }
    }
    let result = records.join(";") + ";";
    if let Some(parent) = out.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    fs::write(out, &result).map_err(|e| e.to_string())?;
    Ok(format!("BSP v{version}: arena {w}x{d} celle (scala {:.0}%), {} punti di partenza. Geometria interna, materiali e oggetti non ricostruiti.", scale * 100.0, records.iter().filter(|r| r.starts_with("s ")).count()))
}

fn collect_bsp_files(root: &Path, found: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(root).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() { collect_bsp_files(&path, found)?; }
        else if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("bsp")) { found.push(path); }
    }
    Ok(())
}

fn convert_archive(input: &Path, output: &Path, all: bool) -> Result<String, String> {
    let extracted = extract_vpk(input, output, all)?;
    let mut bsps = Vec::new();
    collect_bsp_files(output, &mut bsps)?;
    let map_dir = output.join("quacher_maps");
    let (mut converted, mut skipped) = (0usize, Vec::new());
    for bsp in bsps {
        let Some(stem) = bsp.file_stem() else { continue };
        match bsp_to_map(&bsp, &map_dir.join(stem).with_extension("map")) {
            Ok(_) => converted += 1,
            Err(e) => skipped.push(format!("{}: {e}", stem.to_string_lossy())),
        }
    }
    let mut msg = format!("Estratti {extracted} file in {}. Mappe convertite: {converted} in {}.", output.display(), map_dir.display());
    if converted > 0 { msg += "\nPer giocarle copia i file .map in assets/maps (accanto al gioco)."; }
    if !skipped.is_empty() { msg += &format!("\nNon convertibili: {}", skipped.join("; ")); }
    Ok(msg)
}

fn main() {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let all = args.iter().any(|a| a == "--all");
    args.retain(|a| a != "--all");
    if args.len() < 2 {
        eprintln!("Uso:\n  vpk2quacher <archivio_dir.vpk> <cartella_estrazione> [--all]\n  vpk2quacher <mappa.bsp> <output.map>\n\nSenza --all dall'archivio si estraggono solo le mappe (.bsp).");
        std::process::exit(2);
    }
    let (input, output) = (Path::new(&args[0]), Path::new(&args[1]));
    let ext = input.extension().and_then(|s| s.to_str()).map(str::to_ascii_lowercase);
    let result = match ext.as_deref() {
        Some("vpk") => convert_archive(input, output, all),
        Some("bsp") => bsp_to_map(input, output),
        _ => Err("Input non supportato: fornire un .vpk o un .bsp".into()),
    };
    match result {
        Ok(msg) => println!("{msg}"),
        Err(e) => { eprintln!("Errore: {e}"); std::process::exit(1) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("quacher-vpk-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// BSP minimo: 8 vertici ai bordi (più un punto lontano, il "cielo") e due spawn.
    fn sample_bsp() -> Vec<u8> {
        let verts: Vec<[f32; 3]> = vec![[-1024.0, -512.0, 0.0], [1024.0, -512.0, 0.0], [1024.0, 512.0, 0.0], [-1024.0, 512.0, 0.0],
            [-1024.0, -512.0, 256.0], [1024.0, -512.0, 256.0], [1024.0, 512.0, 256.0], [-1024.0, 512.0, 256.0]];
        let mut vbytes = Vec::new();
        for _ in 0..30 { for v in &verts { for c in v { vbytes.extend(c.to_le_bytes()); } } }
        let ents = "{\n\"origin\" \"-800 -300 16\"\n\"classname\" \"info_player_terrorist\"\n}\n{\n\"classname\" \"info_player_counterterrorist\"\n\"origin\" \"800 300 16\"\n}\n{\n\"classname\" \"light\"\n\"origin\" \"0 0 200\"\n}\n\0";
        let mut out = b"VBSP".to_vec();
        out.extend(20u32.to_le_bytes());
        let ents_off = 1036u32;
        let verts_off = ents_off + ents.len() as u32;
        for i in 0..64 {
            let (off, len) = match i { 0 => (ents_off, ents.len() as u32), 3 => (verts_off, vbytes.len() as u32), _ => (1036, 0) };
            out.extend(off.to_le_bytes());
            out.extend(len.to_le_bytes());
            out.extend(0u32.to_le_bytes());
            out.extend(0u32.to_le_bytes());
        }
        out.extend(0u32.to_le_bytes()); // revisione della mappa, ultimo campo dell'intestazione (1036 byte)
        out.extend(ents.as_bytes());
        out.extend(vbytes);
        out
    }

    /// VPK v2 secondo la specifica Valve. `external` mette i dati in `<nome>_000.vpk`.
    fn build_vpk(dir: &Path, name: &str, files: &[(&str, &str, &str, Vec<u8>)], external: bool) -> PathBuf {
        let mut tree = Vec::new();
        let mut data = Vec::new();
        let mut exts: Vec<&str> = files.iter().map(|f| f.0).collect();
        exts.dedup();
        for ext in exts {
            tree.extend(ext.bytes());
            tree.push(0);
            let mut folders: Vec<&str> = files.iter().filter(|f| f.0 == ext).map(|f| f.1).collect();
            folders.dedup();
            for folder in folders {
                tree.extend(folder.bytes());
                tree.push(0);
                for f in files.iter().filter(|f| f.0 == ext && f.1 == folder) {
                    tree.extend(f.2.bytes());
                    tree.push(0);
                    tree.extend(0xdeadbeefu32.to_le_bytes()); // CRC
                    tree.extend(0u16.to_le_bytes()); // preload
                    tree.extend((if external { 0u16 } else { DIRECTORY_ARCHIVE }).to_le_bytes());
                    tree.extend((data.len() as u32).to_le_bytes());
                    tree.extend((f.3.len() as u32).to_le_bytes());
                    tree.extend(0xffffu16.to_le_bytes());
                    data.extend(&f.3);
                }
                tree.push(0);
            }
            tree.push(0);
        }
        tree.push(0);
        let mut vpk = VPK_MAGIC.to_le_bytes().to_vec();
        vpk.extend(2u32.to_le_bytes());
        vpk.extend((tree.len() as u32).to_le_bytes());
        vpk.extend((if external { 0u32 } else { data.len() as u32 }).to_le_bytes());
        vpk.extend([0u8; 12]);
        vpk.extend(&tree);
        if !external { vpk.extend(&data); } else { fs::write(dir.join(format!("{name}_000.vpk")), &data).unwrap(); }
        let path = dir.join(format!("{name}_dir.vpk"));
        fs::write(&path, vpk).unwrap();
        path
    }

    #[test]
    fn estrae_vpk_con_dati_nel_file_dir_e_in_archivi_numerati() {
        for external in [false, true] {
            let dir = temp(&format!("estrai{external}"));
            let files = [("bsp", "maps", "arena_prova", sample_bsp()), ("txt", "docs", "leggimi", b"ciao".to_vec())];
            let vpk = build_vpk(&dir, "pak01", &files, external);
            let out = dir.join("out");
            assert_eq!(extract_vpk(&vpk, &out, false).unwrap(), 1, "solo le mappe");
            assert_eq!(fs::read(out.join("maps/arena_prova.bsp")).unwrap(), sample_bsp());
            assert_eq!(extract_vpk(&vpk, &out, true).unwrap(), 2, "con --all");
            assert_eq!(fs::read(out.join("docs/leggimi.txt")).unwrap(), b"ciao");
        }
    }

    #[test]
    fn la_mappa_convertita_e_valida_e_giocabile() {
        let dir = temp("converti");
        let vpk = build_vpk(&dir, "pak01", &[("bsp", "maps", "arena_prova", sample_bsp())], true);
        let msg = convert_archive(&vpk, &dir.join("out"), false).unwrap();
        assert!(msg.contains("convertite: 1"), "{msg}");
        let text = fs::read_to_string(dir.join("out/quacher_maps/arena_prova.map")).unwrap();
        assert!(maps::validate(&text), "mappa non valida: {text}");
        let (brushes, spawns, _) = maps::parse(&text);
        assert_eq!(brushes.len(), 5);
        assert_eq!(spawns.len(), 2, "i due spawn devono restare: {text}");
    }

    #[test]
    fn archivi_rovinati_danno_errori_chiari() {
        let dir = temp("errori");
        let bad = dir.join("rotto_dir.vpk");
        fs::write(&bad, b"non e' un vpk").unwrap();
        assert!(extract_vpk(&bad, &dir.join("o"), false).is_err());
        let vpk = build_vpk(&dir, "x", &[("bsp", "maps", "a", sample_bsp())], true);
        fs::remove_file(dir.join("x_000.vpk")).unwrap();
        assert!(extract_vpk(&vpk, &dir.join("o2"), false).unwrap_err().contains("Archivio"));
        let notbsp = dir.join("a.bsp");
        fs::write(&notbsp, vec![0u8; 2000]).unwrap();
        assert!(bsp_to_map(&notbsp, &dir.join("a.map")).is_err());
    }
}
