//! Utility-Based AI — Score-based action selection.
//!
//! ## Overview
//! Utility AI calculates a score for each possible action and selects
//! the highest-scoring action. More flexible than behavior trees for
//! dynamic decision-making.
//!
//! ## Architecture
//! - **Considerations**: Evaluate a single factor (health, ammo, etc.)
//! - **UtilityActions**: Combine multiple considerations with modifiers
//! - **UtilityDecisionMaker**: Score all actions, execute highest
//!
//! ## Usage
//! ```rust
//! let maker = UtilityDecisionMaker::new()
//!     .add_action("Attack", attack_consideration, 1.0)
//!     .add_action("Flee", health_consideration, 1.0);
//! let action = maker.select(&ctx);
//! ```

pub mod actions;
pub mod considerations;
pub mod decisionmaker;

pub use actions::{CombatActions, MovementActions, UtilityAction};
pub use considerations::{CompositeConsideration, Curve, Modifier, Score, UtilityConsideration};
pub use decisionmaker::UtilityDecisionMaker;

pub type Action = UtilityAction;
