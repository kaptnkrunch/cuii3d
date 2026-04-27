//!
//! Post-Processing Composite Shader
//!
//! Combines the HDR scene with bloom and applies tone mapping.
//! Supports ACES filmic and Reinhard tone mapping operators.
//!

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

// Composite uniforms
struct CompositeUniforms {
    bloom_intensity: f32,
    exposure: f32,
    tone_mapping: u32,
    vignette_radius: f32,
    vignette_smoothness: f32,
    vignette_intensity: f32,
    _pad: vec2<f32>,
}

@group(0) @binding(0) var<uniform> composite_uniforms: CompositeUniforms;
@group(0) @binding(1) var hdr_texture: texture_2d<f32>;
@group(0) @binding(2) var bloom_texture: texture_2d<f32>;
@group(0) @binding(3) var texture_sampler: sampler;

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

// ACES filmic tone mapping
fn aces_tonemap(x: vec3<f32>) -> vec3<f32> {
    // ACES filmic tone mapping curve
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

// Reinhard tone mapping (simple)
fn reinhard_tonemap(x: vec3<f32>) -> vec3<f32> {
    return x / (x + vec3<f32>(1.0));
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let uniforms = composite_uniforms;
    
    // Sample HDR scene
    let hdr_color = textureSample(hdr_texture, texture_sampler, input.uv).rgb;
    
    // Sample bloom
    let bloom_color = textureSample(bloom_texture, texture_sampler, input.uv).rgb;
    
    // Combine scene + bloom with additive blend
    var combined = hdr_color + bloom_color * uniforms.bloom_intensity;
    
    // Apply exposure
    combined = combined * uniforms.exposure;
    
    // Apply tone mapping based on setting
    var tonemapped: vec3<f32>;
    if (uniforms.tone_mapping == 0u) {
        // ACES filmic
        tonemapped = aces_tonemap(combined);
    } else {
        // Reinhard
        tonemapped = reinhard_tonemap(combined);
    }
    
    // Gamma correction (2.2)
    let gamma = 1.0 / 2.2;
    var output_color = pow(tonemapped, vec3<f32>(gamma));

    // Vignette effect
    let uv = input.uv - vec2<f32>(0.5);
    let dist = length(uv);
    let vignette_factor = 1.0 - smoothstep(uniforms.vignette_radius, uniforms.vignette_radius + uniforms.vignette_smoothness, dist);
    let vignette_color = output_color * vignette_factor;
    output_color = mix(output_color, vignette_color, uniforms.vignette_intensity);
    
    return vec4<f32>(output_color, 1.0);
}

// Separate tonemap-only pass (for final output before FXAA)
@fragment
fn fs_tonemap_only(input: VertexOutput) -> @location(0) vec4<f32> {
    let uniforms = composite_uniforms;
    
    let hdr_color = textureSample(hdr_texture, texture_sampler, input.uv).rgb;
    var tonemapped: vec3<f32>;
    
    if (uniforms.tone_mapping == 0u) {
        tonemapped = aces_tonemap(hdr_color * uniforms.exposure);
    } else {
        tonemapped = reinhard_tonemap(hdr_color * uniforms.exposure);
    }
    
    let gamma = 1.0 / 2.2;
    let output_color = pow(tonemapped, vec3<f32>(gamma));
    
    return vec4<f32>(output_color, 1.0);
}
