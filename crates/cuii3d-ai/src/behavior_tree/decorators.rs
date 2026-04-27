//! Decorator nodes that modify the behavior of a single child.
//!
//! Decorators wrap a single child and modify its behavior:
//! - **Inverter**: Inverts success/failure
//! - **Repeater**: Executes child multiple times
//! - **Succeeder**: Always succeeds (ignores child result)
//! - **Failer**: Always fails
//! - **Limiter**: Limits number of executions
//! - **Until**: Repeats until condition is met

use super::{BTContext, BehaviorNode, NodeResult, NodeType};
use crate::decorator_boilerplate;
use std::fmt::Debug;

/// A decorator node that wraps a single child
pub trait DecoratorNode: BehaviorNode {
    fn child(&self) -> &Box<dyn BehaviorNode>;
    fn child_mut(&mut self) -> &mut Box<dyn BehaviorNode>;
}

/// Inverts the child's result: Success -> Failure, Failure -> Success
#[derive(Clone)]
pub struct Inverter {
    pub name: String,
    child: Box<dyn BehaviorNode>,
}

impl Debug for Inverter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Inverter")
            .field("name", &self.name)
            .finish()
    }
}

impl Inverter {
    pub fn new(name: &str, child: Box<dyn BehaviorNode>) -> Self {
        Self {
            name: name.to_string(),
            child,
        }
    }
}

impl DecoratorNode for Inverter {
    fn child(&self) -> &Box<dyn BehaviorNode> {
        &self.child
    }

    fn child_mut(&mut self) -> &mut Box<dyn BehaviorNode> {
        &mut self.child
    }
}

impl BehaviorNode for Inverter {
    decorator_boilerplate!();

    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        self.child.tick(ctx).invert()
    }
}

/// Repeats the child a specified number of times (or forever)
#[derive(Clone)]
pub struct Repeater {
    pub name: String,
    child: Box<dyn BehaviorNode>,
    count: usize,
    current_count: usize,
    forever: bool,
}

impl Debug for Repeater {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Repeater")
            .field("name", &self.name)
            .field("count", &self.count)
            .field("current_count", &self.current_count)
            .field("forever", &self.forever)
            .finish()
    }
}

impl Repeater {
    pub fn new(name: &str, child: Box<dyn BehaviorNode>, count: usize) -> Self {
        Self {
            name: name.to_string(),
            child,
            count,
            current_count: 0,
            forever: count == usize::MAX,
        }
    }

    /// Create a repeater that runs forever
    pub fn forever(name: &str, child: Box<dyn BehaviorNode>) -> Self {
        Self {
            name: name.to_string(),
            child,
            count: usize::MAX,
            current_count: 0,
            forever: true,
        }
    }
}

impl DecoratorNode for Repeater {
    fn child(&self) -> &Box<dyn BehaviorNode> {
        &self.child
    }

    fn child_mut(&mut self) -> &mut Box<dyn BehaviorNode> {
        &mut self.child
    }
}

impl BehaviorNode for Repeater {
    decorator_boilerplate!();

    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        if !self.forever && self.current_count >= self.count {
            self.current_count = 0;
            return NodeResult::Success;
        }

        let result = self.child.tick(ctx);

        match result {
            NodeResult::Success => {
                self.current_count += 1;
                if self.forever || self.current_count < self.count {
                    self.child.reset();
                    NodeResult::Running
                } else {
                    self.current_count = 0;
                    NodeResult::Success
                }
            }
            NodeResult::Failure => {
                self.current_count = 0;
                NodeResult::Failure
            }
            NodeResult::Running => NodeResult::Running,
        }
    }
}


/// Always succeeds, ignoring child's result
#[derive(Clone)]
pub struct Succeeder {
    pub name: String,
    child: Box<dyn BehaviorNode>,
}

impl Debug for Succeeder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Succeeder")
            .field("name", &self.name)
            .finish()
    }
}

impl Succeeder {
    pub fn new(name: &str, child: Box<dyn BehaviorNode>) -> Self {
        Self {
            name: name.to_string(),
            child,
        }
    }
}

impl DecoratorNode for Succeeder {
    fn child(&self) -> &Box<dyn BehaviorNode> {
        &self.child
    }

    fn child_mut(&mut self) -> &mut Box<dyn BehaviorNode> {
        &mut self.child
    }
}

impl BehaviorNode for Succeeder {
    decorator_boilerplate!();

    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        self.child.tick(ctx);
        NodeResult::Success
    }
}

/// Always fails, ignoring child's result
#[derive(Clone)]
pub struct Failer {
    pub name: String,
    child: Box<dyn BehaviorNode>,
}

impl Debug for Failer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Failer").field("name", &self.name).finish()
    }
}

impl Failer {
    pub fn new(name: &str, child: Box<dyn BehaviorNode>) -> Self {
        Self {
            name: name.to_string(),
            child,
        }
    }
}

impl DecoratorNode for Failer {
    fn child(&self) -> &Box<dyn BehaviorNode> {
        &self.child
    }

    fn child_mut(&mut self) -> &mut Box<dyn BehaviorNode> {
        &mut self.child
    }
}

impl BehaviorNode for Failer {
    decorator_boilerplate!();

    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        self.child.tick(ctx);
        NodeResult::Failure
    }
}

/// Limits the number of times a child can execute
#[derive(Clone)]
pub struct Limiter {
    pub name: String,
    child: Box<dyn BehaviorNode>,
    max_count: usize,
    current_count: usize,
}

impl Debug for Limiter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Limiter")
            .field("name", &self.name)
            .field("max_count", &self.max_count)
            .field("current_count", &self.current_count)
            .finish()
    }
}

impl Limiter {
    pub fn new(name: &str, child: Box<dyn BehaviorNode>, max_count: usize) -> Self {
        Self {
            name: name.to_string(),
            child,
            max_count,
            current_count: 0,
        }
    }
}

impl DecoratorNode for Limiter {
    fn child(&self) -> &Box<dyn BehaviorNode> {
        &self.child
    }

    fn child_mut(&mut self) -> &mut Box<dyn BehaviorNode> {
        &mut self.child
    }
}

impl BehaviorNode for Limiter {
    decorator_boilerplate!();

    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        if self.current_count >= self.max_count {
            return NodeResult::Failure;
        }

        let result = self.child.tick(ctx);

        match result {
            NodeResult::Success | NodeResult::Failure => {
                self.current_count += 1;
            }
            NodeResult::Running => {}
        }

        result
    }
}

/// Repeats until the child succeeds (or fails if inverted)
#[derive(Clone)]
pub struct Until {
    pub name: String,
    child: Box<dyn BehaviorNode>,
    invert: bool,
    finished: bool,
}

impl Debug for Until {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Until")
            .field("name", &self.name)
            .field("invert", &self.invert)
            .field("finished", &self.finished)
            .finish()
    }
}

impl Until {
    pub fn new(name: &str, child: Box<dyn BehaviorNode>) -> Self {
        Self {
            name: name.to_string(),
            child,
            invert: false,
            finished: false,
        }
    }

    pub fn until_success(name: &str, child: Box<dyn BehaviorNode>) -> Self {
        Self {
            name: name.to_string(),
            child,
            invert: false,
            finished: false,
        }
    }

    pub fn until_failure(name: &str, child: Box<dyn BehaviorNode>) -> Self {
        Self {
            name: name.to_string(),
            child,
            invert: true,
            finished: false,
        }
    }
}

impl DecoratorNode for Until {
    fn child(&self) -> &Box<dyn BehaviorNode> {
        &self.child
    }

    fn child_mut(&mut self) -> &mut Box<dyn BehaviorNode> {
        &mut self.child
    }
}

impl BehaviorNode for Until {
    decorator_boilerplate!();

    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        let result = self.child.tick(ctx);

        if self.invert {
            // Until failure: repeat while child succeeds
            match result {
                NodeResult::Success => {
                    self.child.reset();
                    NodeResult::Running
                }
                NodeResult::Failure => NodeResult::Success,
                NodeResult::Running => NodeResult::Running,
            }
        } else {
            // Until success: repeat while child fails
            match result {
                NodeResult::Failure => {
                    self.child.reset();
                    NodeResult::Running
                }
                NodeResult::Success => NodeResult::Success,
                NodeResult::Running => NodeResult::Running,
            }
        }
    }
}

/// Runs the child once and remembers the result
#[derive(Clone)]
pub struct Memoir {
    pub name: String,
    child: Box<dyn BehaviorNode>,
    result: Option<NodeResult>,
    executed: bool,
}

impl Debug for Memoir {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Memoir")
            .field("name", &self.name)
            .field("executed", &self.executed)
            .field("result", &self.result)
            .finish()
    }
}

impl Memoir {
    pub fn new(name: &str, child: Box<dyn BehaviorNode>) -> Self {
        Self {
            name: name.to_string(),
            child,
            result: None,
            executed: false,
        }
    }
}

impl DecoratorNode for Memoir {
    fn child(&self) -> &Box<dyn BehaviorNode> {
        &self.child
    }

    fn child_mut(&mut self) -> &mut Box<dyn BehaviorNode> {
        &mut self.child
    }
}

impl BehaviorNode for Memoir {
    decorator_boilerplate!();

    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        if !self.executed {
            let result = self.child.tick(ctx);
            self.result = Some(result);
            self.executed = true;
            result
        } else {
            self.result.unwrap_or(NodeResult::Failure)
        }
    }
}

/// Time limiter: fails if child doesn't complete in time
#[derive(Clone)]
pub struct TimeLimit {
    pub name: String,
    child: Box<dyn BehaviorNode>,
    max_time: f32,
    elapsed: f32,
}

impl Debug for TimeLimit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TimeLimit")
            .field("name", &self.name)
            .field("max_time", &self.max_time)
            .field("elapsed", &self.elapsed)
            .finish()
    }
}

impl TimeLimit {
    pub fn new(name: &str, child: Box<dyn BehaviorNode>, max_time: f32) -> Self {
        Self {
            name: name.to_string(),
            child,
            max_time,
            elapsed: 0.0,
        }
    }
}

impl DecoratorNode for TimeLimit {
    fn child(&self) -> &Box<dyn BehaviorNode> {
        &self.child
    }

    fn child_mut(&mut self) -> &mut Box<dyn BehaviorNode> {
        &mut self.child
    }
}

impl BehaviorNode for TimeLimit {
    decorator_boilerplate!();

    fn tick(&mut self, ctx: &mut BTContext) -> NodeResult {
        if self.elapsed >= self.max_time {
            return NodeResult::Failure;
        }

        let result = self.child.tick(ctx);
        self.elapsed += ctx.dt;

        if self.elapsed >= self.max_time && result == NodeResult::Running {
            return NodeResult::Failure;
        }

        result
    }
}
