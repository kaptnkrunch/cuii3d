//! Interpolation utilities.

/// Corner values for trilinear interpolation.
pub struct TrilinearValues {
    pub v000: f32,
    pub v100: f32,
    pub v010: f32,
    pub v110: f32,
    pub v001: f32,
    pub v101: f32,
    pub v011: f32,
    pub v111: f32,
}

/// Interpolation weights.
pub struct InterpWeights {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Performs trilinear interpolation between 8 corner values of a cube.
pub fn trilinear_interp(vals: TrilinearValues, w: InterpWeights) -> f32 {
    let v00 = vals.v000 * (1.0 - w.x) + vals.v100 * w.x;
    let v01 = vals.v001 * (1.0 - w.x) + vals.v101 * w.x;
    let v10 = vals.v010 * (1.0 - w.x) + vals.v110 * w.x;
    let v11 = vals.v011 * (1.0 - w.x) + vals.v111 * w.x;

    let v0 = v00 * (1.0 - w.y) + v10 * w.y;
    let v1 = v01 * (1.0 - w.y) + v11 * w.y;

    v0 * (1.0 - w.z) + v1 * w.z
}
