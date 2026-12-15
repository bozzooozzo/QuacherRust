# Quacher Graphics Pipeline — Technical Design

Status: design baseline, not yet implemented.
Target branch: `feature/pc-multiplayer-gameplay`
Primary platform: Windows desktop. Linux secondary; macOS later. Android gameplay/source is out of scope for this graphics-tooling track.

## 1. Visual direction

- Visual target: realistic.
- Gameplay camera: first person.
- First production priority: characters, especially the first-person arms/hands, weapon presentation, and readable remote-player silhouettes.
- Quality target: a coherent, polished indie FPS, not a AAA renderer. Stable frame pacing and readable combat take priority over expensive effects.

## 2. Current renderer audit

The current game is a Rust + Macroquad 0.4.16 application. Rendering is primarily immediate-mode calls in `src/main.rs` and `src/draw.rs`.

### Character and weapon rendering
- Remote players and menu characters are drawn by `draw::soldier`.
- The current soldier is assembled procedurally from cuboids, spheres and repeated armor pieces. Eight visual variants are selected from actor IDs.
- The first-person weapon is drawn by `draw::viewmodel`; the weapon and gloves are currently mostly cuboids.
- `draw::animate` derives a small set of procedural values from position deltas: walk phase, movement amplitude, lean, airborne, landing, hurt and death.
- There is no skeletal rig, skinning, animation clip system, animation blending, or animated first-person arm rig yet.

### Existing model and texture pipeline
- `assets/models/*.obj` are loaded by a small custom OBJ parser.
- The parser currently reads positions and polygon faces only, triangulates faces, flips X, and caps geometry at 20,000 triangles.
- It discards UVs, normals, material assignments, object hierarchy, skeletons and animation data.
- The current custom mesh path applies a simple directional brightness term and a flat tint.
- The current texture loader manages nine named texture slots. If a corresponding `*_hd.png` is missing it generates a 256x256 procedural grayscale tile; it then loads that single texture. This is not a PBR material system.
- Existing OBJ templates in `assets/models/templates/` are blockout starting points, not final character assets.

### Main technical constraints
- Macroquad 0.4.16 exposes a fixed vertex layout (`position`, `texcoord`, `color0`, `normal`); its `normal` field is a `Vec4` and can carry custom shader data, but the stock layout does not provide dedicated joint-index and joint-weight attributes while also preserving vertex normals and color. Packing skin data into the spare channels is a constrained compromise, not a robust full-quality character path. A dedicated miniquad vertex layout/pipeline is the likely production solution; a CPU-skinning prototype can validate animation first.
- The current game camera and render loop are intertwined with gameplay and UI. New rendering should be introduced behind a narrow renderer API rather than rewriting the game loop.
- The current actor animation values are useful gameplay signals, but they are not a substitute for animation clips and a character animation state machine.

## 3. Proposed runtime asset standard

Use **glTF 2.0** as the canonical interchange/runtime asset format for new character and weapon assets.

Why:
- Blender can author and export glTF 2.0.
- It carries mesh primitives, hierarchy, transforms, UVs, normals, tangents, PBR material parameters, textures, skins, joints, inverse bind matrices and animation clips.
- It is an open, well-supported format and avoids inventing a proprietary model container too early.

Suggested project layout:

```text
assets/
  characters/
    operator_a/
      character.gltf
      character.bin
      textures/
      quacher.asset.json
  viewmodels/
    arms/
      arms.gltf
    weapons/
      weapon_<id>.gltf
  animations/
    operator_a/
      locomotion.gltf
      combat.gltf
  materials/
    material_library/
  thumbnails/
```

The `.gltf` may alternatively be a self-contained `.glb`; the asset manifest must record the chosen file and dependencies. Keep source files and runtime-ready assets distinct where practical.

### Material target
Implement glTF metallic-roughness PBR first:
- base color factor/texture;
- metallic and roughness factors/texture;
- normal map;
- occlusion;
- emissive factor/texture;
- alpha mode/cutoff where needed.

Do not promise full HDR, global illumination, subsurface scattering or cinematic post-processing in the first renderer pass. Start with a dependable directional/key light, ambient fill, tone mapping/gamma correctness, normal mapping and a small number of controlled lights.

## 4. Rendering architecture

Keep Macroquad as the window/input/audio/game framework for this phase. Do not migrate the entire game engine.

Introduce a renderer boundary in stages:
- `render::assets`: asset manifest, glTF loading, validation and resource cache.
- `render::material`: material definitions and GPU texture/shader resources.
- `render::mesh`: static mesh upload and draw submission.
- `render::skinning`: skeleton pose evaluation and skinning.
- `render::animation`: clip sampling, looping, transitions and layered masks.
- `render::character`: character instance, pose, material overrides and LOD selection.
- `render::viewmodel`: first-person arms and weapon presentation, isolated from world characters.

Macroquad 0.4.16 supports custom materials/shaders and custom uniforms/textures, so the first PBR material path can remain inside Macroquad. Its standard material pipeline uses the fixed vertex layout described above. For skeletal rendering, run a small technical spike before committing to the final implementation:
1. Confirm the exact Macroquad/miniquad custom-pipeline hooks available in the pinned dependency.
2. Prototype one skinned mesh with a two-bone animation.
3. Prefer GPU skinning using a custom vertex layout/pipeline if feasible.
4. If Macroquad's standard mesh path blocks the required vertex attributes, use a narrowly scoped miniquad pipeline for skinned meshes only. Do not fork or replace the entire engine.
5. CPU skinning may be used as a correctness prototype, not assumed to be the final path for multiple animated players.

The renderer must support static meshes even if a model has no skeleton, and must fail gracefully to a placeholder if an asset is missing or invalid.

## 5. Animation model

Use glTF clips as the source of authored skeletal motion. The game owns a semantic state machine that chooses and blends clips.

Initial character states:
- idle;
- walk/run (with speed-based blend);
- jump start, airborne, land;
- aim/weapon-ready;
- fire/recoil;
- reload;
- weapon switch;
- hit reaction;
- death.

Separate animation layers where useful:
- locomotion base layer;
- upper-body aim/fire/reload layer;
- additive recoil/hit layer;
- optional facial/secondary motion later.

Remote players must be animated from replicated movement/state without requiring a full animation stream every frame. Networked gameplay state remains authoritative; animation is presentation-only and interpolates smoothly between snapshots. Do not add large per-frame skeletal pose payloads to P2P networking.

First-person presentation is its own rig:
- arms/hands and weapon share a stable camera-relative coordinate space;
- aim offsets and recoil are layered over locomotion sway;
- reload and weapon-switch clips are authored and previewed independently;
- first-person meshes use a dedicated FOV/depth treatment so they do not clip into world geometry.

## 6. Unified developer environment

All developer editing tools are one desktop application: **Quacher Dev Studio**. Do not create separate Asset Studio, Animation Studio or Map Workshop executables. They are workspaces inside the same application, sharing one project session, asset database, preview renderer, file browser, undo/redo infrastructure and settings.

The application remains in the same Quacher repository and development branch. It is not included in public game release packages. The game remains a separate runtime executable. Map Workshop is integrated as a first-class workspace, not a separate product or repository.

### Main application layout

- One project launcher and project browser.
- One main window with a left asset/project panel, central viewport, contextual inspector and bottom timeline/output panel.
- Workspace tabs: **Map**, **Assets**, **Materials**, **Characters**, **Animations**.
- Context-sensitive inspector; selected map brush, mesh, material, skeleton or animation clip exposes the relevant properties.
- Shared viewport controls where possible: orbit, pan, zoom, focus selection, grid and camera presets.
- Shared undo/redo, save, autosave/recovery, validation messages and asset dependency tracking.
- Workspace-specific tools appear contextually; do not overload every workspace with every control.

### Map workspace — integrate existing Map Workshop

- Preserve current map editing, brush creation, ramps, spawns, boosters, prefabs, snapping, undo, save/export and in-game test workflow.
- Extend map editing to assign materials from the shared material library and place reusable asset prefabs.
- Provide object preview and transform controls without breaking the existing .map format or automatic-bounds behavior.
- Keep existing maps compatible; new asset references must have safe fallbacks if a referenced asset is unavailable.
- The map editor is a workspace in Quacher Dev Studio, not a separate binary or separate project.

### Assets and Materials workspaces

Purpose: inspect, validate, organize and preview runtime assets using the same importer/material code as the game.

First useful version:
- asset browser with folders, search and thumbnails;
- import GLB/GLTF and textures;
- shared 3D preview viewport with orbit/pan/zoom and reference lighting;
- material inspector for base color, metallic, roughness, normal, occlusion and emissive;
- mesh/skeleton/clip inventory and dependency view;
- validation for missing textures, invalid scales, missing normals/UVs and triangle counts;
- preview presets: neutral studio, outdoor daylight and indoor combat lighting;
- save a small quacher.asset.json manifest without destructively rewriting source models;
- material library shared by characters, weapons, props and maps.

It is an asset review/configuration tool, not a replacement for Blender's mesh modelling, sculpting or UV authoring.

### Characters and Animations workspaces

Purpose: preview and tune the character assets and animation data that Quacher actually plays.

First useful version:
- load a character GLB/GLTF and show its skeleton;
- inspect mesh parts, materials, attachment points and first-person arms;
- timeline with clip selection, play/pause, scrub and playback speed;
- show clip duration, loop setting and root-motion metadata;
- preview locomotion, aim, reload, fire, hit and death clips;
- blend two clips and inspect transitions;
- edit Quacher-side state-machine settings (blend duration, speed thresholds, layer masks, additive recoil amount);
- save settings to a versioned animation/controller manifest, without destructively rewriting the source glTF.

Blender remains the authoring tool for rigging, modelling and detailed keyframe animation. Quacher Dev Studio is the game-specific environment for importing, configuring, previewing and validating the result.

### Shared preview/runtime rule

Every workspace must use the same asset importer, material definitions and skeleton/animation code as the game. A model or material that looks correct only in the editor but fails in the game is not accepted. The Map workspace must preview the same materials and placeable assets that the runtime loads.
## 7. Character-first production plan

### Phase A — Renderer feasibility spike
- Add a minimal glTF loader experiment on the development branch.
- Load one test mesh with UVs, normals and one PBR material.
- Display it in a standalone preview window.
- Verify shader/material support on Windows and Linux.
- Prototype a two-bone skinned character and one looping animation.
- Measure frame time and memory before expanding scope.

Exit criteria: one textured static glTF asset and one skinned animated glTF asset render correctly in the game-compatible renderer path.

### Phase B — First character
- Create one high-quality operator character in Blender.
- Establish scale, origin, forward axis, skeleton naming and export settings.
- Build a neutral body/gear material set and team-color customization through material parameters, not vertex tint alone.
- Add a first-person arms/hand model that matches the character's gear.
- Keep a simple fallback model until the new asset passes validation.

Exit criteria: remote character is recognizable and animated; first-person arms and hands render without clipping; missing assets do not crash the game.

### Phase C — Animation system
- Implement clip sampling and skeleton pose evaluation.
- Add idle and locomotion blend first.
- Add jump/land, aim and fire/recoil.
- Add reload and weapon-switch clips.
- Add hit/death reactions.
- Drive remote character animation from interpolated movement and replicated action events.

Exit criteria: transitions are smooth, deterministic enough for multiplayer presentation, and do not change gameplay physics or hitboxes.

### Phase D — Unified Quacher Dev Studio
- Integrate the existing Map Workshop as the Map workspace in the single application.
- Add shared project browser, viewport, inspector, asset library and save/undo infrastructure.
- Add Assets and Materials workspaces on the shared renderer/importer.
- Add Characters and Animations workspaces on the same skeleton/clip runtime.
- Add cross-workspace workflows: assign a material to a character, save it to the library, then use it on a map prop.
- Add round-trip validation and sample projects.
- Keep the single developer application out of public game release packaging.

### Phase E — Expand content and quality
- Replace the remaining character variants using a shared rig and modular gear.
- Upgrade weapon viewmodels and world weapon models.
- Add environment materials and props after the character pipeline is stable.
- Add LODs, frustum culling, texture compression and quality presets based on profiling.

## 8. Performance and quality safeguards

- Target a stable 60 FPS baseline on ordinary Windows gaming hardware; offer scalable quality settings rather than forcing expensive effects.
- Use texture atlases/material batching only where they simplify draw submission and do not damage material quality.
- Add frustum culling and distance-based LOD before filling maps with high-poly props.
- Avoid allocating mesh buffers and texture resources every frame.
- Keep first-person arms, world characters and environment on separately configurable quality paths.
- Add a render-debug overlay for draw calls, visible meshes, triangle counts, texture memory, animation count and frame time.
- Compare Windows and Linux results; do not make Android part of this desktop graphics rollout.

## 9. Explicit non-goals for the first iteration

- Replacing Macroquad with Unreal, Unity, Bevy or another full engine.
- Building a Blender-scale modelling/sculpting application.
- Full real-time global illumination, ray tracing or photorealistic cinematic effects.
- Changing gameplay collision geometry, hitboxes, weapon balance or P2P protocol as part of the first graphics spike.
- Shipping developer editors in the public Quacher installer/release.

## 10. Immediate next engineering task

Before implementing the unified developer application beyond the existing Map Workshop, create the renderer feasibility spike:
1. inspect pinned Macroquad/miniquad shader and buffer APIs;
2. add a minimal glTF import test asset and loader;
3. render a textured static mesh in a standalone developer preview;
4. render a two-bone skinned test character with one animation;
5. record Windows build/runtime results and Linux compatibility.

This avoids building editor workspaces on top of a renderer that cannot yet display the assets they are meant to manage.
