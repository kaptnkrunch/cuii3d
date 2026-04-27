//! CDN and P2P Sync for the mod system.
//!
//! Provides functionality to download `.cu` packages and sync mod registries
//! from remote HTTP servers.

use crate::{
    error::{ModError, Result},
    package::Meta,
};
use reqwest::blocking::Client;
use std::io::Read;

/// Configuration for a mod CDN provider.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CdnConfig {
    pub base_url: String,
    pub registry_path: String,
}

/// CDN client for fetching mod packages and metadata.
pub struct CdnClient {
    client: Client,
    config: CdnConfig,
}

impl CdnClient {
    /// Create a new CDN client.
    pub fn new(config: CdnConfig) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    /// Download a `.cu` package from the CDN by its mod ID.
    pub fn download_package(&self, mod_id: &str) -> Result<Vec<u8>> {
        let url = format!("{}/mods/{}.cu", self.config.base_url, mod_id);
        log::info!("cdn download: {}", url);

        let mut response =
            self.client.get(url).send().map_err(|e| {
                ModError::Network(format!("Failed to download mod {}: {}", mod_id, e))
            })?;

        if !response.status().is_success() {
            return Err(ModError::Network(format!(
                "CDN returned error {} for mod {}",
                response.status(),
                mod_id
            )));
        }

        let mut buffer = Vec::new();
        response
            .read_to_end(&mut buffer)
            .map_err(|e| ModError::Network(format!("Failed to read mod data: {}", e)))?;

        Ok(buffer)
    }

    /// Sync the mod registry to get a list of available mods.
    pub fn sync_registry(&self) -> Result<Vec<Meta>> {
        let url = format!("{}/{}", self.config.base_url, self.config.registry_path);
        log::info!("cdn sync registry: {}", url);

        let response = self
            .client
            .get(url)
            .send()
            .map_err(|e| ModError::Network(format!("Failed to fetch registry: {}", e)))?;

        if !response.status().is_success() {
            return Err(ModError::Network(format!(
                "CDN registry returned error {}",
                response.status()
            )));
        }

        let registry: Vec<Meta> = response.json().map_err(|e| ModError::InvalidPackage {
            reason: format!("Failed to parse registry JSON: {}", e),
        })?;

        Ok(registry)
    }
}
