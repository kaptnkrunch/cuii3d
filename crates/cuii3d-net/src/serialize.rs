//! Network serialization utilities

use serde::{Deserialize, Serialize};

/// Serialize a message to bytes
pub fn serialize<T: Serialize>(value: &T) -> Result<Vec<u8>, bincode::Error> {
    bincode::serialize(value)
}

/// Deserialize a message from bytes
pub fn deserialize<T: for<'de> Deserialize<'de>>(data: &[u8]) -> Result<T, bincode::Error> {
    bincode::deserialize(data)
}

/// Get encoded size estimate
pub fn encoded_size<T: serde::Serialize>(value: &T) -> Result<usize, bincode::Error> {
    serialize(value).map(|v| v.len())
}

/// Delta compression helper
/// Returns a serialized delta between current and previous state.
/// If states are identical, returns empty Vec to signal "no change".
pub fn compute_delta<T: Serialize + PartialEq>(
    current: &T,
    previous: &T,
) -> Result<Vec<u8>, bincode::Error> {
    if current == previous {
        return Ok(vec![]);
    }
    serialize(current)
}

/// Apply delta to base state
/// If delta is empty, returns base unchanged (no-op delta).
/// Otherwise deserializes and returns the delta as the new state.
pub fn apply_delta<T: for<'de> Deserialize<'de> + Clone>(
    base: &T,
    delta: &[u8],
) -> Result<T, bincode::Error> {
    if delta.is_empty() {
        return Ok(base.clone());
    }
    deserialize(delta)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::protocol::{EntityState, EntityUpdate, WorldSnapshot};

    #[test]
    fn test_serialize_entity_update() {
        let update = EntityUpdate {
            entity: 1,
            components: vec![1, 2, 3],
            tick: 100,
        };

        let bytes = serialize(&update).unwrap();
        let decoded: EntityUpdate = deserialize(&bytes).unwrap();

        assert_eq!(update.entity, decoded.entity);
        assert_eq!(update.tick, decoded.tick);
    }

    #[test]
    fn test_serialize_snapshot() {
        let snapshot = WorldSnapshot {
            tick: 1234,
            server_time: 100.0,
            entities: vec![EntityState {
                entity: 1,
                transform: None,
                velocity: None,
                removed: false,
            }],
        };

        let bytes = serialize(&snapshot).unwrap();
        let decoded: WorldSnapshot = deserialize(&bytes).unwrap();

        assert_eq!(snapshot.tick, decoded.tick);
        assert_eq!(snapshot.entities.len(), decoded.entities.len());
    }
}
