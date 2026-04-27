//! AI and A-Life systems for the Cuii3D engine.

pub mod reward;
pub mod traits;
pub mod cellular_automata;
pub mod behavior_tree;
pub mod decision_tree;
pub mod lattice;
pub mod locomotion;
pub mod nca;
pub mod nca_cells;
pub mod alive_system;
pub mod research;
pub mod combat; pub mod wildlife;
pub mod interaction;
pub mod lattice_ai;
pub mod lattice_defaults;
pub mod reinforcement;
pub mod utility;

pub use traits::*;
pub use decision_tree::*;
pub use lattice::*;
pub use nca::*;
