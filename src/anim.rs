//! Animazioni con fotogrammi chiave (assets/gfx/animazioni.anim), scritte dall'editor.
//! Senza una clip il gioco si muove con le formule di weapon.rs e character.rs; una clip puo' aggiungersi
//! al movimento originale o prenderne il posto. Il tempo va da 0 a 1 per tutta la clip.
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

pub const FILE: &str = "animazioni.anim";
const MAX_KEYS: usize = 400;

/// Spostamento e rotazione (gradi, ordine Y X Z). `smooth`: arriva e riparte dolcemente.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Key { pub t: f32, pub pos: Vec3, pub rot: Vec3, pub smooth: bool }

#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    /// Vero: si somma al movimento originale. Falso: lo sostituisce.
    pub original: bool,
    pub tracks: BTreeMap<String, Vec<Key>>,
}
impl Default for Clip { fn default() -> Self { Clip { original: true, tracks: Default::default() } } }

/// Clip per nome: "m4/ricarica", "personaggi/corsa".
pub type Library = BTreeMap<String, Clip>;

pub fn quat(degrees: Vec3) -> Quat { let r = degrees * std::f32::consts::PI / 180.0; Quat::from_euler(EulerRot::YXZ, r.y, r.x, r.z) }

/// Valore di una traccia al tempo `t`; `looped` = dopo l'ultimo fotogramma si torna al primo.
pub fn sample(keys: &[Key], t: f32, looped: bool) -> (Vec3, Quat) {
    let (Some(first), Some(last)) = (keys.first(), keys.last()) else { return (Vec3::ZERO, Quat::IDENTITY) };
    let t = if looped { t.rem_euclid(1.0) } else { t.clamp(0.0, 1.0) };
    let i = keys.partition_point(|k| k.t <= t);
    let (a, b, from, to) = if i > 0 && i < keys.len() { (&keys[i - 1], &keys[i], keys[i - 1].t, keys[i].t) }
        else if !looped { let k = if i == 0 { first } else { last }; return (k.pos, quat(k.rot)); }
        else if i == 0 { (last, first, last.t - 1.0, first.t) } else { (last, first, last.t, first.t + 1.0) };
    let mut f = if to - from > 1e-5 { ((t - from) / (to - from)).clamp(0.0, 1.0) } else { 1.0 };
    if b.smooth { f = f * f * (3.0 - 2.0 * f); }
    let (p, mut q) = (quat(a.rot), quat(b.rot));
    if p.dot(q) < 0.0 { q = -q; }
    (a.pos.lerp(b.pos, f), p.slerp(q, f))
}

pub fn read(text: &str) -> Library {
    let mut out = Library::new();
    let mut now: Option<String> = None;
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        match w[..] {
            ["clip", name, mode] if name.len() < 64 => { out.insert(name.into(), Clip { original: mode != "sostituisce", ..Default::default() }); now = Some(name.into()); }
            ["k", track, ref n @ ..] if n.len() == 8 && track.len() < 32 => {
                let v: Vec<f32> = n.iter().filter_map(|x| x.parse().ok()).filter(|x: &f32| x.is_finite() && x.abs() < 10_000.0).collect();
                let Some(clip) = now.as_ref().and_then(|n| out.get_mut(n)) else { continue };
                let keys = clip.tracks.entry(track.into()).or_default();
                if v.len() == 8 && keys.len() < MAX_KEYS { keys.push(Key { t: v[0].clamp(0.0, 1.0), pos: vec3(v[1], v[2], v[3]), rot: vec3(v[4], v[5], v[6]), smooth: v[7] > 0.5 }); }
            }
            _ => {}
        }
    }
    for k in out.values_mut().flat_map(|c| c.tracks.values_mut()) { k.sort_by(|a, b| a.t.total_cmp(&b.t)); }
    out
}


thread_local!(static LIBRARY: RefCell<Option<Rc<Library>>> = const { RefCell::new(None) });

pub fn library() -> Rc<Library> {
    LIBRARY.with(|l| l.borrow_mut().get_or_insert_with(|| Rc::new(crate::gfx::asset(FILE).map_or(Library::new(), |b| read(&String::from_utf8_lossy(&b))))).clone())
}

/// Una clip in corso: nome, tempo, peso (0..1), se si ripete.
#[derive(Clone, Copy)]
pub struct Playing<'a> { pub name: &'a str, pub t: f32, pub weight: f32, pub looped: bool }

/// Le clip attive di un soggetto (arma o "personaggi").
pub struct Layers<'a> { list: Vec<(&'a Clip, Playing<'a>)> }

impl<'a> Layers<'a> {
    pub fn new(all: &'a Library, subject: &str, playing: &[Playing<'a>]) -> Self {
        if all.is_empty() { return Layers { list: vec![] }; }
        Layers { list: playing.iter().filter(|p| p.weight > 0.001).filter_map(|p| Some((all.get(&format!("{subject}/{}", p.name))?, *p))).collect() }
    }
    pub fn is_empty(&self) -> bool { self.list.is_empty() }
    /// La clip `name` sostituisce il movimento originale?
    pub fn replaces(&self, name: &str) -> bool { self.list.iter().any(|(c, p)| p.name == name && !c.original) }
    /// Quanto le clip che sostituiscono decidono una parte, 0..1.
    pub fn taken(&self, track: &str) -> f32 { self.list.iter().filter(|(c, _)| !c.original && c.tracks.get(track).is_some_and(|k| !k.is_empty())).map(|(_, p)| p.weight.min(1.0)).fold(0.0, f32::max) }
    /// Somma di tutte le clip su una parte.
    pub fn offset(&self, track: &str) -> (Vec3, Quat) {
        let mut out = (Vec3::ZERO, Quat::IDENTITY);
        for (c, p) in &self.list {
            let Some(keys) = c.tracks.get(track).filter(|k| !k.is_empty()) else { continue };
            let (pos, rot) = sample(keys, p.t, p.looped);
            let w = p.weight.min(1.0);
            out = (out.0 + pos * w, out.1 * Quat::IDENTITY.slerp(rot, w));
        }
        out
    }
    /// Porta `now` verso la clip: quelle che sostituiscono danno il valore intero, le altre si sommano.
    pub fn apply(&self, track: &str, now: (Vec3, Quat)) -> (Vec3, Quat) {
        let mut out = now;
        for (c, p) in &self.list {
            let Some(keys) = c.tracks.get(track).filter(|k| !k.is_empty()) else { continue };
            let (pos, rot) = sample(keys, p.t, p.looped);
            let w = p.weight.min(1.0);
            if c.original { out = (out.0 + pos * w, out.1 * Quat::IDENTITY.slerp(rot, w)); }
            else { let rot = if rot.dot(out.1) < 0.0 { -rot } else { rot }; out = (out.0.lerp(pos, w), out.1.slerp(rot, w)); }
        }
        out
    }
    pub fn matrix(&self, track: &str) -> Mat4 { let (p, q) = self.offset(track); Mat4::from_rotation_translation(q, p) }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campiona_ripete_e_ignora_le_righe_rovinate() {
        let l = read("clip m4/ricarica sostituisce\nk arma 0.5 10 0 0 0 0 90 0\nk arma 0 0 0 0 0 0 0 0\nk arma 1 nan 0 0 0 0 0 0\nk arma 1\nclip\nxyz\nk mano 0 1 2 3 4 5 6 7 8 9\n");
        let c = &l["m4/ricarica"];
        assert!(!c.original && c.tracks["arma"].len() == 2);
        let (p, q) = sample(&c.tracks["arma"], 0.25, false);
        assert!((p.x - 5.0).abs() < 1e-4 && (q.angle_between(Quat::IDENTITY).to_degrees() - 45.0).abs() < 0.1);
        assert!((sample(&c.tracks["arma"], 0.9, false).0.x - 10.0).abs() < 1e-4);
        assert!((sample(&c.tracks["arma"], 0.75, true).0.x - 5.0).abs() < 1e-4, "in ripetizione torna al primo");
        assert_eq!(sample(&[], 0.3, true), (Vec3::ZERO, Quat::IDENTITY));
    }


    #[test]
    fn le_clip_si_sommano_o_sostituiscono() {
        let l = read("clip a/x aggiunge\nk p 0 2 0 0 0 0 0 0\nclip a/y sostituisce\nk p 0 5 0 0 0 0 0 0\n");
        let play = |name, weight| Playing { name, t: 0.3, weight, looped: false };
        let run = |list: &[Playing]| Layers::new(&l, "a", list).apply("p", (vec3(1.0, 0.0, 0.0), Quat::IDENTITY)).0.x;
        assert_eq!((run(&[play("x", 1.0)]), run(&[play("y", 1.0)]), run(&[play("y", 0.5)]), run(&[play("z", 1.0)])), (3.0, 5.0, 3.0, 1.0));
        assert!(Layers::new(&l, "a", &[play("y", 1.0)]).replaces("y"));
    }
}
