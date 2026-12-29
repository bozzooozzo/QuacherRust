//! Mesh con scheletro: la GPU deforma i vertici con le matrici delle ossa (al massimo 4 per vertice).
//! File `.bin` scritti da tools/characters/genera.py; stesse luci e materiali di gfx.rs.
use crate::gfx::{self, Material, Uniforms};
use macroquad::miniquad::*;
use macroquad::prelude::{get_internal_gl, vec2, vec3, Mat4, Vec2, Vec3, Vec4};
use std::cell::RefCell;

pub const BONES: usize = 23;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct SkinVtx { pos: Vec3, uv: Vec2, normal: Vec3, tangent: Vec4, bones: [u8; 4], weights: [u8; 4] }

pub struct SkinMesh {
    vertices: BufferId,
    indices: BufferId,
    /// Intervalli di indici: corpo, fascia del giocatore.
    pub parts: [(i32, i32); 2],
    /// Genitore (-1 = radice) e posizione a riposo di ogni osso.
    pub rig: Vec<(i32, Vec3)>,
}

/// Dati letti da un file `.bin`.
struct Raw { rig: Vec<(i32, Vec3)>, vertices: Vec<SkinVtx>, indices: Vec<u16>, body: usize }

fn read(b: &[u8]) -> Option<Raw> {
    let u16_ = |i: usize| b.get(i..i + 2).map(|x| u16::from_le_bytes([x[0], x[1]]));
    let i16_ = |i: usize| u16_(i).map(|x| x as i16 as f32);
    if b.get(..4)? != b"QOP1" { return None; }
    let (nb, nv, ni, body) = (u16_(4)? as usize, u16_(6)? as usize, u16_(8)? as usize * 3, u16_(10)? as usize * 3);
    let mut at = 12;
    let mut rig = vec![];
    for _ in 0..nb {
        rig.push((i16_(at)? as i32, vec3(i16_(at + 2)?, i16_(at + 4)?, i16_(at + 6)?) / 500.0));
        at += 8;
    }
    let mut vertices = Vec::with_capacity(nv);
    for _ in 0..nv {
        let v = b.get(at..at + 25)?;
        let s = |k: usize| v[k] as i8 as f32 / 127.0;
        vertices.push(SkinVtx {
            pos: vec3(i16_(at)?, i16_(at + 2)?, i16_(at + 4)?) / 500.0,
            uv: vec2(u16_(at + 6)? as f32, u16_(at + 8)? as f32) / 65535.0,
            normal: vec3(s(10), s(11), s(12)),
            tangent: Vec4::new(s(13), s(14), s(15), s(16)),
            bones: [v[17], v[18], v[19], v[20]],
            weights: [v[21], v[22], v[23], v[24]],
        });
        at += 25;
    }
    let indices = (0..ni).map(|i| u16_(at + i * 2)).collect::<Option<Vec<_>>>()?;
    let valid = nb == BONES && body <= ni && vertices.iter().all(|v| v.bones.iter().all(|&x| (x as usize) < nb)) && indices.iter().all(|&i| (i as usize) < nv);
    valid.then_some(Raw { rig, vertices, indices, body })
}

/// Modello dell'utente: ogni vertice prende i pesi del vertice piu' vicino dell'operatore originale.
fn dress(raw: &mut Raw, obj: &str) {
    let parts = gfx::parse_obj(obj);
    let near = |p: Vec3| raw.vertices.iter().min_by(|a, b| a.pos.distance_squared(p).total_cmp(&b.pos.distance_squared(p))).copied().unwrap_or_default();
    let mut vertices = vec![];
    let mut indices = vec![];
    for (_, m) in parts {
        if vertices.len() + m.vertices.len() > 65535 { break; }
        let base = vertices.len() as u16;
        vertices.extend(m.vertices.iter().map(|v| { let o = near(v.pos); SkinVtx { pos: v.pos, uv: v.uv, normal: v.normal, tangent: v.tangent, ..o } }));
        indices.extend(m.indices.iter().map(|&i| base + i as u16));
    }
    if !indices.is_empty() { (raw.body, raw.vertices, raw.indices) = (indices.len(), vertices, indices); }
}

impl SkinMesh {
    /// `characters/op0`: legge op0.bin e, se l'utente ha aggiunto op0.obj, ne usa la forma.
    pub fn load(name: &str) -> Option<Self> {
        let mut raw = read(&gfx::asset(&format!("{name}.bin"))?)?;
        if let Some(text) = gfx::asset(&format!("{name}.obj")) { dress(&mut raw, &String::from_utf8_lossy(&text)); }
        let ctx = unsafe { get_internal_gl() }.quad_context;
        Some(SkinMesh {
            vertices: ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&raw.vertices)),
            indices: ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&raw.indices)),
            parts: [(0, raw.body as i32), (raw.body as i32, (raw.indices.len() - raw.body) as i32)],
            rig: raw.rig,
        })
    }
}

#[repr(C)]
struct SkinUniforms { base: Uniforms, bones: [Vec4; BONES * 3] }

thread_local!(static PIPELINES: RefCell<Option<[Pipeline; 2]>> = const { RefCell::new(None) });

fn pipelines() -> [Pipeline; 2] {
    PIPELINES.with(|p| *p.borrow_mut().get_or_insert_with(|| {
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let mut meta = gfx::shader_meta();
        meta.uniforms.uniforms.push(UniformDesc::new("bones", UniformType::Float4).array(BONES * 3));
        let shader = ctx.new_shader(ShaderSource::Glsl { vertex: include_str!("shaders/skin.vert"), fragment: include_str!("shaders/lit.frag") }, meta).expect("shader skin");
        [FrontFaceOrder::CounterClockwise, FrontFaceOrder::Clockwise].map(|front_face_order| ctx.new_pipeline(&[BufferLayout::default()],
            &[VertexAttribute::new("a_pos", VertexFormat::Float3), VertexAttribute::new("a_uv", VertexFormat::Float2), VertexAttribute::new("a_normal", VertexFormat::Float3),
                VertexAttribute::new("a_tangent", VertexFormat::Float4), VertexAttribute::new("a_bones", VertexFormat::Byte4), VertexAttribute::new("a_weights", VertexFormat::Byte4)],
            shader, PipelineParams { depth_test: Comparison::LessOrEqual, depth_write: true, cull_face: CullFace::Back, front_face_order, ..Default::default() }))
    }))
}

/// Disegna la mesh nella posa `pose` (una matrice per osso, gia' moltiplicata per l'inversa della posa a riposo).
/// `materials`: corpo e fascia. `sun` come in `gfx::draw`.
pub fn draw(mesh: &SkinMesh, materials: [&Material; 2], model: Mat4, pose: &[Mat4; BONES], sun: f32) {
    let mut bones = [Vec4::ZERO; BONES * 3];
    for (out, m) in bones.chunks_exact_mut(3).zip(pose) {
        let t = m.transpose();
        out.copy_from_slice(&[t.x_axis, t.y_axis, t.z_axis]);
    }
    let pipeline = pipelines()[(model.determinant() < 0.0) as usize];
    let mut gl = unsafe { get_internal_gl() };
    gl.flush();
    let ctx = gl.quad_context;
    for (m, (first, count)) in materials.into_iter().zip(mesh.parts) {
        if count == 0 { continue; }
        let uniforms = SkinUniforms { base: gfx::uniforms(m, model, sun), bones };
        ctx.begin_default_pass(PassAction::Nothing);
        ctx.apply_pipeline(&pipeline);
        ctx.apply_bindings(&Bindings { vertex_buffers: vec![mesh.vertices], index_buffer: mesh.indices, images: vec![m.albedo, m.normal, m.orm, m.lightmap, gfx::noise_map()] });
        ctx.apply_uniforms(UniformsSource::table(&uniforms));
        ctx.draw(first, count, 1);
        gfx::counted(count);
        ctx.end_render_pass();
    }
}
