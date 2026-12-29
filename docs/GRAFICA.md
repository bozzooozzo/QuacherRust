# Accordi tra i moduli (rework grafico 0.4.0)

Obiettivo: aspetto realistico e leggero in stile CS:GO (materiali credibili, luce solare con ombre
precalcolate, colori sobri, silhouette leggibili), 144+ fps su una GPU integrata. Tutto deve restare
originale: niente loghi, marchi, mappe, texture o modelli copiati da altri giochi.

## Chi possiede cosa
| Area | File |
|---|---|
| Layout mappe | `assets/maps/*.map`, `src/maps.rs`, `src/objmap.rs`, `tools/maps/` |
| Materiali, luce, mondo | `src/world.rs`, `src/gfx.rs`, `src/shaders/`, `assets/gfx/textures/`, `tools/textures/` |
| Arredi delle mappe | `src/props.rs`, `assets/gfx/props/`, `tools/props/` |
| Personaggi | `src/character.rs`, `src/hitbox.rs`, `assets/gfx/characters/`, `tools/characters/` |
| Armi, granate (modelli), effetti | `src/weapon.rs`, `src/pickups.rs`, `src/fx.rs`, `assets/gfx/weapons/`, `assets/gfx/icons/`, `tools/weapons/` |
| Loadout e granate (regole) | `src/loadout.rs`, `src/grenades.rs`, `src/game.rs`, `src/net.rs` |
| Interfaccia | `src/ui.rs`, `src/menu.rs`, `src/hud.rs` |

`main.rs`, `i18n.rs`, `Cargo.toml` e `build.rs` sono di tutti: modifiche piccole e mirate. Negli altri
file altrui solo il minimo indispensabile. `gfx.rs`: chi non lo possiede puo' aggiungere, non cambiare firme.

## Spazio e unita'
Y in alto. 1 unita' mappa = 32 unita' di gioco. Giocatore: 32 x 56 x 32, occhi a 46, gradino 18, salto ~45.
Un giocatore di 56 unita' rappresenta 1,80 m: quindi **1 m reale = 31 unita' ~ 1 unita' mappa**.
Porta: 1,2-1,5 x 2,5 unita' mappa. Muro di un piano: 3-4. Cassa: 1,4. Copertura a meta' busto: 1,2.
Modelli .obj: scala in unita' di gioco, guardano verso **+Z**, Y in alto. Da Blender 4.0 (guardando verso -Y):
`bpy.ops.wm.obj_export(filepath=..., forward_axis='NEGATIVE_Z', up_axis='Y', export_triangulated_mesh=True, export_materials=True, path_mode='STRIP')`
I modelli finiscono compressi nell'eseguibile (`build.rs`). Lo script Blender in unita' di gioco: 1 unita' Blender = 1 unita' di gioco. Il .mtl non serve: va cancellato.

## Materiali: `assets/gfx/<cartella>/<nome>_a.jpg` (colore), `_n.jpg` (normale OpenGL), `_orm.jpg` (AO, ruvidita', metallo)
JPEG qualita' 85-90; PNG solo con trasparenza. Tutto e' generato da script in `tools/`, cosi' si puo' rifare.
Un nome che finisce in `_alfa` ha i buchi (foglie, reti): `Material::load` mette `cutoff`. Negli .obj `v x y z r g b` da' una tinta al vertice.
Limiti di peso (tutto finisce dentro l'exe): texture mondo 14 MB, arredi 6 MB, personaggi 6 MB, armi 6 MB, icone 1 MB.

## Numeri dei materiali nelle mappe (7o numero di `b`, `r`, `q`; 0 = automatico)
1 cemento, 2 cemento_sporco, 3 intonaco_beige, 4 intonaco_bianco, 5 intonaco_azzurro, 6 intonaco_verde,
7 mattoni_rossi, 8 blocchi_arenaria, 9 pietra, 10 asfalto, 11 lastricato, 12 piastrelle, 13 marmo,
14 assi_legno, 15 cassa_legno, 16 container_blu, 17 container_rosso, 18 metallo_ruggine, 19 lamiera_grecata,
20 grigliato, 21 acciaio_scuro, 22 segnaletica_gialla, 23 terra, 24 sabbia, 25 ghiaia, 26 erba, 27 neve,
28 ghiaccio, 29 roccia, 30 tegole, 31 moquette, 32 cartongesso, 33 controsoffitto, 34 vetro (trasparente),
35 legno_scuro, 36 gomma. Il nome e' anche il nome della texture. Una texture copre 4 x 4 unita' mappa.

## Nuovi elementi del formato mappa
- `p <nome> <x> <y> <z> <gradi>`: arredo; y = base. Collisione dalla tabella in `props.rs`.
- `d x y z l a p materiale`: blocco solo visivo, senza collisione (cornici, cavi, insegne).
- `c x y z l a p`: collisione invisibile (evita gli incastri sui dettagli).
- `e <nome>`: ambiente (luce e cielo): `giorno`, `tramonto`, `nuvoloso`, `neve`, `notte`, `interno`.
Una mappa intera deve restare sotto 15.000 byte e 700 elementi (viaggia in un solo pacchetto).

## Arredi (`p`)
cassa, cassa_militare, barile, barile_ruggine, container, bancale, sacchi_sabbia, new_jersey, cassonetto,
auto, furgone, condizionatore, tubo, lampione, lampada_muro, porta_legno, porta_metallo, finestra, persiana,
tenda_sole, banco_mercato, vaso_pianta, cespuglio, albero, palma, colonna, arco, ringhiera, scala_pioli,
scrivania, sedia, scaffale, armadietto, server, divano, letto, lavello, panchina, cartello, quadro_elettrico,
bidone, rete, traliccio, vagone.

Ingombri e scatole: tabella `BOXES` in `src/props.rs`. Origine alla base e al centro; finestra, persiana, porte, lampada,
condizionatore, quadro, tenda, scala e tubo hanno il retro a z=0. Auto, furgone, container, vagone e letto sono lunghi su Z.
Si rifanno con `tools/props/genera.sh` (`--bozza` per prove veloci). Quattro atlanti condivisi: `esterni`, `strada`, `interni`, `veicoli`.

## Funzioni che gli altri usano
- `gfx::Model::load(path)`, `gfx::draw/draw_blend`, `gfx::Material::load`, `gfx::light()`.
- `world::load(map, text, aspetta)`: prepara la mappa su un altro thread, vero quando e' pronta; `world::draw(map, text, eye)`, `world::sun_at(pos, map)`.
- `gfx::quality()`: 0 bassa (texture dimezzate, anisotropia 2x, niente MSAA, arredi bassi fino a 900 unita', meno particelle), 1 media (4x, MSAA 2x, 1700), 2 alta (8x, MSAA 4x, 3000). `gfx::count(true)`: disegni e triangoli del fotogramma (F10).
- `weapon::gun(matrice, id, flash)`: arma con l'impugnatura nell'origine e la canna verso +Z.
- `weapon::icon(id, x, y, larghezza, colore)`: sagoma dell'arma o granata per menu, HUD e killfeed.
- `character::soldier(pos, &Actor)`, `character::animate(...)`.
- `props::draw(nome, matrice, sole)`, `props::boxes(nome)`: scatole di collisione (min, max) prima della rotazione.
- `props::parts(nome)`: le stesse mesh sulla CPU con il nome del materiale; `props::place(&mut mesh, parte, matrice)` le unisce alla geometria statica.
- `loadout::...`: arsenale salvato; `ui::...`: componenti grafici dell'interfaccia.

Id: armi 0-11 come in `game::WEAPONS`; granate 20 frammentazione, 21 flash, 22 fumogena, 23 incendiaria, 24 esca.

## Verificare a occhio
`cargo build --release --features workshop --bin quacher`, poi
`xvfb-run -a -s "-screen 0 1280x720x24" $CARGO_TARGET_DIR/release/quacher --foto out.png <mappa> <x> <y> <z> <yaw> <pitch> [arma] [mira] [soldati]`
(coordinate dei piedi in unita' mappa). `--foto cartella/ giro [mappa] [viste]` fotografa tutte le mappe e stampa disegni e triangoli. Si guarda sempre l'immagine: un modello non visto non e' finito.
