pub mod lattice;
pub mod sdf_generator;
#[cfg(test)]
mod sdf_generator_tests;

pub struct GenerativeModel {
    pub lattice_generator: lattice::LatticeGenerator,
    pub sdf_generator: sdf_generator::SdfGenerator,
}

impl GenerativeModel {
    pub fn new(seed: u64) -> Self {
        Self {
            lattice_generator: lattice::LatticeGenerator::new(seed),
            sdf_generator: sdf_generator::SdfGenerator::new(seed),
        }
    }

    /// Generate The Lattice crystalline assets at runtime (no need for pre-made .glb files)
    pub fn generate_lattice_pattern(
        &mut self,
        pattern_type: &str,
        scale: f32,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> crate::assets::manager::GltfMesh {
        match pattern_type {
            "glider" => self
                .lattice_generator
                .generate_glider_mesh(scale, device, queue),
            "breeder" => self
                .lattice_generator
                .generate_breeder_mesh(scale, device, queue),
            "oscillator" => self
                .lattice_generator
                .generate_oscillator_mesh(scale, device, queue),
            _ => self
                .lattice_generator
                .generate_crystal_cluster(scale, device, queue),
        }
    }
}
