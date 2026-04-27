struct Uniforms {
    view_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    camera_pos: vec3<f32>,
    time: f32,
    num_lights: u32,
    _pad: vec3<f32>,
};

struct Material {
    base_color: vec4<f32>,
    metallic_roughness: vec4<f32>, // r: occlusion, g: roughness, b: metallic, a: alpha
    emissive: vec4<f32>,
    flags: vec4<u32>,
};

struct Light {
    position: vec4<f32>,
    color: vec4<f32>,
    intensity: f32,
    _pad: vec3<f32>,
};

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tangent: vec4<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) material_id: u32,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@group(1) @binding(0)
var<storage, read> materials: array<Material>;

// Assuming lights are passed in a similar way, for now we'll use a simplified
// lighting model that can be expanded to a light buffer later.
// Since MeshRenderer current implementation doesn't have a light buffer 
// we'll implement a single high-quality light source for now or expect 
// the user to add the light buffer in the next iteration.
// For consistency with ShowcaseRenderer, let's implement point lighting.

const PI: f32 = 3.14159265358979;

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
    return f0 + (1.0 - f0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
}

fn distribution_ggx(n: vec3<f32>, h: vec3<f32>, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let n_dot_h = max(dot(n, h), 0.0);
    let n_dot_h2 = n_dot_h * n_dot_h;
    let denom = (n_dot_h2 * (a2 - 1.0) + 1.0);
    return a2 / (PI * denom * denom);
}

fn geometry_schlick_ggx(n_dot_v: f32, roughness: f32) -> f32 {
    let r = (roughness + 1.0);
    let k = (r * r) / 8.0;
    return n_dot_v / (n_dot_v * (1.0 - k) + k);
}

fn geometry_smith(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, roughness: f32) -> f32 {
    let n_dot_v = max(dot(n, v), 0.0);
    let n_dot_l = max(dot(n, l), 0.0);
    return geometry_schlick_ggx(n_dot_v, roughness) * geometry_schlick_ggx(n_dot_l, roughness);
}

@vertex
fn vs_main(model: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = uniforms.view_proj * uniforms.model * vec4<f32>(model.position, 1.0);
    out.world_pos = (uniforms.model * vec4<f32>(model.position, 1.0)).xyz;
    out.normal = normalize((uniforms.model * vec4<f32>(model.normal, 0.0)).xyz);
    out.uv = model.uv;
    out.color = model.color;
    // The material_id is currently missing from MeshVertex. 
    // For now we will assume a global material or use a default.
    // In a full implementation, we'd add material_id to the vertex or use a push constant.
    out.material_id = 0u; 
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let material = materials[in.material_id];
    
    let n = normalize(in.normal);
    let v = normalize(uniforms.camera_pos - in.world_pos);
    
    var lo = vec3<f32>(0.0);
    
    // Simplified single directional light for now, as MeshRenderer doesn't have a light buffer yet.
    // We will add the light buffer in the next step to match ShowcaseRenderer.
    let l_dir = normalize(vec3<f32>(1.0, 1.0, 1.0));
    let l = l_dir;
    let h = normalize(v + l);
    
    let roughness = material.metallic_roughness.g;
    let metallic = material.metallic_roughness.b;
    let albedo = material.base_color.rgb * in.color.rgb;
    
    var f0 = vec3<f32>(0.04);
    f0 = mix(f0, albedo, metallic);
    
    let ndf = distribution_ggx(n, h, roughness);
    let g = geometry_smith(n, v, l, roughness);
    let f = fresnel_schlick(max(dot(h, v), 0.0), f0);
    
    let numerator = ndf * g * f;
    let denominator = 4.0 * max(dot(n, v), 0.0) * max(dot(n, l), 0.0) + 0.0001;
    let specular = numerator / denominator;
    
    let ks = f;
    var kd = vec3<f32>(1.0) - ks;
    kd *= (1.0 - metallic);
    
    let n_dot_l = max(dot(n, l), 0.0);
    lo = (kd * albedo / PI + specular) * vec3<f32>(1.0) * n_dot_l;
    
    let ambient = vec3<f32>(0.03) * albedo;
    let color = ambient + lo + material.emissive.rgb;
    
    return vec4<f32>(color, material.base_color.a * in.color.a);
}
