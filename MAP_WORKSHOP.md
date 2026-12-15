# Quacher Developer · Map Workshop

Standalone desktop-only editor for creating, editing, exporting and testing Quacher \`.map\` levels.

## Build and launch

\`\`\`sh
cargo build --release --bin quacher --bin quacher-dev --bin vpk2quacher
# Linux/macOS:
./target/release/quacher-dev --new "NomeMappa"
# Windows:
target\release\quacher-dev.exe --new "NomeMappa"
\`\`\`

Open an existing map file:

\`\`\`sh
./target/release/quacher-dev maps/custom1.map
\`\`\`

Open a built-in map by its exact displayed name:

\`\`\`sh
./target/release/quacher-dev --builtin Bastione
./target/release/quacher-dev --builtin "Casa (CQB)"
\`\`\`

The packaged desktop build contains both \`quacher\` and \`quacher-dev\`.

## Map workspace controls

- Right mouse: orbit the 3D camera; Shift + right click: delete the brush under the cursor.
- WASD: move the camera target; Q/E: lower/raise it; mouse wheel: zoom.
- V: toggle top view.
- 1: block; 2: Z ramp; 3: spawn; 4: X ramp; 5: booster; 6: select; 7: prefab object.
- With prefab tool selected, `P` cycles through crate, barrel, sandbags, pillar, stairs, cover and container; click once to place the object from grouped blocks.
- Left click/drag: create a brush; left click with Spawn: place a spawn; two clicks with Booster: set start and end.
- 6: select a brush; IJKL: move it; Up/Down: change its height; PageUp/PageDown: change its base; M: change its material; Backspace: delete it.
- M: cycle the nine material presets.
- Up/Down: brush height; PageUp/PageDown: base height.
- Ctrl+Z: undo the last created item.
- Ctrl+S: save the working file under \`maps/dev/\` (or overwrite the file passed on the command line).
- F5: export to \`maps/overrides/<slug>.map\`.
- F6: save a temporary test map and launch the regular game directly on it.
- \`--builtin "Map Name"\`: start from an existing built-in map. Exporting with F5 overrides that map without changing the source code.

## VPK Importer GUI (desktop)

The desktop test build also includes `vpk2quacher-gui`, a graphical front end for the same converter:
- Select a `.vpk` archive or a single `.bsp` map.
- Choose the destination folder.
- Start conversion and read the result/error in the log panel.
- On Windows, **Sfoglia** opens native file/folder dialogs. On Linux/macOS, enter or paste the paths in the fields.
- Keep `vpk2quacher.exe` (or the platform binary) beside the GUI executable; the GUI launches that converter in the background.

Build all developer tools with:
```sh
cargo build --release --bin quacher --bin quacher-dev --bin vpk2quacher --bin vpk2quacher-gui
``

## Source VPK/BSP compatibility

The standalone `vpk2quacher` utility accepts a Source VPK archive directly. It extracts the archive and automatically converts every supported `.bsp` it finds:

```sh
./target/release/vpk2quacher pak01_dir.vpk extracted_assets
```

The generated `.map` files are placed in `extracted_assets/quacher_maps/`. You can also convert a single BSP manually:

```sh
./target/release/vpk2quacher extracted_assets/maps/de_dust2.bsp maps/dev/de_dust2.map
./target/release/quacher-dev maps/dev/de_dust2.map
```

On Windows use `target\\release\\vpk2quacher.exe` and Windows paths. The importer validates VPK v1/v2 archives, extracts their entries (including numbered companion archives), searches the extracted tree for BSP maps, and reads Source BSP headers, vertex bounds and common player-start entities. BSP conversion is intentionally conservative: it creates a playable perimeter/floor blockout and preserves recognized spawn locations. It does **not** reconstruct original brush CSG, detailed face geometry, displacement surfaces, lighting, models, materials or game-specific entities. Those require a richer BSP-to-brush reconstruction and asset/material pipeline; extracted assets remain available for future mapping. `.vpk` itself is an archive, not a map format; `.bsp` is the compiled map inside it.

## Export and replacement

The game checks \`maps/overrides/<slug>.map\` before using a built-in map. For example, exporting while editing \`Bastione\` writes \`maps/overrides/bastione.map\`; the normal game loads that version instead of the built-in one. Overrides are already in final coordinates and are not scaled again.

An override whose name does not match a built-in map is added to the map list as a custom map. The original built-in map data remains in the source and can be restored by deleting its override file.

## \`.map\` format

UTF-8 plain text; records are separated by semicolons. Coordinates and dimensions are grid units; one unit equals 32 world units.

- \`v;\` — opt out of the parser's automatic floor and perimeter.
- \`b x y z width height depth material\` — block.
- \`r x y z width height depth material\` — ramp along Z.
- \`q x y z width height depth material\` — ramp along X.
- \`s x z\` or \`s x y z\` — spawn.
- \`j x y z targetX targetY targetZ\` — booster launch point and target.

Material IDs are 1–9: Cement, Wood, Stone, Neon, Gold, Glass, Metal, Brick, Technical. The regular game's renderer applies the corresponding built-in procedural surface textures.

## Current scope

The Map workspace currently includes a 3D perspective viewport, orbit/pan/zoom, top view, grid snapping, axis-aligned brushes, two ramp types, spawns, boosters, seven grouped prefab object patterns, material presets, file save/export and direct in-game test launch. The other four workspaces are navigation shells only at this stage. The VPK tool extracts Source assets and converts BSP bounds/player starts into a playable blockout. It is not yet a full Source Hammer replacement: arbitrary vertex/face editing, entity properties, texture alignment, visgroups and compile/lighting tools are future work.
