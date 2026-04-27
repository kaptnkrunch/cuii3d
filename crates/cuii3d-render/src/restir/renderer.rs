//! Main ReSTIR PT Enhanced renderer.
//!
//! This module ties together all algorithmic contributions:
//! - Initial candidate generation and RIS
//! - Temporal reuse with disocclusion handling
//! - Paired spatial reuse with reciprocal neighbor selection
//! - Footprint-based reconnection criteria
//! - Duplication maps for correlation reduction
//! - Unified DI/GI resampling
//! - Color noise and disocclusion optimizations

use cuii3d_common::restir::error::{Result, RestirError};
use cuii3d_common::restir::types::FrameIndex;
use cuii3d_common::restir::types::PixelCoord;
use cuii3d_math::restir::vec::Vec3;
use cuii3d_world::restir::scene::Scene;
use cuii3d_world::restir::camera::Camera;
use cuii3d_world::restir::gbuffer::GBuffer;
use crate::restir::reservoir::{ReservoirGrid, PathReservoir};
use crate::restir::reconnection::FootprintBasedCriteria;
use crate::restir::reuse_texture::ReuseTextureSet;
use crate::restir::duplication_map::DuplicationTracker;
use crate::restir::temporal::{TemporalReuse, TemporalReuseParams};
use crate::restir::spatial::{SpatialReuse, SpatialReuseParams};
use crate::restir::unified::UnifiedReuse;
use crate::restir::color_noise::{ColorNoiseReducer, ColorNoiseConfig};
use crate::restir::disocclusion::{DisocclusionHandler, DisocclusionConfig};
use crate::restir::pipeline::{RenderPipeline, PipelineStage};
use rand::SeedableRng;

/// Parameters controlling the renderer.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderParams {
    /// Image width.
    pub width: u32,
    /// Image height.
    pub height: u32,
    /// Maximum path length (bounces).
    pub max_path_length: u32,
    /// Number of initial candidates per pixel.
    pub initial_candidates: usize,
    /// Temporal reuse parameters.
    pub temporal_params: TemporalReuseParams,
    /// Spatial reuse parameters.
    pub spatial_params: SpatialReuseParams,
    /// Color noise reduction config.
    pub color_noise_config: ColorNoiseConfig,
    /// Disocclusion handling config.
    pub disocclusion_config: DisocclusionConfig,
    /// Target standard deviation for reuse textures.
    pub reuse_texture_sigma: f32,
}

impl Default for RenderParams {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            max_path_length: 4,
            initial_candidates: 4,
            temporal_params: TemporalReuseParams::default(),
            spatial_params: SpatialReuseParams::default(),
            color_noise_config: ColorNoiseConfig::default(),
            disocclusion_config: DisocclusionConfig::default(),
            reuse_texture_sigma: 8.0,
        }
    }
}

/// Output of a render frame.
#[derive(Debug, Clone)]
pub struct RenderOutput {
    /// Final color buffer (RGB).
    pub color: Vec<Vec3>,
    /// G-Buffer for the frame.
    pub gbuffer: GBuffer,
    /// Reservoir grid for temporal reuse in next frame.
    pub reservoirs: ReservoirGrid,
}

/// A view into the scene for ray tracing operations.
///
/// This is passed to shift mapping and path tracing routines.
pub struct SceneView<'a> {
    /// The scene geometry and lights.
    pub scene: &'a Scene,
    /// The camera.
    pub camera: &'a Camera,
}

/// The main ReSTIR PT Enhanced renderer.
///
/// Owns all persistent state (reservoirs, G-Buffers, textures) and
/// orchestrates the rendering pipeline.
pub struct RestirRenderer {
    /// Render parameters.
    pub params: RenderParams,
    /// Current frame index.
    pub frame_index: FrameIndex,
    /// Current reservoir grid (ping).
    pub reservoirs_current: ReservoirGrid,
    /// Previous reservoir grid (pong).
    pub reservoirs_previous: ReservoirGrid,
    /// Current G-Buffer.
    pub gbuffer_current: GBuffer,
    /// Previous G-Buffer.
    pub gbuffer_previous: GBuffer,
    /// Reuse textures for paired spatial reuse.
    pub reuse_textures: ReuseTextureSet,
    /// Duplication tracker for correlation reduction.
    pub duplication_tracker: DuplicationTracker,
    /// Color noise reducer.
    pub color_noise: ColorNoiseReducer,
    /// Disocclusion handler.
    pub disocclusion: DisocclusionHandler,
    /// Unified DI/GI handler.
    pub unified: UnifiedReuse,
    /// Reconnection criteria.
    pub reconnection_criteria: FootprintBasedCriteria,
}

impl RestirRenderer {
    /// Creates a new renderer with the given parameters.
    pub fn new(params: RenderParams) -> Self {
        let width = params.width;
        let height = params.height;

        // Generate reuse textures
        let mut rng = rand::rngs::StdRng::seed_from_u64(42);
        let reuse_textures = ReuseTextureSet::generate(
            params.spatial_params.neighbor_count,
            width.min(height),
            params.reuse_texture_sigma,
            &mut rng,
        );

        Self {
            params: params.clone(),
            frame_index: 0,
            reservoirs_current: ReservoirGrid::new(width, height),
            reservoirs_previous: ReservoirGrid::new(width, height),
            gbuffer_current: GBuffer::new(width, height),
            gbuffer_previous: GBuffer::new(width, height),
            reuse_textures,
            duplication_tracker: DuplicationTracker::new(width, height),
            color_noise: ColorNoiseReducer::new(width, height, params.color_noise_config),
            disocclusion: DisocclusionHandler::new(width, height, params.disocclusion_config),
            unified: UnifiedReuse::new(),
            reconnection_criteria: FootprintBasedCriteria::default_params(),
        }
    }

    /// Renders a single frame.
    ///
    /// # Pipeline
    ///
    /// 1. **G-Buffer Pass**: Trace primary rays, store depth/normal/motion.
    /// 2. **Initial Sampling**: Generate candidate paths, perform RIS.
    /// 3. **Temporal Reuse**: Reproject and merge with previous frame.
    /// 4. **Spatial Reuse**: Paired reciprocal neighbor reuse.
    /// 5. **Shading**: Evaluate reservoirs to produce final colors.
    /// 6. **Swap Buffers**: Prepare for next frame.
    pub fn render_frame(&mut self, scene: &Scene, camera: &Camera) -> Result<RenderOutput> {
        // Update per-frame state
        self.duplication_tracker.begin_frame();
        self.reuse_textures.randomize_all(&mut rand::rngs::StdRng::seed_from_u64(self.frame_index as u64));

        // Detect disocclusions
        self.disocclusion.detect(&self.gbuffer_current, &self.gbuffer_previous);

        // Build pipeline
        let mut pipeline = RenderPipeline::new();
        pipeline.add_stage(PipelineStage::GBufferPass);
        pipeline.add_stage(PipelineStage::InitialSampling);
        pipeline.add_stage(PipelineStage::TemporalReuse);
        pipeline.add_stage(PipelineStage::SpatialReuse);
        pipeline.add_stage(PipelineStage::Shading);

        // Execute pipeline
        let _scene_view = SceneView { scene, camera };

        // Step 1: G-Buffer Pass
        self.gbuffer_pass(scene, camera)?;

        // Step 2: Initial Sampling (RIS)
        self.initial_sampling(scene, camera)?;

        // Step 3: Temporal Reuse
        self.temporal_reuse()?;

        // Step 4: Spatial Reuse (Paired)
        self.spatial_reuse()?;

        // Step 5: Shading
        let color = self.shading()?;

        // Step 6: Swap buffers for next frame
        self.swap_buffers();
        self.frame_index += 1;

        Ok(RenderOutput {
            color,
            gbuffer: self.gbuffer_current.clone(),
            reservoirs: self.reservoirs_current.clone(),
        })
    }

    /// G-Buffer pass: trace primary rays for all pixels.
    fn gbuffer_pass(&mut self, _scene: &Scene, camera: &Camera) -> Result<()> {
        self.gbuffer_current.clear();

        for y in 0..self.params.height {
            for x in 0..self.params.width {
                let coord = PixelCoord::new(x, y);
                let ray = camera.generate_ray((x, y), 0.5, 0.5);

                // In a full implementation: intersect scene, fill G-Buffer
                // For now, create a dummy entry
                let entry = cuii3d_world::restir::gbuffer::GBufferEntry::new(
                    ray.origin + ray.direction * 5.0,
                    Vec3::Z,
                    5.0,
                    0.5,
                    cuii3d_math::restir::vec::Vec2::ZERO,
                    0,
                );
                if let Some(e) = self.gbuffer_current.get_mut(coord) {
                    *e = entry;
                }
            }
        }

        Ok(())
    }

    /// Initial sampling: generate candidates and perform RIS.
    fn initial_sampling(&mut self, _scene: &Scene, _camera: &Camera) -> Result<()> {
        self.reservoirs_current.clear();

        for y in 0..self.params.height {
            for x in 0..self.params.width {
                let coord = PixelCoord::new(x, y);
                let reservoir = PathReservoir::empty();

                // Generate M initial candidates and perform streaming RIS
                for _ in 0..self.params.initial_candidates {
                    // In a full implementation:
                    // 1. Generate path using path tracer
                    // 2. Precompute reconnection vertex
                    // 3. Compute target PDF
                    // 4. Update reservoir
                }

                if let Some(r) = self.reservoirs_current.get_mut(coord) {
                    *r = reservoir;
                }
            }
        }

        Ok(())
    }

    /// Temporal reuse pass.
    fn temporal_reuse(&mut self) -> Result<()> {
        let prev_reservoirs: Vec<PathReservoir> = self.reservoirs_previous.reservoirs.clone();

        for y in 0..self.params.height {
            for x in 0..self.params.width {
                let coord = PixelCoord::new(x, y);
                let rng = 0.5; // Would use seeded RNG

                let temporal = TemporalReuse::new(
                    &prev_reservoirs,
                    &self.gbuffer_current,
                    &self.gbuffer_previous,
                    self.params.temporal_params,
                    self.params.width,
                    self.params.height,
                );

                if let Some(reservoir) = self.reservoirs_current.get_mut(coord) {
                    temporal.reuse(reservoir, coord, rng)?;
                }
            }
        }

        Ok(())
    }

    /// Spatial reuse pass (paired reciprocal).
    fn spatial_reuse(&mut self) -> Result<()> {
        let mut spatial = SpatialReuse::new(
            &mut self.reservoirs_current.reservoirs,
            &self.gbuffer_current,
            &self.reuse_textures,
            self.params.spatial_params,
            self.params.width,
            self.params.height,
        );

        spatial.reuse_all()?;
        Ok(())
    }

    /// Shading pass: evaluate reservoirs to produce final colors.
    fn shading(&self) -> Result<Vec<Vec3>> {
        let mut color = vec![Vec3::ZERO; (self.params.width * self.params.height) as usize];

        for y in 0..self.params.height {
            for x in 0..self.params.width {
                let coord = PixelCoord::new(x, y);
                let idx = coord.to_index(self.params.width);

                if let Some(reservoir) = self.reservoirs_current.get(coord) {
                    if let Some(sample) = reservoir.sample() {
                        // Compute unbiased estimate: f(Y) * W_Y
                        let weight = reservoir.reservoir.contribution_weight(sample.target_pdf);
                        let radiance = sample.reconnection_radiance * weight;
                        color[idx] = radiance;
                    }
                }
            }
        }

        Ok(color)
    }

    /// Swaps current/previous buffers for the next frame.
    fn swap_buffers(&mut self) {
        std::mem::swap(&mut self.reservoirs_current, &mut self.reservoirs_previous);
        std::mem::swap(&mut self.gbuffer_current, &mut self.gbuffer_previous);
        self.disocclusion.update_previous(&self.gbuffer_previous);
    }
}
