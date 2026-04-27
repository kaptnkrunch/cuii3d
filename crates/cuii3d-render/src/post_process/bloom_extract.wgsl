//!
//! Bloom Brightness Extraction Shader
//!
//! Extracts pixels above the brightness threshold for bloom processing.
//! Threshold is set to 1.0 - only very bright areas produce bloom.
//!

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    var pos: vec2<f32>;
    var uv: vec2<f32>;

    switch (vertex_index) {
        case 0u: { pos = vec2<f32>(-1.0, -1.0); uv = vec2<f32>(0.0, 1.0); }
        case 1u: { pos = vec2<f32>(1.0, -1.0); uv = vec2<f32>(1.0, 1.0); }
        case 2u: { pos = vec2<f32>(-1.0, 1.0); uv = vec2<f32>(0.0, 0.0); }
        case 3u: { pos = vec2<f32>(-1.0, 1.0); uv = vec2<f32>(0.0, 0.0); }
        case 4u: { pos = vec2<f32>(1.0, -1.0); uv = vec2<f32>(1.0, 1.0); }
        case 5u: { pos = vec2<f32>(1.0, 1.0); uv = vec2<f32>(1.0, 0.0); }
        default: { pos = vec2<f32>(0.0, 0.0); uv = vec2<f32>(0.0, 0.0); }
    }
    
    var output: VertexOutput;
    output.position = vec4<f32>(pos, 0.0, 1.0);
    output.uv = uv;
    
    return output;
}

// Brightness threshold uniform
struct ExtractUniforms {
    threshold: f32,
    intensity: f32,
}

@group(0) @binding(0) var<uniform> extract_uniforms: ExtractUniforms;
@group(0) @binding(1) var hdr_texture: texture_2d<f32>;
@group(0) @binding(2) var texture_sampler: sampler;

// Calculate luminance using standard weights
fn luminance(color: vec3<f32>) -> f32 {
    return dot(color, vec3<f32>(0.299, 0.587, 0.114));
}

@fragment
fn fs_extract(input: VertexOutput) -> @location(0) vec4<f32> {
    let hdr_color = textureSample(hdr_texture, texture_sampler, input.uv);
    
    // Calculate brightness
    let luma = luminance(hdr_color.rgb);
    
    // Apply threshold and extract bright areas
    let threshold = extract_uniforms.threshold;
    let intensity = extract_uniforms.intensity;
    
    // Soft threshold for smoother bloom
    let soft_threshold = max(0.0, luma - threshold + 0.5) * 0.5;
    let brightness = smoothstep(threshold - 0.5, threshold + 0.5, luma);
    
    // Output bright pixels with intensity
    var output_color = hdr_color.rgb * brightness * intensity;
    
    return vec4<f32>(output_color, 1.0);
}
