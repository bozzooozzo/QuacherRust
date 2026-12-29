//! Cio' che cambia da un sistema all'altro: dove si salvano i file e l'avvio dell'audio su Android.

/// Da chiamare per prima cosa. Dopo, i percorsi relativi (quacher.cfg...) puntano a una cartella in cui si puo' scrivere.
pub fn prepare() {
    #[cfg(target_os = "macos")]
    mac();
    #[cfg(target_os = "android")]
    android();
}

/// Dentro Quacher.app la cartella di lavoro e' `/`: si usa quella dei dati dell'utente. Lanciato da terminale non cambia nulla.
#[cfg(target_os = "macos")]
fn mac() {
    let bundled = std::env::current_exe().is_ok_and(|p| p.components().any(|c| c.as_os_str().to_string_lossy().ends_with(".app")));
    let Some(home) = std::env::var_os("HOME").filter(|_| bundled) else { return };
    let folder = std::path::Path::new(&home).join("Library/Application Support/Quacher");
    let _ = std::fs::create_dir_all(&folder).and_then(|_| std::env::set_current_dir(folder));
}

#[cfg(target_os = "android")]
fn android() {
    // Il nome del processo e' quello del pacchetto: la sua cartella privata e' sempre scrivibile.
    let name = std::fs::read("/proc/self/cmdline").unwrap_or_default();
    let name = String::from_utf8_lossy(name.split(|b| *b == 0).next().unwrap_or_default()).into_owned();
    let folder = format!("/data/data/{name}/files");
    let _ = std::fs::create_dir_all(&folder).and_then(|_| std::env::set_current_dir(&folder));
    // La libreria audio cerca la macchina Java dell'app: miniquad non la registra.
    use macroquad::miniquad::native::android::{ndk_sys::JavaVM, attach_jni_env, ACTIVITY};
    unsafe {
        let env = attach_jni_env();
        let mut vm: *mut JavaVM = std::ptr::null_mut();
        (**env).GetJavaVM.unwrap()(env, &mut vm);
        ndk_context::initialize_android_context(vm.cast(), ACTIVITY.cast());
    }
}
