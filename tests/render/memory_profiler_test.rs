#[test]
fn test_memory_profiler_basic() {
    let mut profiler = MemoryProfiler::new();

    // Test initial state
    assert_eq!(profiler.current_gpu_usage(), 0);
    assert_eq!(profiler.peak_gpu_usage(), 0);
    assert_eq!(profiler.allocation_count(), 0);

    // Test allocation
    let texture_id = profiler.allocate_texture(100, 100, 4);
    assert_eq!(profiler.current_gpu_usage(), 100 * 100 * 4);
    assert_eq!(profiler.peak_gpu_usage(), 100 * 100 * 4);
    assert!(profiler.contains_texture(texture_id));
    assert_eq!(profiler.allocation_count(), 1);

    // Test second allocation
    let texture_id2 = profiler.allocate_texture(50, 50, 4);
    assert_eq!(profiler.current_gpu_usage(), 100 * 100 * 4 + 50 * 50 * 4);
    assert_eq!(profiler.peak_gpu_usage(), 100 * 100 * 4 + 50 * 50 * 4);
    assert!(profiler.contains_texture(texture_id2));
    assert_eq!(profiler.allocation_count(), 2);

    // Test deallocation
    assert!(profiler.deallocate_texture(texture_id));
    assert_eq!(profiler.current_gpu_usage(), 50 * 50 * 4);
    assert!(!profiler.contains_texture(texture_id));
    assert_eq!(profiler.allocation_count(), 1);

    // Test deallocation of non-existent texture
    assert!(!profiler.deallocate_texture(999));
}
