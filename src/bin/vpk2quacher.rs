//! VPK/BSP compatibility importer for Quacher's grid-based .map format.
//! A BSP is compiled geometry, not an editable brush source. This importer extracts
//! VPK members and creates a conservative playable blockout from BSP world bounds
//! and player-start entities; it deliberately does not pretend to reconstruct CSG.
use std::{env, fs, path::{Path, PathBuf}};

const VPK_MAGIC: u32 = 0x55aa1234;
const DIRECTORY_ARCHIVE: u16 = 0x7fff;
const MAX_FILE: u64 = 512 * 1024 * 1024;

fn u16le(b: &[u8], p: usize) -> Result<u16, String> {
    let s = b.get(p..p+2).ok_or("VPK troncato")?;
    Ok(u16::from_le_bytes([s[0],s[1]]))
}
fn u32le(b: &[u8], p: usize) -> Result<u32, String> {
    let s = b.get(p..p+4).ok_or("VPK troncato")?;
    Ok(u32::from_le_bytes([s[0],s[1],s[2],s[3]]))
}
fn cstr(b: &[u8], p: &mut usize) -> Result<String, String> {
    let start=*p;
    while *p < b.len() && b[*p] != 0 { *p+=1; }
    if *p >= b.len() { return Err("Stringa VPK non terminata".into()); }
    let out=String::from_utf8_lossy(&b[start..*p]).to_string(); *p+=1; Ok(out)
}
fn archive_path(dir_vpk: &Path, index: u16) -> PathBuf {
    if index == DIRECTORY_ARCHIVE { return dir_vpk.to_path_buf(); }
    let name=dir_vpk.file_name().unwrap_or_default().to_string_lossy();
    let stem=name.strip_suffix("_dir.vpk").unwrap_or(name.as_ref());
    dir_vpk.with_file_name(format!("{stem}_{index:03}.vpk"))
}
fn extract_vpk(path: &Path, out: &Path) -> Result<usize,String> {
    let data=fs::read(path).map_err(|e| format!("Lettura VPK: {e}"))?;
    if u32le(&data,0)? != VPK_MAGIC { return Err("Firma VPK non valida".into()); }
    let version=u32le(&data,4)?;
    if version != 1 && version != 2 { return Err(format!("Versione VPK {version} non supportata")); }
    let tree_size=u32le(&data,8)? as usize;
    let header: usize = if version==1 {12} else {28};
    let tree_end=header.checked_add(tree_size).ok_or("Dimensione tree non valida")?;
    if tree_end>data.len() { return Err("Directory VPK incompleta".into()); }
    let mut p=header; let mut count=0usize;
    loop {
        let ext=cstr(&data[..tree_end],&mut p)?;
        if ext.is_empty(){break;}
        loop {
            let folder=cstr(&data[..tree_end],&mut p)?;
            if folder.is_empty(){break;}
            loop {
                let name=cstr(&data[..tree_end],&mut p)?;
                if name.is_empty(){break;}
                let fixed_end=p.checked_add(18).ok_or("Indice VPK non valido")?;
                if fixed_end>tree_end { return Err("Entry VPK troncata".into()); }
                let archive=u16le(&data,p+4)?;
                let offset=u32le(&data,p+6)? as u64;
                let length=u32le(&data,p+10)? as u64;
                let preload=u16le(&data,p+14)? as usize;
                if u16le(&data,p+16)? != 0xffff { return Err("Terminatore entry VPK non valido".into()); }
                p=fixed_end;
                let preload_end=p.checked_add(preload).ok_or("Preload non valido")?;
                let pre=data.get(p..preload_end).ok_or("Preload VPK troncato")?;
                p=preload_end;
                if length+preload as u64 > MAX_FILE { return Err("File VPK oltre il limite di sicurezza".into()); }
                let mut bytes=pre.to_vec();
                if length>0 {
                    let ap=archive_path(path,archive);
                    let external=if archive==DIRECTORY_ARCHIVE { None } else { Some(fs::read(&ap).map_err(|e| format!("Archivio {}: {e}",ap.display()))?) };
                    let source: &[u8]=external.as_deref().unwrap_or(&data);
                    let start=if archive==DIRECTORY_ARCHIVE { tree_end.checked_add(offset as usize).ok_or("Offset VPK non valido")? } else { offset as usize };
                    let end=start.checked_add(length as usize).ok_or("Offset VPK non valido")?;
                    bytes.extend_from_slice(source.get(start..end).ok_or("Entry VPK fuori dai limiti")?);
                }
                let filename=if ext==" " || ext==" " { name.clone() } else { format!("{name}.{ext}") };
                let relative=if folder==" " || folder==" " || folder=="." { PathBuf::from(filename) } else { PathBuf::from(&folder).join(filename) };
                if relative.is_absolute() || relative.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))) { return Err("Percorso file non sicuro nell'indice VPK".into()); }
                let target=out.join(relative);
                if let Some(parent)=target.parent(){fs::create_dir_all(parent).map_err(|e|e.to_string())?;}
                fs::write(target,bytes).map_err(|e|e.to_string())?; count+=1;
            }
        }
    }
    Ok(count)
}

fn bsp_to_map(path: &Path, out: &Path) -> Result<String,String> {
    let b=fs::read(path).map_err(|e|format!("Lettura BSP: {e}"))?;
    if b.len()<1036 || &b[0..4]!=b"VBSP" { return Err("BSP Source non valido (firma VBSP assente)".into()); }
    let version=u32le(&b,4)?;
    let mut lumps=[(0usize,0usize);64];
    for (i,l) in lumps.iter_mut().enumerate() {
        let at=8+i*16; let off=u32le(&b,at)? as usize; let len=u32le(&b,at+4)? as usize;
        if off.checked_add(len).filter(|e|*e<=b.len()).is_none() { return Err(format!("Lump BSP {i} fuori dai limiti")); }
        *l=(off,len);
    }
    let (vo,vl)=lumps[3];
    if vl<12 || vl%12!=0 { return Err("Lump vertex BSP assente o malformato".into()); }
    let mut min=[f32::INFINITY;3]; let mut max=[f32::NEG_INFINITY;3];
    for p in (vo..vo+vl).step_by(12) {
        for axis in 0..3 {
            let v=f32::from_le_bytes(b[p+axis*4..p+axis*4+4].try_into().unwrap());
            if !v.is_finite() || v.abs()>1_000_000.0 { return Err("Coordinate BSP non valide".into()); }
            min[axis]=min[axis].min(v); max[axis]=max[axis].max(v);
        }
    }
    // Source uses Z-up; Quacher uses Y-up. Map X->X, Source Z->Y, Source Y->Z.
    let gx0=(min[0]/32.0).floor() as i32; let gx1=(max[0]/32.0).ceil() as i32;
    let gy0=(min[2]/32.0).floor() as i32; let gy1=(max[2]/32.0).ceil() as i32;
    let gz0=(min[1]/32.0).floor() as i32; let gz1=(max[1]/32.0).ceil() as i32;
    let clamp=|v:i32|v.clamp(-220,220);
    let x=clamp(gx0); let z=clamp(gz0); let w=(clamp(gx1)-x).max(8); let d=(clamp(gz1)-z).max(8);
    let floor=clamp(gy0); let h=(clamp(gy1)-floor).max(8);
    let mut records=vec!["v".to_string(),format!("b {x} {floor} {z} {w} 1 {d} 3")];
    // Boundary walls keep the coarse conversion enclosed and playable.
    records.push(format!("b {x} {floor} {z} 1 {h} {d} 3"));
    records.push(format!("b {} {floor} {z} 1 {h} {d} 3",x+w-1));
    records.push(format!("b {x} {floor} {z} {w} {h} 1 3"));
    records.push(format!("b {x} {floor} {} {w} {h} 1 3",z+d-1));
    // Preserve common player starts where the entity lump is readable.
    let (eo,el)=lumps[0];
    if el>0 {
        let entities=String::from_utf8_lossy(&b[eo..eo+el]);
        for chunk in entities.split("classname") {
            if !(chunk.contains("info_player_start") || chunk.contains("info_player_deathmatch") || chunk.contains("info_player_counterterrorist") || chunk.contains("info_player_terrorist")) {continue;}
            if let Some(pos)=chunk.find("origin") {
                let tail=&chunk[pos+6..];
                if let Some(q1)=tail.find('"') { if let Some(q2)=tail[q1+1..].find('"') {
                    let nums:Vec<f32>=tail[q1+1..q1+1+q2].split_whitespace().filter_map(|s|s.parse().ok()).collect();
                    if nums.len()==3 && nums.iter().all(|v|v.is_finite()) {
                        let sx=clamp((nums[0]/32.0).round() as i32);
                        let sy=clamp((nums[2]/32.0).round() as i32);
                        let sz=clamp((nums[1]/32.0).round() as i32);
                        records.push(format!("s {sx} {sy} {sz}"));
                    }
                }}
            }
        }
    }
    if !records.iter().any(|r|r.starts_with("s ")) { records.push(format!("s {} {} {}",x+w/2,floor+1,z+d/2)); }
    let result=records.join(";")+";";
    if let Some(parent)=out.parent(){fs::create_dir_all(parent).map_err(|e|e.to_string())?;}
    fs::write(out,&result).map_err(|e|e.to_string())?;
    Ok(format!("BSP v{version}: bounds {}x{}x{} celle; {} spawn. Geometria dettagliata/materiali/props non ricostruiti: conversione blockout.",w,h,d,records.iter().filter(|r|r.starts_with("s ")).count()))
}

fn collect_bsp_files(root: &Path, found: &mut Vec<PathBuf>) -> Result<(),String> {
    for entry in fs::read_dir(root).map_err(|e|e.to_string())? {
        let entry=entry.map_err(|e|e.to_string())?;
        let path=entry.path();
        if path.is_dir() { collect_bsp_files(&path,found)?; }
        else if path.extension().and_then(|e|e.to_str()).is_some_and(|e|e.eq_ignore_ascii_case("bsp")) { found.push(path); }
    }
    Ok(())
}

fn main(){
    let args:Vec<String>=env::args().skip(1).collect();
    if args.len()<2 { eprintln!("Uso:\n  vpk2quacher <archivio_dir.vpk> <cartella_estrazione>\n  vpk2quacher <mappa.bsp> <output.map>"); std::process::exit(2); }
    let input=Path::new(&args[0]); let output=Path::new(&args[1]);
    let result=if input.extension().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("vpk")) {
        extract_vpk(input,output).and_then(|n| {
            let mut bsps=Vec::new();
            collect_bsp_files(output,&mut bsps)?;
            let map_dir=output.join("quacher_maps");
            let mut converted=0usize; let mut skipped=0usize;
            for bsp in bsps {
                let Some(stem)=bsp.file_stem() else { skipped+=1; continue; };
                let destination=map_dir.join(stem).with_extension("map");
                match bsp_to_map(&bsp,&destination) { Ok(_)=>converted+=1, Err(_)=>skipped+=1 }
            }
            Ok(format!("Estratti {n} file in {}. Convertite {converted} mappe BSP in {}. BSP non convertibili: {skipped}.",output.display(),map_dir.display()))
        })
    } else if input.extension().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("bsp")) {
        bsp_to_map(input,output)
    } else { Err("Input non supportato: fornire un .vpk o un .bsp".into()) };
    match result {Ok(msg)=>println!("{msg}"),Err(e)=>{eprintln!("Errore: {e}");std::process::exit(1)}}
}
