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

Files whose names begin with an underscore are internal maps and are not shown in the map selection menu. Map display names are derived from the filename: underscores become spaces and each word is capitalized. Category is inferred from the name: `surf`, `competitive`, or `sandbox`; other maps appear under Arena. Custom slots in `maps/custom1.map` through `maps/custom4.map` remain supported for the existing editor workflow.
