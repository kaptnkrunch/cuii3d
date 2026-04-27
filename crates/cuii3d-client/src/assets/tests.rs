//! Tests for glTF loader and asset pipeline

#[cfg(test)]
mod tests {
    use crate::assets::{
        async_loader::*, bvh::*, draco::*, gltf_loader::*, ktx2::*, lod::*, material_instancing::*,
    };

    #[test]
    fn test_gltf_scene_default() {
        let scene = GltfScene::new();
        assert_eq!(scene.meshes.len(), 0);
        assert_eq!(scene.materials.len(), 0);
        assert_eq!(scene.nodes.len(), 0);
        assert_eq!(scene.default_scene, 0);
    }

    #[test]
    fn test_gltf_material_default() {
        let mat = GltfMaterial::default();
        assert_eq!(mat.base_color, [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(mat.metallic_factor, 0.0);
        assert_eq!(mat.roughness_factor, 1.0);
        assert_eq!(mat.emissive_factor, [0.0, 0.0, 0.0]);
        assert!(matches!(mat.alpha_mode, AlphaMode::Opaque));
        assert!(!mat.double_sided);
    }

    #[test]
    fn test_vertex_is_pod() {
        assert!(std::mem::size_of::<Vertex>() == 64);
        assert!(bytemuck::try_cast_slice::<Vertex, u8>(&[]).is_ok());
    }

    #[test]
    fn test_ktx2_magic_bytes() {
        let valid = [
            0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
        ];
        assert!(is_ktx2(&valid));

        let invalid = [0x00; 12];
        assert!(!is_ktx2(&invalid));
    }

    #[test]
    fn test_draco_magic_detection() {
        let draco_data = b"DRACOcompressed";
        assert!(is_draco_compressed(draco_data));

        let normal_data = b"not compressed";
        assert!(!is_draco_compressed(normal_data));
    }

    #[test]
    fn test_lod_group_auto_generation() {
        use glam::Vec3;

        let vertices = vec![Vertex {
            position: [0.0, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            tangent: [1.0, 0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
            color: [1.0, 1.0, 1.0, 1.0],
        }];
        let indices = vec![0, 1, 2, 3, 4, 5];

        let lod = LodGroup::generate_auto_lods(Vec3::ZERO, &vertices, &indices);

        assert_eq!(lod.levels.len(), 3);
        assert_eq!(lod.levels[0].max_distance, 10.0);
        assert_eq!(lod.levels[1].max_distance, 50.0);
        assert_eq!(lod.levels[2].max_distance, f32::MAX);
    }

    #[test]
    fn test_lod_selection_by_distance() {
        use glam::Vec3;

        let mut lod = LodGroup::new(Vec3::ZERO);
        lod.add_level(10.0, vec![0, 1, 2]);
        lod.add_level(50.0, vec![0, 1]);
        lod.add_level(f32::MAX, vec![0]);

        assert_eq!(
            lod.get_lod_for_distance(5.0).unwrap().mesh_indices,
            vec![0, 1, 2]
        );
        assert_eq!(
            lod.get_lod_for_distance(25.0).unwrap().mesh_indices,
            vec![0, 1]
        );
        assert_eq!(
            lod.get_lod_for_distance(100.0).unwrap().mesh_indices,
            vec![0]
        );
    }

    #[test]
    fn test_material_batcher() {
        let mut batcher = MaterialBatcher::new();

        let instance1 = InstanceData {
            model_matrix: [[1.0; 4]; 4],
            normal_matrix: [[1.0; 3]; 3],
            material_index: 0,
            _pad: [0; 3],
        };

        let instance2 = InstanceData {
            model_matrix: [[2.0; 4]; 4],
            normal_matrix: [[2.0; 3]; 3],
            material_index: 0,
            _pad: [0; 3],
        };

        let instance3 = InstanceData {
            model_matrix: [[3.0; 4]; 4],
            normal_matrix: [[3.0; 3]; 3],
            material_index: 1,
            _pad: [0; 3],
        };

        batcher.add_instance(0, instance1);
        batcher.add_instance(0, instance2);
        batcher.add_instance(1, instance3);

        assert_eq!(batcher.total_draw_calls, 3);
        assert_eq!(batcher.batch_count(), 2);

        let batches = batcher.get_batches();
        assert_eq!(batches.len(), 2);
        assert_eq!(batches[0].0, 0);
        assert_eq!(batches[0].1.len(), 2);
        assert_eq!(batches[1].0, 1);
        assert_eq!(batches[1].1.len(), 1);

        batcher.clear();
        assert_eq!(batcher.batch_count(), 0);
    }

    #[test]
    fn test_load_progress() {
        let mut progress = LoadProgress::new(10);
        assert_eq!(progress.percent_complete(), 0.0);
        assert!(!progress.is_complete());

        progress.completed_files = 5;
        assert_eq!(progress.percent_complete(), 0.5);

        progress.completed_files = 10;
        assert!(progress.is_complete());
        assert_eq!(progress.percent_complete(), 1.0);
    }

    #[test]
    fn test_ktx2_format_to_wgpu() {
        assert_eq!(
            Ktx2Format::Bc1Unorm.to_wgpu_format(),
            Some(wgpu::TextureFormat::Bc1RgbaUnormSrgb)
        );
        assert_eq!(
            Ktx2Format::Bc3Unorm.to_wgpu_format(),
            Some(wgpu::TextureFormat::Bc3RgbaUnormSrgb)
        );
        assert_eq!(
            Ktx2Format::Bc7Unorm.to_wgpu_format(),
            Some(wgpu::TextureFormat::Bc7RgbaUnormSrgb)
        );
        assert_eq!(
            Ktx2Format::Rgba8Unorm.to_wgpu_format(),
            Some(wgpu::TextureFormat::Rgba8UnormSrgb)
        );
        assert_eq!(Ktx2Format::Astc4x4Unorm.to_wgpu_format(), None);
    }

    #[test]
    fn test_aabb_operations() {
        let mut aabb = Aabb::empty();
        aabb.expand(glam::Vec3::new(0.0, 0.0, 0.0));
        aabb.expand(glam::Vec3::new(1.0, 1.0, 1.0));

        assert_eq!(aabb.min, glam::Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(aabb.max, glam::Vec3::new(1.0, 1.0, 1.0));
        assert!(aabb.contains_point(glam::Vec3::new(0.5, 0.5, 0.5)));
        assert!(!aabb.contains_point(glam::Vec3::new(2.0, 2.0, 2.0)));
    }

    #[test]
    fn test_bvh_builder() {
        let triangles = vec![
            Triangle {
                v0: glam::Vec3::new(0.0, 0.0, 0.0),
                v1: glam::Vec3::new(1.0, 0.0, 0.0),
                v2: glam::Vec3::new(0.5, 1.0, 0.0),
                index: 0,
            },
            Triangle {
                v0: glam::Vec3::new(2.0, 0.0, 0.0),
                v1: glam::Vec3::new(3.0, 0.0, 0.0),
                v2: glam::Vec3::new(2.5, 1.0, 0.0),
                index: 1,
            },
        ];

        let mut builder = BvhBuilder::new();
        builder.build(&triangles);

        assert!(!builder.nodes.is_empty());
        assert!(builder.nodes[0].bb_min[0] <= 3.0);
        assert!(builder.nodes[0].bb_max[0] >= 0.0);
    }
}
