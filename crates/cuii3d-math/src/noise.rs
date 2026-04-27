use crate::interpolate::{lerp, smoothstep_poly as smoothstep};

/// Hash function for noise
pub fn hash(x: i32, y: i32, z: i32) -> f32 {
    let n = (x as f32 * 127.1 + y as f32 * 311.7 + z as f32 * 74.7).sin() * 43758.5453;
    n.fract() * 2.0 - 1.0
}

/// 3D Simplex-like noise (simplified value noise for terrain)
pub fn simplex3d(x: f32, y: f32, z: f32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let zi = z.floor() as i32;

    let xf = x.fract();
    let yf = y.fract();
    let zf = z.fract();

    let u = smoothstep(xf);
    let v = smoothstep(yf);
    let w = smoothstep(zf);

    let n000 = hash(xi, yi, zi);
    let n100 = hash(xi + 1, yi, zi);
    let n010 = hash(xi, yi + 1, zi);
    let n110 = hash(xi + 1, yi + 1, zi);
    let n001 = hash(xi, yi, zi + 1);
    let n101 = hash(xi + 1, yi, zi + 1);
    let n011 = hash(xi, yi + 1, zi + 1);
    let n111 = hash(xi + 1, yi + 1, zi + 1);

    let nx00 = lerp(n000, n100, u);
    let nx10 = lerp(n010, n110, u);
    let nx01 = lerp(n001, n101, u);
    let nx11 = lerp(n011, n111, u);

    let nxy0 = lerp(nx00, nx10, v);
    let nxy1 = lerp(nx01, nx11, v);

    lerp(nxy0, nxy1, w)
}

/// 2D Simplex noise
pub fn simplex2d(x: f32, y: f32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;

    let xf = x.fract();
    let yf = y.fract();

    let u = smoothstep(xf);
    let v = smoothstep(yf);

    let n00 = hash(xi, yi, 0);
    let n10 = hash(xi + 1, yi, 0);
    let n01 = hash(xi, yi + 1, 0);
    let n11 = hash(xi + 1, yi + 1, 0);

    let nx0 = lerp(n00, n10, u);
    let nx1 = lerp(n01, n11, u);

    lerp(nx0, nx1, v)
}

/// Multi-octave 3D noise (fBm)
pub fn octaves_3d(x: f32, y: f32, z: f32, octaves: u32, persistence: f32, lacunarity: f32) -> f32 {
    let mut total = 0.0;
    let mut frequency = 1.0;
    let mut amplitude = 1.0;
    let mut max_value = 0.0;

    for _ in 0..octaves {
        total += amplitude * simplex3d(x * frequency, y * frequency, z * frequency);
        max_value += amplitude;
        amplitude *= persistence;
        frequency *= lacunarity;
    }

    total / max_value
}
