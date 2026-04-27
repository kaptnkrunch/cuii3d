//! Packed SDF (Signed Distance Field) evaluation logic.
//!
//! This module provides the orchestration logic to evaluate a scene of packed SDF primitives
//! defined in cuii3d-common.

use glam::Vec3;
use cuii3d_common::sdf_types::{SdfPrimitive, SdfOp};
use crate::sdf::eval::eval_primitive;
use crate::sdf::combine_sdf;

/// Evaluate a single packed SDF primitive.
pub fn eval_prim_cpu(p: &SdfPrimitive, q: Vec3) -> f32 {
    eval_primitive(*p, q)
}

/// Combine packed SDF results.
pub type SdfResult = (f32, Option<SdfPrimitive>, f32);

pub fn combine_sdf_result((acc_d, op, k): SdfResult, (_, _, _): SdfResult) -> f32 {
    combine_sdf(acc_d, op.map(|p| p.op).unwrap_or(SdfOp::Union), k)
}
