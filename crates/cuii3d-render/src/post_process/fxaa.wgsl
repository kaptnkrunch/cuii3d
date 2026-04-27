//!
//! FXAA (Fast Approximate Anti-Aliasing) Shader
//!
//! Edge detection based on luminance with smoothed local contrast.
//! This is a simplified implementation that provides good quality at
//! lower computational cost than MSAA.
//!

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

struct FxaaUniforms {
    texel_size: vec2<f32>,  // 1.0 / resolution
    quality: f32,           // Quality setting (0-2)
    _pad: vec2<f32>,
}

@group(0) @binding(0) var<uniform> fxaa_uniforms: FxaaUniforms;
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

// Convert to luminance
fn luma(color: vec3<f32>) -> f32 {
    return dot(color, vec3<f32>(0.299, 0.587, 0.114));
}

// FXAA main algorithm
@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let texel = fxaa_uniforms.texel_size;
    let quality = fxaa_uniforms.quality;
    
    // Quality-dependent settings
    let edge_threshold = mix(0.125, 0.0625, quality);
    let edge_threshold_min = mix(0.0312, 0.0104, quality);
    let search_steps = i32(mix(12.0, 32.0, quality));
    
    // Sample center pixel
    let center = textureSample(input_texture, texture_sampler, input.uv);
    let center_luma = luma(center.rgb);
    
    // Sample neighboring pixels
    let N = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(0.0, texel.y)).rgb;
    let S = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(0.0, -texel.y)).rgb;
    let E = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(texel.x, 0.0)).rgb;
    let W = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(-texel.x, 0.0)).rgb;
    
    let luma_N = luma(N);
    let luma_S = luma(S);
    let luma_E = luma(E);
    let luma_W = luma(W);
    
    // Calculate edge detection
    let edge_horizontal = abs(luma_N - luma_S);
    let edge_vertical = abs(luma_E - luma_W);
    
    // Determine if horizontal or vertical edge
    var is_horizontal: bool;
    if (edge_horizontal >= edge_vertical) {
        is_horizontal = true;
    } else {
        is_horizontal = false;
    }
    
    // Get opposite gradient for blend strength
    var gradient_opposite: f32;
    var gradient_side: f32;
    if (is_horizontal) {
        gradient_opposite = abs(luma_N - luma_S);
        gradient_side = abs(luma_E - luma_W);
    } else {
        gradient_opposite = abs(luma_E - luma_W);
        gradient_side = abs(luma_N - luma_S);
    }
    
    // Re-luminance the two remaining corners
    let NE = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(texel.x, texel.y)).rgb;
    let NW = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(-texel.x, texel.y)).rgb;
    let SE = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(texel.x, -texel.y)).rgb;
    let SW = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(-texel.x, -texel.y)).rgb;
    
    let luma_NE = luma(NE);
    let luma_NW = luma(NW);
    let luma_SE = luma(SE);
    let luma_SW = luma(SW);
    
    var gradient_side1: f32;
    var gradient_side2: f32;
    if (is_horizontal) {
        gradient_side1 = (luma_NE + luma_NW) - (luma_SE + luma_SW);
        gradient_side2 = (luma_SE + luma_SW) - (luma_NE + luma_NW);
    } else {
        gradient_side1 = (luma_NE + luma_SE) - (luma_NW + luma_SW);
        gradient_side2 = (luma_NW + luma_SW) - (luma_NE + luma_SE);
    }
    
    let gradient_other = (gradient_side1 + gradient_side2) / 4.0;
    
    // Local contrast check
    let local_contrast = max(max(max(max(luma_N, luma_S), luma_E), luma_W), center_luma) 
        - min(min(min(min(luma_N, luma_S), luma_E), luma_W), center_luma);
    
    // Determine if we should apply FXAA
    let edge_found = local_contrast > max(edge_threshold_min, edge_threshold * max(abs(gradient_opposite), abs(gradient_other)));
    
    // If edge is found, blend based on direction
    var result = center;
    
    if (edge_found) {
        // Calculate blend amount based on local contrast
        let blend_amount = clamp(abs(gradient_other) / max(local_contrast, 0.0001), 0.0, 1.0);
        
        // Smooth the blend
        let blend = smoothstep(0.0, 1.0, blend_amount);
        
        // Edge direction interpolation
        if is_horizontal {
            let pixel_near = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(0.0, -texel.y));
            let pixel_far = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(0.0, -texel.y * 2.0));
            result = mix(center, pixel_near, blend * 0.5);
            result = mix(result, pixel_far, blend * 0.25);
        } else {
            let pixel_near = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(texel.x, 0.0));
            let pixel_far = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(texel.x * 2.0, 0.0));
            result = mix(center, pixel_near, blend * 0.5);
            result = mix(result, pixel_far, blend * 0.25);
        }
    }
    
    return vec4<f32>(result.rgb, 1.0);
}

// Simplified FXAA - faster version
@fragment
fn fs_simple(input: VertexOutput) -> @location(0) vec4<f32> {
    let texel = fxaa_uniforms.texel_size;
    
    // Sample center and 4 neighbors
    let center = textureSample(input_texture, texture_sampler, input.uv);
    let N = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(0.0, texel.y));
    let S = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(0.0, -texel.y));
    let E = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(texel.x, 0.0));
    let W = textureSample(input_texture, texture_sampler, input.uv + vec2<f32>(-texel.x, 0.0));
    
    // Calculate luminance
    let luma_center = luma(center.rgb);
    let luma_N = luma(N.rgb);
    let luma_S = luma(S.rgb);
    let luma_E = luma(E.rgb);
    let luma_W = luma(W.rgb);
    
    // Edge detection
    let horizontal = abs(luma_N - luma_S);
    let vertical = abs(luma_E - luma_W);
    
    // Simple blend based on direction
    var result = center;
    
    if (horizontal + vertical > 0.25) {
        var edge: vec3<f32>;
        if (horizontal > vertical) {
            edge = (N.rgb + S.rgb) / 2.0;
        } else {
            edge = (E.rgb + W.rgb) / 2.0;
        }
        
        // Soft blend
        result = mix(center, vec4<f32>(edge, 1.0), 0.5);
    }
    
    return result;
}
