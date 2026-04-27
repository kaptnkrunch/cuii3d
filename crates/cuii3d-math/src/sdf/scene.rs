//! SDF Scene container for L1 Foundation.

use cuii3d_common::sdf_types::{SdfLayer, SdfPrimitiveDef};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct MapSdfScene {
    pub primitives: Vec<SdfPrimitiveDef>,
    pub layers: HashMap<SdfLayer, Vec<usize>>,
}

impl MapSdfScene {
    pub fn new() -> Self {
        Self {
            primitives: Vec::new(),
            layers: HashMap::new(),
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
