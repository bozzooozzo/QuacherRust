//! Matrice di un oggetto che guarda verso yaw e pitch: specchiata, come i modelli caricati da `gfx`.
use crate::game::look;
use macroquad::prelude::*;

pub fn frame(origin: Vec3, yaw: f32, pitch: f32) -> Mat4 {
    let f = look(yaw, pitch);
    let r = vec3(-yaw.sin(), 0.0, yaw.cos());
    Mat4::from_cols(r.extend(0.0), r.cross(f).extend(0.0), f.extend(0.0), origin.extend(1.0))
}

