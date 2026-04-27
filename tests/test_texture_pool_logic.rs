// Simple test to verify texture pool logic
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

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
            // Move key to front of LRU (most recently used)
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

        // Evict if at capacity (LRU policy)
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

    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

fn mock_texture() -> Arc<MockTextureView> {
    Arc::new(MockTextureView)
}

fn main() {
    // Test 1: Basic pool creation
    let pool: TexturePool = TexturePool::new(10);
    assert_eq!(pool.capacity(), 10);
    assert_eq!(pool.size(), 0);
    println!("✓ Test 1: Basic pool creation passed");

    // Test 2: Insertion and retrieval
    let mut pool = TexturePool::new(5);
    let texture = pool.get_or_insert("tex1", || mock_texture());
    assert!(pool.get("tex1").is_some());
    assert_eq!(pool.size(), 1);
    println!("✓ Test 2: Insertion and retrieval passed");

    // Test 3: LRU eviction policy
    let mut pool = TexturePool::new(2);
    pool.get_or_insert("tex1", || mock_texture());
    pool.get_or_insert("tex2", || mock_texture());
    pool.get_or_insert("tex3", || mock_texture());

    assert!(pool.get("tex1").is_none());
    assert!(pool.get("tex2").is_some());
    assert!(pool.get("tex3").is_some());
    assert_eq!(pool.size(), 2);
    println!("✓ Test 3: LRU eviction policy passed");

    // Test 4: Access order updates LRU
    let mut pool = TexturePool::new(3);
    pool.get_or_insert("tex1", || mock_texture());
    pool.get_or_insert("tex2", || mock_texture());
    pool.get_or_insert("tex3", || mock_texture());

    // Access tex1 again
    pool.get("tex1").unwrap();

    // Insert tex4, should evict tex2 (not tex1)
    pool.get_or_insert("tex4", || mock_texture());

    assert!(pool.get("tex1").is_some());
    assert!(pool.get("tex2").is_none());
    assert!(pool.get("tex3").is_some());
    assert!(pool.get("tex4").is_some());
    println!("✓ Test 4: Access order updates LRU passed");

    // Test 5: Edge case - empty pool
    let mut pool: TexturePool = TexturePool::new(5);
    assert!(pool.get("nonexistent").is_none());
    assert!(!pool.get_or_insert("tex1", || mock_texture()).as_ref() as *const _ as usize == 0);
    println!("✓ Test 5: Edge case - empty pool passed");

    // Test 6: Edge case - capacity zero
    let mut pool: TexturePool = TexturePool::new(0);
    pool.get_or_insert("tex1", || mock_texture());
    assert!(pool.get("tex1").is_none());
    assert_eq!(pool.size(), 0);
    println!("✓ Test 6: Edge case - capacity zero passed");

    // Test 7: Duplicate insertion
    let mut pool = TexturePool::new(5);
    let tex1_v1 = pool.get_or_insert("tex1", || mock_texture());
    let tex1_v2 = pool.get_or_insert("tex1", || mock_texture());
    assert_eq!(Arc::as_ptr(&tex1_v1), Arc::as_ptr(&tex1_v2));
    assert_eq!(pool.size(), 1);
    println!("✓ Test 7: Duplicate insertion passed");

    // Test 8: Complex sequence
    let mut pool = TexturePool::new(3);
    pool.get_or_insert("A", || mock_texture());
    pool.get_or_insert("B", || mock_texture());
    pool.get_or_insert("C", || mock_texture());
    pool.get("A").unwrap();
    pool.get_or_insert("D", || mock_texture());

    assert!(pool.get("A").is_some());
    assert!(pool.get("B").is_none());
    assert!(pool.get("C").is_some());
    assert!(pool.get("D").is_some());
    println!("✓ Test 8: Complex sequence passed");

    // Test 9: Explicit removal
    let mut pool = TexturePool::new(5);
    pool.get_or_insert("tex1", || mock_texture());
    pool.get_or_insert("tex2", || mock_texture());
    assert!(pool.remove("tex1"));
    assert!(!pool.remove("tex1"));
    assert!(pool.get("tex1").is_none());
    assert!(pool.get("tex2").is_some());
    assert_eq!(pool.size(), 1);
    println!("✓ Test 9: Explicit removal passed");

    // Test 10: Clear
    let mut pool = TexturePool::new(5);
    pool.get_or_insert("tex1", || mock_texture());
    pool.get_or_insert("tex2", || mock_texture());
    pool.clear();
    assert_eq!(pool.size(), 0);
    assert!(pool.get("tex1").is_none());
    assert!(pool.get("tex2").is_none());
    println!("✓ Test 10: Clear passed");

    println!("\n✅ All tests passed!");
}

impl Drop for MockTextureView {
    fn drop(&mut self) {}
}

// Add remove and clear methods for the test
impl TexturePool {
    pub fn remove(&mut self, key: &str) -> bool {
        if self.textures.remove(key).is_some() {
            if let Some(pos) = self.lru_order.iter().position(|k| k == key) {
                self.lru_order.remove(pos);
            }
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.textures.clear();
        self.lru_order.clear();
    }
}
