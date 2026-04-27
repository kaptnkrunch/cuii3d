//! Simulation logic for SDF scenes.
//!
//! This service handles the animation and temporal updates of SDF primitives,
//! coordinating between L1-Common types and L1-Math.

use cuii3d_render::traits::SdfSimulationService;
use cuii3d_common::sdf_types::SdfPrimitiveKind;
use cuii3d_math::sdf::MapSdfScene;
use cuii3d_math::sdf;

/// Service providing simulation updates for SDF scenes.
pub struct SdfService;

impl SdfSimulationService for SdfService {
    /// Updates the SDF scene for the current time step.
    fn tick(&self, scene: &mut MapSdfScene, time: f32) {
        for primitives_indices in scene.layers.values() {
            for &idx in primitives_indices {
                let prim = &mut scene.primitives[idx];
                if !prim.animated {
                    continue;
                }
                match prim.kind {
                    SdfPrimitiveKind::Torus { .. } => {
                        prim.params[0] *= sdf::calculate_torus_pulse(time);
                    }
                    SdfPrimitiveKind::Sphere { .. } => {
                        prim.material = sdf::calculate_sphere_material(time);
                    }
                    _ => {}
                }
            }
        }
    }
}
