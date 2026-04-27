use crate::client::interpolation_modes::ExtrapolationMode;
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use crate::utils::RingBuffer;

/// A snapshot of an entity's state at a specific point in time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySnapshot {
    pub entity_id: u32,
    pub tick: u64,
    pub timestamp: f64,
    pub position: Vec3,
    pub rotation: Quat,
    pub velocity: Vec3,
}

impl EntitySnapshot {
    /// Linear interpolate position between two snapshots
    pub fn lerp_position(&self, other: &EntitySnapshot, t: f32) -> Vec3 {
        self.position.lerp(other.position, t)
    }

    /// Spherical linear interpolate rotation between two snapshots
    pub fn slerp_rotation(&self, other: &EntitySnapshot, t: f32) -> Quat {
        self.rotation.slerp(other.rotation, t)
    }
}

/// Interpolated state of an entity
#[derive(Debug, Clone)]
pub struct InterpolatedState {
    pub entity_id: u32,
    pub position: Vec3,
    pub rotation: Quat,
}

/// Ring buffer for storing entity snapshots for interpolation
pub struct SnapshotBuffer {
    /// Ring buffer of snapshots (most recent at back)
    snapshots: RingBuffer<EntitySnapshot>,

    /// Interpolation delay (in ticks)
    /// Higher = more tolerant of jitter, lower = more responsive
    interpolation_delay_ticks: u32,
}

impl SnapshotBuffer {
    /// Create a new snapshot buffer
    pub fn new(max_size: usize, interpolation_delay_ticks: u32) -> Self {
        Self {
            snapshots: RingBuffer::new(max_size),
            interpolation_delay_ticks,
        }
    }

    /// Add a new snapshot to the buffer
    pub fn push(&mut self, snapshot: EntitySnapshot) {
        self.snapshots.push(snapshot);
    }

    /// Get interpolated state at current time
    pub fn get_interpolated(&self, current_time: f64, tick_rate: u32) -> Option<InterpolatedState> {
        if self.snapshots.len() < 2 {
            return None;
        }

        let tick_duration = 1.0 / tick_rate as f64;

        // Target time is current time minus interpolation delay
        let target_time = current_time - (self.interpolation_delay_ticks as f64 * tick_duration);

        // Find the two snapshots to interpolate between
        let (before, after) = self.find_snapshots(target_time)?;

        // Calculate interpolation factor
        let dt = after.timestamp - before.timestamp;
        if dt <= 0.0 {
            return None;
        }

        let t = ((target_time - before.timestamp) / dt).clamp(0.0, 1.0) as f32;

        Some(InterpolatedState {
            entity_id: before.entity_id,
            position: before.lerp_position(&after, t),
            rotation: before.slerp_rotation(&after, t),
        })
    }

    /// Find snapshots surrounding target time
    fn find_snapshots(&self, target_time: f64) -> Option<(EntitySnapshot, EntitySnapshot)> {
        let mut before_idx = 0;
        let mut after_idx = self.snapshots.len() - 1;

        for (i, snapshot) in self.snapshots.iter().enumerate() {
            if snapshot.timestamp <= target_time {
                before_idx = i;
            }
            if snapshot.timestamp >= target_time {
                after_idx = i;
                break;
            }
        }

        if before_idx >= after_idx || after_idx >= self.snapshots.len() {
            return None;
        }

        Some((
            self.snapshots.iter().nth(before_idx)?.clone(),
            self.snapshots.iter().nth(after_idx)?.clone(),
        ))
    }

    /// Get buffer utilization
    pub fn len(&self) -> usize {
        self.snapshots.len()
    }

    /// Check if buffer is empty
    pub fn is_empty(&self) -> bool {
        self.snapshots.is_empty()
    }

    /// Clear all snapshots
    pub fn clear(&mut self) {
        self.snapshots.clear();
    }

    /// Get extrapolated state when we don't have future data
    pub fn get_extrapolated(&self, current_time: f64, mode: ExtrapolationMode) -> Option<Vec3> {
        let latest = self.snapshots.back()?;

        match mode {
            ExtrapolationMode::None => Some(latest.position),

            ExtrapolationMode::Velocity => {
                if self.snapshots.len() >= 2 {
                    // Get the second to last element
                    let prev_idx = self.snapshots.len() - 2;
                    let prev = self.snapshots.iter().nth(prev_idx)?;
                    let dt = latest.timestamp - prev.timestamp;
                    if dt > 0.0 {
                        let velocity = (latest.position - prev.position) / dt as f32;
                        let extrapolation_time = (current_time - latest.timestamp) as f32;
                        return Some(latest.position + velocity * extrapolation_time);
                    }
                }
                Some(latest.position)
            }

            ExtrapolationMode::Acceleration => {
                // Simplified - would need acceleration component
                Some(latest.position)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Quat, Vec3};

    #[test]
    fn test_snapshot_buffer_push_and_len() {
        let mut buffer = SnapshotBuffer::new(3, 2);

        let snapshot1 = EntitySnapshot {
            entity_id: 1,
            tick: 0,
            timestamp: 0.0,
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            velocity: Vec3::ZERO,
        };

        buffer.push(snapshot1);
        assert_eq!(buffer.len(), 1);

        let snapshot2 = EntitySnapshot {
            entity_id: 1,
            tick: 1,
            timestamp: 0.016,
            position: Vec3::new(1.0, 0.0, 0.0),
            rotation: Quat::IDENTITY,
            velocity: Vec3::ZERO,
        };

        buffer.push(snapshot2);
        assert_eq!(buffer.len(), 2);

        // Push more than max size to test removal
        let snapshot3 = EntitySnapshot {
            entity_id: 1,
            tick: 2,
            timestamp: 0.033,
            position: Vec3::new(2.0, 0.0, 0.0),
            rotation: Quat::IDENTITY,
            velocity: Vec3::ZERO,
        };

        buffer.push(snapshot3);
        assert_eq!(buffer.len(), 3);

        let snapshot4 = EntitySnapshot {
            entity_id: 1,
            tick: 3,
            timestamp: 0.050,
            position: Vec3::new(3.0, 0.0, 0.0),
            rotation: Quat::IDENTITY,
            velocity: Vec3::ZERO,
        };

        buffer.push(snapshot4);
        // Should still be at max size (3), oldest removed
        assert_eq!(buffer.len(), 3);
    }

    #[test]
    fn test_snapshot_buffer_interpolation() {
        let mut buffer = SnapshotBuffer::new(10, 0); // No delay for testing

        let snapshot1 = EntitySnapshot {
            entity_id: 1,
            tick: 0,
            timestamp: 0.0,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Quat::IDENTITY,
            velocity: Vec3::ZERO,
        };

        let snapshot2 = EntitySnapshot {
            entity_id: 1,
            tick: 1,
            timestamp: 0.016, // ~60 FPS
            position: Vec3::new(2.0, 0.0, 0.0),
            rotation: Quat::IDENTITY,
            velocity: Vec3::ZERO,
        };

        buffer.push(snapshot1);
        buffer.push(snapshot2);

        // Interpolate at halfway point
        let result = buffer.get_interpolated(0.008, 60); // Halfway between timestamps
        assert!(result.is_some());

        let state = result.unwrap();
        assert_eq!(state.entity_id, 1);
        // Should be halfway between positions
        assert_eq!(state.position, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(state.rotation, Quat::IDENTITY);
    }

    #[test]
    fn test_snapshot_buffer_extrapolation() {
        let mut buffer = SnapshotBuffer::new(10, 0);

        let snapshot1 = EntitySnapshot {
            entity_id: 1,
            tick: 0,
            timestamp: 0.0,
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Quat::IDENTITY,
            velocity: Vec3::new(1.0, 0.0, 0.0), // Moving at 1 unit/sec
        };

        let snapshot2 = EntitySnapshot {
            entity_id: 1,
            tick: 1,
            timestamp: 0.016,
            position: Vec3::new(0.016, 0.0, 0.0), // Actually moved 0.016 units
            rotation: Quat::IDENTITY,
            velocity: Vec3::new(1.0, 0.0, 0.0),
        };

        buffer.push(snapshot1);
        buffer.push(snapshot2);

        // Extrapolate 0.016 seconds ahead (should be 0.032 total from start)
        let result = buffer.get_extrapolated(0.032, super::ExtrapolationMode::Velocity);
        assert!(result.is_some());

        // Position should be start + velocity * time = 0 + 1.0 * 0.032 = 0.032
        assert_eq!(result.unwrap(), Vec3::new(0.032, 0.0, 0.0));
    }
}
