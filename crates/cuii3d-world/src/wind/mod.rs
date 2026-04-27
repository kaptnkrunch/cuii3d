//! Wind System — Dynamic wind simulation for foliage and atmospheric effects.

pub mod deformation;
pub mod system;

pub use deformation::WindDeformation;
pub use system::{WindConfig, WindGust, WindSystem};
