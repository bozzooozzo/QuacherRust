//! Motore grafico condiviso: mesh statiche sulla GPU, materiali con normal map, una luce
//! solare + cielo, nebbia e tonemapping. Mondo, oggetti, personaggi e armi passano tutti da
//! qui, cosi' hanno la stessa luce.
//!
//! Spazio dei modelli (.obj): Y in alto, il modello guarda verso +Z, scala = unita' di gioco
//! (32 unita' = 1 metro circa; un giocatore e' alto 56). La X viene specchiata al caricamento, perche' le matrici
//! di modello del gioco (`draw::frame`, `Prop::matrix`) sono specchiate: insieme si annullano.
//! I triangoli in `MeshData` sono antiorari visti da fuori.
#![allow(dead_code)] // da togliere quando tutti i moduli la usano
use macroquad::miniquad::*;
use macroquad::prelude::{get_internal_gl, Mat4, Vec2, Vec3, Vec4};
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// File di assets/gfx dentro l'eseguibile (build.rs). I file su disco hanno la precedenza.
include!(concat!(env!("OUT_DIR"), "/gfx_embedded.rs"));

/// Vero se il percorso resta dentro la cartella. Su Windows `con.obj`, `nul.png`... sono periferiche: aprirle puo' bloccare il gioco.
fn safe_path(path: &str) -> bool {
    path.split('/').all(|part| {
        let stem = part.split('.').next().unwrap_or("").trim().to_ascii_lowercase();
        let device = matches!(stem.as_str(), "con" | "prn" | "aux" | "nul") || stem.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt"));
        !part.is_empty() && !part.starts_with('.') && !device && !part.contains([':', '\\'])
    })
}

/// Contenuto di `assets/gfx/<path>`. I nomi possono venire da mappe ricevute in rete o da OBJ altrui.
pub fn asset(path: &str) -> Option<Cow<'static, [u8]>> {
    if !safe_path(path) { return None; }
    if let Ok(bytes) = std::fs::read(format!("assets/gfx/{path}")) { return Some(Cow::Owned(bytes)); }
    let bytes = EMBEDDED_GFX.iter().find(|(p, _)| *p == path)?.1;
    if path.ends_with(".obj") || path.ends_with(".bin") { return miniz_oxide::inflate::decompress_to_vec(bytes).ok().map(Cow::Owned); }
    Some(Cow::Borrowed(bytes))
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vtx {
    pub pos: Vec3,
    pub uv: Vec2,
    pub normal: Vec3,
    /// Tangente per la normal map; w = verso della bitangente.
    pub tangent: Vec4,
    /// RGB = tinta, A = occlusione ambientale calcolata prima (255 = aperto).
    pub color: [u8; 4],
    /// Coordinate della lightmap.
    pub uv2: Vec2,
}

#[derive(Clone, Default)]
pub struct MeshData { pub vertices: Vec<Vtx>, pub indices: Vec<u32> }

impl MeshData {
    /// Ricava le tangenti da posizioni, normali e uv.
    pub fn tangents(&mut self) {
        let mut acc = vec![(Vec3::ZERO, Vec3::ZERO); self.vertices.len()];
        for t in self.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| self.vertices[i as usize]);
            let (e1, e2, d1, d2) = (b.pos - a.pos, c.pos - a.pos, b.uv - a.uv, c.uv - a.uv);
            let det = d1.x * d2.y - d2.x * d1.y;
            if det.abs() < 1e-9 { continue; }
            let tan = (e1 * d2.y - e2 * d1.y) / det;
            let bit = (e2 * d1.x - e1 * d2.x) / det;
            for &i in t { acc[i as usize].0 += tan; acc[i as usize].1 += bit; }
        }
        for (v, (t, b)) in self.vertices.iter_mut().zip(acc) {
            let t = (t - v.normal * v.normal.dot(t)).try_normalize().unwrap_or_else(|| v.normal.any_orthonormal_vector());
            v.tangent = t.extend(if v.normal.cross(t).dot(b) < 0.0 { -1.0 } else { 1.0 });
        }
    }
}

/// Legge un OBJ: una mesh per ogni `usemtl` (nome del materiale, mesh). Usa le normali del
/// file, o quelle delle facce se mancano.
pub fn parse_obj(text: &str) -> Vec<(String, MeshData)> {
    let (mut p, mut uv, mut n) = (Vec::<Vec3>::new(), Vec::<Vec2>::new(), Vec::<Vec3>::new());
    let mut tint = Vec::<[u8; 4]>::new();
    let mut parts: Vec<(String, MeshData, HashMap<(usize, usize, usize), u32>)> = vec![];
    let mut current = usize::MAX;
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let kind = it.next();
        let floats = |it: std::str::SplitWhitespace| -> [f32; 3] {
            let mut out = [0.0; 3];
            for (o, x) in out.iter_mut().zip(it) { *o = x.parse().unwrap_or(0.0); }
            out
        };
        match kind {
            Some("v") => {
                // Dopo la posizione puo' esserci una tinta `r g b`, che si moltiplica al colore (in luce lineare).
                let rgb = it.clone().skip(3).filter_map(|c| c.parse::<f32>().ok()).map(|c| (c * 255.0) as u8).collect::<Vec<_>>();
                tint.push(if let [r, g, b] = rgb[..] { [r, g, b, 255] } else { [255; 4] });
                let [x, y, z] = floats(it); p.push(Vec3::new(-x, y, z));
            }
            Some("vn") => { let [x, y, z] = floats(it); n.push(Vec3::new(-x, y, z)); }
            Some("vt") => { let [x, y, _] = floats(it); uv.push(Vec2::new(x, 1.0 - y)); }
            Some("usemtl") => {
                let name = it.next().unwrap_or("").to_string();
                current = parts.iter().position(|x| x.0 == name).unwrap_or_else(|| { parts.push((name, MeshData::default(), HashMap::new())); parts.len() - 1 });
            }
            Some("f") => {
                if current == usize::MAX { parts.push((String::new(), MeshData::default(), HashMap::new())); current = parts.len() - 1; }
                let index = |s: Option<&str>, len: usize| -> usize {
                    match s.and_then(|s| s.parse::<i64>().ok()) { Some(i) if i > 0 => i as usize, Some(i) if i < 0 => (len as i64 + i + 1).max(0) as usize, _ => 0 }
                };
                let corners: Vec<(usize, usize, usize)> = it.map(|c| { let mut s = c.split('/'); (index(s.next(), p.len()), index(s.next(), uv.len()), index(s.next(), n.len())) }).collect();
                if corners.len() < 3 || corners.iter().any(|c| c.0 == 0 || c.0 > p.len()) { continue; }
                let at = |c: (usize, usize, usize)| p[c.0 - 1];
                // La X specchiata inverte il verso: la normale di riserva ne tiene conto.
                let flat = -(at(corners[1]) - at(corners[0])).cross(at(corners[2]) - at(corners[0])).normalize_or_zero();
                let (_, mesh, seen) = &mut parts[current];
                let ids: Vec<u32> = corners.iter().map(|&c| {
                    let mut push = || {
                        mesh.vertices.push(Vtx { pos: at(c), uv: c.1.checked_sub(1).and_then(|i| uv.get(i)).copied().unwrap_or_default(),
                            normal: c.2.checked_sub(1).and_then(|i| n.get(i)).copied().unwrap_or(flat), color: tint[c.0 - 1], ..Default::default() });
                        mesh.vertices.len() as u32 - 1
                    };
                    if c.2 == 0 { push() } else { *seen.entry(c).or_insert_with(push) }
                }).collect();
                for k in 2..ids.len() { mesh.indices.extend([ids[0], ids[k], ids[k - 1]]); }
            }
            _ => {}
        }
    }
    parts.into_iter().filter(|x| !x.1.indices.is_empty()).map(|(name, mut mesh, _)| { mesh.tangents(); (name, mesh) }).collect()
}

/// Mesh sulla GPU. La memoria si libera da sola quando la mesh non serve piu'.
/// Se la tieni in una `thread_local!`, avvolgila in `ManuallyDrop` (vedi `Model::load`).
pub struct Mesh { vertices: BufferId, indices: BufferId, count: i32 }

impl Mesh {
    pub fn new(data: &MeshData) -> Self {
        let ctx = unsafe { get_internal_gl() }.quad_context;
        Mesh {
            vertices: ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&data.vertices)),
            indices: ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&data.indices)),
            count: data.indices.len() as i32,
        }
    }
}

impl Drop for Mesh {
    fn drop(&mut self) {
        let ctx = unsafe { get_internal_gl() }.quad_context;
        ctx.delete_buffer(self.vertices);
        ctx.delete_buffer(self.indices);
    }
}

/// Aspetto di una superficie. Le texture mancanti usano un colore neutro.
#[derive(Clone)]
pub struct Material {
    pub albedo: TextureId,
    pub normal: TextureId,
    /// R = occlusione, G = ruvidita', B = metallo.
    pub orm: TextureId,
    pub lightmap: TextureId,
    pub tint: Vec4,
    /// Moltiplicatori di ruvidita' e metallo.
    pub rough: f32,
    pub metal: f32,
    /// Luce propria (0 = nessuna; negativa = solo dove il canale metallo e' acceso).
    pub glow: f32,
    /// Pixel con alfa minore di questo valore non vengono disegnati (0 = opaco).
    pub cutoff: f32,
    /// Il colore dei vertici contiene la luce (sole, cielo, rimbalzo, lampade) invece della tinta.
    pub baked: bool,
    /// Spezza la ripetizione della texture (superfici senza giunti: terra, neve, roccia).
    pub vary: bool,
    /// Mappe private: la mappa di luce contiene direttamente il colore dell'ambiente, e 1 vale questo (0 = mappe normali).
    pub raw: f32,
}

impl Material {
    /// Cerca `<name>_a`, `<name>_n`, `<name>_orm` (.jpg o .png) in assets/gfx.
    /// Esempio: `Material::load("textures/cemento")`. Un nome che finisce in `_alfa` ha i buchi
    /// (foglie, reti): i pixel trasparenti non vengono disegnati.
    pub fn load(name: &str) -> Self {
        Material { albedo: texture(&format!("{name}_a"), [200, 200, 200, 255]), normal: texture(&format!("{name}_n"), [128, 128, 255, 255]),
            orm: texture(&format!("{name}_orm"), [255, 200, 0, 255]),
            cutoff: if name.ends_with("_alfa") { 0.4 } else { 0.0 }, ..Self::plain(Vec4::ONE) }
    }
    /// Colore unito, senza texture.
    pub fn plain(tint: Vec4) -> Self {
        Material { albedo: solid([255; 4]), normal: solid([128, 128, 255, 255]), orm: solid([255, 255, 255, 255]), lightmap: solid([255; 4]), tint, rough: 1.0, metal: 1.0, glow: 0.0, cutoff: 0.0, baked: false, vary: false, raw: 0.0 }
    }
}

/// Luce della scena: la decide il mondo in base alla mappa.
#[derive(Clone, Copy)]
pub struct Light {
    pub sun_dir: Vec3, // verso il sole
    pub sun: Vec3,
    pub sky: Vec3,
    pub ground: Vec3,
    pub fog: Vec3,
    pub fog_density: f32,
    pub exposure: f32,
    /// Colore delle lampade.
    pub lamp: Vec3,
    /// Luce ambiente nel punto dell'oggetto (cielo, rimbalzo, lampade): la imposta `world::sun_at`.
    pub local: Vec3,
    /// Lampo (spari, esplosioni): posizione + raggio, e colore.
    pub flash: Vec4,
    pub flash_color: Vec3,
}

impl Default for Light {
    fn default() -> Self {
        Light { sun_dir: Vec3::new(0.45, 0.8, 0.35).normalize(), sun: Vec3::new(3.2, 2.9, 2.4), sky: Vec3::new(0.55, 0.68, 0.9), ground: Vec3::new(0.32, 0.28, 0.23),
            fog: Vec3::new(0.62, 0.7, 0.8), fog_density: 0.00006, exposure: 0.55, lamp: Vec3::new(1.6, 1.25, 0.85), local: Vec3::new(1.0, 0.0, 0.0), flash: Vec4::ZERO, flash_color: Vec3::ZERO }
    }
}

#[repr(C)]
pub(crate) struct Uniforms { mvp: Mat4, model: Mat4, tint: Vec4, params: Vec4, extra: Vec4, local: Vec4, lamp: Vec4, eye: Vec4, sun_dir: Vec4, sun: Vec4, sky: Vec4, ground: Vec4, fog: Vec4, flash: Vec4, flash_color: Vec4 }

struct Gpu { pipelines: [Pipeline; 4], sky: (Pipeline, Bindings), noise: TextureId, textures: HashMap<String, TextureId>, coverage: HashMap<TextureId, f32>, light: Light, view: Mat4, eye: Vec3 }

thread_local!(static GPU: RefCell<Option<Gpu>> = const { RefCell::new(None) });

fn gpu<R>(f: impl FnOnce(&mut Gpu) -> R) -> R {
    GPU.with(|g| f(g.borrow_mut().get_or_insert_with(Gpu::new)))
}

/// Texture e uniform di lit.frag, nell'ordine di `Uniforms` (anche per skin.rs).
pub(crate) fn shader_meta() -> ShaderMeta {
    let four = ["tint", "params", "extra", "local", "lamp", "eye", "sun_dir", "sun", "sky", "ground", "fog", "flash", "flash_color"];
    let mut uniforms = vec![UniformDesc::new("mvp", UniformType::Mat4), UniformDesc::new("model", UniformType::Mat4)];
    uniforms.extend(four.map(|n| UniformDesc::new(n, UniformType::Float4)));
    ShaderMeta { images: ["albedo_map", "normal_map", "orm_map", "light_map", "noise_map"].map(String::from).to_vec(), uniforms: UniformBlockLayout { uniforms } }
}

/// Valori delle uniform per un disegno con la luce e la telecamera correnti.
fn values(g: &Gpu, m: &Material, model: Mat4, sun: f32) -> Uniforms {
    let l = &g.light;
    // Oggetti mobili: luce ambiente del punto. Mondo: tutto nella lightmap o nei vertici.
    let mobile = !m.baked && Some(m.lightmap) == g.textures.get("#[255, 255, 255, 255]").copied();
    Uniforms { mvp: g.view * model, model, tint: m.tint, params: Vec4::new(m.rough, m.metal, m.glow, m.cutoff), extra: Vec4::new(sun, l.exposure, m.baked as u8 as f32, mobile as u8 as f32),
        local: if m.raw > 0.0 { Vec3::splat(m.raw).extend(2.0) } else if mobile { l.local.extend(0.0) } else { Vec4::new(1.0, 1.0, 1.0, m.vary as u8 as f32) }, lamp: l.lamp.extend(0.0), eye: g.eye.extend(1.0),
        sun_dir: l.sun_dir.extend(0.0), sun: l.sun.extend(0.0), sky: l.sky.extend(0.0), ground: l.ground.extend(0.0), fog: l.fog.extend(l.fog_density), flash: l.flash, flash_color: l.flash_color.extend(0.0) }
}
pub(crate) fn uniforms(m: &Material, model: Mat4, sun: f32) -> Uniforms { gpu(|g| values(g, m, model, sun)) }
pub(crate) fn noise_map() -> TextureId { gpu(|g| g.noise) }

impl Gpu {
    fn new() -> Self {
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let meta = shader_meta();
        let shader = ctx.new_shader(ShaderSource::Glsl { vertex: include_str!("shaders/lit.vert"), fragment: include_str!("shaders/lit.frag") }, meta).expect("shader");
        let mut pipeline = |blend: bool, order: FrontFaceOrder| ctx.new_pipeline(&[BufferLayout::default()],
            &[VertexAttribute::new("a_pos", VertexFormat::Float3), VertexAttribute::new("a_uv", VertexFormat::Float2), VertexAttribute::new("a_normal", VertexFormat::Float3),
                VertexAttribute::new("a_tangent", VertexFormat::Float4), VertexAttribute::new("a_color", VertexFormat::Byte4), VertexAttribute::new("a_uv2", VertexFormat::Float2)],
            shader, PipelineParams {
                depth_test: Comparison::LessOrEqual, depth_write: true, cull_face: CullFace::Back, front_face_order: order,
                color_blend: blend.then(|| BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha))),
                ..Default::default() });
        use FrontFaceOrder::{Clockwise, CounterClockwise};
        let pipelines = [pipeline(false, CounterClockwise), pipeline(false, Clockwise), pipeline(true, CounterClockwise), pipeline(true, Clockwise)];
        let meta = ShaderMeta { images: vec!["noise_map".into()], uniforms: UniformBlockLayout { uniforms: ["sun_dir", "sun", "zenith", "horizon", "cloud", "extra"].map(|n| UniformDesc::new(n, UniformType::Float4)).to_vec() } };
        let shader = ctx.new_shader(ShaderSource::Glsl { vertex: include_str!("shaders/sky.vert"), fragment: include_str!("shaders/sky.frag") }, meta).expect("shader del cielo");
        let sky = ctx.new_pipeline(&[BufferLayout::default()], &[VertexAttribute::new("a_pos", VertexFormat::Float2), VertexAttribute::new("a_dir", VertexFormat::Float3)], shader,
            PipelineParams { depth_test: Comparison::LessOrEqual, depth_write: true, ..Default::default() });
        let noise = upload(256, 256, &noise(256));
        let bindings = Bindings { vertex_buffers: vec![ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::empty::<[f32; 5]>(4))],
            index_buffer: ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&[0u16, 1, 2, 0, 2, 3])), images: vec![noise] };
        Gpu { pipelines, sky: (sky, bindings), noise, textures: HashMap::new(), coverage: HashMap::new(), light: Light::default(), view: Mat4::IDENTITY, eye: Vec3::ZERO }
    }
}

/// Rumore ripetibile a quattro scale (R, G, B, A = dal piu' largo al piu' fine): nuvole e variazione dei materiali.
fn noise(n: usize) -> Vec<u8> {
    let hash = |x: usize, y: usize, s: usize| { let h = (x * 374_761_393 + y * 668_265_263 + s * 1_274_126_177) as u32; let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177); ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0 };
    let value = |x: f32, y: f32, cells: usize, s: usize| {
        let (gx, gy) = (x * cells as f32, y * cells as f32);
        let (i, j) = (gx as usize, gy as usize);
        let f = |t: f32| t * t * (3.0 - 2.0 * t);
        let (u, v) = (f(gx.fract()), f(gy.fract()));
        let c = |a: usize, b: usize| hash((i + a) % cells, (j + b) % cells, s);
        (c(0, 0) * (1.0 - u) + c(1, 0) * u) * (1.0 - v) + (c(0, 1) * (1.0 - u) + c(1, 1) * u) * v
    };
    (0..n * n).flat_map(|k| {
        let (x, y) = ((k % n) as f32 / n as f32, (k / n) as f32 / n as f32);
        [3usize, 5, 11, 23].map(|base| {
            let (mut sum, mut amp, mut total) = (0.0, 1.0, 0.0);
            for o in 0..5 { let cells = base << o; if cells > n / 2 { break; } sum += value(x, y, cells, base + o) * amp; total += amp; amp *= 0.55; }
            (((sum / total - 0.5) * 1.9 + 0.5).clamp(0.0, 1.0) * 255.0) as u8
        })
    }).collect()
}

/// Texture 1x1.
pub fn solid(c: [u8; 4]) -> TextureId {
    let key = format!("#{c:?}");
    if let Some(t) = gpu(|g| g.textures.get(&key).copied()) { return t; }
    let t = upload(1, 1, &c);
    gpu(|g| g.textures.insert(key, t));
    t
}

/// Carica RGBA con mipmap e ripetizione.
pub fn upload(w: u16, h: u16, rgba: &[u8]) -> TextureId {
    let ctx = unsafe { get_internal_gl() }.quad_context;
    let t = ctx.new_texture_from_data_and_format(rgba, TextureParams { format: TextureFormat::RGBA8, wrap: TextureWrap::Repeat, min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear,
        mipmap_filter: MipmapFilterMode::Linear, width: w as u32, height: h as u32, allocate_mipmaps: true, ..Default::default() });
    ctx.texture_generate_mipmaps(t);
    anisotropy(ctx, t);
    t
}

/// Filtro anisotropico (2x, 4x, 8x secondo la qualita'), se la scheda lo offre: pavimenti nitidi anche di taglio.
fn anisotropy(ctx: &mut dyn RenderingBackend, t: TextureId) {
    use macroquad::miniquad::native::gl::*;
    #[allow(irrefutable_let_patterns)] // su macOS esiste anche Metal
    let RawId::OpenGl(id) = (unsafe { ctx.texture_raw_id(t) }) else { return };
    unsafe {
        let mut old = 0;
        glGetIntegerv(0x8069, &mut old); // TEXTURE_BINDING_2D
        while glGetError() != 0 {}
        glBindTexture(GL_TEXTURE_2D, id);
        glTexParameterf(GL_TEXTURE_2D, 0x84FE, [2.0, 4.0, 8.0][quality()]); // TEXTURE_MAX_ANISOTROPY_EXT
        glGetError(); // sconosciuta: resta il filtro normale
        glBindTexture(GL_TEXTURE_2D, old as u32);
    }
}

/// Lightmap: senza mipmap e senza ripetizione.
pub fn upload_lightmap(w: usize, h: usize, rgba: &[u8]) -> TextureId {
    unsafe { get_internal_gl() }.quad_context.new_texture_from_data_and_format(rgba, TextureParams { format: TextureFormat::RGBA8, wrap: TextureWrap::Clamp,
        min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear, width: w as u32, height: h as u32, ..Default::default() })
}

/// Libera le texture che cominciano con `prefix` e non servono ai materiali in `keep`. Solo per texture
/// che nessun `Model` in memoria usa.
pub fn release(prefix: &str, keep: &[String]) {
    let unused = |name: &str| name.starts_with(prefix) && !keep.iter().any(|k| name.rsplit_once('_').is_some_and(|n| n.0 == k));
    let old: Vec<TextureId> = gpu(|g| { let names: Vec<String> = g.textures.keys().filter(|n| unused(n)).cloned().collect(); names.iter().filter_map(|n| g.textures.remove(n)).collect() });
    let shared: Vec<TextureId> = gpu(|g| g.textures.values().copied().collect()); // colori uniti di riserva
    for t in old { if !shared.contains(&t) { delete(t); } }
}

/// Falso se la scatola e' tutta fuori dalla vista di `set_view`.
pub fn visible(min: Vec3, max: Vec3) -> bool {
    let corners: [Vec4; 8] = gpu(|g| std::array::from_fn(|i| g.view * Vec3::new(if i & 1 == 0 { min.x } else { max.x }, if i & 2 == 0 { min.y } else { max.y }, if i & 4 == 0 { min.z } else { max.z }).extend(1.0)));
    (0..3).all(|k| corners.iter().any(|c| c[k] <= c.w) && corners.iter().any(|c| c[k] >= -c.w))
}

pub fn delete(t: TextureId) { unsafe { get_internal_gl() }.quad_context.delete_texture(t); }

/// Immagine decodificata; `opaque` = quota di pixel pieni (1 = nessuna trasparenza).
pub struct Picture { image: image::RgbaImage, pub opaque: f32 }

/// Qualita' grafica: 0 bassa (texture dimezzate, pochi arredi lontani), 1 media, 2 alta.
static QUALITY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
pub fn quality() -> usize { QUALITY.load(std::sync::atomic::Ordering::Relaxed) }

/// Cambia la qualita'; le texture gia' in memoria si rifanno sul posto.
pub fn set_quality(level: usize) {
    let before = QUALITY.swap(level.min(2), std::sync::atomic::Ordering::Relaxed);
    if before == quality() { return; }
    let list: Vec<(String, TextureId)> = GPU.with(|g| g.borrow().as_ref().map_or(vec![], |g| g.textures.iter().filter(|t| !t.0.starts_with('#')).map(|t| (t.0.clone(), *t.1)).collect()));
    if list.is_empty() { return; }
    let resize = (before == 0) != (quality() == 0);
    let pictures = crate::bake::parallel(if resize { list.len() } else { 0 }, |i| decode(&list[i].0));
    let ctx = unsafe { get_internal_gl() }.quad_context;
    for (i, (_, t)) in list.iter().enumerate() {
        if let Some(Some(p)) = pictures.get(i) {
            ctx.texture_resize(*t, p.image.width(), p.image.height(), Some(&p.image));
            ctx.texture_generate_mipmaps(*t);
        } else if resize { continue; } // colore unito al posto di un file che manca
        anisotropy(ctx, *t);
    }
}

fn decode(name: &str) -> Option<Picture> {
    picture(&["jpg", "png"].iter().find_map(|x| asset(&format!("{name}.{x}")))?, name.ends_with("_a"))
}

/// Immagine da un file in memoria; `color` = i pixel vuoti prendono il colore medio.
pub fn picture(bytes: &[u8], color: bool) -> Option<Picture> {
    let mut image = image::load_from_memory(bytes).ok()?.to_rgba8();
    if quality() == 0 && image.width().min(image.height()) >= 256 { image = image::imageops::thumbnail(&image, image.width() / 2, image.height() / 2); }
    let opaque = image.pixels().filter(|p| p.0[3] > 127).count() as f32 / (image.width() * image.height()).max(1) as f32;
    if opaque < 1.0 && color {
        // Il colore dei buchi (bianco) finirebbe nelle mipmap: foglie lontane pallide. Prende quello medio delle parti piene.
        let (mut sum, mut n) = ([0u64; 3], 0u64);
        for p in image.pixels().filter(|p| p.0[3] > 127) { for k in 0..3 { sum[k] += p.0[k] as u64; } n += 1; }
        let mean = sum.map(|s| (s / n.max(1)) as u8);
        for p in image.pixels_mut().filter(|p| p.0[3] <= 127) { p.0[..3].copy_from_slice(&mean); }
    }
    Some(Picture { image, opaque })
}

/// Materiali gia' in memoria, con la quota di pixel opachi.
pub fn loaded() -> HashMap<String, f32> {
    gpu(|g| g.textures.iter().filter_map(|(n, t)| n.strip_suffix("_a").map(|n| (n.to_string(), g.coverage.get(t).copied().unwrap_or(1.0)))).collect())
}

/// Decodifica su piu' processori le texture dei materiali che non sono in `ready`. Si puo' chiamare da qualunque thread.
pub fn decode_all(materials: &[String], ready: &HashMap<String, f32>) -> Vec<(String, Picture)> {
    let names: Vec<String> = materials.iter().filter(|m| !ready.contains_key(*m)).flat_map(|m| ["a", "n", "orm"].map(|s| format!("{m}_{s}"))).collect();
    let pictures = crate::bake::parallel(names.len(), |i| decode(&names[i]));
    names.into_iter().zip(pictures).filter_map(|(n, p)| Some((n, p?))).collect()
}

/// Porta un'immagine sulla scheda video, se non c'e' gia'.
pub fn keep(name: &str, p: &Picture) -> TextureId {
    if let Some(t) = gpu(|g| g.textures.get(name).copied()) { return t; }
    let t = upload(p.image.width() as u16, p.image.height() as u16, &p.image);
    gpu(|g| { g.textures.insert(name.into(), t); if p.opaque < 1.0 { g.coverage.insert(t, p.opaque); } });
    t
}

/// Texture `assets/gfx/<name>.jpg|png` (una sola copia in memoria), o `missing` se non c'e'.
pub fn texture(name: &str, missing: [u8; 4]) -> TextureId {
    if let Some(t) = gpu(|g| g.textures.get(name).copied()) { return t; }
    if let Some(i) = decode(name) { return keep(name, &i); }
    let t = solid(missing);
    gpu(|g| g.textures.insert(name.into(), t));
    t
}

pub fn light() -> Light { gpu(|g| g.light) }
pub fn set_light(light: Light) { gpu(|g| g.light = light) }

/// Da chiamare dopo `set_camera`, con la stessa telecamera.
pub fn set_view(view_projection: Mat4, eye: Vec3) { gpu(|g| (g.view, g.eye) = (view_projection, eye)) }

/// Disegna una mesh. `sun` = quanto sole prende (0 in ombra, 1 al sole): per il mondo e' 1,
/// perche' le ombre stanno nella lightmap; per attori e oggetti usa `world::sun_at`.
pub fn draw(mesh: &Mesh, material: &Material, model: Mat4, sun: f32) { submit([(mesh, material)], model, sun, false) }

/// Come `draw`, con trasparenza (alfa della texture per quella della tinta). Dopo gli oggetti opachi.
pub fn draw_blend(mesh: &Mesh, material: &Material, model: Mat4, sun: f32) { submit([(mesh, material)], model, sun, true) }

thread_local!(static COUNT: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) });
/// Disegni e triangoli contati finora; con `reset` riparte da zero (una volta per fotogramma).
pub fn count(reset: bool) -> (usize, usize) { COUNT.with(|c| if reset { c.replace((0, 0)) } else { c.get() }) }
pub(crate) fn counted(indices: i32) { COUNT.with(|c| { let (a, b) = c.get(); c.set((a + 1, b + indices as usize / 3)); }); }

/// Piu' mesh con la stessa matrice: un solo passaggio.
pub fn submit<'a>(parts: impl IntoIterator<Item = (&'a Mesh, &'a Material)>, model: Mat4, sun: f32, blend: bool) {
    let parts: Vec<_> = parts.into_iter().collect(); // gli iteratori possono chiamare gfx: prima del blocco
    let mut gl = unsafe { get_internal_gl() };
    gl.flush(); // prima cio' che macroquad ha in coda
    let ctx = gl.quad_context;
    gpu(|g| {
        ctx.begin_default_pass(PassAction::Nothing);
        // Una matrice che specchia (come draw::frame) inverte il verso dei triangoli.
        ctx.apply_pipeline(&g.pipelines[blend as usize * 2 + (model.determinant() < 0.0) as usize]);
        // Con `depth_write: false` miniquad spegne anche il confronto: la scrittura si ferma a mano.
        if blend { unsafe { macroquad::miniquad::native::gl::glDepthMask(0) } }
        for (mesh, m) in parts {
            ctx.apply_bindings(&Bindings { vertex_buffers: vec![mesh.vertices], index_buffer: mesh.indices, images: vec![m.albedo, m.normal, m.orm, m.lightmap, g.noise] });
            ctx.apply_uniforms(UniformsSource::table(&values(g, m, model, sun)));
            ctx.draw(0, mesh.count, 1);
            counted(mesh.count);
        }
        if blend { unsafe { macroquad::miniquad::native::gl::glDepthMask(1) } }
        ctx.end_render_pass();
    });
}

/// Colori del cielo.
#[derive(Clone, Copy)]
pub struct Sky { pub zenith: Vec3, pub horizon: Vec3, pub cloud: Vec3, /** 0 sereno, 1 coperto */ pub cover: f32, pub stars: f32 }

/// Disegna con macroquad cose trasparenti: si fermano dietro i muri ma non coprono quello che viene dopo.
/// (Con `depth_write: false` miniquad spegne anche il confronto: la scrittura si ferma a mano.)
pub fn see_through(draw: impl FnOnce()) {
    let flush = || unsafe { get_internal_gl() }.flush();
    flush();
    unsafe { macroquad::miniquad::native::gl::glDepthMask(0) }
    draw();
    flush();
    unsafe { macroquad::miniquad::native::gl::glDepthMask(1) }
}

/// Riempie di cielo i pixel ancora vuoti: va chiamata dopo la geometria opaca.
pub fn sky(s: &Sky, time: f32) {
    let mut gl = unsafe { get_internal_gl() };
    gl.flush();
    let ctx = gl.quad_context;
    gpu(|g| {
        let inverse = g.view.inverse();
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| {
            let d = inverse.project_point3(Vec3::new(x, y, 0.5)) - g.eye;
            [x, y, d.x, d.y, d.z]
        });
        let l = &g.light;
        #[repr(C)]
        struct U { sun_dir: Vec4, sun: Vec4, zenith: Vec4, horizon: Vec4, cloud: Vec4, extra: Vec4 }
        let u = U { sun_dir: l.sun_dir.extend(0.0), sun: l.sun.extend(0.0), zenith: s.zenith.extend(0.0), horizon: s.horizon.extend(0.0), cloud: s.cloud.extend(s.cover), extra: Vec4::new(l.exposure, time, s.stars, 0.0) };
        ctx.buffer_update(g.sky.1.vertex_buffers[0], BufferSource::slice(&corners));
        ctx.begin_default_pass(PassAction::Nothing);
        ctx.apply_pipeline(&g.sky.0);
        ctx.apply_bindings(&g.sky.1);
        ctx.apply_uniforms(UniformsSource::table(&u));
        ctx.draw(0, 6, 1);
        ctx.end_render_pass();
    });
}

/// Azzera la profondita': l'arma in mano non entra nei muri.
pub fn clear_depth() {
    let mut gl = unsafe { get_internal_gl() };
    gl.flush();
    gl.quad_context.begin_default_pass(PassAction::Clear { color: None, depth: Some(1.0), stencil: None });
    gl.quad_context.end_render_pass();
}

// ManuallyDrop: alla chiusura il contesto grafico non c'e' gia' piu', liberare i buffer farebbe crashare.
thread_local!(static CACHE: std::mem::ManuallyDrop<RefCell<HashMap<String, Option<Rc<Model>>>>> = Default::default());


/// Modello .obj pronto da disegnare: un materiale per ogni `usemtl`, cercato in `<cartella>/<nome>`.
pub struct Model { pub parts: Vec<(Mesh, Material)> }

impl Model {
    /// `Model::load("weapons/m4.obj")`: `usemtl corpo` usa `weapons/corpo_a.jpg`, `_n`, `_orm`.
    /// Un materiale che contiene `/` e' relativo ad assets/gfx (`usemtl textures/legno`).
    /// I modelli restano in memoria: chiamala pure a ogni fotogramma.
    pub fn load(path: &str) -> Option<Rc<Self>> {
        if let Some(m) = CACHE.with(|c| c.borrow().get(path).cloned()) { return m; }
        let folder = path.rsplit_once('/').map_or("", |x| x.0);
        let model = asset(path).and_then(|b| String::from_utf8(b.into_owned()).ok()).map(|text| Rc::new(Model { parts: parse_obj(&text).iter().map(|(name, data)| {
            let full = if name.contains('/') { name.clone() } else { format!("{folder}/{name}") };
            (Mesh::new(data), Material::load(&full))
        }).collect() }));
        CACHE.with(|c| c.borrow_mut().insert(path.into(), model.clone()));
        model
    }
    pub fn draw(&self, model: Mat4, sun: f32) { submit(self.parts.iter().map(|(a, b)| (a, b)), model, sun, false) }
    /// Come `draw`, con luce propria (spie, valvole).
    pub fn draw_glow(&self, model: Mat4, sun: f32, glow: f32) {
        for (mesh, material) in &self.parts { draw(mesh, &Material { glow, ..material.clone() }, model, sun); }
    }
    /// Vetro: tinta con alfa, senza le texture del modello.
    pub fn draw_glass(&self, model: Mat4, sun: f32, tint: Vec4) {
        for (mesh, _) in &self.parts { draw_blend(mesh, &Material { rough: 0.05, metal: 0.0, ..Material::plain(tint) }, model, sun); }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn i_percorsi_non_escono_dalla_cartella() {
        use super::{asset, safe_path, EMBEDDED_GFX};
        for bad in ["../../Cargo.toml", "props/../../maps/bazar.map", "/etc/hostname", "props//x.obj", "C:/x.png", "props\\..\\x", "props/con.obj", "props/NUL.png", "com1/x.jpg", ""] {
            assert!(!safe_path(bad) && asset(bad).is_none(), "{bad}");
        }
        assert!(EMBEDDED_GFX.iter().all(|(p, _)| safe_path(p)) && asset("props/cassa.obj").is_some());
    }

    #[test]
    fn obj_con_materiali_normali_e_verso_corretto() {
        // Quadrato rivolto in alto, antiorario visto da sopra come lo esporta Blender.
        let obj = "v 0 0 0\nv 0 0 1\nv 1 0 1\nv 1 0 0\nvt 0 0\nvt 0 1\nvt 1 1\nvt 1 0\nusemtl a\nf 1/1 2/2 3/3 4/4\nusemtl b\nf 1/1 2/2 3/3";
        let parts = super::parse_obj(obj);
        assert_eq!(parts.iter().map(|p| (p.0.as_str(), p.1.indices.len())).collect::<Vec<_>>(), [("a", 6), ("b", 3)]);
        let [a, b, c] = [0, 1, 2].map(|i| parts[0].1.vertices[parts[0].1.indices[i] as usize].pos);
        assert!((b - a).cross(c - a).y > 0.0);
        assert!(parts[0].1.vertices.iter().all(|v| v.normal.y > 0.99 && v.tangent.truncate().length() > 0.99));
    }
}
