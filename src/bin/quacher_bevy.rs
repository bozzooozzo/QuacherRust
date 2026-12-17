//! Bevy desktop renderer spike for Quacher.
//!
//! This binary is intentionally separate from the existing Macroquad game.
//! It validates the Bevy window, 3D renderer, lighting and basic scene setup
//! without changing gameplay, networking, maps or the default executable.

use bevy::prelude::*;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.035, 0.045, 0.06)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Quacher — Bevy Renderer Prototype".into(),
                resolution: (1280, 720).into(),
                resizable: true,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup_scene)
        .run();
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Camera is positioned like a simple inspection viewport, not yet the FPS camera.
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(5.5, 4.5, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Neutral ground plane and a single test block make material response
    // and directional shadows easy to inspect in the first renderer spike.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(16.0, 16.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.23, 0.25),
            perceptual_roughness: 0.92,
            ..default()
        })),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.6, 2.2, 1.6))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.38, 0.34),
            metallic: 0.12,
            perceptual_roughness: 0.68,
            ..default()
        })),
        Transform::from_xyz(0.0, 1.1, 0.0),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-4.0, 8.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
