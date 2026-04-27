//! Composite nodes for behavior tree flow control.
//!
//! Composites are nodes with multiple children that control how children are executed:
//! - **Sequence**: Run children in order until one fails
//! - **Selector**: Run children in order until one succeeds
//! - **Parallel**: Run all children simultaneously
//! - **RandomSelector**: Run children in random order

use super::{BTContext, BehaviorNode, NodeResult, NodeType};
use crate::composite_boilerplate;
use std::fmt::Debug;

/// Trait for composite nodes with children
pub trait CompositeNode: BehaviorNode {
    fn children(&self) -> &Vec<Box<dyn BehaviorNode>>;
    fn children_mut(&mut self) -> &mut Vec<Box<dyn BehaviorNode>>;
}

/// Sequence node: succeeds if all children succeed, fails on first failure.
/// Runs children left-to-right, stopping on first failure.
#[derive(Clone)]
pub struct Sequence {
    pub name: String,
    children: Vec<Box<dyn BehaviorNode>>,
    current_child: usize,
    last_result: Option<NodeResult>,
}

impl Debug for Sequence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sequence")
            .field("name", &self.name)
            .field("current_child", &self.current_child)
            .field("child_count", &self.children.len())
            .finish()
    }
}

impl Sequence {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            children: Vec::new(),
            current_child: 0,
            last_result: None,
        }
    }

    pub fn with_capacity(name: &str, capacity: usize) -> Self {
        Self {
            name: name.to_string(),
            children: Vec::with_capacity(capacity),
            current_child: 0,
            last_result: None,
        }
    }

    pub fn add_child(&mut self, child: Box<dyn BehaviorNode>) {
        self.children.push(child);
    }

    pub fn push(&mut self, child: Box<dyn BehaviorNode>) {
        self.children.push(child);
    }
}

impl CompositeNode for Sequence {
    fn children(&self) -> &Vec<Box<dyn BehaviorNode>> {
        &self.children
    }

    fn children_mut(&mut self) -> &mut Vec<Box<dyn BehaviorNode>> {
        &mut self.children
    }
}

impl BehaviorNode for Sequence {
    composite_boilerplate!();

    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        if self.children.is_empty() {
            return NodeResult::Success;
        }

        // Check if we were running from last tick
        if let Some(NodeResult::Running) = self.last_result {
            // Continue from where we left off
        } else {
            // Start from beginning
            self.current_child = 0;
        }

        while self.current_child < self.children.len() {
            let child_result = self.children[self.current_child].tick(ctx);

            match child_result {
                NodeResult::Running => {
                    self.last_result = Some(NodeResult::Running);
                    return NodeResult::Running;
                }
                NodeResult::Failure => {
                    self.current_child = 0;
                    self.last_result = Some(NodeResult::Failure);
                    return NodeResult::Failure;
                }
                NodeResult::Success => {
                    self.current_child += 1;
                }
            }
        }

        // All children succeeded
        self.current_child = 0;
        self.last_result = Some(NodeResult::Success);
        NodeResult::Success
    }

    fn is_running(&self) -> bool {
        self.last_result == Some(NodeResult::Running)
    }
}

/// Selector node: succeeds if any child succeeds, fails if all fail.
/// Runs children left-to-right, stopping on first success.
#[derive(Clone)]
pub struct Selector {
    pub name: String,
    children: Vec<Box<dyn BehaviorNode>>,
    current_child: usize,
    last_result: Option<NodeResult>,
}

impl Debug for Selector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Selector")
            .field("name", &self.name)
            .field("current_child", &self.current_child)
            .field("child_count", &self.children.len())
            .finish()
    }
}

impl Selector {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            children: Vec::new(),
            current_child: 0,
            last_result: None,
        }
    }

    pub fn with_capacity(name: &str, capacity: usize) -> Self {
        Self {
            name: name.to_string(),
            children: Vec::with_capacity(capacity),
            current_child: 0,
            last_result: None,
        }
    }

    pub fn push(&mut self, child: Box<dyn BehaviorNode>) {
        self.children.push(child);
    }
}

impl CompositeNode for Selector {
    fn children(&self) -> &Vec<Box<dyn BehaviorNode>> {
        &self.children
    }

    fn children_mut(&mut self) -> &mut Vec<Box<dyn BehaviorNode>> {
        &mut self.children
    }
}

impl BehaviorNode for Selector {
    composite_boilerplate!();

    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        if self.children.is_empty() {
            return NodeResult::Failure;
        }

        // Check if we were running from last tick
        if let Some(NodeResult::Running) = self.last_result {
            // Continue from where we left off
        } else {
            // Start from beginning
            self.current_child = 0;
        }

        while self.current_child < self.children.len() {
            let child_result = self.children[self.current_child].tick(ctx);

            match child_result {
                NodeResult::Running => {
                    self.last_result = Some(NodeResult::Running);
                    return NodeResult::Running;
                }
                NodeResult::Success => {
                    self.current_child = 0;
                    self.last_result = Some(NodeResult::Success);
                    return NodeResult::Success;
                }
                NodeResult::Failure => {
                    self.current_child += 1;
                }
            }
        }

        // All children failed
        self.current_child = 0;
        self.last_result = Some(NodeResult::Failure);
        NodeResult::Failure
    }

    fn is_running(&self) -> bool {
        self.last_result == Some(NodeResult::Running)
    }
}

/// Parallel node: runs all children simultaneously.
/// Succeeds when `success_count` children succeed.
/// Fails when `children.len() - failure_count` children fail.
#[derive(Clone)]
pub struct Parallel {
    pub name: String,
    children: Vec<Box<dyn BehaviorNode>>,
    success_count: usize,
    failure_count: usize,
    running_children: Vec<usize>,
    last_result: Option<NodeResult>,
}

impl Debug for Parallel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Parallel")
            .field("name", &self.name)
            .field("success_count", &self.success_count)
            .field("failure_count", &self.failure_count)
            .field("running", &self.running_children.len())
            .finish()
    }
}

impl Parallel {
    pub fn new(name: &str, success_count: usize, failure_count: usize) -> Self {
        Self {
            name: name.to_string(),
            children: Vec::new(),
            success_count,
            failure_count,
            running_children: Vec::new(),
            last_result: None,
        }
    }

    pub fn push(&mut self, child: Box<dyn BehaviorNode>) {
        self.children.push(child);
        self.running_children.push(self.children.len() - 1);
    }

    /// Create a parallel that succeeds on all
    pub fn succeed_on_all(name: &str) -> Self {
        Self::new(name, usize::MAX, usize::MAX)
    }

    /// Create a parallel that succeeds on one
    pub fn succeed_on_one(name: &str) -> Self {
        Self::new(name, 1, usize::MAX)
    }
}

impl CompositeNode for Parallel {
    fn children(&self) -> &Vec<Box<dyn BehaviorNode>> {
        &self.children
    }

    fn children_mut(&mut self) -> &mut Vec<Box<dyn BehaviorNode>> {
        &mut self.children
    }
}

impl BehaviorNode for Parallel {
    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        if self.children.is_empty() {
            return NodeResult::Success;
        }

        let mut success_count = 0;
        let mut failure_count = 0;
        let mut still_running: Vec<usize> = Vec::new();

        for (idx, child) in self.children.iter_mut().enumerate() {
            let result = child.tick(ctx);

            match result {
                NodeResult::Success => success_count += 1,
                NodeResult::Failure => failure_count += 1,
                NodeResult::Running => still_running.push(idx),
            }
        }

        self.running_children = still_running;

        // Check termination conditions
        if success_count >= self.success_count {
            self.last_result = Some(NodeResult::Success);
            return NodeResult::Success;
        }

        let max_failures = self.children.len().saturating_sub(self.failure_count);
        if failure_count >= max_failures {
            self.last_result = Some(NodeResult::Failure);
            return NodeResult::Failure;
        }

        // Still running
        self.last_result = Some(NodeResult::Running);
        NodeResult::Running
    }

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
        if index < self.children.len() {
            Some(&mut *self.children[index])
        } else {
            None
        }
    }

    fn reset(&mut self) {
        self.running_children.clear();
        self.last_result = None;
        for child in &mut self.children {
            child.reset();
        }
    }

    fn is_running(&self) -> bool {
        !self.running_children.is_empty()
    }
}

/// Random selector: runs children in random order until one succeeds.
#[derive(Clone)]
pub struct RandomSelector {
    pub name: String,
    children: Vec<Box<dyn BehaviorNode>>,
    order: Vec<usize>,
    current_index: usize,
    last_result: Option<NodeResult>,
}

impl Debug for RandomSelector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RandomSelector")
            .field("name", &self.name)
            .field("current_index", &self.current_index)
            .field("child_count", &self.children.len())
            .finish()
    }
}

impl RandomSelector {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            children: Vec::new(),
            order: Vec::new(),
            current_index: 0,
            last_result: None,
        }
    }

    pub fn push(&mut self, child: Box<dyn BehaviorNode>) {
        let idx = self.children.len();
        self.children.push(child);
        self.order.push(idx);
    }

    fn shuffle_order(&mut self) {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        std::time::SystemTime::now().hash(&mut hasher);

        let seed = hasher.finish();
        for i in (1..self.order.len()).rev() {
            let j = ((seed.wrapping_mul(i as u64 + 1)) % (i as u64 + 1)) as usize;
            self.order.swap(i, j);
        }
    }
}

impl CompositeNode for RandomSelector {
    fn children(&self) -> &Vec<Box<dyn BehaviorNode>> {
        &self.children
    }

    fn children_mut(&mut self) -> &mut Vec<Box<dyn BehaviorNode>> {
        &mut self.children
    }
}

impl BehaviorNode for RandomSelector {
    composite_boilerplate!();

    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        if self.children.is_empty() {
            return NodeResult::Failure;
        }

        // Shuffle on first tick
        if self.last_result.is_none() {
            self.shuffle_order();
            self.current_index = 0;
        }

        while self.current_index < self.order.len() {
            let child_idx = self.order[self.current_index];
            let child_result = self.children[child_idx].tick(ctx);

            match child_result {
                NodeResult::Running => {
                    self.last_result = Some(NodeResult::Running);
                    return NodeResult::Running;
                }
                NodeResult::Success => {
                    self.current_index = 0;
                    self.last_result = Some(NodeResult::Success);
                    return NodeResult::Success;
                }
                NodeResult::Failure => {
                    self.current_index += 1;
                }
            }
        }

        self.current_index = 0;
        self.last_result = Some(NodeResult::Failure);
        NodeResult::Failure
    }

    fn is_running(&self) -> bool {
        self.last_result == Some(NodeResult::Running)
    }
}
