use cuii3d_common::combustion_types::{CombustionInterface, CombustionSolverFactory};
use super::CombustionSolver;

pub struct PhysicsCombustionFactory;

impl CombustionSolverFactory for PhysicsCombustionFactory {
    fn create_solver(&self, grid_size: [usize; 3], cell_size: f32) -> Box<dyn CombustionInterface> {
        Box::new(CombustionSolver::new(grid_size, cell_size))
    }
}
