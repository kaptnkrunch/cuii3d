use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

static RESOURCE_ID_GEN: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceType {
    Buffer,
    Texture,
    BindGroup,
    TextureView,
}

#[derive(Debug)]
pub struct ResourceInfo {
    pub id: u64,
    pub rtype: ResourceType,
    pub label: Option<String>,
}

pub struct ResourceTracker {
    pub active_resources: HashMap<u64, ResourceInfo>,
}

impl ResourceTracker {
    pub fn new() -> Self {
        Self { active_resources: HashMap::new() }
    }

    pub fn track(&mut self, rtype: ResourceType, label: Option<&str>) -> u64 {
        let id = RESOURCE_ID_GEN.fetch_add(1, Ordering::SeqCst);
        self.active_resources.insert(
            id,
            ResourceInfo {
                id,
                rtype,
                label: label.map(|s| s.to_string()),
            },
        );
        id
    }

    pub fn untrack(&mut self, id: u64) {
        self.active_resources.remove(&id);
    }

    pub fn count(&self, rtype: ResourceType) -> usize {
        self.active_resources.values().filter(|r| r.rtype == rtype).count()
    }
}
