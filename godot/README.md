# Quacher Godot migration (experimental)

This project is a parallel migration target. It does not replace the Rust/Macroquad 0.2.7 build.

## Direction

- Engine: Godot 4.4+.
- Rendering: Compatibility renderer initially, chosen for competitive-FPS performance and broad GPU support. The renderer is replaceable after profiling.
- Physics: Godot 3D collision solver with a custom Quake-like CharacterBody3D controller.
- Tick: 72 physics ticks per second, matching the legacy Quacher movement tick.
- Units: legacy Quacher/Quake-like units are retained in the first controller prototype.

## Run

Open this folder as a Godot project and run the main scene. WASD moves, Space jumps, mouse looks, Escape releases the mouse, and clicking captures it again.

## Migration rules

1. Keep the existing Rust game and its release workflow untouched.
2. Port systems behind small interfaces and compare behavior against the Rust reference.
3. Preserve movement invariants before adding visual polish: acceleration, air control, jump timing, speed retention, surf behavior, collision response, and spawn positions.
4. Keep map source data independent of engine scenes. Build a deterministic importer from the existing map format; use glTF/GLB as the preferred interchange format for complex models. OBJ remains an import format, not the canonical scene format.
5. Keep game rules separate from engine nodes: weapon definitions, damage, ammo, loadouts, game modes, scoring, and round flow should live in focused scripts/resources.
6. Multiplayer migration comes after deterministic local movement and combat parity. Do not reuse the existing network protocol without a separate security review.

## Stages

- M0: Godot project, input, camera, controller scaffold, test arena.
- M1: movement parity harness and collision fixtures; tune controller against the legacy Rust implementation.
- M2: map importer, materials, spawn points, boosters and custom map loading.
- M3: weapons, projectiles, damage, ammo and loadout.
- M4: HUD, audio, modes, round flow and bots.
- M5: multiplayer protocol, authentication, synchronization and server/browser testing.
- M6: performance profiling, Windows packaging, installer and Workshop integration.

## Acceptance gates

A stage is not complete because it opens in the editor. It must pass automated tests and a playable Windows build. The 0.2.7 Rust executable remains the fallback until a Godot release is explicitly approved.
