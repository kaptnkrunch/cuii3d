//! Phase 4 integration test — Asset pipeline & hot-reload.
//!
//! Tests: texture baking, mip generation, shader pre-compilation,
//! mesh deduplication, incremental baking manifest.

#[cfg(test)]
mod asset_tests {
    use rustengine_tools::{
        AssetBaker, BakerConfig, BakeManifest, TexFormat,
        bake_texture, optimize_vertex_cache, compile_wgsl_to_spirv,
    };
    use std::fs;
    use std::path::Path;

    // ── Texture baker ─────────────────────────────────────────────────────────

    #[test]
    fn bake_texture_rgba8_identity() {
        let w = 4u32; let h = 4u32;
        let rgba: Vec<u8> = (0..w*h*4).map(|i| (i % 256) as u8).collect();
        let result = bake_texture(&rgba, w, h, TexFormat::Rgba8, 1);
        assert_eq!(result.mips.len(), 1);
        assert_eq!(result.mips[0], rgba, "RGBA8 identity must return input unchanged");
    }

    #[test]
    fn bake_texture_generates_mip_chain() {
        let w = 32u32; let h = 32u32;
        let rgba = vec![128u8; (w * h * 4) as usize];
        let result = bake_texture(&rgba, w, h, TexFormat::Rgba8, 0);
        // log2(32) + 1 = 6 mip levels
        assert_eq!(result.mips.len(), 6, "32×32 must produce 6 mip levels");
    }

    #[test]
    fn bake_texture_mip_sizes_halve() {
        let w = 16u32; let h = 16u32;
        let rgba = vec![200u8; (w * h * 4) as usize];
        let result = bake_texture(&rgba, w, h, TexFormat::Rgba8, 0);
        // mip 0 = 16×16×4 = 1024
        // mip 1 =  8× 8×4 = 256
        // mip 2 =  4× 4×4 = 64
        assert_eq!(result.mips[0].len(), 1024);
        assert_eq!(result.mips[1].len(),  256);
        assert_eq!(result.mips[2].len(),   64);
    }

    #[test]
    fn bake_texture_bc7_output_size() {
        let w = 8u32; let h = 8u32;
        let rgba = vec![0u8; (w * h * 4) as usize];
        let result = bake_texture(&rgba, w, h, TexFormat::Bc7, 1);
        // BC7: (8/4)×(8/4) = 4 blocks × 16 bytes = 64 bytes
        assert_eq!(result.mips[0].len(), 64, "BC7 8×8 → 4 blocks × 16 bytes");
    }

    #[test]
    fn bake_texture_astc_output_size() {
        let w = 8u32; let h = 8u32;
        let rgba = vec![128u8; (w * h * 4) as usize];
        let result = bake_texture(&rgba, w, h, TexFormat::Astc4x4, 1);
        assert_eq!(result.mips[0].len(), 64, "ASTC 4×4 8×8 → 4 blocks × 16 bytes");
    }

    #[test]
    fn bake_texture_max_mips_respected() {
        let rgba = vec![0u8; 256 * 256 * 4];
        let result = bake_texture(&rgba, 256, 256, TexFormat::Rgba8, 3);
        assert_eq!(result.mips.len(), 3, "max_mips=3 must clamp mip chain to 3");
    }

    // ── Mesh optimiser ────────────────────────────────────────────────────────

    #[test]
    fn optimize_mesh_deduplicates_vertices() {
        // Triangle with 3 identical vertices sharing position (0,0,0)
        let pos = vec![[0.0_f32, 0.0, 0.0]; 6];
        let nor = vec![[0.0_f32, 1.0, 0.0]; 6];
        let uvs = vec![[0.0_f32, 0.0]; 6];
        let idx: Vec<u32> = (0..6).collect();

        let mesh = optimize_vertex_cache(&idx, &pos, &nor, &uvs);
        assert!(mesh.positions.len() < 6, "duplicate vertices must be merged");
    }

    #[test]
    fn optimize_mesh_preserves_triangle_count() {
        let pos = vec![[0.0f32,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];
        let nor = vec![[0.0f32,0.0,1.0]; 3];
        let uvs = vec![[0.0f32,0.0]; 3];
        let idx = vec![0u32, 1, 2];

        let mesh = optimize_vertex_cache(&idx, &pos, &nor, &uvs);
        assert_eq!(mesh.indices.len(), 3, "must keep 3 indices for a single triangle");
    }

    // ── WGSL → SPIR-V ────────────────────────────────────────────────────────

    #[test]
    fn compile_simple_vertex_shader() {
        let wgsl = r#"
@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-0.5, -0.5),
        vec2<f32>( 0.5, -0.5),
        vec2<f32>( 0.0,  0.5),
    );
    return vec4<f32>(pos[vi], 0.0, 1.0);
}
"#;
        let spirv = compile_wgsl_to_spirv(wgsl, "test_vs");
        assert!(spirv.is_ok(), "simple vertex shader must compile: {:?}", spirv.err());
        let words = spirv.unwrap();
        assert!(!words.is_empty(), "SPIR-V output must not be empty");
        // SPIR-V magic: 0x07230203
        assert_eq!(words[0], 0x07230203, "first word must be SPIR-V magic");
    }

    #[test]
    fn compile_fragment_shader() {
        let wgsl = r#"
@fragment
fn fs_main() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
"#;
        let result = compile_wgsl_to_spirv(wgsl, "test_fs");
        assert!(result.is_ok(), "fragment shader must compile: {:?}", result.err());
    }

    #[test]
    fn compile_invalid_wgsl_returns_error() {
        let bad_wgsl = "this is not valid WGSL at all !!!";
        let result = compile_wgsl_to_spirv(bad_wgsl, "invalid");
        assert!(result.is_err(), "invalid WGSL must return Err");
    }

    // ── BakeManifest incremental ──────────────────────────────────────────────

    #[test]
    fn manifest_needs_bake_when_missing() {
        let m = BakeManifest::new();
        assert!(m.needs_bake("some/asset.png", 12345), "unknown asset always needs bake");
    }

    #[test]
    fn manifest_skip_when_up_to_date() {
        use rustengine_tools::asset_baker::ManifestEntry;
        let mut m = BakeManifest::new();
        m.upsert(ManifestEntry {
            source_path:  "tex.png".to_string(),
            output_path:  "tex.bc7".to_string(),
            asset_type:   "texture".to_string(),
            size_bytes:   1024,
            source_mtime: 1000,
            baked_mtime:  1001,
        });
        // same mtime → no bake needed
        assert!(!m.needs_bake("tex.png", 1000), "up-to-date asset must not be re-baked");
        // newer source → bake needed
        assert!(m.needs_bake("tex.png", 2000), "updated source must trigger rebake");
    }

    #[test]
    fn manifest_save_and_load_roundtrip() {
        let dir = tempdir();
        let path = dir.join("manifest.json");

        use rustengine_tools::asset_baker::ManifestEntry;
        let mut m = BakeManifest::new();
        m.upsert(ManifestEntry {
            source_path:  "a.png".to_string(),
            output_path:  "a.bc7".to_string(),
            asset_type:   "texture".to_string(),
            size_bytes:   512,
            source_mtime: 100,
            baked_mtime:  101,
        });
        m.save(&path).expect("manifest save must succeed");

        let loaded = BakeManifest::load(&path).expect("manifest load must succeed");
        assert_eq!(loaded.entries.len(), 1);
        assert_eq!(loaded.entries[0].source_path, "a.png");
    }

    // ── Full baker: bake a temp PNG ───────────────────────────────────────────

    #[test]
    fn baker_bakes_png_to_bc7() {
        let src_dir = tempdir();
        let out_dir = tempdir();

        // Write a minimal 4×4 RGBA PNG
        let png_path = src_dir.join("test.png");
        write_test_png(&png_path, 4, 4);

        let config = BakerConfig {
            tex_format: TexFormat::Bc7,
            max_mips:   1,
            incremental: false,
            ..BakerConfig::default()
        };
        let baker = AssetBaker::new(config);
        let manifest = baker.bake_all(
            src_dir.to_str().unwrap(),
            out_dir.to_str().unwrap(),
        ).expect("bake_all must succeed");

        assert!(!manifest.entries.is_empty(), "at least one asset must be baked");
        let entry = &manifest.entries[0];
        assert_eq!(entry.asset_type, "texture");
        assert!(Path::new(&entry.output_path).exists(), "output file must exist");
    }

    // ── Helpers ───────────────────────────────────────────────────────────────

    fn tempdir() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "rustengine_test_{}", std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()
        ));
        fs::create_dir_all(&path).ok();
        path
    }

    fn write_test_png(path: &Path, w: u32, h: u32) {
        use std::io::BufWriter;
        let file = fs::File::create(path).unwrap();
        let ref mut writer = BufWriter::new(file);
        let mut encoder = png::Encoder::new(writer, w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        let data: Vec<u8> = (0..w * h * 4).map(|i| (i % 256) as u8).collect();
        writer.write_image_data(&data).unwrap();
    }
}
