//! Il caso del gioco. Nelle prove ogni thread ha il suo: girano tutte insieme e, con un generatore solo, una prova
//! dei bot cambiava risultato secondo quello che facevano le altre (e ogni tanto falliva su GitHub).
#[cfg(not(test))]
pub use macroquad::rand::{gen_range, srand};

#[cfg(test)]
mod own {
    use macroquad::rand::{RandGenerator, RandomRange};
    thread_local!(static OWN: RandGenerator = { let g = RandGenerator::new(); g.srand(1); g });
    pub fn gen_range<T: RandomRange>(low: T, high: T) -> T { OWN.with(|g| g.gen_range(low, high)) }
    pub fn srand(seed: u64) { OWN.with(|g| g.srand(seed)); }
}
#[cfg(test)]
pub use own::{gen_range, srand};
