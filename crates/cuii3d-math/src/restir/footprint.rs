//! Ray footprint estimation for scene-independent reconnection criteria.
//!
//! Section 4 of the paper introduces dual ray footprint thresholds
//! that adapt to scene and materials, replacing fixed distance/roughness
//! thresholds.
//!
//! The intuition: a good shift mapping should have `|∂T/∂u| ≈ 1`.
//! The Jacobian can be factored into two ratios. The footprint
//! thresholds bound these ratios by considering the geometric
//! spread of rays at reconnection vertices.

use crate::restir::geometry::Ray;

/// Ray footprint representing the geometric spread of a ray bundle.
///
/// Used to determine if a reconnection vertex is suitable for
/// hybrid shift mapping without scene-specific tuning.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayFootprint {
    /// Footprint radius at the current vertex.
    pub radius: f32,
    /// Angular spread of the ray bundle (in radians).
    pub angle: f32,
    /// Distance from the previous vertex.
    pub distance: f32,
}

impl RayFootprint {
    /// Creates a new ray footprint.
    pub fn new(radius: f32, angle: f32, distance: f32) -> Self {
        Self { radius, angle, distance }
    }

    /// Propagates the footprint to the next vertex along a ray.
    ///
    /// The footprint grows with distance: `r' = r + d * tan(θ)`.
    pub fn propagate(&self, _ray: &Ray, t: f32) -> Self {
        let new_radius = self.radius + t * self.angle.tan().max(0.0);
        Self {
            radius: new_radius,
            angle: self.angle,
            distance: t,
        }
    }

    /// Computes the dual footprint threshold ratio.
    ///
    /// This corresponds to the first ratio in the Jacobian factorization:
    /// `p^y_{k-1}(ω'_{k-1}) * G(y_{k-1}→x_k) / (p^x_{k-1}(ω_{k-1}) * G(x_{k-1}→x_k))`
    ///
    /// We approximate this by comparing ray footprints at the reconnection
    /// candidate. If footprints are similar, the ratio is close to 1.
    pub fn dual_threshold(&self, other: &RayFootprint) -> f32 {
        let radius_ratio = (self.radius / other.radius.max(1e-6)).clamp(0.1, 10.0);
        let angle_ratio = (self.angle / other.angle.max(1e-6)).clamp(0.1, 10.0);
        // Combined heuristic: both ratios should be close to 1
        radius_ratio.max(angle_ratio)
    }

    /// Checks if this footprint satisfies the reconnection criteria
    /// with respect to a neighbor's footprint.
    ///
    /// # Arguments
    ///
    /// * `neighbor` - The neighbor pixel's footprint at the same path depth.
    /// * `max_ratio` - Maximum allowed ratio (typically 2.0-4.0).
    pub fn is_reconnectable(&self, neighbor: &RayFootprint, max_ratio: f32) -> bool {
        self.dual_threshold(neighbor) <= max_ratio
    }
}

/// Computes the initial ray footprint from camera ray differentials.
///
/// In a real implementation, this would come from ray differentials
/// or cone tracing. Here we provide a simplified version based on
/// pixel footprint and distance.
pub fn initial_footprint(pixel_size: f32, distance: f32, fov: f32) -> RayFootprint {
    let angle = fov * pixel_size;
    RayFootprint::new(pixel_size * distance, angle, distance)
}
