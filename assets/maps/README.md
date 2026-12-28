# Quacher external maps

Every `.map` file in this directory is loaded at runtime by Quacher. Add a new map by placing a valid map file here; no Rust source change or game recompilation is required.

## File format

Map data is a single ASCII line containing semicolon-separated records:

- `v`: suspended/void map (omits the default floor and arena walls)
- `z N`: arena half-size in map units
- `b x y z width height depth [material]`: block
- `r x y z width height depth [material]`: ramp
- `q x y z width height depth [material]`: X-axis ramp
- `s x z` or `s x y z`: spawn point
- `j x y z target_x target_y target_z`: booster
- `o assets/objects/model.obj x y z scale_x scale_y scale_z`: external OBJ model

Coordinates and dimensions use map units (32 world units per map unit). Keep OBJ paths relative to the game root under `assets/objects/`.

Files whose names begin with an underscore are internal maps and are not shown in the map selection menu. Map display names are derived from the filename: underscores become spaces and each word is capitalized. Category is inferred from the name: `surf`, `competitive`, or `sandbox`; other maps appear under Arena.

Il nome del file diventa il nome in gioco: `quattro-torri.map` -> "Quattro Torri", `casa-cqb.map` -> "Casa (CQB)".
La finale `-cqb`, `-surf`, `-vuoto` o `-competitiva` decide la categoria.

## Mappe in OBJ (Blender)

Un file `<nome>.obj` in questa cartella viene caricato come mappa e, se esiste anche `<nome>.map`, vince l'OBJ.
Le mappe attuali gia' convertite sono in `originali/mappe` (si rigenerano con `quacher.exe --esporta-mappe`).

1. Blender: File > Import > Wavefront (.obj), modifica, File > Export > Wavefront (.obj) con le opzioni predefinite.
2. Salva il file qui: stesso nome per sostituire una mappa, nome nuovo per aggiungerne una.
3. Prova con `prova.bat`. Se la mappa non va, il motivo e' in `<nome>.errore.txt`.

Il nome dell'oggetto decide cos'e': `rampa...` (sale lungo un asse), `rampax...` (lungo l'altro),
`spawn...`, `salto...` + `arrivo...` (booster), qualsiasi altro nome = blocco (conta il suo ingombro
rettangolare: niente rotazioni o forme libere). 1 metro in Blender = 1 unita' mappa. Massimo 300 oggetti.
