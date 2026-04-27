//!
//! Bloom Gaussian Blur Shader
//!
//! Two-pass Gaussian blur: horizontal then vertical.
//! Uses 9-tap Gaussian kernel for quality blur.
//!

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

// Blur direction and parameters
struct BlurUniforms {
    direction: vec2<f32>,  // (1,0) for horizontal, (0,1) for vertical
    texel_size: vec2<f32>, // 1.0 / resolution
    radius: f32,
    _pad: f32,
}

@group(0) @binding(0) var<uniform> blur_uniforms: BlurUniforms;
@group(0) @binding(1) var input_texture: texture_2d<f32>;
@group(0) @binding(2) var texture_sampler: sampler;

// 9-tap Gaussian weights
const GAUSS_WEIGHTS = array<f32, 9>(
    0.0162162162,  // 0
    0.0540540541,  // 1
    0.1216216216,  // 2
    0.1945945946,  // 3
    0.2270270270,  // 4 (center)
    0.1945945946,  // 5
    0.1216216216,  // 6
    0.0540540541,  // 7
    0.0162162162   // 8
);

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
fn fs_blur_h(input: VertexOutput) -> @location(0) vec4<f32> {
    let dir = blur_uniforms.direction;
    let texel = blur_uniforms.texel_size;
    
    var result = vec3<f32>(0.0);
    
    // 9-tap Gaussian blur (unrolled for WGSL const indexing)
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * -4.0).rgb * GAUSS_WEIGHTS[0];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * -3.0).rgb * GAUSS_WEIGHTS[1];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * -2.0).rgb * GAUSS_WEIGHTS[2];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * -1.0).rgb * GAUSS_WEIGHTS[3];
    result += textureSample(input_texture, texture_sampler, input.uv).rgb * GAUSS_WEIGHTS[4];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * 1.0).rgb * GAUSS_WEIGHTS[5];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * 2.0).rgb * GAUSS_WEIGHTS[6];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * 3.0).rgb * GAUSS_WEIGHTS[7];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * 4.0).rgb * GAUSS_WEIGHTS[8];
    
    return vec4<f32>(result, 1.0);
}

@fragment
fn fs_blur_v(input: VertexOutput) -> @location(0) vec4<f32> {
    let dir = blur_uniforms.direction;
    let texel = blur_uniforms.texel_size;
    
    var result = vec3<f32>(0.0);
    
    // 9-tap Gaussian blur (unrolled for WGSL const indexing)
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * -4.0).rgb * GAUSS_WEIGHTS[0];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * -3.0).rgb * GAUSS_WEIGHTS[1];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * -2.0).rgb * GAUSS_WEIGHTS[2];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * -1.0).rgb * GAUSS_WEIGHTS[3];
    result += textureSample(input_texture, texture_sampler, input.uv).rgb * GAUSS_WEIGHTS[4];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * 1.0).rgb * GAUSS_WEIGHTS[5];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * 2.0).rgb * GAUSS_WEIGHTS[6];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * 3.0).rgb * GAUSS_WEIGHTS[7];
    result += textureSample(input_texture, texture_sampler, input.uv + dir * texel * 4.0).rgb * GAUSS_WEIGHTS[8];
    
    return vec4<f32>(result, 1.0);
}

// Mipmap LOD blur - samples from lower mip levels
@fragment
fn fs_blur_lod(input: VertexOutput) -> @location(0) vec4<f32> {
    let mip_level = blur_uniforms.radius; // Use radius as mip level
    let mip_color = textureSampleLevel(input_texture, texture_sampler, input.uv, mip_level);
    
    return vec4<f32>(mip_color.rgb, 1.0);
}
