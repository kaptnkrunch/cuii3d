//! Common types for the mesh rendering system.

use bytemuck::{Pod, Zeroable};
use std::sync::Arc;
use wgpu::Buffer;
use cuii3d_math::basic;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TonemapCurve {
    None = 0,
    Aces = 1,
    Reinhard = 2,
    Filmic = 3,
}

impl Default for TonemapCurve {
    fn default() -> Self {
        Self::Aces
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsrQuality {
    UltraQuality,
    Quality,
    Balanced,
    Performance,
    UltraPerformance,
}

impl FsrQuality {
    pub fn scale(self) -> (f32, f32) {
        match self {
            FsrQuality::UltraQuality => (1.3, 1.3),
            FsrQuality::Quality => (1.5, 1.5),
            FsrQuality::Balanced => (1.7, 1.7),
            FsrQuality::Performance => (2.0, 2.0),
            FsrQuality::UltraPerformance => (3.0, 3.0),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            FsrQuality::UltraQuality => "Ultra Quality",
            FsrQuality::Quality => "Quality",
            FsrQuality::Balanced => "Balanced",
            FsrQuality::Performance => "Performance",
            FsrQuality::UltraPerformance => "Ultra Performance",
        }
    }
}

/// Standard PBR vertex format used across the engine.

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, Default)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tangent: [f32; 4],
    pub uv: [f32; 2],
    pub color: [f32; 4],
    pub joint_indices: [u32; 4],
    pub joint_weights: [f32; 4],
}

/// Unified PBR material for GPU consumption.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct MeshMaterial {
    pub base_color: [f32; 4],
    pub metallic_roughness: [f32; 4],
    pub emissive: [f32; 4],
    pub flags: [u32; 4],
}

impl Default for MeshMaterial {
    fn default() -> Self {
        Self {
            base_color: [1.0, 1.0, 1.0, 1.0],
            metallic_roughness: [1.0, 0.5, 0.0, 1.0],
            emissive: [0.0, 0.0, 0.0, 0.0],
            flags: [0, 0, 0, 0],
        }
    }
}

/// Global uniforms for the mesh rendering pipeline.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct MeshUniforms {
    pub view_proj: [[f32; 4]; 4],
    pub model: [[f32; 4]; 4],
    pub camera_pos: [f32; 3],
    pub _pad0: f32,
    pub time: f32,
    pub num_lights: u32,
    pub _pad1: [f32; 2],
    pub _pad2: [f32; 3],
    pub _pad3: f32,
    pub _pad4: [f32; 12],
}

/// PBR light data for GPU consumption.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct MeshLight {
    pub position: [f32; 4],
    pub color: [f32; 4],
    pub intensity: f32,
    pub _pad: [f32; 3],
}

/// Simple view frustum representation for culling.
#[derive(Debug, Clone, Default)]
pub struct Frustum {
    pub planes: [[f32; 4]; 6],
}

impl Frustum {
    pub fn from_view_proj(vp: glam::Mat4) -> Self {
        let m = vp.to_cols_array_2d();
        let r0 = glam::Vec4::new(m[0][0], m[1][0], m[2][0], m[3][0]);
        let r1 = glam::Vec4::new(m[0][1], m[1][1], m[2][1], m[3][1]);
        let r2 = glam::Vec4::new(m[0][2], m[1][2], m[2][2], m[3][2]);
        let r3 = glam::Vec4::new(m[0][3], m[1][3], m[2][3], m[3][3]);

        let mut planes = [[0.0; 4]; 6];
        let raw_planes = [
            r3 + r0,
            r3 - r0,
            r3 + r1,
            r3 - r1,
            r3 + r2,
            r3 - r2,
        ];

        for i in 0..6 {
            let p = raw_planes[i];
            let len = p.x.hypot(p.y).hypot(p.z);
            let inv = if len > f32::EPSILON { 1.0 / len } else { 1.0 };
            planes[i] = [
                p.x * inv,
                p.y * inv,
                p.z * inv,
                p.w * inv,
            ];
        }

        Self { planes }
    }
}

pub type Result<T> = std::result::Result<T, ()>;

/// GPU mesh representation.
pub struct Mesh {
    pub vertex_buffer: Arc<Buffer>,
    pub index_buffer: Arc<Buffer>,
    pub index_count: u32,
}
