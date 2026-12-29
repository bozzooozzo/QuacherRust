# Sicurezza di Quacher

Nessun gioco in rete è sicuro in assoluto. Qui c'è cosa è protetto e cosa resta scoperto.

## Cosa è coperto
- **Entrare in partita.** Entra chi è nella stessa rete di casa o chi è stato annunciato nella stanza (serve il codice).
  Chi ospita manda un gettone segreto, legato all'indirizzo, che va ripetuto in ogni pacchetto: falsificare il mittente
  non basta per entrare, comandare un altro giocatore o usare il gioco per bombardare qualcuno di traffico.
  I vecchi pacchetti registrati e rimandati vengono scartati. Massimo 4 giocatori dallo stesso indirizzo internet.
- **Pacchetti.** Misure esatte, numeri finiti e nei limiti, numero massimo letto per volta. Chat e nomi: niente caratteri
  invisibili, lunghezza limitata; il nome di un altro giocatore riceve un numero accanto.
- **Trucchi.** Vita, danni, munizioni, cadenza, armi e granate li decide chi ospita. Le posizioni sono controllate
  (`src/guard.rs`): teletrasporto, volo e passaggio nei muri riportano il giocatore indietro.
- **Mappe ricevute.** Limiti su dimensione, elementi, modelli esterni e geometria; il calcolo della luce ha un tempo massimo.
- **Stanza.** Il codice è casuale (circa mille miliardi di combinazioni). Nome della stanza e messaggi sono cifrati e
  firmati con una chiave ricavata dal codice, volutamente lenta da calcolare.
- **Aggiornamenti.** Solo HTTPS, solo versioni più nuove, impronta SHA-256, sostituzione in un colpo solo.
- **File.** I nomi scritti in mappe e modelli non possono uscire dalle cartelle del gioco.
- **Installazione.** Non chiede diritti di amministratore e non tocca il firewall: lo chiede Windows al primo avvio in rete.

## Rischi che restano
- **Gli amici vedono il tuo indirizzo IP**, e tu il loro: è inevitabile senza server in mezzo. Dai il codice solo a chi conosci.
- La stanza passa da `broker.hivemq.com` (pubblico, collegamento non cifrato): il gestore vede il tuo IP e che stai giocando,
  non il contenuto. `stun.l.google.com` vede il tuo IP. Se uno dei due è spento, ci si collega solo a fatica o per niente.
- Chi ha molta potenza di calcolo e tempo può provare tutti i codici e scoprire gli indirizzi annunciati.
- **Chi ospita può barare**: decide tutto. Può anche mandare mappe pesanti, che bloccano il gioco per qualche secondo (al peggio circa mezzo minuto).
- Un giocatore modificato può ancora mirare in automatico, vedere attraverso i muri, correre un po' troppo o fingere una
  rete lenta per brevi scatti.
- Il traffico di gioco non è cifrato: chi sta sulla stessa rete o lungo il percorso può leggerlo (chat compresa) e alterarlo.
- Un attacco che satura la linea di casa ferma la partita: il gioco non può impedirlo.
- L'impronta degli aggiornamenti sta su GitHub accanto al file: protegge dai download rovinati, **non** da un account
  GitHub rubato. Servono la verifica in due passaggi sull'account e, un giorno, la firma digitale dell'eseguibile.
- La cartella del gioco è scrivibile dall'utente: un virus già presente sul PC può modificarla.
- UPnP apre la porta UDP 27500 sul router mentre si ospita. Si richiude uscendo dalla partita; se il gioco si chiude di
  colpo resta aperta al massimo 4 ore.
- Librerie: `macroquad` 0.4 ha un avviso di sicurezza senza correzione (RUSTSEC-2025-0035, uso interno della memoria, nessun
  attacco dalla rete a noi noto); `ttf-parser` non è più mantenuta, ma legge solo i caratteri del gioco.

Le prove (falsi mittenti, teletrasporti, mappe e pacchetti casuali) girano con `cargo test`. Un problema? Scrivilo in privato all'autore.
