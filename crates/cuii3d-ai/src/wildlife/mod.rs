//! Wildlife behavior and interaction logic.

pub mod ai;
pub mod birds;
pub mod defaults;
pub mod insects;
pub mod interaction;
pub mod predation;
pub mod service;

pub use ai::*;
pub use birds::*;
pub use insects::*;
pub use interaction::*;
pub use predation::*;
pub use defaults::*;
