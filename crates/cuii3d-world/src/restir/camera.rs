//! Camera model for primary ray generation.

use cuii3d_math::restir::vec::{Vec3, Mat4};
use cuii3d_math::restir::geometry::Ray;
use cuii3d_math::restir::transform::Transform;

/// Perspective camera settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraSettings {
    /// Vertical field of view in radians.
    pub fov_y: f32,
    /// Near clip plane.
    pub near: f32,
    /// Far clip plane.
    pub far: f32,
    /// Image width in pixels.
    pub image_width: u32,
    /// Image height in pixels.
    pub image_height: u32,
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            fov_y: 60.0_f32.to_radians(),
            near: 0.01,
            far: 1000.0,
            image_width: 1920,
            image_height: 1080,
        }
    }
}

/// A camera in the scene.
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    /// Camera transform (world-to-camera).
    pub transform: Transform,
    /// Camera settings.
    pub settings: CameraSettings,
    /// Precomputed projection matrix.
    pub projection: Mat4,
}

impl Camera {
    /// Creates a new camera from transform and settings.
    pub fn new(transform: Transform, settings: CameraSettings) -> Self {
        let projection = Self::perspective_matrix(&settings);
        Self { transform, settings, projection }
    }

    /// Generates a primary ray for a pixel coordinate.
    ///
    /// # Arguments
    ///
    /// * `pixel` - Pixel coordinate `(x, y)` with `(0,0)` at top-left.
    /// * `u` - Subpixel jitter in X (`[0,1)`).
    /// * `v` - Subpixel jitter in Y (`[0,1)`).
    pub fn generate_ray(&self, pixel: (u32, u32), u: f32, v: f32) -> Ray {
        let (x, y) = pixel;
        let w = self.settings.image_width as f32;
        let h = self.settings.image_height as f32;

        // NDC space: [-1, 1]
        let ndc_x = ((x as f32 + u) / w) * 2.0 - 1.0;
        let ndc_y = 1.0 - ((y as f32 + v) / h) * 2.0; // Flip Y

        let aspect = w / h;
        let tan_fov = (self.settings.fov_y * 0.5).tan();

        // Camera space direction
        let dir_cs = Vec3::new(
            ndc_x * aspect * tan_fov,
            ndc_y * tan_fov,
            -1.0,
        ).normalize_or(Vec3::NEG_Z);

        // Transform to world space
        let origin = self.transform.transform_point(Vec3::ZERO);
        let dir = self.transform.transform_vector(dir_cs).normalize_or(Vec3::Z);

        Ray::new(origin, dir)
    }

    /// Computes the perspective projection matrix.
    fn perspective_matrix(settings: &CameraSettings) -> Mat4 {
        let f = 1.0 / (settings.fov_y * 0.5).tan();
        let nf = 1.0 / (settings.near - settings.far);
        let aspect = settings.image_width as f32 / settings.image_height as f32;

        Mat4::from_cols_array(&[
            f / aspect, 0.0, 0.0, 0.0,
            0.0, f, 0.0, 0.0,
            0.0, 0.0, (settings.far + settings.near) * nf, 2.0 * settings.far * settings.near * nf,
            0.0, 0.0, -1.0, 0.0,
        ])
    }
}
