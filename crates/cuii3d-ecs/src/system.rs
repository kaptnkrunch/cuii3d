//! System module - ECS system trait and implementations

use crate::world::World;

/// Trait for ECS systems
pub trait System {
    /// Run the system on the world
    fn run(&mut self, world: &mut World);
}

/// Simple function-based system wrapper
pub struct FnSystem<F: FnMut(&mut World)> {
    func: F,
}

impl<F: FnMut(&mut World)> FnSystem<F> {
    pub fn new(func: F) -> Self {
        FnSystem { func }
    }
}

impl<F: FnMut(&mut World)> System for FnSystem<F> {
    fn run(&mut self, world: &mut World) {
        (self.func)(world);
    }
}

/// Convenience function to create a system from a closure
pub fn system<F: FnMut(&mut World)>(func: F) -> FnSystem<F> {
    FnSystem::new(func)
}
