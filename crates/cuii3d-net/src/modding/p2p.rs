use crate::modding::dependency::Mod;
use std::collections::{HashMap, HashSet};

/// State of P2P mod synchronization
#[derive(Debug, Default)]
pub struct P2PSyncProtocol {
    pub known_mods: HashMap<String, Mod>,
    pub synced_peers: HashSet<String>,
}

impl P2PSyncProtocol {
    pub fn new() -> Self {
        Self::default()
    }

    /// Announces a mod to the network
    pub fn announce_mod(&mut self, mod_info: Mod) {
        self.known_mods.insert(mod_info.name.clone(), mod_info);
    }

    /// Requests a mod from a peer
    pub fn request_mod(&mut self, mod_name: &str, peer_id: &str) -> Option<Mod> {
        self.synced_peers.insert(peer_id.to_string());
        self.known_mods.get(mod_name).cloned()
    }

    /// Syncs overall state with another peer's known mods
    pub fn sync_state(&mut self, peer_mods: Vec<Mod>) {
        for m in peer_mods {
            self.known_mods.insert(m.name.clone(), m);
        }
    }
}

// Rust guideline compliant 2026-02-21
