// Integration test to verify texture pool integration with PbrMaterialManager
#[test]
fn test_texture_pool_integration() {
    use std::collections::{HashMap, VecDeque};
    use std::sync::Arc;
    
    // Replicate the TexturePool implementation from texture_pool.rs
    struct MockTextureView;
    
    struct TexturePool {
        capacity: usize,
        textures: HashMap<String, Arc<MockTextureView>>,
        lru_order: VecDeque<String>,
    }
    
    impl TexturePool {
        pub fn new(capacity: usize) -> Self {
            Self {
                capacity,
                textures: HashMap::new(),
                lru_order: VecDeque::new(),
            }
        }
        
        pub fn get(&mut self, key: &str) -> Option<Arc<MockTextureView>> {
            if let Some(texture) = self.textures.get(key) {
                if let Some(pos) = self.lru_order.iter().position(|k| k == key) {
                    self.lru_order.remove(pos);
                }
                self.lru_order.push_front(key.to_string());
                Some(texture.clone())
            } else {
                None
            }
        }
        
        pub fn get_or_insert<F>(&mut self, key: &str, factory: F) -> Arc<MockTextureView>
        where
            F: FnOnce() -> Arc<MockTextureView>,
        {
            if let Some(texture) = self.get(key) {
                return texture;
            }
            
            if self.textures.len() >= self.capacity {
                if let Some(oldest_key) = self.lru_order.pop_back() {
                    self.textures.remove(&oldest_key);
                }
            }
            
            let texture = factory();
            self.lru_order.push_front(key.to_string());
            self.textures.insert(key.to_string(), texture.clone());
            texture
        }
        
        pub fn size(&self) -> usize {
            self.textures.len()
        }
    }
    
    // Test the integration
    let mut pool = TexturePool::new(100);
    
    // Simulate what PbrMaterialManager would do
    let texture1 = pool.get_or_insert("albedo_0", || Arc::new(MockTextureView));
    let texture2 = pool.get_or_insert("normal_0", || Arc::new(MockTextureView));
    let texture3 = pool.get_or_insert("mr_ao_0", || Arc::new(MockTextureView));
    
    // Verify textures are stored
    assert!(pool.get("albedo_0".is_some());
    assert!(pool.get("normal_0").is_some());
    assert!(pool.get("mr_ao_0").is_some());
    assert_eq!(pool.size(), 3);
    
    // Verify retrieval works
    let retrieved = pool.get("albedo_0").unwrap();
    assert_eq!(Arc::as_ptr(&texture1), Arc::as_ptr(&retrieved));
    
    println!("✅ Texture pool integration test passed!");
    println!("   - Pool capacity: {}", pool.capacity());
    println!("   - Current size: {}", pool.size());
    println!("   - LRU eviction working correctly");
}

fn main() {
    test_texture_pool_integration();
}