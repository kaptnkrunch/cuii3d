use crate::game::loadout::Loadout;
use crate::game::weapons::WeaponTier;
use crate::generative::GenerativeModel;
use std::sync::Arc;
use wgpu::Buffer;

pub struct GltfMesh {
    pub vertex_buffer: Arc<Buffer>,
    pub index_buffer: Arc<Buffer>,
    pub index_count: u32,
}

impl Clone for GltfMesh {
    fn clone(&self) -> Self {
        Self {
            vertex_buffer: Arc::clone(&self.vertex_buffer),
            index_buffer: Arc::clone(&self.index_buffer),
            index_count: self.index_count,
        }
    }
}

impl GltfMesh {
    pub fn load(_path: &str, _device: &wgpu::Device, _queue: &wgpu::Queue) -> Self {
        let vb = _device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("placeholder"),
            size: 0,
            usage: wgpu::BufferUsages::empty(),
            mapped_at_creation: false,
        });
        let ib = _device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("placeholder"),
            size: 0,
            usage: wgpu::BufferUsages::empty(),
            mapped_at_creation: false,
        });
        Self {
            vertex_buffer: Arc::new(vb),
            index_buffer: Arc::new(ib),
            index_count: 0,
        }
    }

    #[allow(dead_code)]
    pub fn from_vertices(_device: &wgpu::Device, _queue: &wgpu::Queue) -> Self {
        let vb = _device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("placeholder"),
            size: 0,
            usage: wgpu::BufferUsages::empty(),
            mapped_at_creation: false,
        });
        let ib = _device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("placeholder"),
            size: 0,
            usage: wgpu::BufferUsages::empty(),
            mapped_at_creation: false,
        });
        Self {
            vertex_buffer: Arc::new(vb),
            index_buffer: Arc::new(ib),
            index_count: 0,
        }
    }

    #[allow(dead_code)]
    pub fn scale(&mut self, _scale: f32) {}

    #[allow(dead_code)]
    pub fn add_crystalline_material(&mut self) {}
}

pub struct AssetManager {
    pub generative: GenerativeModel,
    pub models: std::collections::HashMap<String, GltfMesh>,
    pub lattice_crystals: Vec<GltfMesh>,
    pub procedural_sdf_assets:
        std::collections::HashMap<String, cuii3d_render::MapSdfScene>,
}

impl AssetManager {
    pub fn load_all(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let mut manager = Self {
            generative: GenerativeModel::new(0xC0FFEE),
            models: std::collections::HashMap::new(),
            lattice_crystals: vec![],
            procedural_sdf_assets: std::collections::HashMap::new(),
        };

        let gen = &mut manager.generative.lattice_generator;

        manager
            .lattice_crystals
            .push(gen.generate_block(1.0, device, queue));
        manager
            .lattice_crystals
            .push(gen.generate_beehive(1.2, device, queue));
        manager
            .lattice_crystals
            .push(gen.generate_glider(1.8, device, queue));
        manager
            .lattice_crystals
            .push(gen.generate_spaceship(1.6, device, queue));
        manager
            .lattice_crystals
            .push(gen.generate_breeder(2.5, device, queue));
        manager
            .lattice_crystals
            .push(gen.generate_oscillator(1.4, device, queue));

        // Store references to lattice crystals - cloning is expensive so use indices
        // The lattice_crystals Vec holds the actual meshes
        manager
            .models
            .insert("lattice_block".into(), GltfMesh::load("", device, queue));
        manager
            .models
            .insert("lattice_beehive".into(), GltfMesh::load("", device, queue));
        manager
            .models
            .insert("lattice_glider".into(), GltfMesh::load("", device, queue));
        manager.models.insert(
            "lattice_spaceship".into(),
            GltfMesh::load("", device, queue),
        );
        manager
            .models
            .insert("lattice_breeder".into(), GltfMesh::load("", device, queue));
        manager.models.insert(
            "lattice_oscillator".into(),
            GltfMesh::load("", device, queue),
        );

        manager.models.insert(
            "stormguard_fighter".into(),
            GltfMesh::load("assets/models/stormguard/fighter.glb", device, queue),
        );
        manager.models.insert(
            "ironclad_tank".into(),
            GltfMesh::load("assets/models/ironclad/tank.glb", device, queue),
        );
        manager.models.insert(
            "shadowtech_stealth".into(),
            GltfMesh::load("assets/models/shadowtech/stealth.glb", device, queue),
        );

        manager
    }

    pub fn get_lattice_pattern(&self, pattern: &str) -> Option<&GltfMesh> {
        match pattern {
            "block" => self.lattice_crystals.get(0),
            "beehive" => self.lattice_crystals.get(1),
            "glider" => self.lattice_crystals.get(2),
            "spaceship" => self.lattice_crystals.get(3),
            "breeder" => self.lattice_crystals.get(4),
            "oscillator" => self.lattice_crystals.get(5),
            _ => self.lattice_crystals.get(0),
        }
    }

    pub fn generate_procedural_weapon(
        &mut self,
        id: &str,
        faction: crate::generative::sdf_generator::FactionProfile,
        tier: f32,
    ) {
        let scene = self.generative.sdf_generator.generate_weapon(faction, tier);
        self.procedural_sdf_assets.insert(id.to_string(), scene);
    }

    pub fn generate_procedural_grenade(
        &mut self,
        id: &str,
        faction: crate::generative::sdf_generator::FactionProfile,
    ) {
        let scene = self.generative.sdf_generator.generate_grenade(faction);
        self.procedural_sdf_assets.insert(id.to_string(), scene);
    }

    fn tier_to_f32(tier: WeaponTier) -> f32 {
        match tier {
            WeaponTier::Common => 1.0,
            WeaponTier::Uncommon => 1.2,
            WeaponTier::Rare => 1.5,
            WeaponTier::Epic => 2.0,
            WeaponTier::Legendary => 3.0,
        }
    }

    /// Generates all procedural SDF assets for a given loadout and faction.
    pub fn populate_loadout_assets(
        &mut self,
        player_id: &str,
        faction: crate::generative::sdf_generator::FactionProfile,
        loadout: &Loadout,
    ) {
        let weapons = [
            (&format!("{}_primary", player_id), &loadout.primary),
            (&format!("{}_secondary", player_id), &loadout.secondary),
            (&format!("{}_melee", player_id), &loadout.melee),
        ];

        for (id, weapon) in weapons {
            let tier_val = Self::tier_to_f32(weapon.tier);
            let mut scene = self
                .generative
                .sdf_generator
                .generate_weapon(faction, tier_val);

            for attachment in &weapon.attachments {
                self.generative
                    .sdf_generator
                    .apply_visual_attachment(&mut scene, attachment, faction);
            }

            self.procedural_sdf_assets.insert(id.to_string(), scene);
        }

        self.generate_procedural_grenade(&format!("{}_grenade", player_id), faction);
    }

    pub fn load_preset_weapon(
        &mut self,
        id: &str,
        faction: crate::generative::sdf_generator::FactionProfile,
    ) {
        let scene = self
            .generative
            .sdf_generator
            .load_preset_weapon(id, faction);
        self.procedural_sdf_assets.insert(id.to_string(), scene);
    }
}
