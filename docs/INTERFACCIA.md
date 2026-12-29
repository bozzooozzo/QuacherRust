# Interfaccia: direzione

**Grigioverde.** Il riferimento e' l'attrezzatura vera, non la fantascienza: panno militare, targhette stampate,
moduli compilati. Il menu e' una scena con un soldato e poche parole in testa a sinistra; il resto sono elenchi fitti.
Prima era tutto riquadri neri bordati d'oro, maiuscolo e centrato: qui non c'e' nessun riquadro se non serve a leggere.

**Un solo gesto.** Cio' che scegli o che ti appartiene diventa una *targhetta*: osso pieno, testo scuro. Vale per la voce
sotto il mouse, la mappa scelta, la tua riga in classifica, i tuoi frag in alto, la granata in mano. Non esistono altri modi
di evidenziare: niente bordi luminosi, barre colorate, bagliori, ombre sotto i riquadri.

**Un solo colore.** Il rosso minio vuol dire danno, morte, errore, tempo che finisce. Mai decorazione.

| Token (`ui.rs`) | Valore | Uso |
|---|---|---|
| `FONDO` | #2F3731 | sfondo delle schermate |
| `PIANO` | #1F2521 | riquadri sopra la partita |
| `OSSO` / `INCHIOSTRO` | #ECEBE4 / #1B201C | testo e targhetta / testo sulla targhetta |
| `SALVIA` | #A3AFA3 | testo secondario, valori spenti |
| `MINIO` | #DD482E | danno, morte, errori |

**Caratteri.** Sofia Sans (OFL, latino e cirillico): Extra Condensed ExtraBold per titoli, voci di menu e numeri; Semi Condensed
Medium e Bold per tutto il resto. Cinese: Noto Sans SC. Corpi a 720p: 84 esito, 60 e 48 titoli, 46 vita e munizioni, 34 voci,
19 righe, 17 note. Da 36 pixel in su `draw_text` usa il carattere dei titoli.

**Griglia.** `u()` = 1 pixel a 1280x720 e cresce con la finestra. Margini 64/44 u (`area()`), al massimo 16:9 al centro sugli
ultrawide; HUD a 26 u dagli angoli. Tutto parte da sinistra. Si torna indietro in basso a sinistra, si va avanti in basso a destra.
Densita' diverse: menu e pausa 47 u per voce, impostazioni 40, mappe e classifica 32, killfeed 32.

**Arsenale.** Elenco di cinque dotazioni (`ui::tile`), poi la modifica: tre posti, armi, granate, ritratto a destra. Esc torna indietro di un passo.

**Stati.** Sotto il mouse o con la tastiera: targhetta in 90 ms. Premuto: targhetta salvia. Scelto e a fuoco: cornice staccata.
Disattivato: testo salvia al 50%, nessuna reazione. Entrate di schermata 140 ms, solo in dissolvenza.

**Testi.** Come li direbbe una persona: "Riprendi", "Hai perso", "Voto mappa tra 4". Minuscolo normale, niente istruzioni
su cose che si vedono gia', niente sottotitoli.

**HUD.** Si vede solo mentre si gioca. Basso a sinistra: vita, armatura, granate. Basso a destra: munizioni e arma; le altre armi
compaiono per un attimo quando si cambia. Accanto alle granate c'e' il loro tasto; il nome solo di quella in mano. In alto: i miei frag, il tempo, il migliore degli altri. In alto a destra le uccisioni:
con la cornice se sono mie, su fondo rosso se sono morto io. Zero etichette: i numeri si spiegano con il simbolo accanto.

Simboli e scritta: SVG in `tools/ui/icone`, rifatti con `tools/ui/genera.sh`.
