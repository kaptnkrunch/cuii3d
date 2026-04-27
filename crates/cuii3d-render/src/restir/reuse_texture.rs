//! Reciprocal neighbor selection via reuse textures (Section 3).
//!
//! The key insight: when pixel A reuses from pixel B, the same shift
//! mappings are needed for B to reuse from A. By precomputing reciprocal
//! links, we halve the spatial reuse cost.
//!
//! ## Algorithm
//!
//! 1. Initialize a texture with consecutive link indices.
//! 2. Shuffle each 2×2 block with random permutations `n_σ` times.
//! 3. Pair pixels with matching link indices.
//! 4. Store coordinate deltas (A→B and B→A).
//!
//! The shuffle count is:
//! ```text
//! n_σ ≈ floor(σ² / 2 + 0.5)
//! ```
//! where `σ` is the target standard deviation in pixels.

use cuii3d_common::restir::types::PixelCoord;
use rand::Rng;

/// A reuse texture storing reciprocal neighbor links.
///
/// Each pixel stores the `(dx, dy)` offset to its paired neighbor.
/// The texture is self-inverting: if A links to B, B links to A.
#[derive(Debug, Clone, PartialEq)]
pub struct ReuseTexture {
    /// Width of the texture (should be even).
    pub width: u32,
    /// Height of the texture (should be even).
    pub height: u32,
    /// Per-pixel neighbor offsets.
    pub offsets: Vec<(i16, i16)>,
    /// The link index for each pixel (for debugging/validation).
    pub link_indices: Vec<u32>,
}

impl ReuseTexture {
    /// Generates a reuse texture with the given dimensions and standard deviation.
    ///
    /// # Arguments
    ///
    /// * `width` - Texture width (must be even).
    /// * `height` - Texture height (must be even).
    /// * `sigma` - Target standard deviation in pixels (≥ 0.8).
    ///
    /// # Panics
    ///
    /// Panics if width or height is odd, or if sigma < 0.8.
    pub fn generate<R: Rng>(width: u32, height: u32, sigma: f32, rng: &mut R) -> Self {
        assert!(width % 2 == 0 && height % 2 == 0, "Dimensions must be even");
        assert!(sigma >= 0.8, "Minimum supported sigma is 0.8");

        // Step 1: Initialize with consecutive link indices
        let pixel_count = (width * height) as usize;
        let mut link_indices: Vec<u32> = (0..pixel_count as u32).collect();

        // Step 2: Compute shuffle count
        let n_sigma = ((sigma * sigma / 2.0 + 0.5).floor() as usize).max(1);

        // Step 3: Perform n_sigma shuffles of 2x2 blocks
        for shuffle_idx in 0..n_sigma {
            let offset = if shuffle_idx % 2 == 1 { 1 } else { 0 };
            shuffle_2x2_blocks(&mut link_indices, width, height, offset, rng);
        }

        // Step 4: Find links and compute offsets
        let mut offsets = vec![(0i16, 0i16); pixel_count];
        let mut paired = vec![false; pixel_count];

        for y in 0..height {
            for x in 0..width {
                let idx = (y * width + x) as usize;
                if paired[idx] {
                    continue;
                }

                let link = link_indices[idx];
                // Find the other pixel with the same link index
                if let Some(other_idx) = find_other_pixel(&link_indices, link, idx) {
                    let other_x = (other_idx % width as usize) as u32;
                    let other_y = (other_idx / width as usize) as u32;

                    let dx = other_x as i32 - x as i32;
                    let dy = other_y as i32 - y as i32;

                    // Make tileable: wrap large offsets
                    let half_w = width as i32 / 2;
                    let half_h = height as i32 / 2;
                    let dx = if dx > half_w { dx - width as i32 } else if dx < -half_w { dx + width as i32 } else { dx };
                    let dy = if dy > half_h { dy - height as i32 } else if dy < -half_h { dy + height as i32 } else { dy };

                    offsets[idx] = (dx as i16, dy as i16);

                    // Reciprocal link
                    let other_dx = -dx;
                    let other_dy = -dy;
                    offsets[other_idx] = (other_dx as i16, other_dy as i16);

                    paired[idx] = true;
                    paired[other_idx] = true;
                }
            }
        }

        Self { width, height, offsets, link_indices }
    }

    /// Returns the neighbor offset for a pixel.
    pub fn get_offset(&self, coord: PixelCoord) -> (i16, i16) {
        let idx = coord.to_index(self.width);
        self.offsets.get(idx).copied().unwrap_or((0, 0))
    }

    /// Returns the neighbor coordinate for a pixel, wrapping at edges.
    pub fn get_neighbor(&self, coord: PixelCoord) -> PixelCoord {
        let (dx, dy) = self.get_offset(coord);
        coord.wrapping_add(dx as i32, dy as i32, self.width, self.height)
    }

    /// Randomly flips, mirrors, transposes, and offsets the texture.
    ///
    /// Called each frame to decorrelate reuse patterns.
    pub fn randomize<R: Rng>(&mut self, rng: &mut R) {
        let flip_x = rng.gen_bool(0.5);
        let flip_y = rng.gen_bool(0.5);
        let transpose = rng.gen_bool(0.5);
        let offset_x = rng.gen_range(0..self.width);
        let offset_y = rng.gen_range(0..self.height);

        let mut new_offsets = vec![(0i16, 0i16); self.offsets.len()];

        for y in 0..self.height {
            for x in 0..self.width {
                let src_x = if flip_x { self.width - 1 - x } else { x };
                let src_y = if flip_y { self.height - 1 - y } else { y };
                let (src_x, src_y) = if transpose { (src_y, src_x) } else { (src_x, src_y) };
                let src_x = (src_x + offset_x) % self.width;
                let src_y = (src_y + offset_y) % self.height;

                let src_idx = (src_y * self.width + src_x) as usize;
                let dst_idx = (y * self.width + x) as usize;

                let (mut dx, mut dy) = self.offsets[src_idx];
                if flip_x { dx = -dx; }
                if flip_y { dy = -dy; }
                if transpose { std::mem::swap(&mut dx, &mut dy); }

                new_offsets[dst_idx] = (dx, dy);
            }
        }

        self.offsets = new_offsets;
    }
}

/// Configuration for reuse texture generation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShuffleConfig {
    /// Target standard deviation in pixels.
    pub sigma: f32,
    /// Texture width.
    pub width: u32,
    /// Texture height.
    pub height: u32,
}

/// A set of reuse textures for multiple spatial neighbors.
///
/// To avoid correlation artifacts, each neighbor uses a different-sized
/// texture (e.g., 254×254, 230×230, 210×210).
pub struct ReuseTextureSet {
    /// The reuse textures, one per neighbor.
    pub textures: Vec<ReuseTexture>,
}

impl ReuseTextureSet {
    /// Generates a set of reuse textures with different sizes.
    ///
    /// Uses the heuristic from the paper: minimize near-periods within
    /// 3840 pixels by choosing sizes that don't have close multiples.
    pub fn generate<R: Rng>(neighbor_count: usize, base_size: u32, sigma: f32, rng: &mut R) -> Self {
        // Heuristic sizes from the paper: 254, 230, 210 for 3 neighbors
        let sizes = match neighbor_count {
            1 => vec![base_size - 2],
            2 => vec![base_size - 2, base_size - 26],
            3 => vec![base_size - 2, base_size - 26, base_size - 46],
            _ => (0..neighbor_count).map(|i| base_size - 2 - (i as u32 * 20)).collect(),
        };

        let textures = sizes
            .into_iter()
            .map(|size| ReuseTexture::generate(size, size, sigma, rng))
            .collect();

        Self { textures }
    }

    /// Randomizes all textures for the current frame.
    pub fn randomize_all<R: Rng>(&mut self, rng: &mut R) {
        for tex in &mut self.textures {
            tex.randomize(rng);
        }
    }
}

/// Shuffles 2×2 blocks within the texture.
fn shuffle_2x2_blocks<R: Rng>(
    link_indices: &mut [u32],
    width: u32,
    height: u32,
    diagonal_offset: u32,
    rng: &mut R,
) {
    let block_w = width / 2;
    let block_h = height / 2;

    for by in 0..block_h {
        for bx in 0..block_w {
            let base_x = bx * 2 + diagonal_offset;
            let base_y = by * 2 + diagonal_offset;

            // Wrap around
            let x0 = base_x % width;
            let y0 = base_y % height;
            let x1 = (base_x + 1) % width;
            let y1 = (base_y + 1) % height;

            let idx00 = (y0 * width + x0) as usize;
            let idx01 = (y0 * width + x1) as usize;
            let idx10 = (y1 * width + x0) as usize;
            let idx11 = (y1 * width + x1) as usize;

            // Random permutation of 4 elements
            let perm = random_permutation_4(rng);
            let vals = [link_indices[idx00], link_indices[idx01], link_indices[idx10], link_indices[idx11]];

            link_indices[idx00] = vals[perm[0]];
            link_indices[idx01] = vals[perm[1]];
            link_indices[idx10] = vals[perm[2]];
            link_indices[idx11] = vals[perm[3]];
        }
    }
}

/// Generates a random permutation of [0, 1, 2, 3].
fn random_permutation_4<R: Rng>(rng: &mut R) -> [usize; 4] {
    let mut arr = [0, 1, 2, 3];
    for i in (1..4).rev() {
        let j = rng.gen_range(0..=i);
        arr.swap(i, j);
    }
    arr
}

/// Finds another pixel with the same link index.
fn find_other_pixel(link_indices: &[u32], link: u32, exclude: usize) -> Option<usize> {
    link_indices.iter().enumerate()
        .find(|&(i, l)| i != exclude && *l == link)
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    #[test]
    fn test_reuse_texture_generation() {
        let mut rng = StdRng::seed_from_u64(42);
        let tex = ReuseTexture::generate(16, 16, 1.0, &mut rng);
        assert_eq!(tex.width, 16);
        assert_eq!(tex.height, 16);

        // Verify reciprocity
        for y in 0..16 {
            for x in 0..16 {
                let coord = PixelCoord::new(x, y);
                let neighbor = tex.get_neighbor(coord);
                let back = tex.get_neighbor(neighbor);
                assert_eq!(back, coord, "Reciprocity violated at ({}, {})", x, y);
            }
        }
    }

    #[test]
    fn test_reuse_texture_randomize() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut tex = ReuseTexture::generate(16, 16, 1.0, &mut rng);
        let original = tex.clone();
        tex.randomize(&mut rng);

        // Verify reciprocity still holds after randomization
        for y in 0..16 {
            for x in 0..16 {
                let coord = PixelCoord::new(x, y);
                let neighbor = tex.get_neighbor(coord);
                let back = tex.get_neighbor(neighbor);
                assert_eq!(back, coord);
            }
        }

        // Should be different from original (with high probability)
        assert_ne!(tex.offsets, original.offsets);
    }
}
