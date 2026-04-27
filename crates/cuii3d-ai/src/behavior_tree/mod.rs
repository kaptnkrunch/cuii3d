//! Behavior Tree — Hierarchical task execution for NPC AI.
//!
//! ## Overview
//! A Behavior Tree (BT) is a directed acyclic graph of nodes that defines
//! the decision-making logic for NPCs. Unlike Finite State Machines, BTs are:
//! - **More readable**: Hierarchical tree structure
//! - **More modular**: Nodes can be reused across trees
//! - **More expressive**: Supports sequence, selector, parallel execution
//!
//! ## Node Categories
//! 1. **Composite**: Control flow (Sequence, Selector, Parallel)
//! 2. **Decorator**: Modify child behavior (Inverter, Repeater, etc.)
//! 3. **Leaf**: Actions and conditions (DoAction, CheckCondition)
//!
//! ## Execution Model
//! - Nodes return: `Success`, `Failure`, `Running`
//! - `Running` nodes suspend execution until next tick
//! - Tick order: left-to-right depth-first (default)
//!
//! ## Usage Example
//! ```rust
//! let tree = Builder::new()
//!     .sequence()
//!         .check("HasEnemyInSight")
//!         .do_action("AttackEnemy")
//!     .end()
//!     .sequence()
//!         .do_action("Patrol")
//!     .end()
//!     .build();
//! ```

pub mod builder;
pub mod composites;
pub mod context;
pub mod decorators;
pub mod nodes;

pub use builder::BehaviorTreeBuilder;

pub type BehaviorTree = Box<dyn BehaviorNode>;
pub use composites::{CompositeNode, Parallel, RandomSelector, Selector, Sequence};
pub use context::BTContext;
pub use decorators::{DecoratorNode, Inverter, Limiter, Repeater, Succeeder, Until};
pub use nodes::{ActionNode, BehaviorNode, ConditionNode, NodeResult, NodeType};

pub type ActionResult = NodeResult;

mod sealed {
    pub trait Sealed {}
    impl Sealed for &str {}
    impl Sealed for String {}
}

/// A trait for types that can be queried in the blackboard.
pub trait Queryable: sealed::Sealed {
    fn query_key(&self) -> &str;
}

impl Queryable for &str {
    fn query_key(&self) -> &str {
        self
    }
}

impl Queryable for String {
    fn query_key(&self) -> &str {
        self.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_result() {
        assert!(matches!(NodeResult::Success, NodeResult::Success));
        assert!(matches!(NodeResult::Failure, NodeResult::Failure));
        assert!(matches!(NodeResult::Running, NodeResult::Running));
    }
}
