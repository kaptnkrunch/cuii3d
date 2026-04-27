//! SDF Scene container for L2 coordination.

use cuii3d_common::sdf_types::{SdfLayer, SdfPrimitiveDef};

#[derive(Debug, Clone)]
pub struct MapSdfScene {
    pub primitives: Vec<SdfPrimitiveDef>,
    pub layers: std::collections::HashMap<SdfLayer, Vec<usize>>,
}

impl MapSdfScene {
    pub fn new() -> Self {
        Self {
            primitives: Vec::new(),
            layers: std::collections::HashMap::new(),
        }
    }

    pub fn push(&mut self, layer: SdfLayer, prim: SdfPrimitiveDef) {
        let idx = self.primitives.len();
        self.primitives.push(prim);
        self.layers.entry(layer).or_default().push(idx);
    }

    pub fn primitives_mut(&mut self) -> &mut [SdfPrimitiveDef] {
        &mut self.primitives
    }
}
