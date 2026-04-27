//! PBR Material Integration Test
//!
//! Verifies that PbrMaterialManager can manage materials and create valid BindGroups
//! for use in the rendering pipeline.
//!
//! Rust guideline compliant 2026-02-21

#[cfg(test)]
mod pbr_tests {
    use cuii3d_render::pbr_material_manager::{PbrMaterialManager, PbrMaterialSet};
    use std::fs::{self, File};
    use std::io::Write;
    use std::sync::Arc;
    use wgpu::{DeviceDescriptor, InstanceDescriptor, SamplerDescriptor, TextureFormat};

    /// Request a headless (no surface) wgpu device for offline testing.
    fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            compatible_surface: None,
            force_fallback_adapter: true,
        }))
        .ok()?;
        Some(pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?)
    }

    #[test]
    fn test_pbr_material_integration() {
        let Some((device, queue)) = headless_device() else {
            return;
        };

        let mut manager = PbrMaterialManager::new(&device);
        let sampler = device.create_sampler(&SamplerDescriptor::default());

        // 1. Create a temporary material directory structure
        let temp_root = std::env::temp_dir().join("pbr_integration_test");
        if temp_root.exists() {
            fs::remove_dir_all(&temp_root).unwrap();
        }
        fs::create_dir_all(&temp_root).unwrap();

        let mat_folder = temp_root.join("test_mat");
        fs::create_dir_all(&mat_folder).unwrap();

        // 2. Create a dummy .ntc file with valid header
        let ntc_path = mat_folder.join("basecolor.ntc");
        let mut file = File::create(&ntc_path).unwrap();

        let width: u32 = 4;
        let height: u32 = 4;
        let channels: u32 = 4;
        let hidden_dim: u32 = 16;
        let layers: u32 = 2;

        file.write_all(&width.to_le_bytes()).unwrap();
        file.write_all(&height.to_le_bytes()).unwrap();
        file.write_all(&channels.to_le_bytes()).unwrap();
        file.write_all(&hidden_dim.to_le_bytes()).unwrap();
        file.write_all(&layers.to_le_bytes()).unwrap();

        // Latent tensor: width * height * 16 * 4 bytes
        let latent_size = (width * height * 16) as usize;
        let latent_data = vec![0u8; latent_size * 4];
        file.write_all(&latent_data).unwrap();

        // Weights: dummy data
        let weights_data = vec![0u8; 1024];
        file.write_all(&weights_data).unwrap();
        file.sync_all().unwrap();

        // 3. Load materials through the pipeline
        let res = manager.load_materials(&device, &queue, &temp_root);
        assert!(res.is_ok(), "Failed to load materials: {:?}", res.err());

        // 4. Verify that the material was loaded and a BindGroup can be created
        let bg = manager.create_bind_group(&device, &sampler);
        assert!(
            bg.is_some(),
            "PbrMaterialManager should produce a valid BindGroup for loaded NTC material"
        );

        // Cleanup
        let _ = fs::remove_dir_all(&temp_root);
    }
}
