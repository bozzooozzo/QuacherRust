//! Forma colpibile di un giocatore per i colpi istantanei: capsule che seguono sguardo, corsa e salto.
//! Dipende solo dallo stato della partita (mai dall'animazione disegnata), quindi l'host decide sempre allo stesso modo.
use crate::game::Actor;
use crate::physics::{CROUCH, PRONE, SLIDE};
use macroquad::math::{vec2, vec3, Vec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zone { Head, Torso, Arms, Legs }

/// Capsula tra `a` e `b`, in coordinate del mondo.
pub struct Capsule { pub zone: Zone, pub a: Vec3, pub b: Vec3, pub r: f32 }

/// Capsule dell'attore; `airborne` = piedi staccati da terra.
pub fn capsules(a: &Actor, airborne: bool) -> [Capsule; 9] {
    let (sin, cos) = a.yaw.sin_cos();
    let at = |x: f32, y: f32, z: f32| a.body.pos + vec3(cos * z - sin * x, y, sin * z + cos * x);
    // le gambe si allargano lungo la direzione di corsa
    let v = vec2(a.body.vel.x, a.body.vel.z);
    let pace = v.normalize_or_zero() * (v.length() / 320.0).min(1.0);
    let (stride, lean) = (pace * 11.0, vec3(pace.x, 0.0, pace.y) * 2.2);
    let foot = |side: f32| {
        if airborne { return (at(side * 4.0, 18.0, 7.0 - side), at(side * 4.0, 11.0 - side * 2.0, -side * 5.0)); }
        let step = vec3(stride.x, 0.0, stride.y) * side;
        (at(side * 4.2, 15.5, 4.0 - side * 2.2) + step * 0.5, at(side * 4.4, 3.2, 0.8 - side * 5.0) + step)
    };
    // le braccia tengono l'arma: salgono e scendono con la mira
    let (ps, pc) = a.pitch.sin_cos();
    let aim = |x: f32, y: f32, z: f32| at(x, 42.8 + y * pc + z * ps, 3.0 - ps * 4.0 + z * pc - y * ps) + lean;
    let c = |zone, (a, b): (Vec3, Vec3), r| Capsule { zone, a, b, r };
    match a.body.stance {
        // disteso lungo lo sguardo, testa avanti
        PRONE => return [
            c(Zone::Head, (at(0.0, 14.5 + ps * 1.5, 12.0), at(0.0, 16.0 + ps * 1.5, 13.0)), 4.4),
            c(Zone::Torso, (at(0.0, 6.0, -8.0), at(0.0, 9.0, 7.0)), 6.0),
            c(Zone::Arms, (at(7.0, 9.0, 10.0), at(8.0, 3.5, 18.0)), 2.6),
            c(Zone::Arms, (at(8.0, 3.5, 18.0), at(3.0, 8.0, 27.0)), 2.3),
            c(Zone::Arms, (at(-7.0, 9.0, 10.0), at(-4.0, 6.0, 28.0)), 2.6),
            c(Zone::Legs, (at(3.5, 5.0, -8.0), at(5.5, 4.0, -22.0)), 4.0),
            c(Zone::Legs, (at(5.5, 4.0, -22.0), at(7.0, 3.5, -31.0)), 3.4),
            c(Zone::Legs, (at(-3.5, 5.0, -8.0), at(-5.5, 4.0, -22.0)), 4.0),
            c(Zone::Legs, (at(-5.5, 4.0, -22.0), at(-7.0, 3.5, -31.0)), 3.4),
        ],
        // il busto scende, le ginocchia si aprono; in scivolata il busto va indietro e i piedi avanti
        low @ (CROUCH | SLIDE) => {
            let (back, down) = if low == SLIDE { (-13.0, 20.0) } else { (-1.0, 15.0) };
            let arm = |x: f32, y: f32, z: f32| aim(x, y, z + back) - vec3(0.0, down, 0.0);
            let leg = |side: f32| if low == SLIDE { (at(side * 4.0, 13.0 + side * 2.0, 10.0 + side * 3.0), at(side * 4.0, 4.0, 19.0 + side * 5.0)) } else { (at(side * 6.0, 13.0, 9.0 - side * 2.0), at(side * 5.0, 3.4, -side * 6.0)) };
            let ((kr, fr), (kl, fl)) = (leg(1.0), leg(-1.0));
            let hips = if low == SLIDE { 8.0 } else { 13.0 };
            return [
                c(Zone::Head, (at(0.0, 47.6 - down, 5.0 + back - ps * 5.0), at(0.0, 50.4 - down, 4.0 + back - ps * 6.0)), 4.4),
                c(Zone::Torso, (at(0.0, hips + 2.0, back * 0.3 - 2.0), at(0.0, 38.2 - down, 3.0 + back - ps * 3.0)), 6.8),
                c(Zone::Arms, (arm(7.0, 0.0, 0.0), arm(7.6, -6.5, 5.0)), 2.6),
                c(Zone::Arms, (arm(7.6, -6.5, 5.0), arm(3.6, -3.6, 11.0)), 2.3),
                c(Zone::Arms, (arm(-7.0, 0.0, 0.0), arm(-4.0, -4.5, 15.0)), 2.6),
                c(Zone::Legs, (at(3.2, hips, -2.0), kr), 4.0), c(Zone::Legs, (kr, fr), 3.4),
                c(Zone::Legs, (at(-3.2, hips, -2.0), kl), 4.0), c(Zone::Legs, (kl, fl), 3.4),
            ];
        }
        _ => {}
    }
    let ((kr, fr), (kl, fl)) = (foot(1.0), foot(-1.0));
    [
        c(Zone::Head, (at(0.0, 47.6 + ps.min(0.0) * 1.5, 4.4 - ps * 7.0) + lean, at(0.0, 50.4 + ps.min(0.0) * 1.5, 3.4 - ps * 8.0) + lean), 4.4),
        c(Zone::Torso, (at(0.0, 30.0, 0.0), at(0.0, 38.2, 2.0 - ps * 3.5) + lean * 0.6), 6.8),
        c(Zone::Arms, (aim(7.0, 0.0, 0.0), aim(7.6, -6.5, 5.0)), 2.6),
        c(Zone::Arms, (aim(7.6, -6.5, 5.0), aim(3.6, -3.6, 11.0)), 2.3),
        c(Zone::Arms, (aim(-7.0, 0.0, 0.0), aim(-4.0, -4.5, 15.0)), 2.6),
        c(Zone::Legs, (at(3.2, 26.0, 0.0), kr), 4.0),
        c(Zone::Legs, (kr, fr), 3.4),
        c(Zone::Legs, (at(-3.2, 26.0, 0.0), kl), 4.0),
        c(Zone::Legs, (kl, fl), 3.4),
    ]
}

/// Primo punto colpito dal segmento: (frazione, zona).
pub fn hit(from: Vec3, to: Vec3, a: &Actor, airborne: bool) -> Option<(f32, Zone)> {
    capsules(a, airborne).iter().filter_map(|c| Some((segment(from, to - from, c)?, c.zone))).min_by(|x, y| x.0.total_cmp(&y.0))
}

/// Frazione del segmento `from + d` alla quale entra nella capsula.
fn segment(from: Vec3, d: Vec3, c: &Capsule) -> Option<f32> {
    let sphere = |center: Vec3| {
        let m = from - center;
        let (a, b, k) = (d.length_squared(), m.dot(d), m.length_squared() - c.r * c.r);
        if k <= 0.0 { return Some(0.0); }
        let h = b * b - a * k;
        (h >= 0.0).then(|| (-b - h.sqrt()) / a).filter(|t| (0.0..=1.0).contains(t))
    };
    let axis = c.b - c.a;
    let (l2, m) = (axis.length_squared().max(1e-6), from - c.a);
    let (dp, mp) = (d - axis * (d.dot(axis) / l2), m - axis * (m.dot(axis) / l2));
    let (a, b, k) = (dp.length_squared(), mp.dot(dp), mp.length_squared() - c.r * c.r);
    let h = b * b - a * k;
    let side = (a > 1e-9 && h >= 0.0).then(|| (-b - h.sqrt()) / a)
        .filter(|t| (0.0..=1.0).contains(t) && (0.0..=1.0).contains(&((m + d * *t).dot(axis) / l2)));
    [side, sphere(c.a), sphere(c.b)].into_iter().flatten().min_by(f32::total_cmp)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(y: f32, side: f32, a: &Actor) -> Option<Zone> { hit(vec3(-300.0, y, side), vec3(300.0, y, side), a, false).map(|h| h.1) }

    #[test]
    fn zone_colpite_da_davanti() {
        let a = Actor::default();
        assert_eq!(shot(46.0, 0.0, &a), Some(Zone::Head), "mira livellata = testa");
        assert_eq!(shot(54.0, 0.0, &a), Some(Zone::Head));
        assert_eq!(shot(32.0, 0.0, &a), Some(Zone::Torso));
        assert_eq!(shot(10.0, 4.5, &a), Some(Zone::Legs));
        assert_eq!(shot(50.0, 12.0, &a), None, "di fianco alla testa si manca");
        assert_eq!(shot(57.0, 0.0, &a), None);
    }

    #[test]
    fn abbassarsi_abbassa_il_bersaglio() {
        for (stance, eye, free) in [(CROUCH, 32.0, 42.0), (SLIDE, 28.0, 37.0), (PRONE, 15.0, 24.0)] {
            let mut a = Actor::default();
            a.body.stance = stance;
            assert_eq!(a.body.eye().y, eye);
            let front = hit(vec3(300.0, eye, 0.0), vec3(-300.0, eye, 0.0), &a, false).map(|h| h.1);
            assert_eq!(front, Some(Zone::Head), "mira livellata tra due nella stessa posizione {stance}");
            assert_eq!(shot(free, 0.0, &a), None, "sopra la testa {stance}");
            for c in capsules(&a, false) { assert!(c.a.y - c.r >= -1.0 && c.b.y - c.r >= -1.0 && c.a.y.max(c.b.y) + c.r <= free, "{stance} {:?}", c.zone); }
        }
    }

    #[test]
    fn in_volo_le_gambe_si_raccolgono() {
        let a = Actor::default();
        assert!(hit(vec3(-300.0, 2.0, 4.0), vec3(300.0, 2.0, 4.0), &a, true).is_none());
        assert!(hit(vec3(-300.0, 2.0, 4.0), vec3(300.0, 2.0, 4.0), &a, false).is_some());
    }

    #[test]
    fn tutto_dentro_il_volume_di_movimento() {
        for pitch in [-1.2, 0.0, 1.2] {
            for c in capsules(&Actor { pitch, ..Default::default() }, false) {
                for p in [c.a, c.b] { assert!(p.y + c.r <= 60.0 && p.y - c.r >= -1.0 && p.x.hypot(p.z) + c.r < 30.0, "{:?} {p}", c.zone); }
            }
        }
    }
}
