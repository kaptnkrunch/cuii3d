//! Utility AI Considerations — Factors for scoring actions.
//!
//! Each consideration evaluates a single factor and returns a score [0, 1].

use crate::behavior_tree::BTContext;

#[derive(Debug, Clone)]
pub struct Score {
    pub value: f32,
    pub reasons: Vec<String>,
}

impl Score {
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            reasons: Vec::new(),
        }
    }

    pub fn with_reason(value: f32, reason: impl Into<String>) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            reasons: vec![reason.into()],
        }
    }

    pub fn min(self, other: Score) -> Score {
        if self.value < other.value {
            self
        } else {
            other
        }
    }

    pub fn max(self, other: Score) -> Score {
        if self.value > other.value {
            self
        } else {
            other
        }
    }

    pub fn invert(self) -> Score {
        Score {
            value: 1.0 - self.value,
            reasons: self.reasons,
        }
    }

    pub fn add(self, other: Score) -> Score {
        Score {
            value: (self.value + other.value).min(1.0),
            reasons: [self.reasons, other.reasons].concat(),
        }
    }

    pub fn multiply(self, other: Score) -> Score {
        Score {
            value: self.value * other.value,
            reasons: [self.reasons, other.reasons].concat(),
        }
    }
}

pub struct Modifier {
    pub name: String,
    pub multiplier: f32,
    pub additive: f32,
    pub curve: Curve,
}

impl Modifier {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            multiplier: 1.0,
            additive: 0.0,
            curve: Curve::Linear,
        }
    }

    pub fn multiply(mut self, m: f32) -> Self {
        self.multiplier = m;
        self
    }

    pub fn add(mut self, a: f32) -> Self {
        self.additive = a;
        self
    }

    pub fn curve(mut self, c: Curve) -> Self {
        self.curve = c;
        self
    }

    pub fn apply(&self, score: f32) -> f32 {
        let curved = self.curve.transform(score);
        (curved * self.multiplier + self.additive).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Curve {
    Linear,
    Quadratic,
    Sigmoid { midpoint: f32, steepness: f32 },
    Step,
}

impl Curve {
    pub fn transform(&self, x: f32) -> f32 {
        match self {
            Curve::Linear => x,
            Curve::Quadratic => x * x,
            Curve::Sigmoid {
                midpoint,
                steepness,
            } => {
                let x_centered = (x - midpoint) * steepness;
                1.0 / (1.0 + (-x_centered).exp())
            }
            Curve::Step => {
                if x >= 0.5 {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

pub trait UtilityConsideration: Send + Sync {
    fn name(&self) -> &str;
    fn score(&self, ctx: &BTContext) -> Score;
}

pub struct HealthConsideration {
    thresholds: HealthThresholds,
}

#[derive(Debug, Clone, Copy)]
pub struct HealthThresholds {
    pub critical: f32,
    pub low: f32,
    pub medium: f32,
}

impl Default for HealthThresholds {
    fn default() -> Self {
        Self {
            critical: 0.2,
            low: 0.4,
            medium: 0.7,
        }
    }
}

impl HealthConsideration {
    pub fn new() -> Self {
        Self {
            thresholds: HealthThresholds::default(),
        }
    }

    pub fn with_thresholds(mut self, thresholds: HealthThresholds) -> Self {
        self.thresholds = thresholds;
        self
    }
}

impl UtilityConsideration for HealthConsideration {
    fn name(&self) -> &str {
        "Health"
    }

    fn score(&self, ctx: &BTContext) -> Score {
        let health_pct = ctx.health_percent();

        let (value, reason) = if health_pct <= self.thresholds.critical {
            (1.0, "Critical health!")
        } else if health_pct <= self.thresholds.low {
            (0.8, "Low health")
        } else if health_pct <= self.thresholds.medium {
            (0.3, "Medium health")
        } else {
            (0.0, "Healthy")
        };

        Score::with_reason(value, reason)
    }
}

pub struct EnemyDistanceConsideration {
    pub engage_range: f32,
    pub flee_range: f32,
}

impl EnemyDistanceConsideration {
    pub fn new() -> Self {
        Self {
            engage_range: 30.0,
            flee_range: 10.0,
        }
    }
}

impl UtilityConsideration for EnemyDistanceConsideration {
    fn name(&self) -> &str {
        "EnemyDistance"
    }

    fn score(&self, ctx: &BTContext) -> Score {
        let distance = ctx.distance_to_target().unwrap_or(100.0);

        let (engage, flee) = if distance <= self.flee_range {
            (Score::new(1.0), Score::new(0.8))
        } else if distance <= self.engage_range {
            (Score::new(0.5), Score::new(0.2))
        } else {
            (Score::new(0.1), Score::new(0.0))
        };

        let should_flee = ctx.is_low_health();

        if should_flee {
            flee
        } else {
            engage
        }
    }
}

pub struct AmmoConsideration {
    pub low_threshold: f32,
    pub critical_threshold: f32,
}

impl AmmoConsideration {
    pub fn new() -> Self {
        Self {
            low_threshold: 0.3,
            critical_threshold: 0.1,
        }
    }
}

impl UtilityConsideration for AmmoConsideration {
    fn name(&self) -> &str {
        "Ammo"
    }

    fn score(&self, ctx: &BTContext) -> Score {
        let ammo = ctx.blackboard.get_float("ammo").unwrap_or(1.0);

        if ammo <= self.critical_threshold {
            Score::with_reason(1.0, "Critical ammo")
        } else if ammo <= self.low_threshold {
            Score::with_reason(0.7, "Low ammo")
        } else {
            Score::new(0.0)
        }
    }
}

pub struct CoverConsideration {
    pub has_cover: bool,
}

impl CoverConsideration {
    pub fn new() -> Self {
        Self { has_cover: false }
    }

    pub fn with_has_cover(mut self, has_cover: bool) -> Self {
        self.has_cover = has_cover;
        self
    }
}

impl UtilityConsideration for CoverConsideration {
    fn name(&self) -> &str {
        "Cover"
    }

    fn score(&self, ctx: &BTContext) -> Score {
        let enemy_shooting = ctx.blackboard.get_bool("enemy_shooting").unwrap_or(false);
        let health_pct = ctx.health_percent();

        if enemy_shooting && health_pct < 0.5 {
            Score::with_reason(1.0, "Taking fire, need cover")
        } else if !self.has_cover && enemy_shooting {
            Score::with_reason(0.7, "No cover, exposed")
        } else {
            Score::new(0.0)
        }
    }
}

pub struct AllyProximityConsideration {
    pub support_range: f32,
}

impl AllyProximityConsideration {
    pub fn new() -> Self {
        Self {
            support_range: 20.0,
        }
    }
}

impl UtilityConsideration for AllyProximityConsideration {
    fn name(&self) -> &str {
        "AllyProximity"
    }

    fn score(&self, ctx: &BTContext) -> Score {
        let nearby_allies = ctx.blackboard.get_int("nearby_allies").unwrap_or(0);
        let enemy_count = ctx.blackboard.get_int("nearby_enemies").unwrap_or(0);

        if nearby_allies == 0 && enemy_count > 0 {
            Score::with_reason(0.8, "Isolated, need backup")
        } else if nearby_allies < enemy_count {
            Score::with_reason(0.5, "Outnumbered")
        } else {
            Score::new(0.0)
        }
    }
}

pub struct ObjectiveProximityConsideration {
    pub objective_range: f32,
}

impl ObjectiveProximityConsideration {
    pub fn new() -> Self {
        Self {
            objective_range: 50.0,
        }
    }
}

impl UtilityConsideration for ObjectiveProximityConsideration {
    fn name(&self) -> &str {
        "ObjectiveProximity"
    }

    fn score(&self, ctx: &BTContext) -> Score {
        let objective_dist = ctx
            .blackboard
            .get_float("objective_distance")
            .unwrap_or(100.0);

        if objective_dist <= 5.0 {
            Score::with_reason(1.0, "At objective")
        } else if objective_dist <= self.objective_range {
            Score::with_reason(0.6, "Near objective")
        } else {
            Score::with_reason(0.3, "Far from objective")
        }
    }
}

pub struct CompositeConsideration<C1, C2> {
    inner: C1,
    other: C2,
    operation: CompositeOp,
}

#[derive(Debug, Clone, Copy)]
pub enum CompositeOp {
    Multiply,
    Average,
    Min,
    Max,
}

pub fn multiply<C1, C2>(c1: C1, c2: C2) -> CompositeConsideration<C1, C2>
where
    C1: UtilityConsideration,
    C2: UtilityConsideration,
{
    CompositeConsideration {
        inner: c1,
        other: c2,
        operation: CompositeOp::Multiply,
    }
}

impl<C1, C2> UtilityConsideration for CompositeConsideration<C1, C2>
where
    C1: UtilityConsideration,
    C2: UtilityConsideration,
{
    fn name(&self) -> &str {
        "Composite"
    }

    fn score(&self, ctx: &BTContext) -> Score {
        let s1 = self.inner.score(ctx);
        let s2 = self.other.score(ctx);

        match self.operation {
            CompositeOp::Multiply => s1.multiply(s2),
            CompositeOp::Average => Score::new((s1.value + s2.value) / 2.0),
            CompositeOp::Min => s1.min(s2),
            CompositeOp::Max => s1.max(s2),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_score_clamp() {
        let s = Score::new(1.5);
        assert!((s.value - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_health_consideration() {
        let mut ctx = BTContext::default();
        let mut being = crate::cellular_automata::LivingBeing::new(
            cuii3d_common::Faction::Stormguard,
            glam::Vec3::ZERO,
        );
        being.health = 15.0;
        ctx.living_being = Some(being);

        let health = HealthConsideration::new();
        let score = health.score(&ctx);

        assert!(score.value > 0.5);
    }

    #[test]
    fn test_sigmoid_curve() {
        let curve = Curve::Sigmoid {
            midpoint: 0.5,
            steepness: 10.0,
        };

        assert!(curve.transform(0.5) > 0.4);
        assert!(curve.transform(0.5) < 0.6);
    }
}
