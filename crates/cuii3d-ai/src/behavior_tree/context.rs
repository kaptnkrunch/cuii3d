//! Behavior Tree Context and Blackboard.
//!
//! The context holds all runtime state for a behavior tree execution,
//! including the blackboard for inter-node communication.

use crate::cellular_automata::LivingBeing;
use cuii3d_common::Faction;
use glam::Vec3;
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

/// A value that can be stored in the blackboard
#[derive(Debug, Clone)]
pub enum BlackboardValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    String(String),
    Vec3(Vec3),
    Entity(u64),
    Faction(Faction),
    Custom(Arc<dyn Any + Send + Sync>),
}

impl BlackboardValue {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            BlackboardValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i32> {
        match self {
            BlackboardValue::Int(i) => Some(*i),
            _ => None,
        }
    }

    pub fn as_float(&self) -> Option<f32> {
        match self {
            BlackboardValue::Float(f) => Some(*f),
            _ => None,
        }
    }

    pub fn as_vec3(&self) -> Option<Vec3> {
        match self {
            BlackboardValue::Vec3(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_entity(&self) -> Option<u64> {
        match self {
            BlackboardValue::Entity(e) => Some(*e),
            _ => None,
        }
    }

    pub fn as_faction(&self) -> Option<Faction> {
        match self {
            BlackboardValue::Faction(f) => Some(*f),
            _ => None,
        }
    }
}

/// The blackboard provides key-value storage for behavior tree nodes.
/// Nodes can read/write data to share state.
#[derive(Debug, Clone)]
pub struct Blackboard {
    data: HashMap<String, BlackboardValue>,
}

impl Default for Blackboard {
    fn default() -> Self {
        Self::new()
    }
}

impl Blackboard {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: &str, value: impl Into<BlackboardValue>) {
        self.data.insert(key.to_string(), value.into());
    }

    pub fn get(&self, key: &str) -> Option<&BlackboardValue> {
        self.data.get(key)
    }

    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.data.get(key).and_then(|v| v.as_bool())
    }

    pub fn get_float(&self, key: &str) -> Option<f32> {
        self.data.get(key).and_then(|v| v.as_float())
    }

    pub fn get_vec3(&self, key: &str) -> Option<Vec3> {
        self.data.get(key).and_then(|v| v.as_vec3())
    }

    pub fn get_int(&self, key: &str) -> Option<i32> {
        self.data.get(key).and_then(|v| v.as_int())
    }

    pub fn get_string(&self, key: &str) -> Option<String> {
        self.data.get(key).and_then(|v| match v {
            BlackboardValue::String(s) => Some(s.clone()),
            _ => None,
        })
    }

    pub fn get_entity(&self, key: &str) -> Option<u64> {
        self.data.get(key).and_then(|v| v.as_entity())
    }

    pub fn remove(&mut self, key: &str) -> Option<BlackboardValue> {
        self.data.remove(key)
    }

    pub fn has(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.data.keys()
    }

    /// Create a child blackboard that inherits from parent
    pub fn child(&self) -> Self {
        Self {
            data: self.data.clone(),
        }
    }
}

impl From<bool> for BlackboardValue {
    fn from(v: bool) -> Self {
        BlackboardValue::Bool(v)
    }
}

impl From<i32> for BlackboardValue {
    fn from(v: i32) -> Self {
        BlackboardValue::Int(v)
    }
}

impl From<f32> for BlackboardValue {
    fn from(v: f32) -> Self {
        BlackboardValue::Float(v)
    }
}

impl From<String> for BlackboardValue {
    fn from(v: String) -> Self {
        BlackboardValue::String(v)
    }
}

impl From<&str> for BlackboardValue {
    fn from(v: &str) -> Self {
        BlackboardValue::String(v.to_string())
    }
}

impl From<Vec3> for BlackboardValue {
    fn from(v: Vec3) -> Self {
        BlackboardValue::Vec3(v)
    }
}

impl From<u64> for BlackboardValue {
    fn from(v: u64) -> Self {
        BlackboardValue::Entity(v)
    }
}

impl From<Faction> for BlackboardValue {
    fn from(v: Faction) -> Self {
        BlackboardValue::Faction(v)
    }
}

/// Target for AI actions
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum Target {
    None,
    Position(Vec3),
    Entity(u64),
    Direction(Vec3),
}

impl Default for Target {
    fn default() -> Self {
        Target::None
    }
}

/// Current NPC state for AI decisions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NPCState {
    Idle,
    Patrolling,
    Alert,
    Combat,
    Searching,
    Fleeing,
    Dead,
}

impl Default for NPCState {
    fn default() -> Self {
        NPCState::Idle
    }
}

/// The context passed to all behavior tree nodes during execution.
pub struct BTContext {
    /// Elapsed time since start (seconds)
    pub elapsed: f32,
    /// Delta time since last tick (seconds)
    pub dt: f32,
    /// The AI entity being controlled
    pub agent_id: u64,
    /// Shared blackboard for data storage
    pub blackboard: Blackboard,
    /// Target position/entity for actions
    pub target: Target,
    /// Current NPC state
    pub state: NPCState,
    /// AI faction
    pub faction: Faction,
    /// Cached living being component (if available)
    pub living_being: Option<LivingBeing>,
    /// Debug information
    pub debug: bool,
}

impl Default for BTContext {
    fn default() -> Self {
        Self {
            elapsed: 0.0,
            dt: 0.016, // Default 60fps
            agent_id: 0,
            blackboard: Blackboard::new(),
            target: Target::None,
            state: NPCState::Idle,
            faction: Faction::Stormguard,
            living_being: None,
            debug: false,
        }
    }
}

impl BTContext {
    pub fn new(agent_id: u64) -> Self {
        let mut ctx = Self::default();
        ctx.agent_id = agent_id;
        ctx
    }

    pub fn with_faction(mut self, faction: Faction) -> Self {
        self.faction = faction;
        self
    }

    pub fn with_living_being(mut self, being: LivingBeing) -> Self {
        self.living_being = Some(being);
        self
    }

    /// Set the target to a position
    pub fn set_target_position(&mut self, pos: Vec3) {
        self.target = Target::Position(pos);
    }

    /// Set the target to an entity
    pub fn set_target_entity(&mut self, entity: u64) {
        self.target = Target::Entity(entity);
    }

    /// Get the target position (if known)
    pub fn get_target_position(&self) -> Option<Vec3> {
        match self.target {
            Target::Position(p) => Some(p),
            Target::Entity(_e) => {
                // Would query world for entity position
                None
            }
            _ => None,
        }
    }

    /// Get agent position
    pub fn agent_position(&self) -> Option<Vec3> {
        self.living_being.as_ref().map(|b| b.position)
    }

    /// Set NPC state
    pub fn set_state(&mut self, state: NPCState) {
        self.state = state;
    }

    /// Get distance to target
    pub fn distance_to_target(&self) -> Option<f32> {
        self.agent_position()
            .zip(self.get_target_position())
            .map(|(a, t)| a.distance(t))
    }

    /// Check if target is in range
    pub fn is_target_in_range(&self, range: f32) -> bool {
        self.distance_to_target()
            .map(|d| d <= range)
            .unwrap_or(false)
    }

    /// Set a blackboard value
    pub fn set(&mut self, key: &str, value: impl Into<BlackboardValue>) {
        self.blackboard.set(key, value);
    }

    /// Get a blackboard value
    pub fn get(&self, key: &str) -> Option<&BlackboardValue> {
        self.blackboard.get(key)
    }

    /// Get count of enemies nearby
    pub fn enemies_nearby(&self) -> Option<usize> {
        // Placeholder: would query ECS world for enemies within range
        Some(0)
    }

    /// Check if agent has line of sight to target
    pub fn has_line_of_sight(&self) -> bool {
        // Simplified: would use raycasting in real implementation
        self.living_being
            .as_ref()
            .map(|b| b.last_known_target.is_some())
            .unwrap_or(false)
    }

    /// Get health percentage
    pub fn health_percent(&self) -> f32 {
        self.living_being
            .as_ref()
            .map(|b| b.health / b.max_health)
            .unwrap_or(1.0)
    }

    /// Check if low on health
    pub fn is_low_health(&self) -> bool {
        self.health_percent() < 0.25
    }

    /// Check if critical health
    pub fn is_critical_health(&self) -> bool {
        self.health_percent() < 0.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blackboard_basic() {
        let mut bb = Blackboard::new();
        bb.set("health", 100);
        bb.set("name", "test");

        assert_eq!(bb.get_int("health"), Some(100));
        assert_eq!(bb.get_string("name").as_deref(), Some("test"));
    }

    #[test]
    fn test_blackboard_child() {
        let mut parent = Blackboard::new();
        parent.set("shared", 42);

        let child = parent.child();
        assert_eq!(child.get_int("shared"), Some(42));
    }

    #[test]
    fn test_bt_context() {
        let mut ctx = BTContext::new(123);
        let mut being = LivingBeing::new(Faction::Stormguard, Vec3::ZERO);
        being.last_known_target = Some(Target::Position(Vec3::new(10.0, 0.0, 5.0)));
        ctx.living_being = Some(being);
        ctx.set("ammo", 30);
        ctx.set_target_position(Vec3::new(10.0, 0.0, 5.0));

        assert_eq!(ctx.get("ammo").and_then(|v| v.as_int()), Some(30));
        assert!(ctx.is_target_in_range(100.0));
    }
}
