//! Tests for the LRU Texture Pool implementation

use std::collections::HashMap;
use std::sync::Arc;
use std::vec;
use wgpu::TextureView;

use crate::render::texture_pool::TexturePool;

// Helper to create mock texture views for testing
fn mock_texture_view(id: u32) -> Arc<TextureView> {
    // In real usage, this would be an actual TextureView from wgpu
    // For testing, we use Arc::new with a dummy value
    Arc::new(unsafe { std::mem::zeroed() })
}

#[test]
fn test_pool_creation() {
    let pool: TexturePool = TexturePool::new(10);
    assert_eq!(pool.capacity(), 10);
    assert_eq!(pool.size(), 0);
}

#[test]
fn test_basic_insertion_and_retrieval() {
    let mut pool = TexturePool::new(5);

    // Insert a texture
    let texture = pool.get_or_insert("tex1", || mock_texture_view(1));
    assert!(pool.get("tex1").is_some());
    assert_eq!(pool.size(), 1);

    // Retrieve the same texture
    let retrieved = pool.get("tex1").unwrap();
    assert_eq!(Arc::as_ptr(&texture), Arc::as_ptr(&retrieved));
}

#[test]
fn test_lru_eviction_policy() {
    let mut pool = TexturePool::new(2);

    // Insert two textures
    pool.get_or_insert("tex1", || mock_texture_view(1));
    pool.get_or_insert("tex2", || mock_texture_view(2));

    // Pool is full, insert third texture - should evict tex1 (LRU)
    pool.get_or_insert("tex3", || mock_texture_view(3));

    // tex1 should be evicted
    assert!(pool.get("tex1").is_none());
    // tex2 and tex3 should be present
    assert!(pool.get("tex2").is_some());
    assert!(pool.get("tex3").is_some());
    assert_eq!(pool.size(), 2);
}

#[test]
fn test_access_order_updates_lru() {
    let mut pool = TexturePool::new(3);

    // Insert three textures
    pool.get_or_insert("tex1", || mock_texture_view(1));
    pool.get_or_insert("tex2", || mock_texture_view(2));
    pool.get_or_insert("tex3", || mock_texture_view(3));

    // Access tex1 again - it becomes MRU
    pool.get("tex1").unwrap();

    // Insert tex4 - should evict tex2 (LRU, not tex1)
    pool.get_or_insert("tex4", || mock_texture_view(4));

    assert!(pool.get("tex1").is_some());
    assert!(pool.get("tex2").is_none());
    assert!(pool.get("tex3").is_some());
    assert!(pool.get("tex4").is_some());
}

#[test]
fn test_edge_case_empty_pool() {
    let mut pool: TexturePool = TexturePool::new(5);

    // Try to get from empty pool
    assert!(pool.get("nonexistent").is_none());

    // Try to remove from empty pool
    assert!(!pool.remove("nonexistent"));
}

#[test]
fn test_edge_case_full_pool_single_item() {
    let mut pool = TexturePool::new(1);

    pool.get_or_insert("tex1", || mock_texture_view(1));

    // Pool is full, insert another - should evict tex1
    pool.get_or_insert("tex2", || mock_texture_view(2));

    assert!(pool.get("tex1").is_none());
    assert!(pool.get("tex2").is_some());
}

#[test]
fn test_edge_case_capacity_zero() {
    let mut pool: TexturePool = TexturePool::new(0);

    // With capacity 0, nothing should be stored
    pool.get_or_insert("tex1", || mock_texture_view(1));

    // Should not be retrievable
    assert!(pool.get("tex1").is_none());
    assert_eq!(pool.size(), 0);
}

#[test]
fn test_explicit_removal() {
    let mut pool = TexturePool::new(5);

    pool.get_or_insert("tex1", || mock_texture_view(1));
    pool.get_or_insert("tex2", || mock_texture_view(2));

    // Explicitly remove tex1
    assert!(pool.remove("tex1"));
    assert!(!pool.remove("tex1")); // Already removed
    assert!(pool.get("tex1").is_none());
    assert!(pool.get("tex2").is_some());
    assert_eq!(pool.size(), 1);
}

#[test]
fn test_clear() {
    let mut pool = TexturePool::new(5);

    pool.get_or_insert("tex1", || mock_texture_view(1));
    pool.get_or_insert("tex2", || mock_texture_view(2));
    pool.get_or_insert("tex3", || mock_texture_view(3));

    assert_eq!(pool.size(), 3);

    pool.clear();

    assert_eq!(pool.size(), 0);
    assert!(pool.get("tex1").is_none());
    assert!(pool.get("tex2").is_none());
    assert!(pool.get("tex3").is_none());
}

#[test]
fn test_duplicate_insertion() {
    let mut pool = TexturePool::new(5);

    let tex1_v1 = pool.get_or_insert("tex1", || mock_texture_view(1));
    let tex1_v2 = pool.get_or_insert("tex1", || mock_texture_view(999));

    // Should return same texture, not create new one
    assert_eq!(Arc::as_ptr(&tex1_v1), Arc::as_ptr(&tex1_v2));
    assert_eq!(pool.size(), 1);
}

#[test]
fn test_multiple_operations_sequence() {
    let mut pool = TexturePool::new(3);

    // Insert A, B, C
    pool.get_or_insert("A", || mock_texture_view(1));
    pool.get_or_insert("B", || mock_texture_view(2));
    pool.get_or_insert("C", || mock_texture_view(3));

    // Access A (now MRU: A, C, B)
    pool.get("A").unwrap();

    // Insert D (should evict B)
    pool.get_or_insert("D", || mock_texture_view(4));

    assert!(pool.get("A").is_some());
    assert!(pool.get("B").is_none());
    assert!(pool.get("C").is_some());
    assert!(pool.get("D").is_some());

    // Access C (now MRU: C, A, D)
    pool.get("C").unwrap();

    // Insert E (should evict A)
    pool.get_or_insert("E", || mock_texture_view(5));

    assert!(pool.get("A").is_none());
    assert!(pool.get("C").is_some());
    assert!(pool.get("D").is_some());
    assert!(pool.get("E").is_some());
}

#[test]
fn test_lru_order_correctness() {
    let mut pool = TexturePool::new(4);

    // Insert in order: 1, 2, 3, 4
    for i in 1..=4 {
        pool.get_or_insert(&format!("tex{}", i), || mock_texture_view(i));
    }

    // Access in order: 2, 3, 1 (making 4 the LRU)
    pool.get("2").unwrap();
    pool.get("3").unwrap();
    pool.get("1").unwrap();

    // Insert 5 - should evict 4 (the LRU)
    pool.get_or_insert("tex5", || mock_texture_view(5));

    assert!(pool.get("1").is_some());
    assert!(pool.get("2").is_some());
    assert!(pool.get("3").is_some());
    assert!(pool.get("4").is_none());
    assert!(pool.get("5").is_some());
}
