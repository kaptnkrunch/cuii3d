use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct NtcBundle {
    pub latent_tensor: Vec<f32>,
    pub weights: Vec<f32>,
    pub width: u32,
    pub height: u32,
    pub channels: u32,
    pub mlp_hidden_dim: u32,
    pub mlp_layers: u32,
}

impl NtcBundle {
    pub fn from_file(path: &str) -> Result<Self, std::io::Error> {
        let data = std::fs::read(path)?;
        Self::from_bytes(&data)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, std::io::Error> {
        let mut offset = 0;

        let width = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        offset += 4;
        let height = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        offset += 4;
        let channels = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        offset += 4;
        let mlp_hidden_dim = u32::from_le_bytes([data[12], data[13], data[14], data[15]]);
        offset += 4;
        let mlp_layers = u32::from_le_bytes([data[16], data[17], data[18], data[19]]);
        offset += 4;

        let latent_size = (width * height * 16) as usize;
        let latent_tensor = data[offset..offset + latent_size]
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        offset += latent_size;

        let weights = data[offset..]
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();

        Ok(Self {
            latent_tensor,
            weights,
            width,
            height,
            channels,
            mlp_hidden_dim,
            mlp_layers,
        })
    }

    pub fn latent_size(&self) -> usize {
        (self.width * self.height * 16) as usize
    }

    pub fn output_size(&self) -> usize {
        (self.width * self.height * self.channels) as usize
    }
}

pub struct NtcLoader {
    cache: HashMap<String, NtcBundle>,
    gpu_cache: HashMap<String, Arc<wgpu::Texture>>,
}

impl NtcLoader {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
            gpu_cache: HashMap::new(),
        }
    }

    pub fn load(&mut self, path: &str) -> Result<NtcBundle, std::io::Error> {
        if let Some(bundle) = self.cache.get(path) {
            return Ok(bundle.clone());
        }

        let bundle = NtcBundle::from_file(path)?;
        self.cache.insert(path.to_string(), bundle.clone());
        Ok(bundle)
    }

    pub fn preload(&mut self, paths: &[String]) {
        for path in paths {
            if let Err(e) = self.load(path) {
                log::warn!("Failed to preload NTC: {} - {}", path, e);
            }
        }
    }

    pub fn clear_cache(&mut self) {
        self.cache.clear();
        self.gpu_cache.clear();
    }

    pub fn get_gpu_texture(&self, path: &str) -> Option<Arc<wgpu::Texture>> {
        self.gpu_cache.get(path).cloned()
    }

    pub fn insert_gpu_texture(&mut self, path: String, texture: Arc<wgpu::Texture>) {
        self.gpu_cache.insert(path, texture);
    }
}

impl Default for NtcLoader {
    fn default() -> Self {
        Self::new()
    }
}

// Rust guideline compliant 2026-02-21
