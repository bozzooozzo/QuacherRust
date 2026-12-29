# Mappe di Quacher

Ogni file `.map` o `.obj` in questa cartella e' una mappa: basta aggiungerlo, senza ricompilare. Il nome del file e' il nome in
gioco (`quattro-torri.map` -> "Quattro Torri", `casa-cqb.map` -> "Casa (CQB)"); la finale `-cqb`, `-surf`, `-vuoto` o
`-competitiva` decide la categoria, tutto il resto va in Arena. I file che iniziano con `_` non compaiono nei menu.

Le mappe del gioco sono prodotte da `tools/maps/genera.py`: chi le cambia a mano o in Blender non deve rilanciare il generatore
su quella mappa, altrimenti la riscrive. Se esistono sia `<nome>.obj` sia `<nome>.map`, vince l'OBJ.

## Modificare una mappa in Blender

1. `quacher.exe --esporta-mappe` scrive tutte le mappe in `originali/mappe`.
2. Blender: File > Import > Wavefront (.obj), modifica, File > Export > Wavefront (.obj) con le opzioni predefinite.
3. Salva il file qui: stesso nome per sostituire una mappa, nome nuovo per aggiungerne una.
4. Prova con `prova.bat`. Se la mappa non va, il motivo e' in `<nome>.errore.txt`.

1 metro in Blender = 1 unita' mappa. Riferimenti: giocatore largo 1 e alto 1,75; porta 1,7 x 2,5; piano 3-4; gradino al massimo
0,56; salto 1,4. Il nome dell'oggetto decide cos'e' (il numero finale e le copie `.001` non contano):

| Nome | Cos'e' |
|---|---|
| `blocco...` o qualsiasi altro nome | solido: conta il suo ingombro, quindi niente rotazioni libere |
| `rampa...` | cuneo inclinato; il lato alto si legge dalla forma, si puo' ruotare di 90 gradi |
| `dettaglio...` | blocco solo visivo, ci si passa attraverso (cornici, cavi, strisce a terra) |
| `collisione...` | muro invisibile |
| `arredo_<nome>...` | arredo; la freccia indica il davanti, il vertice alto la posizione. Si puo' ruotare |
| `spawn...` | punto di partenza (almeno 8, non a vista tra loro) |
| `sito_a...`, `sito_b...` | solo mappe `-cqb`: scatola che segna dove si innesca la bomba |
| `attacco...`, `difesa...` | solo mappe `-cqb`: partenze delle due squadre, almeno 5 per una |
| `vita...`, `scudo...`, `munizioni...` | oggetti da raccogliere, al massimo 24; se mancano li mette il gioco |
| `salto...` + `arrivo...` | booster: stesso numero finale per la partenza e l'arrivo |
| `ambiente_<nome>` | luce e cielo: `giorno`, `tramonto`, `nuvoloso`, `neve`, `notte`, `interno` |
| `arena_z<N>` | mezza larghezza dell'area di gioco |

Il materiale di Blender decide la texture: `mat_07_mattoni_rossi` (conta il numero, o il nome senza numero). Tabella in
`docs/GRAFICA.md`; per usarne uno nuovo basta creare in Blender un materiale con quel nome.

Limiti: 1500 oggetti e 40.000 caratteri dopo la conversione (gli oggetti uguali messi a distanza costante vengono riuniti e pesano
pochissimo: usa copie identiche e passi regolari).

## Formato `.map`

Una riga ASCII, elementi separati da `;`, al massimo 40.000 byte e 1500 elementi scritti (1500 dopo le ripetizioni). Y in alto.

- `v`: niente pavimento ne' muri automatici (deve essere il primo); `z N`: mezza larghezza; `e nome`: ambiente
- `b x y z largo alto profondo [materiale]`: blocco, da uno spigolo minimo
- `r`, `R`, `q`, `Q` (stessi numeri): rampa alta a z minimo, z massimo, x minimo, x massimo
- `d x y z largo alto profondo materiale`: dettaglio visivo; `c x y z largo alto profondo`: collisione invisibile
- `p nome x y z gradi`: arredo; 0 guarda verso +z, 90 verso -x, 180 verso -z, 270 verso +x
- `s x z` oppure `s x y z`: spawn; `h`, `a`, `m` con `x y z`: vita, scudo, munizioni
- `j x y z x2 y2 z2`: booster
- `S x y z largo alto profondo`: sito della bomba (il primo e' A); `T`, `D` (come `s`): partenze di chi attacca e di chi difende.
  Se una mappa CQB non li ha, il gioco li ricava dagli spawn
- Tre o piu' `S` in una mappa non CQB ne fanno un percorso a tempo: la prima e' la partenza, l'ultima l'arrivo, le altre i punti
  di controllo, da toccare in ordine. Si corre senza armi e senza bot; cadere riporta all'ultimo punto; sul materiale 17
  (container rosso) si puo' solo rimbalzare. I record restano in `quacher.percorsi`
- `x volte dx dy dz [quanti]`: ripete gli ultimi `quanti` elementi (di norma 1) spostandoli ogni volta di (dx, dy, dz)
- `o assets/objects/modello.obj x y z sx sy sz`: modello OBJ esterno (al massimo 16)

## Generatore

`python3 tools/maps/genera.py [--piante cartella] [nome...]` (servono numpy e Pillow) riscrive le mappe e le controlla: facce
sovrapposte, spawn incastrati, a vista o scollegati, oggetti irraggiungibili, punti senza ritorno. `--piante` salva un PNG per mappa:
a sinistra la vista dall'alto, a destra le zone raggiungibili colorate per quota. I pezzi riusabili stanno in `kit.py`, le piante
nei file `mappe_*.py`. Per gli interni c'e' `Mappa.locali`: si disegna la pianta con una lettera per stanza e si elencano le porte.
