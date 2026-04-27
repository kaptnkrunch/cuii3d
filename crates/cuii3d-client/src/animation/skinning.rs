//! GPU Dual-Quaternion Skinning
//!
//! Uploads joint palette as dual-quaternion pairs to the GPU.
//! A compute pre-pass transforms vertices before the PBR draw call,
//! eliminating CPU-side skinning bottlenecks.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec3};
use std::sync::Arc;
use wgpu::{util::DeviceExt, BindGroupLayout, Buffer, ComputePipeline, Device, Queue};

/// Maximum joints per skeleton (matches shader constant).
pub const MAX_JOINTS: usize = 128;

/// Dual quaternion: [real: Quat, dual: Quat] packed as 8 floats.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct DualQuat {
    pub real: [f32; 4],
    pub dual: [f32; 4],
}

impl DualQuat {
    pub fn identity() -> Self {
        Self {
            real: [0.0, 0.0, 0.0, 1.0],
            dual: [0.0, 0.0, 0.0, 0.0],
        }
    }

    /// Convert a rigid-body transform (rotation + translation) to dual quaternion.
    pub fn from_rotation_translation(rot: Quat, trans: Vec3) -> Self {
        let r = [rot.x, rot.y, rot.z, rot.w];
        // dual = 0.5 * t_quat * rot
        let tx = trans.x * 0.5;
        let ty = trans.y * 0.5;
        let tz = trans.z * 0.5;
        let d = [
            tx * rot.w + ty * rot.z - tz * rot.y,
            -tx * rot.z + ty * rot.w + tz * rot.x,
            tx * rot.y - ty * rot.x + tz * rot.w,
            -tx * rot.x - ty * rot.y - tz * rot.z,
        ];
        Self { real: r, dual: d }
    }

    /// From a full Mat4 (decomposes to rotation + translation, ignores scale).
    pub fn from_mat4(m: &Mat4) -> Self {
        let (_, rot, trans) = m.to_scale_rotation_translation();
        Self::from_rotation_translation(rot, trans)
    }
}

/// Joint palette uploaded to the GPU each frame.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct JointPalette {
    pub joints: [DualQuat; MAX_JOINTS],
}

impl JointPalette {
    pub fn identity() -> Self {
        Self {
            joints: [DualQuat::identity(); MAX_JOINTS],
        }
    }

    /// Write joint transforms from a slice of world-space matrices and their
    /// corresponding inverse-bind matrices.
    pub fn from_world_joints(world_joints: &[Mat4], inv_bind: &[Mat4]) -> Self {
        let mut palette = Self::identity();
        let n = world_joints.len().min(MAX_JOINTS).min(inv_bind.len());
        for i in 0..n {
            let skinned = world_joints[i] * inv_bind[i];
            palette.joints[i] = DualQuat::from_mat4(&skinned);
        }
        palette
    }
}

// ─── Per-vertex skinning data ─────────────────────────────────────────────────

/// Up to 4 joint influences per vertex.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct SkinVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub joint_ids: [u32; 4],
    pub weights: [f32; 4],
}

/// Skinned output vertex (position + normal, post-transform).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct SkinnedVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
}

// ─── WGSL compute shader (dual-quaternion blend) ──────────────────────────────

const SKINNING_WGSL: &str = r#"
struct DualQuat {
    real: vec4<f32>,
    dual: vec4<f32>,
}

struct JointPalette {
    joints: array<DualQuat, 128>,
}

struct SkinVertex {
    position:  vec3<f32>,
    normal:    vec3<f32>,
    joint_ids: vec4<u32>,
    weights:   vec4<f32>,
}

struct SkinnedVertex {
    position: vec3<f32>,
    normal:   vec3<f32>,
}

@group(0) @binding(0) var<storage, read>       in_verts:  array<SkinVertex>;
@group(0) @binding(1) var<storage, read_write> out_verts: array<SkinnedVertex>;
@group(0) @binding(2) var<uniform>             palette:   JointPalette;

fn dq_mul(a: DualQuat, b: DualQuat) -> DualQuat {
    let r = quat_mul(a.real, b.real);
    let d = quat_add(quat_mul(a.real, b.dual), quat_mul(a.dual, b.real));
    return DualQuat(r, d);
}

fn quat_mul(a: vec4<f32>, b: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(
        a.w*b.x + a.x*b.w + a.y*b.z - a.z*b.y,
        a.w*b.y - a.x*b.z + a.y*b.w + a.z*b.x,
        a.w*b.z + a.x*b.y - a.y*b.x + a.z*b.w,
        a.w*b.w - a.x*b.x - a.y*b.y - a.z*b.z,
    );
}

fn quat_add(a: vec4<f32>, b: vec4<f32>) -> vec4<f32> { return a + b; }

fn dq_transform_point(dq: DualQuat, p: vec3<f32>) -> vec3<f32> {
    let r = dq.real;
    let d = dq.dual;
    let t = 2.0 * vec3<f32>(
        -d.w*r.x + d.x*r.w - d.y*r.z + d.z*r.y,
        -d.w*r.y + d.x*r.z + d.y*r.w - d.z*r.x,
        -d.w*r.z - d.x*r.y + d.y*r.x + d.z*r.w,
    );
    return p + 2.0*cross(r.xyz, cross(r.xyz, p) + r.w*p) + t;
}

fn dq_transform_normal(dq: DualQuat, n: vec3<f32>) -> vec3<f32> {
    let r = dq.real;
    return n + 2.0*cross(r.xyz, cross(r.xyz, n) + r.w*n);
}

fn dq_blend(dqs: array<DualQuat, 4>, weights: vec4<f32>) -> DualQuat {
    // Antipodality fix: flip sign so all quats in same hemisphere as dqs[0]
    var blended_r = vec4<f32>(0.0);
    var blended_d = vec4<f32>(0.0);
    for (var i = 0u; i < 4u; i++) {
        let w = weights[i];
        if (w < 0.0001) { continue; }
        var r = dqs[i].real;
        var d = dqs[i].dual;
        if (dot(r, dqs[0].real) < 0.0) { r = -r; d = -d; }
        blended_r += w * r;
        blended_d += w * d;
    }
    let len = length(blended_r);
    return DualQuat(blended_r / len, blended_d / len);
}

@compute @workgroup_size(64)
fn cs_skin(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= arrayLength(&in_verts)) { return; }

    let v = in_verts[idx];
    var dqs: array<DualQuat, 4>;
    for (var i = 0u; i < 4u; i++) {
        dqs[i] = palette.joints[v.joint_ids[i]];
    }

    let dq  = dq_blend(dqs, v.weights);
    let pos = dq_transform_point(dq, v.position);
    let nor = normalize(dq_transform_normal(dq, v.normal));

    out_verts[idx] = SkinnedVertex(pos, nor);
}
"#;

// ─── GPU Skinner ─────────────────────────────────────────────────────────────

pub struct GpuSkinner {
    pipeline: ComputePipeline,
    bgl: BindGroupLayout,
    palette_buf: Buffer,
    device: Arc<Device>,
}

impl GpuSkinner {
    pub fn new(device: Arc<Device>) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("skinning_cs"),
            source: wgpu::ShaderSource::Wgsl(SKINNING_WGSL.into()),
        });

        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("skinning_bgl"),
            entries: &[
                // in_verts
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // out_verts
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // palette uniform
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("skinning_layout"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });

        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("skinning_pipeline"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some("cs_skin"),
            compilation_options: Default::default(),
            cache: None,
        });

        let palette_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("joint_palette"),
            size: std::mem::size_of::<JointPalette>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            pipeline,
            bgl,
            palette_buf,
            device,
        }
    }

    /// Upload updated joint palette and dispatch skinning compute pass.
    pub fn dispatch(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        queue: &Queue,
        palette: &JointPalette,
        in_buf: &Buffer,
        out_buf: &Buffer,
        vert_count: u32,
    ) {
        queue.write_buffer(&self.palette_buf, 0, bytemuck::bytes_of(palette));

        let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skinning_bg"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: in_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: out_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.palette_buf.as_entire_binding(),
                },
            ],
        });

        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("skinning_pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bg, &[]);
        pass.dispatch_workgroups((vert_count + 63) / 64, 1, 1);
    }

    /// Create a GPU buffer for skinned input vertices.
    pub fn create_input_buffer(&self, verts: &[SkinVertex]) -> Buffer {
        self.device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("skin_input"),
                contents: bytemuck::cast_slice(verts),
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            })
    }

    /// Create a GPU buffer for skinned output vertices.
    pub fn create_output_buffer(&self, vert_count: usize) -> Buffer {
        self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("skin_output"),
            size: (vert_count * std::mem::size_of::<SkinnedVertex>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::VERTEX,
            mapped_at_creation: false,
        })
    }
}
