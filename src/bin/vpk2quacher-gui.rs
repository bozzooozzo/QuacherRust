use macroquad::prelude::*;
use std::{path::{Path, PathBuf}, process::Command, sync::mpsc, thread};

fn conf() -> Conf {
    Conf { window_title: "Quacher · VPK Map Importer".into(), window_width: 1000, window_height: 680, window_resizable: true, ..Default::default() }
}
fn panel(x:f32,y:f32,w:f32,h:f32) {
    draw_rectangle(x,y,w,h,Color::new(0.035,0.045,0.06,0.98));
    draw_rectangle_lines(x,y,w,h,1.0,Color::new(0.25,0.31,0.38,1.0));
}
fn button(label:&str,x:f32,y:f32,w:f32,h:f32,hot:bool)->bool {
    let (mx,my)=mouse_position();
    let hover=mx>=x&&mx<=x+w&&my>=y&&my<=y+h;
    draw_rectangle(x,y,w,h,if hover {Color::new(0.22,0.28,0.34,1.0)} else {Color::new(0.11,0.14,0.18,1.0)});
    draw_rectangle_lines(x,y,w,h,1.0,if hot {GOLD} else {Color::new(0.29,0.35,0.42,1.0)});
    let tw=measure_text(label,None,17,1.0).width;
    draw_text(label,x+(w-tw)*0.5,y+h*0.5+6.0,17.0,if hot {GOLD} else {WHITE});
    hover&&is_mouse_button_pressed(MouseButton::Left)
}
fn draw_field(label:&str,value:&str,y:f32,active:bool) {
    draw_text(label,64.0,y,16.0,LIGHTGRAY);
    draw_rectangle(64.0,y+13.0,700.0,42.0,Color::new(0.075,0.09,0.115,1.0));
    draw_rectangle_lines(64.0,y+13.0,700.0,42.0,1.0,if active {GOLD} else {Color::new(0.25,0.30,0.36,1.0)});
    let shown=if value.is_empty() {"Inserisci o seleziona un percorso..."} else {value};
    draw_text(shown,78.0,y+40.0,16.0,if value.is_empty(){GRAY}else{WHITE});
}
fn windows_dialog(folder:bool)->Option<String> {
    #[cfg(target_os="windows")] {
        let script=if folder {
            "Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.FolderBrowserDialog; if($d.ShowDialog() -eq 'OK'){[Console]::Write($d.SelectedPath)}"
        } else {
            "Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.OpenFileDialog; $d.Filter='Source map files (*.vpk;*.bsp)|*.vpk;*.bsp|VPK archives (*.vpk)|*.vpk|BSP maps (*.bsp)|*.bsp|All files (*.*)|*.*'; if($d.ShowDialog() -eq 'OK'){[Console]::Write($d.FileName)}"
        };
        let out=Command::new("powershell").args(["-NoProfile","-STA","-Command",script]).output().ok()?;
        let s=String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty(){None}else{Some(s)}
    }
    #[cfg(not(target_os="windows"))] { let _=folder; None }
}
fn append_input(value:&mut String) {
    while let Some(c)=get_char_pressed() {
        if !c.is_control() && value.len()<1024 { value.push(c); }
    }
    if is_key_pressed(KeyCode::Backspace) { value.pop(); }
}
fn sibling_converter()->PathBuf {
    let exe=std::env::current_exe().unwrap_or_else(|_|PathBuf::from("quacher-vpk-gui"));
    let name=if cfg!(windows){"vpk2quacher.exe"}else{"vpk2quacher"};
    exe.parent().unwrap_or(Path::new(".")).join(name)
}

#[macroquad::main(conf)]
async fn main() {
    let mut source=String::new();
    let mut output=String::new();
    let mut active=0u8;
    let mut status="Pronto. Seleziona un archivio VPK o una mappa BSP.".to_string();
    let mut busy=false;
    let (tx,rx)=mpsc::channel::<String>();
    loop {
        if let Ok(result)=rx.try_recv(){status=result;busy=false;}
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx,my)=mouse_position();
            if mx>55.0&&mx<780.0&&my>125.0&&my<180.0 {active=1;}
            else if mx>55.0&&mx<780.0&&my>215.0&&my<270.0 {active=2;}
            else if my<110.0 {active=0;}
        }
        if active==1 {append_input(&mut source);}
        if active==2 {append_input(&mut output);}
        clear_background(Color::new(0.045,0.055,0.072,1.0));
        draw_rectangle(0.0,0.0,screen_width(),88.0,Color::new(0.025,0.032,0.045,1.0));
        draw_text("QUACHER",38.0,42.0,27.0,GOLD);
        draw_text("VPK / BSP  ·  MAP IMPORTER",190.0,42.0,19.0,WHITE);
        draw_text("CONVERTI MAPPE SOURCE IN FORMATO QUACHER",64.0,125.0,20.0,WHITE);
        draw_field("FILE DI INGRESSO  (.vpk oppure .bsp)",&source,146.0,active==1);
        if button("SFOGLIA",790.0,159.0,145.0,42.0,false) {
            if let Some(p)=windows_dialog(false){source=p;}
            else if !cfg!(windows){status="Su Linux/macOS inserisci il percorso nel campo oppure incollalo.".into();}
        }
        draw_field("CARTELLA DI DESTINAZIONE",&output,236.0,active==2);
        if button("SFOGLIA",790.0,249.0,145.0,42.0,false) {
            if let Some(p)=windows_dialog(true){output=p;}
            else if !cfg!(windows){status="Su Linux/macOS inserisci il percorso nel campo oppure incollalo.".into();}
        }
        panel(64.0,330.0,871.0,142.0);
        draw_text("COSA SUCCEDE",86.0,366.0,18.0,GOLD);
        draw_text("VPK: estrae gli asset e converte automaticamente i BSP trovati.",86.0,400.0,16.0,LIGHTGRAY);
        draw_text("BSP: genera un blockout .map con perimetro e spawn riconosciuti.",86.0,430.0,16.0,LIGHTGRAY);
        draw_text("Nota: non ricostruisce ancora geometria CSG, texture, luci o modelli originali.",86.0,456.0,14.0,GRAY);
        let ready=!busy&&!source.trim().is_empty()&&!output.trim().is_empty();
        if button(if busy {"CONVERSIONE IN CORSO..."}else{"AVVIA CONVERSIONE"},64.0,500.0,270.0,54.0,true)&&ready {
            let input=PathBuf::from(source.trim());
            let dest=PathBuf::from(output.trim());
            let converter=sibling_converter();
            let tx=tx.clone();
            busy=true;
            status="Avvio convertitore...".into();
            thread::spawn(move||{
                let result=if !converter.exists(){Err(format!("Convertitore non trovato: {}. Metti vpk2quacher accanto a questa GUI.",converter.display()))}
                else {
                    let is_bsp=input.extension().and_then(|e|e.to_str()).is_some_and(|e|e.eq_ignore_ascii_case("bsp"));
                    let target=if is_bsp {
                        let stem=input.file_stem().unwrap_or_default();
                        dest.join(stem).with_extension("map")
                    } else {dest.clone()};
                    Command::new(converter).arg(&input).arg(&target).output().map_err(|e|e.to_string()).and_then(|o|{
                        let stdout=String::from_utf8_lossy(&o.stdout).trim().to_string();
                        let stderr=String::from_utf8_lossy(&o.stderr).trim().to_string();
                        if o.status.success(){Ok(if stdout.is_empty(){"Conversione completata.".into()}else{stdout})}
                        else{Err(if stderr.is_empty(){format!("Conversione fallita: {stdout}")}else{stderr})}
                    })
                };
                let _=tx.send(match result{Ok(s)=>format!("COMPLETATO\n{s}"),Err(e)=>format!("ERRORE\n{e}")});
            });
        }
        if button("APRI CARTELLA OUTPUT",355.0,500.0,240.0,54.0,false)&&!output.trim().is_empty() {
            #[cfg(target_os="windows")] {let _=Command::new("explorer").arg(output.trim()).spawn();}
            #[cfg(target_os="linux")] {let _=Command::new("xdg-open").arg(output.trim()).spawn();}
            #[cfg(target_os="macos")] {let _=Command::new("open").arg(output.trim()).spawn();}
        }
        panel(64.0,578.0,871.0,72.0);
        let status_color=if status.starts_with("ERRORE"){RED}else if status.starts_with("COMPLETATO"){GREEN}else{SKYBLUE};
        draw_text("LOG",82.0,606.0,15.0,GOLD);
        draw_text(&status.chars().take(105).collect::<String>(),145.0,606.0,14.0,status_color);
        draw_text("GUI desktop · il convertitore CLI resta disponibile anche per automazioni.",64.0,668.0,13.0,GRAY);
        next_frame().await;
    }
}
