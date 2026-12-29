# Quacher su Mac e Android

Il gioco e' lo stesso di Windows e si gioca insieme, se la versione e' uguale. Le app si creano su GitHub, a mano, dalla pagina **Actions**.

## Android
Actions > **Build Android APK** > **Run workflow**. Alla fine si scarica `quacher-android-arm64`: dentro c'e' `quacher.apk`.
Serve un telefono a 64 bit con Android 8 o piu' nuovo. Al primo avvio la qualita' grafica e' "bassa": si cambia in Impostazioni > Video.

## Mac
Su un Mac con Rust: `sh installer/mac.sh` crea `dist/Quacher-mac.zip` (Mac Intel e Apple Silicon, macOS 11 o piu' nuovo).
L'app non e' firmata con un account Apple a pagamento: la prima volta macOS la blocca e va autorizzata in
Impostazioni di Sistema > Privacy e sicurezza > **Apri comunque**.

## Dove finiscono impostazioni e statistiche
- Mac: `~/Library/Application Support/Quacher`
- Android: nella cartella privata dell'app
