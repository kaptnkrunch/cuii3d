use wgpu::Adapter;

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub vram_bytes: u64,
    pub is_integrated: bool,
}

impl DeviceInfo {
    pub async fn query(adapter: &Adapter) -> Self {
        let info = adapter.get_info();
        
        let is_integrated = info.name.to_lowercase().contains("integrated")
            || info.name.to_lowercase().contains("intel")
            || info.name.to_lowercase().contains("amd radeon");

        Self {
            name: info.name,
            vendor_id: info.vendor,
            device_id: info.device,
            vram_bytes: 0,
            is_integrated,
        }
    }

    pub fn vendor_name(&self) -> &'static str {
        match self.vendor_id {
            0x10DE => "NVIDIA",
            0x1002 => "AMD",
            0x8086 => "Intel",
            _ => "Unknown",
        }
    }

    pub fn is_nvidia(&self) -> bool {
        self.vendor_id == 0x10DE
    }

    pub fn is_amd(&self) -> bool {
        self.vendor_id == 0x1002
    }

    pub fn is_intel(&self) -> bool {
        self.vendor_id == 0x8086
    }

    pub fn vram_gb(&self) -> f64 {
        self.vram_bytes as f64 / (1024.0 * 1024.0 * 1024.0)
    }
}

impl std::fmt::Display for DeviceInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} ({} {})",
            self.name,
            self.vendor_name(),
            if self.is_integrated { "Integrated" } else { "Discrete" }
        )
    }
}

// Rust guideline compliant 2026-02-21
