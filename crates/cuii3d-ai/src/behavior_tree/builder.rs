//! Fluent Behavior Tree Builder API.
//!
//! Provides a chainable API for constructing behavior trees:
//!
//! ## Example
//! ```rust
//! use crate::behavior_tree::*;
//!
//! let tree = Builder::new("root")
//!     .selector()
//!         .sequence()
//!             .check("HasEnemy", |ctx| ctx.has_line_of_sight())
//!             .action("Attack", |ctx| {
//!                 // Attack logic
//!                 NodeResult::Success
//!             })
//!         .end()
//!         .sequence()
//!             .action("Patrol", |_| NodeResult::Success)
//!         .end()
//!     .end()
//!     .build();
//! ```

use super::composites::{Parallel, RandomSelector, Selector, Sequence};
use super::decorators::{Failer, Inverter, Limiter, Repeater, Succeeder, TimeLimit, Until};
use super::{ActionNode, BTContext, BehaviorNode, ConditionNode, NodeResult};

/// A builder for constructing behavior trees with a fluent API
pub struct BehaviorTreeBuilder {
    root: Option<Box<dyn BehaviorNode>>,
    stack: Vec<StackEntry>,
}

enum StackEntry {
    Sequence(Sequence),
    Selector(Selector),
    Parallel(Parallel),
    RandomSelector(RandomSelector),
}

impl From<Sequence> for StackEntry {
    fn from(s: Sequence) -> Self {
        StackEntry::Sequence(s)
    }
}

impl From<Selector> for StackEntry {
    fn from(s: Selector) -> Self {
        StackEntry::Selector(s)
    }
}

impl From<Parallel> for StackEntry {
    fn from(p: Parallel) -> Self {
        StackEntry::Parallel(p)
    }
}

impl From<RandomSelector> for StackEntry {
    fn from(r: RandomSelector) -> Self {
        StackEntry::RandomSelector(r)
    }
}

impl BehaviorTreeBuilder {
    /// Start building a new tree
    pub fn new(_name: &str) -> Self {
        Self {
            root: None,
            stack: Vec::new(),
        }
    }

    /// Add a sequence node
    pub fn sequence(mut self) -> Self {
        self.push_composite(Sequence::new("Sequence"));
        self
    }

    /// Add a named sequence node
    pub fn named_sequence(mut self, name: &str) -> Self {
        self.push_composite(Sequence::new(name));
        self
    }

    /// Add a selector node
    pub fn selector(mut self) -> Self {
        self.push_composite(Selector::new("Selector"));
        self
    }

    /// Add a named selector node
    pub fn named_selector(mut self, name: &str) -> Self {
        self.push_composite(Selector::new(name));
        self
    }

    /// Add a parallel node
    pub fn parallel(mut self, success_count: usize, failure_count: usize) -> Self {
        let entry = StackEntry::Parallel(Parallel::new("Parallel", success_count, failure_count));
        self.stack.push(entry);
        self
    }

    /// Add a parallel that succeeds when all children succeed
    pub fn parallel_all(mut self) -> Self {
        let entry = StackEntry::Parallel(Parallel::succeed_on_all("ParallelAll"));
        self.stack.push(entry);
        self
    }

    /// Add a parallel that succeeds on first child success
    pub fn parallel_one(mut self) -> Self {
        let entry = StackEntry::Parallel(Parallel::succeed_on_one("ParallelOne"));
        self.stack.push(entry);
        self
    }

    /// Add a random selector node
    pub fn random_selector(mut self) -> Self {
        let entry = StackEntry::RandomSelector(RandomSelector::new("RandomSelector"));
        self.stack.push(entry);
        self
    }

    fn push_composite<C: Into<StackEntry>>(&mut self, composite: C) -> &mut Self {
        self.stack.push(composite.into());
        self
    }

    /// End the current composite and pop from stack
    pub fn end(mut self) -> Self {
        if let Some(entry) = self.stack.pop() {
            let node: Box<dyn BehaviorNode> = match entry {
                StackEntry::Sequence(s) => Box::new(s),
                StackEntry::Selector(s) => Box::new(s),
                StackEntry::Parallel(p) => Box::new(p),
                StackEntry::RandomSelector(r) => Box::new(r),
            };

            if let Some(parent) = self.stack.last_mut() {
                match parent {
                    StackEntry::Sequence(s) => s.push(node),
                    StackEntry::Selector(s) => s.push(node),
                    StackEntry::Parallel(p) => p.push(node),
                    StackEntry::RandomSelector(r) => r.push(node),
                }
            } else {
                self.root = Some(node);
            }
        }
        self
    }

    /// Add an action node
    pub fn action<F>(mut self, name: &'static str, f: F) -> Self
    where
        F: Fn(&mut BTContext) -> NodeResult + 'static + Send + Sync,
    {
        let node: Box<dyn BehaviorNode> = Box::new(ActionNode::new(name, f));
        self.add_node(node);
        self
    }

    /// Add a condition node (returns Success if true)
    pub fn check<F>(mut self, name: &'static str, f: F) -> Self
    where
        F: Fn(&BTContext) -> bool + 'static + Send + Sync,
    {
        let node: Box<dyn BehaviorNode> = Box::new(ConditionNode::new(name, f));
        self.add_node(node);
        self
    }

    /// Add a condition that inverts the result
    pub fn check_not<F>(mut self, name: &'static str, f: F) -> Self
    where
        F: Fn(&BTContext) -> bool + 'static + Send + Sync,
    {
        let node: Box<dyn BehaviorNode> = Box::new(ConditionNode::new(name, f).inverted());
        self.add_node(node);
        self
    }

    /// Add an inverter decorator
    pub fn invert(mut self) -> Self {
        if let Some(child) = self.take_last_child() {
            let node: Box<dyn BehaviorNode> = Box::new(Inverter::new("Inverter", child));
            self.add_node(node);
        }
        self
    }

    /// Add a repeater decorator
    pub fn repeat(mut self, count: usize) -> Self {
        if let Some(child) = self.take_last_child() {
            let node: Box<dyn BehaviorNode> = Box::new(Repeater::new("Repeater", child, count));
            self.add_node(node);
        }
        self
    }

    /// Add a repeater that runs forever
    pub fn repeat_forever(mut self) -> Self {
        if let Some(child) = self.take_last_child() {
            let node: Box<dyn BehaviorNode> = Box::new(Repeater::forever("RepeatForever", child));
            self.add_node(node);
        }
        self
    }

    /// Add a succeeder decorator
    pub fn always_succeed(mut self) -> Self {
        if let Some(child) = self.take_last_child() {
            let node: Box<dyn BehaviorNode> = Box::new(Succeeder::new("Succeeder", child));
            self.add_node(node);
        }
        self
    }

    /// Add a failer decorator
    pub fn always_fail(mut self) -> Self {
        if let Some(child) = self.take_last_child() {
            let node: Box<dyn BehaviorNode> = Box::new(Failer::new("Failer", child));
            self.add_node(node);
        }
        self
    }

    /// Add a limiter decorator
    pub fn limit(mut self, max_count: usize) -> Self {
        if let Some(child) = self.take_last_child() {
            let node: Box<dyn BehaviorNode> = Box::new(Limiter::new("Limiter", child, max_count));
            self.add_node(node);
        }
        self
    }

    /// Add an until-success decorator
    pub fn until_success(mut self) -> Self {
        if let Some(child) = self.take_last_child() {
            let node: Box<dyn BehaviorNode> = Box::new(Until::until_success("UntilSuccess", child));
            self.add_node(node);
        }
        self
    }

    /// Add an until-failure decorator
    pub fn until_failure(mut self) -> Self {
        if let Some(child) = self.take_last_child() {
            let node: Box<dyn BehaviorNode> = Box::new(Until::until_failure("UntilFailure", child));
            self.add_node(node);
        }
        self
    }

    /// Add a time limit decorator
    pub fn time_limit(mut self, max_time: f32) -> Self {
        if let Some(child) = self.take_last_child() {
            let node: Box<dyn BehaviorNode> =
                Box::new(TimeLimit::new("TimeLimit", child, max_time));
            self.add_node(node);
        }
        self
    }

    fn add_node(&mut self, node: Box<dyn BehaviorNode>) {
        if let Some(parent) = self.stack.last_mut() {
            match parent {
                StackEntry::Sequence(s) => s.push(node),
                StackEntry::Selector(s) => s.push(node),
                StackEntry::Parallel(p) => p.push(node),
                StackEntry::RandomSelector(r) => r.push(node),
            }
        } else {
            self.root = Some(node);
        }
    }

    fn take_last_child(&mut self) -> Option<Box<dyn BehaviorNode>> {
        // This is tricky - we'd need to modify the last composite
        // For now, use the simpler API
        None
    }

    /// Build and return the behavior tree
    pub fn build(mut self) -> Box<dyn BehaviorNode> {
        // Pop any remaining composites
        while !self.stack.is_empty() {
            self = self.end();
        }

        self.root
            .unwrap_or_else(|| Box::new(ActionNode::new("Empty", |_| NodeResult::Success)))
    }
}

/// Helper to create a simple action
pub fn action<F>(name: &'static str, f: F) -> Box<dyn BehaviorNode>
where
    F: Fn(&mut BTContext) -> NodeResult + 'static + Send + Sync,
{
    Box::new(ActionNode::new(name, f))
}

/// Helper to create a simple condition
pub fn condition<F>(name: &'static str, f: F) -> Box<dyn BehaviorNode>
where
    F: Fn(&BTContext) -> bool + 'static + Send + Sync,
{
    Box::new(ConditionNode::new(name, f))
}

/// Helper to create a sequence
pub fn sequence(children: Vec<Box<dyn BehaviorNode>>) -> Box<dyn BehaviorNode> {
    let mut seq = Sequence::new("Sequence");
    for child in children {
        seq.push(child);
    }
    Box::new(seq)
}

/// Helper to create a selector
pub fn selector(children: Vec<Box<dyn BehaviorNode>>) -> Box<dyn BehaviorNode> {
    let mut sel = Selector::new("Selector");
    for child in children {
        sel.push(child);
    }
    Box::new(sel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_simple() {
        let tree = BehaviorTreeBuilder::new("test")
            .sequence()
            .action("action1", |_| NodeResult::Success)
            .action("action2", |_| NodeResult::Success)
            .end()
            .build();

        assert_eq!(tree.name(), "Sequence");
        assert_eq!(tree.child_count(), 2);
    }

    #[test]
    fn test_builder_nested() {
        let tree = BehaviorTreeBuilder::new("root")
            .selector()
            .sequence()
            .check("condition", |_| true)
            .action("do_it", |_| NodeResult::Success)
            .end()
            .action("fallback", |_| NodeResult::Success)
            .end()
            .build();

        assert_eq!(tree.name(), "Selector");
        assert_eq!(tree.child_count(), 2);
    }

    #[test]
    fn test_action_helper() {
        let node = action("test", |_| NodeResult::Success);
        assert_eq!(node.name(), "test");
    }
}
