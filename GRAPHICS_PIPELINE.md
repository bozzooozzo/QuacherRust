# Quacher Graphics Architecture and Bevy Migration Plan

Status: **Bevy selected; architecture and migration plan approved for implementation planning. No engine migration has been performed yet.**
Target branch: `feature/pc-multiplayer-gameplay`
Primary platform: Windows desktop. Linux is the secondary validation platform; macOS is a later target. Android gameplay/source is explicitly outside this migration.
Decision: **Bevy, with performance and stable frame pacing as the top priority.**

## 1. Product and rendering goals

- Game: realistic first-person shooter.
- First visual production priority: player characters, first-person arms/hands and weapon presentation.
- Next priorities: readable and detailed combat spaces, props, weapon world models, lighting and atmosphere.
- Performance is a feature: prefer predictable frame times, sensible draw submission and scalable settings over costly effects.
- Baseline target: stable 60 FPS on ordinary gaming PCs, with higher frame-rate options on stronger hardware. Establish actual reference hardware and budgets through profiling rather than promising a universal minimum specification.
- The target is a polished, coherent indie FPS. Do not pursue expensive AAA effects before the core pipeline is measured and stable.

## 2. Engine decision

### Selected engine: Bevy

Bevy is the chosen runtime engine because it is Rust-native, ECS-oriented, cross-platform and provides a modern 3D rendering and asset pipeline. It gives Quacher a coherent foundation for glTF assets, skeletal animation, materials, scene management, rendering and editor previews without maintaining a custom renderer on top of Macroquad.

The engine decision is not a claim that Bevy automatically guarantees better performance. Performance must be measured in Quacher's real scenes on Windows and Linux.

### Why not keep Macroquad

The current renderer is heavily procedural and immediate-mode. Its custom OBJ parser drops UVs, normals, materials, hierarchy, skeletons and animation data. The fixed standard mesh vertex layout also makes a robust production skinning path awkward. Continuing would mean building and maintaining increasingly large pieces of a renderer and asset pipeline ourselves.

### Why not Godot or Unreal

- Godot would provide a strong editor, but would introduce a different primary engine workflow and a Rust integration boundary.
- Unreal offers a mature high-end rendering stack, but would require a major language, build and project workflow change.
- Bevy keeps the project in Rust and gives direct control over performance-sensitive systems.

### Version policy

- Initial pinned version: **Bevy 0.20.1** (`=0.20.1`), the latest stable release selected for this spike.
- Use the stable Rust toolchain and keep it current; Bevy's MSRV tracks recent stable Rust.
- Keep Bevy's features explicit and minimal for the first 3D desktop slice (`default_app`, `3d_bevy_render`, `bevy_winit`, `std`, `multi_threaded`, `x11`, `wayland`, `default_font`). Avoid enabling Bevy audio or gamepad features during the renderer spike because Quacher still uses Macroquad audio and a separate gamepad backend; revisit these when their subsystems are migrated.
- Keep the dependency pinned exactly and commit the resolved Cargo.lock as part of the dependency baseline. Do not float versions in release builds.
- Re-evaluate the pin only at a deliberate engine-upgrade milestone, with Windows and Linux builds.

## 3. Current project baseline and migration boundary

The current game is a Rust + Macroquad 0.4.16 application. Rendering and much of the frame loop are in `src/main.rs` and `src/draw.rs`.

Current rendering limitations:
- Characters and menu soldiers are assembled from procedural cuboids, spheres and repeated armor pieces.
- First-person weapons and gloves are primarily procedural geometry.
- `draw::animate` derives a limited set of procedural motion values; there is no skeletal rig, skinning, animation clip system or animation blending.
- `assets/models/*.obj` are read by a custom parser that keeps positions and faces only.
- Existing texture slots and generated grayscale tiles are not a PBR material system.
- Gameplay, camera, UI and rendering are intertwined in the Macroquad loop.

Keep the following existing gameplay modules as domain logic during the early migration wherever practical:
- `game`: gameplay rules, actors, weapons and match state;
- `physics`: movement and collision rules;
- `net` and `room`: existing P2P/session and room logic;
- `maps`: current map parsing, validation and compatibility;
- `ui`: settings/profile data and UI logic, to be adapted to the new presentation layer.

Do not rewrite gameplay rules just to fit Bevy. First define clean boundaries and adapters. The existing custom `game::World` is domain state; it must not be confused with Bevy's ECS `World`.

The old Macroquad executable remains the known-good fallback until the Bevy vertical slice builds and passes acceptance checks. Do not delete the old renderer or replace the default executable at the start of the migration.

## 4. Target runtime architecture

Use Bevy as the desktop game runtime and rendering engine. The architecture is split into domain logic, engine integration, presentation and tools.

### Proposed Rust module layout

Names are a target organization, not a requirement to move every file in one commit:

```text
src/
  main.rs                    # legacy entry point during transition
  bin/
    quacher_bevy.rs          # Bevy runtime entry point during migration
    quacher_dev.rs           # one private developer application
  core/
    game/                    # gameplay rules and domain state
    physics/                 # movement, collision and queries
    net/                     # P2P transport/protocol
    room/                    # room/session lifecycle
    maps/                    # map schema, parser and validation
  engine/
    app.rs                   # Bevy App and plugin composition
    schedule.rs              # fixed/update/render schedule boundaries
    input/                   # keyboard, mouse and controller adapters
    camera/                  # FPS camera and viewmodel camera
    world/                   # map/prop entity spawning
    character/               # character entities and presentation
    weapon/                  # world weapons and viewmodels
    animation/                # animation state and clip transitions
    audio/                    # spatial audio adapters
    network/                  # bridge from core net state to ECS
    ui/                       # game menus, HUD and in-game overlays
    diagnostics/              # performance counters and debug overlays
  render/
    materials/                # material conventions and quality settings
    effects/                  # restrained, scalable visual effects
  devstudio/
    project/                  # project and asset database
    map/                      # integrated Map workspace
    assets/                   # asset browser/import/validation
    materials/                # material inspector
    characters/               # character preview/configuration
    animations/               # clip and state-machine preview
```

The migration can preserve current source paths until each subsystem is ready. This layout is the intended separation, not a mandate for a large mechanical file move.

### Bevy plugin boundaries

Compose the application from small plugins with explicit responsibilities:
- `QuacherCorePlugin`: gameplay/domain adapters and shared resources.
- `QuacherInputPlugin`: keyboard, mouse and controller mapping.
- `QuacherWorldPlugin`: maps, static geometry, props and spawn points.
- `QuacherCharacterPlugin`: player entities, appearance and animation state.
- `QuacherWeaponPlugin`: world weapons, first-person arms and weapon presentation.
- `QuacherCameraPlugin`: FPS camera, viewmodel camera and camera effects.
- `QuacherNetworkPlugin`: session lifecycle, snapshot ingestion and interpolation.
- `QuacherAudioPlugin`: spatial sound and audio events.
- `QuacherUiPlugin`: menus, HUD, pause, voting and results.
- `QuacherDiagnosticsPlugin`: frame timing, entity/mesh counts and render diagnostics.

Keep plugins independently testable. Avoid a single giant startup/update system and avoid putting gameplay rules inside render systems.

### Simulation and scheduling

- Keep authoritative gameplay simulation on a fixed timestep.
- Keep render presentation on Bevy's frame/update schedule and interpolate between simulation states.
- Network snapshots update domain/network state; presentation systems interpolate visual transforms between snapshots.
- Do not let animation frame rate alter hit detection, weapon balance, movement or network authority.
- Preserve the existing P2P protocol initially. Do not send skeletal bone transforms every frame; replicate compact gameplay/action state and derive animation locally.
- Establish explicit ordering for input collection, simulation, network processing, transform presentation, animation and UI.

## 5. Rendering strategy: performance first

### Rendering baseline

Use Bevy's supported 3D rendering path and standard material pipeline first. Prefer built-in engine features over custom render passes until profiling demonstrates a concrete need.

Initial capabilities:
- glTF 2.0 / GLB model import;
- metallic-roughness PBR materials;
- directional/key lighting and controlled ambient fill;
- shadow quality tiers;
- normal, occlusion and emissive maps where useful;
- skeletal animation and clip blending;
- frustum culling and distance-based LOD;
- configurable render resolution and quality settings.

Do not put ray tracing, real-time global illumination, expensive volumetrics, cinematic depth of field or high-cost screen-space effects on the critical path. They are not requirements for the first playable renderer.

### Performance rules

1. **Profile before optimizing.** Record CPU frame time, GPU frame time where available, frame-time percentiles, draw calls, visible entities, triangle counts, texture memory and animation count.
2. **No per-frame asset creation.** Load/cache meshes, materials, textures and animation data; reuse handles.
3. **Batch by material and mesh where appropriate.** Avoid premature custom batching if Bevy's render pipeline already handles the workload efficiently.
4. **Cull early.** Use frustum culling, visibility ranges and LOD for environment props and characters.
5. **Budget characters explicitly.** Use shared meshes/materials, modular gear, sensible bone counts and animation LOD. Avoid unique material instances for every player.
6. **Separate first-person rendering.** Viewmodels use a dedicated camera/layer and quality settings; they must not force world geometry to use the viewmodel FOV or clipping behavior.
7. **Scale quality gracefully.** Low/medium/high presets control shadows, render scale, effects, texture quality and LOD distances.
8. **Avoid uncontrolled physics/render coupling.** Render interpolation must not modify collision transforms or authoritative simulation.
9. **Test representative maps.** Empty test scenes are not sufficient; include a combat scene with cover, props, multiple characters and weapon effects.
10. **Protect multiplayer performance.** Animation and visual effects must remain presentation-only and must not inflate P2P payloads.

### Initial profiling acceptance targets

Treat these as project goals to validate and refine, not claims about current performance:
- stable 60 FPS target on the agreed baseline PC in a representative combat scene;
- no recurring frame-time spikes caused by asset loading or per-frame allocations;
- no unbounded growth in GPU resources during map changes or repeated matches;
- quality presets produce measurable GPU/CPU cost differences;
- multiplayer with several visible animated players remains within the same frame-time budget.

Record the test machine, resolution, quality preset, scene and player count with every benchmark.

## 6. Asset and character pipeline

### Canonical asset format

Use **glTF 2.0**, preferably GLB for self-contained runtime assets, as the canonical interchange format for new characters, weapons and props. Keep editable source files (such as Blender projects) separate from runtime exports.

Suggested layout:

```text
assets/
  characters/
    operator_a/
      operator_a.glb
      quacher.asset.json
      source/
  viewmodels/
    arms/
      arms.glb
    weapons/
      weapon_<id>.glb
  weapons/
    world/
  environments/
  props/
  materials/
  animations/
  thumbnails/
```

### Material conventions

Start with glTF metallic-roughness PBR:
- base color;
- metallic/roughness;
- normal;
- ambient occlusion;
- emissive;
- alpha mode/cutoff when required.

Define consistent texture resolution, color-space rules, naming, scale, forward axis, origin and attachment-point conventions. Validate imported assets rather than silently accepting missing maps or incorrect scale.

### Character-first pilot

Build one complete operator before creating a large character roster:
- realistic tactical body and modular equipment;
- shared skeleton and clear bone naming;
- suitable remote-player mesh and first-person arms;
- material set with team/variant parameters;
- attachment points for weapons and equipment;
- idle, walk/run, jump/land, aim, fire/recoil, reload, hit and death clips.

The first-person arms should be a dedicated viewmodel asset/rig and not simply the full remote character scaled in front of the camera.

### Animation state

Use authored glTF clips with a Quacher-side semantic state machine:
- locomotion base layer with speed blending;
- upper-body aim/fire/reload layer where the rig supports it;
- additive recoil and hit reaction;
- jump/airborne/land and death transitions.

Remote player animation is derived from interpolated movement and compact action events. Do not replicate full bone poses per frame.

## 7. Camera, world and UI

- World camera: FPS perspective, configurable FOV, stable mouse/controller look and no coupling to viewmodel projection.
- Viewmodel camera: independent FOV/depth behavior, weapon/arms layer and separate clipping configuration.
- World: static map geometry should be combined/organized by material and spatial region where appropriate; dynamic props and players remain separate entities.
- UI: menus, HUD, pause, voting and end-of-match screens are migrated after the basic world and camera vertical slice. Keep UI logic separate from rendering and input adapters.
- Preserve current map data and collision behavior during the renderer migration. Visual meshes must not silently change gameplay collision or hitboxes.

## 8. Quacher Dev Studio — one private desktop application

All developer tools remain in one desktop application called **Quacher Dev Studio**. Do not create separate Asset Studio, Animation Studio or Map Workshop executables.

The application remains in the same repository and development branch. It is not included in public game release packages. The game runtime and private developer application are separate build/package targets.

Workspaces:
- **Map**: existing Map Workshop functionality, extended with asset prefabs and shared materials.
- **Assets**: browser, import, thumbnails, metadata and validation.
- **Materials**: PBR material preview and parameter editing.
- **Characters**: character, skeleton, attachment and equipment preview.
- **Animations**: timeline, clip playback, scrubbing, blending and state-machine tuning.

Shared application shell:
- one project browser and asset database;
- one viewport and preview scene;
- contextual inspector;
- shared file browser, undo/redo, save and recovery;
- diagnostics/output panel and asset dependency tracking.

The editor must use the same Bevy asset loading, material definitions, skeleton/animation code and rendering settings as the game. A material or character that only looks correct in the editor is not accepted.

Blender remains the tool for mesh modelling, sculpting, UVs, rigging and detailed animation authoring. Dev Studio is for game-specific import, configuration, preview and validation.

The existing Map Workshop must be integrated as the Map workspace, not discarded or split into a separate project. Preserve the current map format and compatibility; new asset references require safe fallbacks.

## 9. Migration plan — incremental, reversible

### Stage 0 — Baseline and dependency spike

- Keep the current Macroquad game runnable.
- Record baseline build/test status and representative CPU/GPU frame times.
- Pin Bevy 0.20.1 with an explicit 3D desktop feature set that excludes audio and gamepad backends; use current stable Rust.
- Add `src/bin/quacher_bevy.rs` as a minimal, separate Bevy desktop executable with a camera, lit ground plane and test block.
- Keep `quacher` as Cargo's default executable; do not replace or package the Bevy prototype as the public game.
- Build the Bevy prototype in both Windows and Linux CI jobs. Validate actual window launch on desktop before declaring the spike complete.

Exit criteria: both legacy and Bevy binaries compile; the Bevy binary opens a scene on both desktop targets; dependency versions are locked.

### Stage 1 — Rendering vertical slice

- Load one static GLB with UVs, normals and PBR textures.
- Add a directional light, shadows and a simple environment.
- Load one skinned test character and play one looping animation.
- Add a basic FPS camera and separate viewmodel camera.
- Add a repeatable benchmark scene and diagnostics.

Exit criteria: static and skinned GLB assets render correctly; animation is stable; no gameplay/network code has been rewritten; performance measurements are recorded.

### Stage 2 — Core gameplay bridge

- Adapt existing map parser and domain data to spawn Bevy world entities.
- Bridge existing movement/collision and gameplay state into Bevy schedules without changing gameplay semantics.
- Add local player input, FPS camera and one test weapon.
- Preserve existing P2P protocol and connect remote snapshots to presentation entities.
- Add a comparison test for movement/collision and map loading against the legacy build.

Exit criteria: a minimal playable practice scene works in Bevy; local movement, collision, camera and a remote test actor work; the legacy build remains available.

### Stage 3 — Character and weapon production slice

- Import the first complete tactical operator.
- Implement locomotion and basic action animation.
- Add first-person arms and one production-quality weapon viewmodel.
- Add world character LOD and shared materials.
- Profile one player and a representative multiplayer-sized group.

Exit criteria: character-first visual target is met at the agreed performance budget; missing/invalid assets fall back safely.

### Stage 4 — Full game systems

Migrate in controlled groups:
1. map/world rendering and environment props;
2. weapons, projectiles and visual effects;
3. audio and spatial sound;
4. menus, HUD, pause, voting and results;
5. multiplayer room/session integration and match lifecycle;
6. settings, profiles and persistence.

At each step, preserve behavior and add a regression check before removing the legacy equivalent.

Exit criteria: the Bevy runtime supports the existing core game modes and desktop multiplayer workflows, with no known regression in the agreed acceptance suite.

### Stage 5 — Unified Dev Studio

- Build the single private desktop Dev Studio on Bevy.
- Integrate the existing Map Workshop as its Map workspace.
- Add Assets and Materials, then Characters and Animations.
- Share importer, preview renderer, asset database and validation with the runtime.
- Keep editor binaries and editor-only assets out of public release packaging.

Exit criteria: all required workspaces are in one application; map editing/export and asset preview work; public game packages contain no Dev Studio executable or private editor content.

### Stage 6 — Cutover and legacy retirement

Only after all acceptance criteria pass:
- make the Bevy runtime the default desktop game;
- verify clean Windows and Linux release builds;
- verify maps, settings, multiplayer and asset packaging;
- retain a tagged legacy fallback until the new release is validated;
- remove Macroquad only after no required runtime/editor target depends on it.

No merge to the stable branch, public release or legacy deletion is implied by this plan. Those require separate approval.

## 10. Regression and acceptance checklist

Every migration milestone must check:
- Windows build and launch;
- Linux build and launch;
- map loading and existing map compatibility;
- collision, movement and hitbox behavior;
- weapon switching, firing, reload and effects;
- FPS camera, mouse capture and controller input;
- pause/menu/HUD/results flow;
- P2P host/join and remote player interpolation;
- no editor executable or private workspace content in public packages;
- frame-time and memory comparison against the baseline.

## 11. Explicit non-goals for the first Bevy milestone

- Rewriting the P2P protocol.
- Rebalancing weapons or changing gameplay rules.
- Changing map collision geometry as a side effect of visual upgrades.
- Shipping Android as part of this desktop migration.
- Building a Blender replacement.
- Ray tracing, full real-time global illumination or cinematic effects.
- Releasing Dev Studio or the Map Workshop to the public game distribution.

## 12. Immediate next engineering task

Implement **Stage 0 only**:
1. confirm current branch CI baseline;
2. choose and pin a compatible stable Bevy version;
3. add a separate Bevy desktop binary and minimal app plugin;
4. build and launch-check on Windows and Linux;
5. keep Macroquad as the existing default until the vertical slice passes.

Do not begin a broad gameplay rewrite or replace the current game executable in the same change.
