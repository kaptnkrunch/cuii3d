//!
//! Vignette Post-Processing Shader
//!
//! Darkens the edges of the screen for a cinematic look.
//! Uses a smooth radial falloff from center to edges.
//!

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

struct VignetteUniforms {
    // x: radius, y: smoothness, z: intensity, w: padding
    params: vec4<f32>,
}

@group(0) @binding(0) var<uniform> vignette: VignetteUniforms;
@group(0) @binding(1) var input_texture: texture_2d<f32>;
@group(0) @binding(2) var texture_sampler: sampler;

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


@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(input_texture, texture_sampler, input.uv).rgb;

    let radius = vignette.params.x;
    let smoothness = vignette.params.y;
    let intensity = vignette.params.z;

    // Distance from center (0.5, 0.5) normalized to aspect-corrected coordinates
    let uv = input.uv - vec2<f32>(0.5);
    let dist = length(uv);

    // Smooth vignette falloff
    let vignette_factor = 1.0 - smoothstep(radius, radius + smoothness, dist);

    // Blend: lerp between original and darkened based on intensity
    let vignette_color = color * vignette_factor;
    let result = mix(color, vignette_color, intensity);

    return vec4<f32>(result, 1.0);
}
