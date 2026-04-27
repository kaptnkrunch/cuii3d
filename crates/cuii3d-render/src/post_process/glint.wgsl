struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) in_vertex_index: u32) -> VertexOutput {
    var out: VertexOutput;
    let x = f32(i32(in_vertex_index) << 1u & 2) - 1.0;
    let y = f32(i32(in_vertex_index) & 2) - 1.0;
    out.position = vec4<f32>(x, y, 0.0, 1.0);
    out.uv = vec2<f32>(x * 0.5 + 0.5, 1.0 - (y * 0.5 + 0.5));
    return out;
}

struct GlintUniforms {
    time: f32,
    intensity: f32,
    scale: f32,
    _pad: f32,
};

@group(0) @binding(0) var<uniform> uniforms: GlintUniforms;
@group(0) @binding(1) var t_diffuse: texture_2d<f32>;
@group(0) @binding(2) var s_diffuse: sampler;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(t_diffuse, s_diffuse, in.uv);
    let luminance = dot(color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    
    if (luminance < 0.8) {
        return color;
    }

    let noise = hash(in.uv * uniforms.scale + uniforms.time * 0.1);
    let glint = smoothstep(0.98, 1.0, noise) * uniforms.intensity;
    
    return vec4<f32>(color.rgb + vec3<f32>(glint), color.a);
}
