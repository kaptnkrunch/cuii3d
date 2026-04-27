//! Profiler utilities for statistical analysis.

/// Calculates the value at a given percentile for a slice of samples.
/// 
/// # Arguments
/// * `samples` - Slice of values to analyze
/// * `percentile` - The percentile to calculate (e.g., 0.95 for 95th percentile)
pub fn calculate_percentile<T: PartialOrd + Copy>(samples: &[T], percentile: f32) -> Option<T> {
    if samples.is_empty() {
        return None;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = (sorted.len() as f32 * percentile) as usize;
    sorted.get(idx).copied()
}
