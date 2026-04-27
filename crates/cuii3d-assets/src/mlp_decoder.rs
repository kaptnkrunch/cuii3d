use crate::ntc::NtcBundle;
use wgpu::{BindGroup, BindGroupEntry, Buffer, CommandEncoder, ComputePipeline, Device};

pub struct MlpDecoder {
    compute_pipeline: ComputePipeline,
    bind_group: BindGroup,
}

impl MlpDecoder {
    pub fn new(
        device: &Device,
        _bundle: &NtcBundle,
        latent_buffer: &Buffer,
        weights_buffer: &Buffer,
        output_buffer: &Buffer,
        uniforms_buffer: &Buffer,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mlp_decoder"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(MLP_SHADER)),
        });

        let compute_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("mlp_decoder_pipeline"),
            layout: None,
            module: &shader,
            entry_point: Some("decode"),
            cache: None,
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mlp_decoder_bind_group"),
            layout: &compute_pipeline.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: latent_buffer,
                        offset: 0,
                        size: None,
                    }),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: weights_buffer,
                        offset: 0,
                        size: None,
                    }),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: output_buffer,
                        offset: 0,
                        size: None,
                    }),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: uniforms_buffer,
                        offset: 0,
                        size: None,
                    }),
                },
            ],
        });

        Self {
            compute_pipeline,
            bind_group,
        }
    }

    pub fn decode(&self, encoder: &mut CommandEncoder, bundle: &NtcBundle) {
        let mut compute_pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("mlp_decoder_pass"),
            timestamp_writes: None,
        });
        compute_pass.set_pipeline(&self.compute_pipeline);
        compute_pass.set_bind_group(0, &self.bind_group, &[]);
        compute_pass.dispatch_workgroups(bundle.width.div_ceil(8), bundle.height.div_ceil(8), 1);
    }
}

const MLP_SHADER: &str = r#"
struct MlpUniforms {
    width: u32,
    height: u32,
    input_channels: u32,
    output_channels: u32,
    hidden_dim: u32,
    layer_count: u32,
    use_stochastic: bool,
}

@group(0) @binding(0) var<storage, read> latent_tensor: array<f32>;
@group(0) @binding(1) var<storage, read> weights: array<f32>;
@group(0) @binding(2) var<storage, write> output_tensor: array<f32>;
@group(0) @binding(3) var<uniform> uniforms: MlpUniforms;

fn relu(x: f32) -> f32 {
    return select(0.0, x, x > 0.0);
}

@compute @workgroup_size(8, 8)
fn decode(
    @builtin(global_invocation_id) global_id: vec3<u32>,
) {
    let pixel_idx = global_id.y * uniforms.width + global_id.x;
    if (pixel_idx >= uniforms.width * uniforms.height) {
        return;
    }

    var latent_start = pixel_idx * 16u;
    var input = array<f32, 16>(
        latent_tensor[latent_start],
        latent_tensor[latent_start + 1u],
        latent_tensor[latent_start + 2u],
        latent_tensor[latent_start + 3u],
        latent_tensor[latent_start + 4u],
        latent_tensor[latent_start + 5u],
        latent_tensor[latent_start + 6u],
        latent_tensor[latent_start + 7u],
        latent_tensor[latent_start + 8u],
        latent_tensor[latent_start + 9u],
        latent_tensor[latent_start + 10u],
        latent_tensor[latent_start + 11u],
        latent_tensor[latent_start + 12u],
        latent_tensor[latent_start + 13u],
        latent_tensor[latent_start + 14u],
        latent_tensor[latent_start + 15u],
    );

    var hidden = input;
    for (var layer = 0u; layer < uniforms.layer_count - 1u; layer++) {
        var output = array<f32, 64>();
        for (var i = 0u; i < uniforms.hidden_dim; i++) {
            for (var j = 0u; j < input.len(); j++) {
                output[i] += input[j] * weights[j * uniforms.hidden_dim + i];
            }
            output[i] = relu(output[i]);
        }
        input = output;
    }

    let output_start = pixel_idx * uniforms.output_channels;
    for (var c = 0u; c < uniforms.output_channels; c++) {
        output_tensor[output_start + c] = hidden[c];
    }
}
"#;

// Rust guideline compliant 2026-02-21

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use wgpu::util::DeviceExt;

    #[repr(C)]
    #[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
    struct MlpUniforms {
        width: u32,
        height: u32,
        input_channels: u32,
        output_channels: u32,
        hidden_dim: u32,
        layer_count: u32,
        use_stochastic: u32,
    }

    fn headless_device() -> Option<(Arc<wgpu::Device>, Arc<wgpu::Queue>)> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            compatible_surface: None,
            force_fallback_adapter: true,
        }))
        .ok()?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;
        Some((Arc::new(device), Arc::new(queue)))
    }

    fn run_decoder(
        device: &Arc<wgpu::Device>,
        queue: &Arc<wgpu::Queue>,
        bundle: &NtcBundle,
        uniforms: &MlpUniforms,
    ) -> Vec<f32> {
        let latent_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("latent_buffer"),
            contents: bytemuck::cast_slice(&bundle.latent_tensor),
            usage: wgpu::BufferUsages::STORAGE,
        });
        let weights_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("weights_buffer"),
            contents: bytemuck::cast_slice(&bundle.weights),
            usage: wgpu::BufferUsages::STORAGE,
        });
        let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("output_buffer"),
            size: (bundle.output_size() * 4) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let uniforms_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("uniforms_buffer"),
            contents: bytemuck::cast_slice(std::slice::from_ref(uniforms)),
            usage: wgpu::BufferUsages::UNIFORM,
        });

        let decoder = MlpDecoder::new(
            device,
            bundle,
            &latent_buffer,
            &weights_buffer,
            &output_buffer,
            &uniforms_buffer,
        );
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        decoder.decode(&mut encoder, bundle);

        let staging_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("staging_buffer"),
            size: (bundle.output_size() * 4) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        encoder.copy_buffer_to_buffer(
            &output_buffer,
            0,
            &staging_buffer,
            0,
            (bundle.output_size() * 4) as u64,
        );

        queue.submit(Some(encoder.finish()));

        let buffer_slice = staging_buffer.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        buffer_slice.map_async(wgpu::MapMode::Read, move |v| {
            if let Err(e) = sender.send(v) {
                panic!("Failed to send map result: {:?}", e);
            }
        });
        let _ = device.poll(wgpu::PollType::Poll);
        let res = receiver.recv().expect("Failed to receive map result");
        let _ = res.expect("WGPU map async failed");

        let data = buffer_slice.get_mapped_range();
        bytemuck::cast_slice(&data).to_vec()
    }

    #[test]
    fn test_basic_decoding_multilayer() {
        let Some((device, queue)) = headless_device() else {
            return;
        };

        let bundle = NtcBundle {
            latent_tensor: vec![1.0; 16],
            weights: vec![1.0; 16 * 1], // input_channels * hidden_dim
            width: 1,
            height: 1,
            channels: 1,
            mlp_hidden_dim: 1,
            mlp_layers: 2,
        };

        let uniforms = MlpUniforms {
            width: bundle.width,
            height: bundle.height,
            input_channels: 16,
            output_channels: bundle.channels,
            hidden_dim: bundle.mlp_hidden_dim,
            layer_count: bundle.mlp_layers,
            use_stochastic: 0,
        };

        let result = run_decoder(&device, &queue, &bundle, &uniforms);
        assert_eq!(result[0], 16.0);
    }

    #[test]
    fn test_relu_activation() {
        let Some((device, queue)) = headless_device() else {
            return;
        };

        let bundle = NtcBundle {
            latent_tensor: vec![1.0; 16],
            weights: vec![-1.0; 16 * 1],
            width: 1,
            height: 1,
            channels: 1,
            mlp_hidden_dim: 1,
            mlp_layers: 2,
        };

        let uniforms = MlpUniforms {
            width: bundle.width,
            height: bundle.height,
            input_channels: 16,
            output_channels: bundle.channels,
            hidden_dim: bundle.mlp_hidden_dim,
            layer_count: bundle.mlp_layers,
            use_stochastic: 0,
        };

        let result = run_decoder(&device, &queue, &bundle, &uniforms);
        assert_eq!(result[0], 0.0);
    }

    #[test]
    fn test_boundary_conditions() {
        let Some((device, queue)) = headless_device() else {
            return;
        };

        let bundle = NtcBundle {
            latent_tensor: vec![1.0; 2 * 2 * 16],
            weights: vec![1.0; 16 * 1],
            width: 2,
            height: 2,
            channels: 1,
            mlp_hidden_dim: 1,
            mlp_layers: 2,
        };

        let uniforms = MlpUniforms {
            width: bundle.width,
            height: bundle.height,
            input_channels: 16,
            output_channels: bundle.channels,
            hidden_dim: bundle.mlp_hidden_dim,
            layer_count: bundle.mlp_layers,
            use_stochastic: 0,
        };

        let result = run_decoder(&device, &queue, &bundle, &uniforms);
        assert_eq!(result.len(), 4);
        for &val in &result {
            assert_eq!(val, 16.0);
        }
    }
}
