//! RNG utilities for the world simulation.

use rand::{Rng, SeedableRng, rngs::StdRng};
use std::cell::UnsafeCell;

thread_local! {
    static GLOBAL_RNG: UnsafeCell<StdRng> = UnsafeCell::new(StdRng::seed_from_u64(987654321));
}

/// Generates a random f32 in [0, 1) using the global seeded RNG.
pub fn rand_float() -> f32 {
    GLOBAL_RNG.with(|rng| unsafe {
        let rng = &mut *rng.get();
        rng.gen::<f32>()
    })
}

/// Generates a random f32 in [0, 1) using a specific seed.
pub fn seeded_rand_float(seed: u64) -> f32 {
    let mut rng = StdRng::seed_from_u64(seed);
    rng.gen::<f32>()
}
