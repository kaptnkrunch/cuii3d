//! Render pipeline stage management.
//!
//! Provides a simple pipeline abstraction for organizing render passes
//! and tracking execution order.

/// A stage in the ReSTIR PT render pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PipelineStage {
    /// G-Buffer generation (primary rays).
    GBufferPass,
    /// Initial path sampling and RIS.
    InitialSampling,
    /// Temporal reuse with previous frame.
    TemporalReuse,
    /// Spatial reuse with neighboring pixels.
    SpatialReuse,
    /// Final shading and color accumulation.
    Shading,
    /// Post-processing (tone mapping, etc.).
    PostProcess,
}

/// A render pipeline is a sequence of stages.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderPipeline {
    /// Ordered list of stages.
    stages: Vec<PipelineStage>,
    /// Current execution index.
    current: usize,
}

impl RenderPipeline {
    /// Creates an empty pipeline.
    pub fn new() -> Self {
        Self {
            stages: Vec::new(),
            current: 0,
        }
    }

    /// Adds a stage to the pipeline.
    pub fn add_stage(&mut self, stage: PipelineStage) {
        self.stages.push(stage);
    }

    /// Returns the next stage to execute.
    pub fn next_stage(&mut self) -> Option<PipelineStage> {
        let stage = self.stages.get(self.current).copied();
        if stage.is_some() {
            self.current += 1;
        }
        stage
    }

    /// Resets the pipeline to the beginning.
    pub fn reset(&mut self) {
        self.current = 0;
    }

    /// Returns all stages.
    pub fn stages(&self) -> &[PipelineStage] {
        &self.stages
    }
}

impl Default for RenderPipeline {
    fn default() -> Self {
        Self::new()
    }
}
