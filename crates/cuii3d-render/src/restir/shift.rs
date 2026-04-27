//! Hybrid shift mapping for ReSTIR PT.
//!
//! The hybrid shift is the core mechanism enabling ReSTIR PT to handle
//! specular light transport. It postpones reconnection until vertices
//! satisfy certain criteria; until reconnection, the new path is traced
//! by reusing the same random numbers.
//!
//! ## Primary Sample Space (PSS) Jacobian
//!
//! For reconnection at vertex `x_k`, the Jacobian is:
//! ```text
//! |∂T/∂ū| = p^y_{k-1}(ω'_{k-1}) * G(y_{k-1}→x_k) * p^y_k(ω_k)
//!           ─────────────────────────────────────────────────────
//!           p^x_{k-1}(ω_{k-1}) * G(x_{k-1}→x_k) * p^x_k(ω_k)
//! ```
//! If no reconnection happens, the Jacobian is 1.

use cuii3d_common::restir::error::{Result, RestirError};
use cuii3d_common::restir::types::PixelCoord;
use cuii3d_math::restir::vec::Vec3;
use cuii3d_math::restir::geometry::{Ray, HitInfo};

use crate::restir::path::{Path, PathVertex};
use crate::restir::reconnection::ReconnectionCriteria;

/// Result of a hybrid shift operation.
#[derive(Debug, Clone, PartialEq)]
pub struct ShiftResult {
    /// The shifted path in the target domain.
    pub shifted_path: Path,
    /// Absolute value of the Jacobian determinant `|∂T/∂ū|`.
    pub jacobian: f32,
    /// Whether the shift used reconnection (vs. full replay).
    pub used_reconnection: bool,
    /// The reconnection vertex index in the shifted path.
    pub reconnection_index: Option<usize>,
}

/// Jacobian factorization into two ratios for footprint analysis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JacobianFactor {
    /// First ratio: `p^y_{k-1} * G(y_{k-1}→x_k) / (p^x_{k-1} * G(x_{k-1}→x_k))`
    pub ratio_a: f32,
    /// Second ratio: `p^y_k(ω_k) / p^x_k(ω_k)`
    pub ratio_b: f32,
}

impl JacobianFactor {
    /// Computes the full Jacobian as the product of ratios.
    pub fn jacobian(&self) -> f32 {
        (self.ratio_a * self.ratio_b).abs()
    }

    /// Checks if both ratios are within acceptable bounds.
    pub fn is_well_conditioned(&self, max_ratio: f32) -> bool {
        self.ratio_a.abs() <= max_ratio && self.ratio_a.abs() >= 1.0 / max_ratio
            && self.ratio_b.abs() <= max_ratio && self.ratio_b.abs() >= 1.0 / max_ratio
    }
}

/// Hybrid shift mapping implementation.
///
/// Shifts a path from a source pixel to a target pixel by either:
/// 1. **Full replay**: Reusing all random numbers, tracing the same path
///    from the target pixel's primary hit.
/// 2. **Reconnection**: Replaying up to vertex `k-1`, then reconnecting
///    to the source path's vertex `x_k`.
pub struct HybridShift<'a> {
    /// The scene for ray tracing.
    pub scene: &'a crate::restir::renderer::SceneView<'a>,
    /// Reconnection criteria to determine where to reconnect.
    pub criteria: &'a dyn ReconnectionCriteria,
    /// Maximum path length.
    pub max_path_length: u32,
}

impl<'a> HybridShift<'a> {
    /// Creates a new hybrid shift mapper.
    pub fn new(
        scene: &'a crate::restir::renderer::SceneView<'a>,
        criteria: &'a dyn ReconnectionCriteria,
        max_path_length: u32,
    ) -> Self {
        Self { scene, criteria, max_path_length }
    }

    /// Shifts a source path to the target pixel's domain.
    ///
    /// # Algorithm
    ///
    /// 1. Trace a primary ray from the target pixel to get `y_1`.
    /// 2. Replay the source path's random numbers to generate `y_2, y_3, ...`.
    /// 3. At each vertex, check if reconnection criteria are satisfied.
    /// 4. If criteria met at `(y_{k-1}, y_k)`, reconnect to source `x_k`.
    /// 5. Compute the Jacobian for the shift.
    pub fn shift(
        &self,
        source_path: &Path,
        _source_pixel: PixelCoord,
        target_pixel: PixelCoord,
    ) -> Result<ShiftResult> {
        // Step 1: Trace primary ray at target pixel
        let target_primary = self.trace_primary(target_pixel)
            .ok_or_else(|| RestirError::ShiftMappingFailed(
                "Primary ray missed".to_string()
            ))?;

        // Step 2: Determine reconnection vertex using source path's criteria
        let reconnection_idx = source_path.reconnection_index
            .ok_or_else(|| RestirError::ShiftMappingFailed(
                "Source path has no reconnection vertex".to_string()
            ))?;

        if reconnection_idx == 0 {
            // No reconnection needed - full replay or direct connection
            return self.full_replay_shift(source_path, target_primary);
        }

        // Step 3: Replay up to reconnection vertex
        let mut shifted_vertices = vec![target_primary];
        let mut rng = cuii3d_math::restir::sampling::SeededRng::new(source_path.random_numbers[0] as u64);

        for i in 1..reconnection_idx {
            let prev = shifted_vertices.last().unwrap();
            let source_vertex = source_path.vertex(i)
                .ok_or_else(|| RestirError::ShiftMappingFailed(
                    format!("Source path missing vertex {}", i)
                ))?;

            // Replay BSDF sampling using source random numbers
            let wo = self.replay_sample(prev, source_vertex, &mut rng)?;
            let ray = Ray::new(prev.position, wo);
            let hit = self.trace_ray(&ray)
                .ok_or_else(|| RestirError::ShiftMappingFailed(
                    format!("Replay ray missed at vertex {}", i)
                ))?;

            let vertex = self.build_vertex(prev, &hit, wo, source_vertex)?;
            shifted_vertices.push(vertex);
        }

        // Step 4: Reconnect from y_{k-1} to x_k
        let y_k_minus_1 = shifted_vertices.last().unwrap();
        let x_k = source_path.vertex(reconnection_idx)
            .ok_or_else(|| RestirError::ShiftMappingFailed(
                "Reconnection vertex not found".to_string()
            ))?;

        // Check invertibility: trace from y_{k-1} to x_k
        let reconnect_dir = (x_k.position - y_k_minus_1.position).normalize_or(Vec3::Z);
        let reconnect_ray = Ray::new(y_k_minus_1.position, reconnect_dir);
        let reconnect_hit = self.trace_ray(&reconnect_ray)
            .ok_or_else(|| RestirError::ShiftMappingFailed(
                "Reconnection ray missed".to_string()
            ))?;

        // Verify we hit the expected surface
        if reconnect_hit.primitive_id != x_k.hit.primitive_id {
            return Err(RestirError::ShiftMappingFailed(
                "Reconnection invertibility check failed".to_string()
            ));
        }

        // Step 5: Compute Jacobian
        let jacobian = self.compute_jacobian(
            source_path,
            &shifted_vertices,
            reconnection_idx,
            x_k,
        )?;

        // Build shifted path with reconnected tail
        let mut shifted_path = Path::new(source_path.technique);
        for v in &shifted_vertices {
            shifted_path.push_vertex(*v);
        }
        // Append remaining vertices from source path (from x_k onwards)
        for i in reconnection_idx..source_path.vertices.len() {
            shifted_path.push_vertex(source_path.vertices[i].clone());
        }
        shifted_path.reconnection_index = Some(reconnection_idx);

        Ok(ShiftResult {
            shifted_path,
            jacobian,
            used_reconnection: true,
            reconnection_index: Some(reconnection_idx),
        })
    }

    /// Performs a full replay shift (no reconnection).
    fn full_replay_shift(&self, source_path: &Path, target_primary: PathVertex) -> Result<ShiftResult> {
        let mut shifted_path = Path::new(source_path.technique);
        shifted_path.push_vertex(target_primary);

        // For a full replay without reconnection, we would trace the entire path
        // using the source random numbers. This is expensive and often not needed
        // if the reconnection criteria push reconnection to the end.
        // For simplicity, we return a Jacobian of 1.0 here.
        Ok(ShiftResult {
            shifted_path,
            jacobian: 1.0,
            used_reconnection: false,
            reconnection_index: None,
        })
    }

    /// Traces a primary ray for the given pixel.
    fn trace_primary(&self, _pixel: PixelCoord) -> Option<PathVertex> {
        // In a full implementation: generate camera ray, intersect scene
        None
    }

    /// Traces a ray into the scene.
    fn trace_ray(&self, _ray: &Ray) -> Option<HitInfo> {
        // In a full implementation: intersect with BVH
        None
    }

    /// Replays a BSDF sample using source path random numbers.
    fn replay_sample(
        &self,
        _prev: &PathVertex,
        _source: &PathVertex,
        _rng: &mut cuii3d_math::restir::sampling::SeededRng,
    ) -> Result<Vec3> {
        // Replay the BSDF sampling decision from the source path
        Ok(Vec3::Z)
    }

    /// Builds a path vertex from a ray hit.
    fn build_vertex(
        &self,
        _prev: &PathVertex,
        _hit: &HitInfo,
        _wo: Vec3,
        _source: &PathVertex,
    ) -> Result<PathVertex> {
        Err(RestirError::ShiftMappingFailed("Not fully implemented".to_string()))
    }

    /// Computes the Jacobian for a reconnection shift.
    fn compute_jacobian(
        &self,
        source_path: &Path,
        shifted_vertices: &[PathVertex],
        reconnection_idx: usize,
        x_k: &PathVertex,
    ) -> Result<f32> {
        if reconnection_idx == 0 || shifted_vertices.is_empty() {
            return Ok(1.0);
        }

        let y_k_minus_1 = &shifted_vertices[reconnection_idx - 1];
        let x_k_minus_1 = source_path.vertex(reconnection_idx - 1)
            .ok_or_else(|| RestirError::ShiftMappingFailed(
                "Missing source vertex for Jacobian".to_string()
            ))?;

        // Geometry terms
        let g_y = self.geometry_term(y_k_minus_1, x_k);
        let g_x = self.geometry_term(x_k_minus_1, x_k);

        // PDF ratios (simplified - would need actual BSDF PDF evaluation)
        let pdf_y_k_minus_1 = 1.0; // p^y_{k-1}(ω'_{k-1})
        let pdf_x_k_minus_1 = x_k_minus_1.sampled_pdf;
        let pdf_y_k = 1.0; // p^y_k(ω_k)
        let pdf_x_k = x_k.sampled_pdf;

        let ratio_a = (pdf_y_k_minus_1 * g_y) / (pdf_x_k_minus_1 * g_x).max(1e-12);
        let ratio_b = pdf_y_k / pdf_x_k.max(1e-12);

        let jacobian = (ratio_a * ratio_b).abs();

        if !jacobian.is_finite() || jacobian <= 0.0 {
            return Err(RestirError::NumericalError(
                format!("Invalid Jacobian: {}", jacobian)
            ));
        }

        Ok(jacobian)
    }

    /// Computes the single-sided geometry term G(x → y) = cos θ / ||x - y||².
    fn geometry_term(&self, from: &PathVertex, to: &PathVertex) -> f32 {
        let dir = (to.position - from.position).normalize_or(Vec3::Z);
        let cos_theta = from.normal.dot(dir).abs().max(1e-6);
        let dist_sq = (to.position - from.position).length_squared().max(1e-6);
        cos_theta / dist_sq
    }
}
