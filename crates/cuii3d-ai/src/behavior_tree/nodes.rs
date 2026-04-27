//! Core behavior tree node types.
//!
//! Defines the fundamental `NodeResult` enum and `BehaviorNode` trait,
//! along with built-in leaf nodes for actions and conditions.

use super::BTContext;
use dyn_clone::DynClone;
use std::any::Any;
use std::fmt::{Debug, Display};
// ... [Existing imports]
use std::sync::Arc;

#[macro_export]
macro_rules! composite_boilerplate {
    () => {
        fn node_type(&self) -> NodeType {
            NodeType::Composite
        }
        fn name(&self) -> &str {
            &self.name
        }
        fn child_count(&self) -> usize {
            self.children.len()
        }
        fn get_child(&mut self, index: usize) -> Option<&mut dyn BehaviorNode> {
            self.children.get_mut(index).map(|c| c.as_mut())
        }
        fn reset(&mut self) {
            for child in &mut self.children {
                child.reset();
            }
        }
    };
}

#[macro_export]
macro_rules! decorator_boilerplate {
    () => {
        fn node_type(&self) -> NodeType {
            NodeType::Decorator
        }
        fn name(&self) -> &str {
            &self.name
        }
        fn child_count(&self) -> usize {
            1
        }
        fn get_child(&mut self, index: usize) -> Option<&mut dyn BehaviorNode> {
            if index == 0 {
                Some(&mut *self.child)
            } else {
                None
            }
        }
        fn reset(&mut self) {
            self.child.reset();
        }
    };
}

// ... [Rest of the file]

/// Result of a single node tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeResult {
    /// Node completed successfully
    Success,
    /// Node failed
    Failure,
    /// Node is still executing (suspended)
    Running,
}

impl NodeResult {
    /// Combine results for composite nodes
    pub fn and(self, other: NodeResult) -> NodeResult {
        match (self, other) {
            (NodeResult::Failure, _) | (_, NodeResult::Failure) => NodeResult::Failure,
            (NodeResult::Running, _) | (_, NodeResult::Running) => NodeResult::Running,
            _ => NodeResult::Success,
        }
    }

    /// OR operation for selectors
    pub fn or(self, other: NodeResult) -> NodeResult {
        match (self, other) {
            (NodeResult::Success, _) | (_, NodeResult::Success) => NodeResult::Success,
            (NodeResult::Running, _) | (_, NodeResult::Running) => NodeResult::Running,
            _ => NodeResult::Failure,
        }
    }

    /// Invert the result
    pub fn invert(self) -> NodeResult {
        match self {
            NodeResult::Success => NodeResult::Failure,
            NodeResult::Failure => NodeResult::Success,
            NodeResult::Running => NodeResult::Running,
        }
    }
}

impl Display for NodeResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NodeResult::Success => write!(f, "Success"),
            NodeResult::Failure => write!(f, "Failure"),
            NodeResult::Running => write!(f, "Running"),
        }
    }
}

/// Type of behavior tree node
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeType {
    /// Leaf node (Action or Condition)
    Leaf,
    /// Composite node (controls execution flow)
    Composite,
    /// Decorator node (modifies child behavior)
    Decorator,
}

/// Core trait for all behavior tree nodes.
pub trait BehaviorNode: Any + Debug + Send + Sync + DynClone {
    /// Tick this node and return the result.
    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult;

    /// Get the node type
    fn node_type(&self) -> NodeType;

    /// Get the node's debug name
    fn name(&self) -> &str;

    /// Get the number of children (0 for leaf nodes)
    fn child_count(&self) -> usize {
        0
    }

    /// Get a child by index
    fn get_child(&mut self, _index: usize) -> Option<&mut dyn BehaviorNode> {
        None
    }

    /// Reset the node state (called when tree restarts)
    fn reset(&mut self) {}

    /// Check if node is in running state
    fn is_running(&self) -> bool {
        false
    }
}

dyn_clone::clone_trait_object!(BehaviorNode);

/// Wrapper for boxed behavior nodes
pub type BehaviorNodePtr = Box<dyn BehaviorNode>;

/// A leaf node that performs an action.
#[derive(Clone)]
pub struct ActionNode {
    pub name: String,
    pub action: Arc<dyn Fn(&mut BTContext) -> NodeResult + Send + Sync>,
}

impl Debug for ActionNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActionNode")
            .field("name", &self.name)
            .finish()
    }
}

impl ActionNode {
    pub fn new<F>(name: &str, action: F) -> Self
    where
        F: Fn(&mut BTContext) -> NodeResult + 'static + Send + Sync,
    {
        Self {
            name: name.to_string(),
            action: Arc::new(action),
        }
    }

    /// Create an action that takes duration (returns Running until done)
    pub fn timed(name: &str, duration: f32) -> Self
    where
        Self: Sized,
    {
        let start_time = std::sync::Arc::new(std::sync::RwLock::new(None::<f32>));
        let dur = duration;

        Self::new(name, move |ctx| {
            let mut start = start_time.write().unwrap();
            if start.is_none() {
                *start = Some(ctx.elapsed);
                return NodeResult::Running;
            }

            if ctx.elapsed - start.unwrap() >= dur {
                *start = None;
                NodeResult::Success
            } else {
                NodeResult::Running
            }
        })
    }
}

impl BehaviorNode for ActionNode {
    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        (self.action)(ctx)
    }

    fn node_type(&self) -> NodeType {
        NodeType::Leaf
    }

    fn name(&self) -> &str {
        &self.name
    }
}

/// A leaf node that checks a condition.
#[derive(Clone)]
pub struct ConditionNode {
    pub name: String,
    pub condition: Arc<dyn Fn(&BTContext) -> bool + Send + Sync>,
    pub invert: bool,
}

impl Debug for ConditionNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConditionNode")
            .field("name", &self.name)
            .field("invert", &self.invert)
            .finish()
    }
}

impl ConditionNode {
    pub fn new<F>(name: &str, condition: F) -> Self
    where
        F: Fn(&BTContext) -> bool + 'static + Send + Sync,
    {
        Self {
            name: name.to_string(),
            condition: Arc::new(condition),
            invert: false,
        }
    }

    pub fn inverted(mut self) -> Self {
        self.invert = true;
        self
    }
}

impl BehaviorNode for ConditionNode {
    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        let result = (self.condition)(ctx);
        if result ^ self.invert {
            NodeResult::Success
        } else {
            NodeResult::Failure
        }
    }

    fn node_type(&self) -> NodeType {
        NodeType::Leaf
    }

    fn name(&self) -> &str {
        &self.name
    }
}

// ... [Remaining content after SucceederNode and FailerNode]
/// A node that always runs (keeps running indefinitely)
#[derive(Clone)]
pub struct RunningNode {
// ... [Rest of the file]
    pub name: String,
}

impl Debug for RunningNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RunningNode")
            .field("name", &self.name)
            .finish()
    }
}

impl RunningNode {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

impl BehaviorNode for RunningNode {
    fn tick(&mut self, _ctx: &mut BTContext) -> NodeResult {
        NodeResult::Running
    }

    fn node_type(&self) -> NodeType {
        NodeType::Leaf
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn is_running(&self) -> bool {
        true
    }
}

/// Helper trait for creating actions
pub trait IntoAction {
    fn into_action(self, name: &'static str) -> ActionNode;
}

impl<F> IntoAction for F
where
    F: Fn(&mut BTContext) -> NodeResult + 'static + Send + Sync,
{
    fn into_action(self, name: &'static str) -> ActionNode {
        ActionNode::new(name, self)
    }
}

/// Helper trait for creating conditions
pub trait IntoCondition {
    fn into_condition(self, name: &'static str) -> ConditionNode;
}

impl<F> IntoCondition for F
where
    F: Fn(&BTContext) -> bool + 'static + Send + Sync,
{
    fn into_condition(self, name: &'static str) -> ConditionNode {
        ConditionNode::new(name, self)
    }
}
