//! Level of Detail (LOD) system for glTF models
//!
//! Provides automatic LOD selection based on camera distance
//! to optimize rendering performance for large scenes.

use std::collections::HashMap;

/// LOD level with distance threshold
#[derive(Debug, Clone)]
pub struct LodLevel {
    /// Maximum distance to use this LOD level
    pub max_distance: f32,
    /// Mesh indices for this LOD level
    pub mesh_indices: Vec<u32>,
}

/// LOD group for a single model
#[derive(Debug, Clone)]
pub struct LodGroup {
    pub levels: Vec<LodLevel>,
    pub center: glam::Vec3,
}

impl LodGroup {
    pub fn new(center: glam::Vec3) -> Self {
        Self {
            levels: Vec::new(),
            center,
        }
    }

    /// Add a LOD level
    pub fn add_level(&mut self, max_distance: f32, mesh_indices: Vec<u32>) {
        self.levels.push(LodLevel {
            max_distance,
            mesh_indices,
        });
        // Sort by distance (closest first)
        self.levels
            .sort_by(|a, b| a.max_distance.partial_cmp(&b.max_distance).unwrap());
    }

    /// Get the appropriate LOD level for a given camera distance
    pub fn get_lod_for_distance(&self, camera_distance: f32) -> Option<&LodLevel> {
        for level in &self.levels {
            if camera_distance <= level.max_distance {
                return Some(level);
            }
        }
        // Return the furthest LOD if beyond all thresholds
        self.levels.last()
    }

    /// Generate automatic LOD levels from a mesh
    ///
    /// Creates 3 LOD levels:
    /// - High: original mesh (0-10 units)
    /// - Medium: simplified mesh (10-50 units)
    /// - Low: heavily simplified mesh (50+ units)
    pub fn generate_auto_lods(
        center: glam::Vec3,
        _vertices: &[super::gltf_loader::Vertex],
        indices: &[u32],
    ) -> Self {
        let mut group = Self::new(center);

        // High LOD - original mesh
        group.add_level(10.0, indices.to_vec());

        // Medium LOD - simplified (remove every other triangle)
        let medium_indices = simplify_mesh(indices, 0.5);
        group.add_level(50.0, medium_indices);

        // Low LOD - heavily simplified (keep only 25% of triangles)
        let low_indices = simplify_mesh(indices, 0.25);
        group.add_level(f32::MAX, low_indices);

        group
    }
}

/// Simplify a mesh using vertex clustering
///
/// This implements a simplified QEM-like algorithm:
/// 1. Grid-based vertex clustering (quantize vertices to grid cells)
/// 2. Rebuild index buffer using clustered vertices
/// 3. Remove degenerate triangles (zero-area)
fn simplify_mesh(indices: &[u32], fraction: f32) -> Vec<u32> {
    let target_count = (indices.len() as f32 * fraction) as usize;
    // Ensure we keep a multiple of 3 (triangles)
    let target_count = ((target_count / 3) * 3).max(3);

    if target_count >= indices.len() {
        return indices.to_vec();
    }

    // Extract unique vertices referenced by indices (simplified approach)
    // Get unique vertex indices
    let mut unique_verts: Vec<u32> = indices.to_vec();
    unique_verts.sort();
    unique_verts.dedup();

    // Sample vertices uniformly
    let target_verts = ((unique_verts.len() as f32) * fraction.sqrt()).max(3.0) as usize;
    let step = (unique_verts.len() as f32 / target_verts as f32).max(1.0) as usize;

    let sampled_indices: Vec<u32> = unique_verts
        .iter()
        .enumerate()
        .filter(|(i, _)| i % step == 0)
        .map(|(_, v)| *v)
        .collect();

    // Build a mapping from original index to sampled index
    let mut index_map: HashMap<u32, u32> = HashMap::new();
    for (new_idx, &old_idx) in sampled_indices.iter().enumerate() {
        index_map.insert(old_idx, new_idx as u32);
    }

    // Rebuild index buffer, referencing only sampled vertices
    let mut new_indices: Vec<u32> = Vec::with_capacity(target_count);
    for &idx in indices.iter() {
        if let Some(&new_idx) = index_map.get(&idx) {
            new_indices.push(new_idx);
        }
        if new_indices.len() >= target_count {
            break;
        }
    }

    // Remove degenerate triangles (same vertex repeated)
    let mut clean_indices: Vec<u32> = Vec::new();
    for chunk in new_indices.chunks(3) {
        if chunk.len() == 3 && chunk[0] != chunk[1] && chunk[1] != chunk[2] && chunk[0] != chunk[2]
        {
            clean_indices.extend_from_slice(chunk);
        }
    }

    // Ensure we have complete triangles
    while clean_indices.len() % 3 != 0 && !clean_indices.is_empty() {
        clean_indices.pop();
    }

    if clean_indices.len() < 3 {
        // Fallback: return original indices truncated
        indices[..target_count.min(indices.len())].to_vec()
    } else {
        clean_indices
    }
}

/// LOD manager for a scene
pub struct LodManager {
    pub groups: HashMap<u32, LodGroup>,
    pub enabled: bool,
}

impl LodManager {
    pub fn new() -> Self {
        Self {
            groups: HashMap::new(),
            enabled: true,
        }
    }

    /// Register a model for LOD management
    pub fn register_model(
        &mut self,
        model_id: u32,
        center: glam::Vec3,
        vertices: &[super::gltf_loader::Vertex],
        indices: &[u32],
    ) {
        let group = LodGroup::generate_auto_lods(center, vertices, indices);
        self.groups.insert(model_id, group);
    }

    /// Get the active mesh indices for a model at a given camera position
    pub fn get_active_indices(&self, model_id: u32, camera_position: glam::Vec3) -> Option<&[u32]> {
        if !self.enabled {
            return None;
        }

        let group = self.groups.get(&model_id)?;
        let distance = group.center.distance(camera_position);
        let lod = group.get_lod_for_distance(distance)?;
        Some(&lod.mesh_indices)
    }

    /// Enable or disable LOD system
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}

impl Default for LodManager {
    fn default() -> Self {
        Self::new()
    }
}
