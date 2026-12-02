use rand::{rngs::StdRng, Rng, SeedableRng};
use std::f64::consts::TAU;

pub const DIM: usize = 512;
pub const CB: usize = 1000;

pub fn gaussian(rng: &mut StdRng) -> f64 {
    let u1: f64 = rng.gen::<f64>().max(1e-12);
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
}

pub fn cabs2(a: (f64, f64)) -> f64 {
    a.0 * a.0 + a.1 * a.1
}

pub fn c_inner(a: &[(f64, f64)], b: &[(f64, f64)]) -> (f64, f64) {
    let mut re = 0.0;
    let mut im = 0.0;
    for (x, y) in a.iter().zip(b.iter()) {
        re += x.0 * y.0 + x.1 * y.1;
        im += x.0 * y.1 - x.1 * y.0;
    }
    (re / DIM as f64, im / DIM as f64)
}

pub fn make_harmonic_codebook() -> Vec<Vec<(f64, f64)>> {
    (0..CB)
        .map(|j| {
            (0..DIM)
                .map(|d| {
                    let angle = TAU * (j as f64) * (d as f64) / (DIM as f64);
                    (angle.cos(), angle.sin())
                })
                .collect()
        })
        .collect()
}