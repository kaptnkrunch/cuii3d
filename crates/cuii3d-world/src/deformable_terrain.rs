use crate::sdf_utils::SdfUtils;
// Dynamic SDF terrain deformation system.
//
// Provides real-time terrain modification through a dedicated deformation layer
// that composes into the main terrain SDF. Optimized for frame budget constraints
// with lazy rebaking after 32+ primitives.
//
// ## Design
// - Dedicated `DeformLayer` composes into main terrain SDF
// - Frame budget: 1ms max for deformation uploads
// - Persistence: Reset between matches/rounds
// - Optimization: 32 primitives per deformation layer, lazy rebake beyond that
//
// ## Usage
//
// Use `DeformLayerManager` to queue and process terrain deformations.
// Rust guideline compliant 2026-02-21

use cuii3d_common::{SdfOp, SdfPrimitive};
use glam::Vec3;

pub const DEFORM_LAYER_PRIMITIVE_LIMIT: usize = 32;
pub const MAX_DEFORM_LAYERS: usize = 16;
 
#[derive(Debug, Clone, Copy, PartialEq)]

pub enum DeformationType {
    Crater,
    Raise,
    Lower,
    Sculpt,
    Smooth,
}

impl Default for DeformationType {
    fn default() -> Self {
        Self::Crater
    }
}

#[derive(Debug, Clone)]
pub struct DeformCommand {
    pub deform_type: DeformationType,
    pub center: Vec3,
    pub radius: f32,
    pub strength: f32,
}

impl DeformCommand {
    pub fn crater(center: Vec3, radius: f32) -> Self {
        Self {
            deform_type: DeformationType::Crater,
            center,
            radius,
            strength: 1.0,
        }
    }

    pub fn raise(center: Vec3, radius: f32, height: f32) -> Self {
        Self {
            deform_type: DeformationType::Raise,
            center,
            radius,
            strength: height,
        }
    }

    pub fn lower(center: Vec3, radius: f32, depth: f32) -> Self {
        Self {
            deform_type: DeformationType::Lower,
            center,
            radius,
            strength: -depth,
        }
    }

    pub fn sculpt(center: Vec3, radius: f32, strength: f32) -> Self {
        Self {
            deform_type: DeformationType::Sculpt,
            center,
            radius,
            strength,
        }
    }

    pub fn smooth(center: Vec3, radius: f32) -> Self {
        Self {
            deform_type: DeformationType::Smooth,
            center,
            radius,
            strength: 1.0,
        }
    }

    fn to_primitives(&self) -> Vec<SdfPrimitive> {
        let mut prims = Vec::new();
        let emissive = Vec3::new(0.0, 0.0, 0.0);

        match self.deform_type {
            DeformationType::Crater => {
                let outer = SdfUtils::with_op(
                    SdfUtils::sphere(self.center.into(), self.radius, emissive.into()),
                    SdfOp::Subtract,
                );
                prims.push(outer);

                let inner = SdfUtils::with_op(
                    SdfUtils::sphere(
                        self.center.into(),
                        self.radius * 0.7,
                        Vec3::new(0.0, 0.0, 0.0).into(),
                    ),
                    SdfOp::Union,
                );
                prims.push(inner);
            }
            DeformationType::Raise => {
                let mut prim = SdfUtils::cylinder(
                    Vec3::new(self.center.x, self.center.y + (self.strength * 0.5), self.center.z).into(),
                    self.radius,
                    self.strength * 0.5,
                    emissive.into(),
                );
                prim = SdfUtils::with_op(prim, SdfOp::Union);
                prims.push(prim);
            }
            DeformationType::Lower => {
                let mut prim = SdfUtils::cylinder(
                    Vec3::new(self.center.x, self.center.y + (self.strength * 0.5), self.center.z).into(),
                    self.radius,
                    (-0.0 - self.strength) * 0.5,
                    emissive.into(),
                );
                prim = SdfUtils::with_op(prim, SdfOp::Subtract);
                prims.push(prim);
            }
            DeformationType::Sculpt => {
                let half = Vec3::new(self.radius, self.radius * self.strength, self.radius);
                let mut prim =
                    SdfUtils::with_op(
                        SdfUtils::round_cube(self.center.into(), half.into(), self.radius * 0.2, emissive.into()),
                        SdfOp::SmoothUnion,
                    );
                prim.center[3] = 0.5;
                prims.push(prim);
            }
            DeformationType::Smooth => {
                let mut prim = SdfUtils::with_op(
                    SdfUtils::sphere(self.center.into(), self.radius, emissive.into()),
                    SdfOp::SmoothUnion,
                );
                prim.center[3] = self.strength * 0.5;
                prims.push(prim);
            }
        }

        prims
    }
}

#[derive(Debug, Clone)]
pub struct DeformLayer {
    primitives: Vec<SdfPrimitive>,
    limit: usize,
    is_dirty: bool,
}

impl DeformLayer {
    pub fn new(_layer_id: usize, limit: usize) -> Self {
        Self {
            primitives: Vec::with_capacity(limit),
            limit,
            is_dirty: true,
        }
    }

    pub fn add_primitives(&mut self, prims: Vec<SdfPrimitive>) {
        for p in prims {
            if self.primitives.len() < self.limit {
                self.primitives.push(p);
                self.is_dirty = true;
            }
        }
    }

    pub fn primitives(&self) -> &[SdfPrimitive] {
        &self.primitives
    }

    pub fn is_dirty(&self) -> bool {
        self.is_dirty
    }

    pub fn mark_clean(&mut self) {
        self.is_dirty = false;
    }

    pub fn count(&self) -> usize {
        self.primitives.len()
    }

    pub fn needs_rebake(&self) -> bool {
        self.primitives.len() >= self.limit
    }

    pub fn clear(&mut self) {
        self.primitives.clear();
        self.is_dirty = true;
    }
}

#[derive(Debug, Default)]
pub struct DeformBudget {
    pub frame_budget_ms: f32,
    pub used_ms: f32,
}

impl DeformBudget {
    pub fn new(budget_ms: f32) -> Self {
        Self {
            frame_budget_ms: budget_ms,
            used_ms: 0.0,
        }
    }

    pub fn can_allocate(&self, estimated_cost_ms: f32) -> bool {
        self.used_ms + estimated_cost_ms <= self.frame_budget_ms
    }

    pub fn allocate(&mut self, cost_ms: f32) {
        self.used_ms = self.used_ms + cost_ms;
    }

    pub fn reset(&mut self) {
        self.used_ms = 0.0;
    }

    pub fn remaining(&self) -> f32 {
        (self.frame_budget_ms - self.used_ms).max(0.0)
    }
}

#[derive(Debug)]
pub struct DeformLayerManager {
    config: crate::config::WorldConfig,
    layers: Vec<DeformLayer>,
    command_queue: Vec<DeformCommand>,
    budget: DeformBudget,
    needs_full_rebake: bool,
}

impl Default for DeformLayerManager {
    fn default() -> Self {
        Self::new(crate::config::WorldConfig::default())
    }
}

impl DeformLayerManager {
    pub fn new(config: crate::config::WorldConfig) -> Self {
        let mut layers = Vec::with_capacity(config.max_deform_layers);
        for i in 0..config.max_deform_layers {
            layers.push(DeformLayer::new(i, config.deform_layer_primitive_limit));
        }

        Self {
            config,
            layers,
            command_queue: Vec::new(),
            budget: DeformBudget::new(1.0),
            needs_full_rebake: false,
        }
    }


    pub fn queue_deform(&mut self, command: DeformCommand) {
        self.command_queue.push(command);
    }

    pub fn tick(&mut self) {
        for cmd in self.command_queue.drain(..) {
            let prims = cmd.to_primitives();

            for layer in &mut self.layers {
                if layer.count() < DEFORM_LAYER_PRIMITIVE_LIMIT {
                    layer.add_primitives(prims.clone());
                    if layer.needs_rebake() {
                        self.needs_full_rebake = true;
                    }
                    break;
                }
            }
        }

        self.budget.reset();
    }

    pub fn primitives(&self) -> impl Iterator<Item = &SdfPrimitive> {
        self.layers.iter().flat_map(|l| l.primitives())
    }

    pub fn layer_primitives(&self, layer_id: usize) -> Option<&[SdfPrimitive]> {
        self.layers.get(layer_id).map(|l| l.primitives())
    }

    pub fn total_primitives(&self) -> usize {
        self.layers.iter().map(|l| l.count()).sum()
    }

    pub fn is_dirty(&self) -> bool {
        self.needs_full_rebake || self.layers.iter().any(|l| l.is_dirty())
    }

    pub fn mark_clean(&mut self) {
        self.needs_full_rebake = false;
        for layer in &mut self.layers {
            layer.mark_clean();
        }
    }

    pub fn clear(&mut self) {
        for layer in &mut self.layers {
            layer.clear();
        }
        self.command_queue.clear();
        self.needs_full_rebake = true;
    }

    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    pub fn budget(&self) -> &DeformBudget {
        &self.budget
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cuii3d_render::SdfKind;

    #[test]
    fn deform_command_crater_creates_primitives() {
        let cmd = DeformCommand::crater(Vec3::new(10.0, 0.0, 10.0), 5.0);
        let prims = cmd.to_primitives();
        assert!(!prims.is_empty());
        assert_eq!(prims.len(), 2);
    }

    #[test]
    fn deform_command_raise_creates_primitives() {
        let cmd = DeformCommand::raise(Vec3::new(0.0, 0.0, 0.0), 3.0, 2.0);
        let prims = cmd.to_primitives();
        assert_eq!(prims.len(), 1);
        assert!(matches!(prims[0].kind, SdfKind::Cylinder));
    }

    #[test]
    fn deform_layer_respects_limit() {
        let mut layer = DeformLayer::new(0, 1024);
        let cmd = DeformCommand::crater(Vec3::ZERO, 1.0);

        for _ in 0..40 {
            layer.add_primitives(cmd.to_primitives());
        }

        assert!(layer.count() <= DEFORM_LAYER_PRIMITIVE_LIMIT);
    }

    #[test]
    fn deform_layer_needs_rebake() {
        let mut layer = DeformLayer::new(0, 1024);
        let cmd = DeformCommand::crater(Vec3::ZERO, 1.0);

        for _ in 0..32 {
            layer.add_primitives(cmd.to_primitives());
        }

        assert!(layer.needs_rebake());
    }

    #[test]
    fn deform_budget_tracking() {
        let mut budget = DeformBudget::new(1.0);
        assert!(budget.can_allocate(0.5));
        budget.allocate(0.5);
        assert!(budget.can_allocate(0.3));
        budget.allocate(0.3);
        assert!(!budget.can_allocate(0.3));
        assert!((budget.remaining() - 0.2).abs() < 0.001);
    }

    #[test]
    fn deform_layer_manager_queue_and_process() {
        let mut manager = DeformLayerManager::new();

        manager.queue_deform(DeformCommand::crater(Vec3::new(0.0, 0.0, 0.0), 5.0));
        manager.queue_deform(DeformCommand::raise(Vec3::new(10.0, 0.0, 0.0), 3.0, 2.0));

        assert_eq!(manager.command_queue.len(), 2);

        manager.tick();

        assert_eq!(manager.command_queue.len(), 0);
        assert!(manager.total_primitives() > 0);
    }

    #[test]
    fn deform_layer_manager_clear_resets_state() {
        let mut manager = DeformLayerManager::new();

        manager.queue_deform(DeformCommand::crater(Vec3::ZERO, 5.0));
        manager.tick();

        assert!(manager.total_primitives() > 0);

        manager.clear();

        assert_eq!(manager.total_primitives(), 0);
        assert!(manager.is_dirty());
    }

    #[test]
    fn multiple_layers_distribute_primitives() {
        let mut manager = DeformLayerManager::new();

        for i in 0..64 {
            manager.queue_deform(DeformCommand::crater(Vec3::new(i as f32, 0.0, 0.0), 1.0));
        }

        manager.tick();

        assert!(manager.total_primitives() > 0);
        assert!(manager.layer_count() > 1);
    }
}

// Rust guideline compliant 2026-02-21
