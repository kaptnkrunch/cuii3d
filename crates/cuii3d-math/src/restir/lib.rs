//! # ReSTIR Math (Layer 1)
//!
//! Mathematical foundations for ReSTIR path tracing: linear algebra,
//! geometry, probability distributions, BSDF models, and sampling routines.
//!
//! ## Dependency
//!
//! Depends only on `restir-common` (Layer 0).

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod vec;
pub mod geometry;
pub mod sampling;
pub mod pdf;
pub mod bsdf;
pub mod footprint;
pub mod transform;

pub use vec::{Vec2, Vec3, Vec4, Mat3, Mat4};
pub use geometry::{Ray, Aabb, HitInfo, Triangle, Sphere};
pub use sampling::{sample_disk, sample_hemisphere_cosine, sample_hemisphere_uniform, sample_sphere_uniform};
pub use pdf::{Pdf, PdfValue, SolidAnglePdf, AreaPdf, DirectionalPdf};
pub use bsdf::{BsdfLobe, BsdfSample, MicrofacetBsdf, LambertianBsdf};
pub use footprint::RayFootprint;
pub use transform::Transform;
