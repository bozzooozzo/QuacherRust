# Mappe online e animazioni

## Mappe online
Il ramo `mappe` contiene `indice.txt` (una riga per mappa: `nome revisione sha256`) e `nome.revisione.map`.
All'avvio il gioco (`src/online.rs`) scarica in `mappe-online/` quelle con una revisione piu' alta di `assets/maps/_revisioni.txt`,
che e' dentro l'eseguibile. Ogni mappa deve avere l'impronta giusta e superare `maps::validate`.
`tools/maps/originali` conserva la prima versione delle mappe ufficiali modificate a mano: le prove automatiche usano quella.

## Animazioni
`assets/gfx/animazioni.anim`: `clip <soggetto>/<movimento> aggiunge|sostituisce`, poi `k <parte> <tempo 0..1> <x y z> <rotazione x y z in gradi> <dolce 0|1>`.
`aggiunge` si somma al movimento scritto nel codice, `sostituisce` ne prende il posto. Le zone dei colpi (`hitbox.rs`) non cambiano.
