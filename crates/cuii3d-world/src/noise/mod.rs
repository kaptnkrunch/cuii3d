pub mod rng;

// Simplex Noise — 3D noise for terrain and voxel generation.
//
// Coordination of noise generation. Actual math is in `cuii3d-math::noise`.

use cuii3d_math::noise;

/// SimplexNoise struct
pub struct SimplexNoise {
    seed: u64,
    offset: f32,
}

impl SimplexNoise {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            offset: seed as f32 * 0.5,
        }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn get(&self, x: f32, y: f32) -> f32 {
        noise::simplex2d(x + self.offset, y + self.offset)
    }

    pub fn get_3d(&self, x: f32, y: f32, z: f32) -> f32 {
        noise::simplex3d(
            x + self.offset,
            y + self.offset,
            z + (self.offset * 0.5),
        )
    }

    pub fn octaves(&self, x: f32, y: f32, z: f32, octaves: u32) -> f32 {
        noise::octaves_3d(x, y, z, octaves, 0.5, 2.0)
    }
}


