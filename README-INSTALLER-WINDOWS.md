# Quacher — pacchetto installer Windows

Questo repository contiene il sorgente Rust di Quacher e la configurazione per creare un installer Windows x64.

## Creazione automatica (consigliata)

1. Crea un repository GitHub e carica tutto il contenuto di questa cartella.
2. Apri la scheda **Actions** del repository.
3. Seleziona **Build Windows installer** e premi **Run workflow**.
4. Al termine, apri l'esecuzione completata e scarica l'artifact **Quacher-Windows-Installer-x64**.
5. Dentro l'artifact trovi `Quacher-Setup-x64.exe`.

A ogni push su `main`/`master` la build viene eseguita automaticamente. I tag `v*` attivano anch'essi la build.

## Creazione locale su Windows

Requisiti:
- Rust stable (https://rustup.rs)
- Inno Setup 6 (https://jrsoftware.org/isinfo.php)
- Toolchain C++ di Visual Studio / Build Tools per il target MSVC

Doppio clic su `build-windows.bat`.

## Note

- Il target è Windows x64 (MSVC).
- L'installer è per utente e installa in `%LOCALAPPDATA%\\Programs\\Quacher`, così il gioco può creare e aggiornare `quacher.cfg`, mappe e risorse senza privilegi amministrativi.
- Il collegamento avvia il gioco dalla cartella di installazione, necessaria perché il programma usa percorsi relativi.
- Mappe, modelli, texture e suoni sono dentro l'eseguibile; un file con lo stesso nome in `assets/` accanto al gioco lo sostituisce.
- Questo pacchetto contiene il sorgente e la pipeline di build; l'eseguibile installer viene prodotto da GitHub Actions o da una build locale Windows.
