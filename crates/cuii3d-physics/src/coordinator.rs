//! Coordination of multiple physics-related simulation systems.

use crate::traits::Stepper;

/// Coordinates multiple simulation systems (e.g., rigid body physics, combustion)
/// to ensure deterministic execution order.
pub struct PhysicsCoordinator {
    /// Ordered list of simulation systems to step.
    steppers: Vec<Box<dyn Stepper>>,
}

impl PhysicsCoordinator {
    /// Creates a new PhysicsCoordinator.
    pub fn new() -> Self {
        Self {
            steppers: Vec::new(),
        }
    }

    /// Adds a simulation system to the coordinator.
    /// Systems are executed in the order they are added.
    pub fn add_stepper(&mut self, stepper: Box<dyn Stepper>) {
        self.steppers.push(stepper);
    }

    /// Advances all registered simulation systems by the given time step.
    pub fn step(&mut self, dt: f32) {
        for stepper in &mut self.steppers {
            stepper.step(dt);
        }
    }
}

impl Default for PhysicsCoordinator {
    fn default() -> Self {
        Self::new()
    }
}
