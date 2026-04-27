//! Wildlife AI — Creature needs, utility-based decision making.

use cuii3d_common::wildlife_types::WildlifeCreatureCore;
use cuii3d_common::wildlife_types::{CreatureAIState, EnvironmentalFactors};
use cuii3d_common::types::LocomotionState;
use crate::locomotion::{ElasticOscillator, OscillatorConfig};
use glam::Vec3;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Need {
    Hunger,
    Thirst,
    Safety,
    Rest,
    Reproduction,
    Territory,
    ThermalComfort,
}

impl Need {
    pub fn index(&self) -> usize {
        match self {
            Need::Hunger => 0,
            Need::Thirst => 1,
            Need::Safety => 2,
            Need::Rest => 3,
            Need::Reproduction => 4,
            Need::Territory => 5,
            Need::ThermalComfort => 6,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CreatureState {
    pub creature_id: u64,
    pub needs: [f32; 7],
    pub energy: f32,
    pub health: f32,
    pub age: f32,
    pub position: Vec3,
    pub target: Option<Vec3>,
    pub current_action: Action,
    pub state: CreatureAIState,
}

impl CreatureState {
    pub fn from_creature(creature: &WildlifeCreatureCore) -> Self {
        Self {
            creature_id: creature.id,
            needs: creature.needs,
            energy: creature.energy,
            health: creature.health,
            age: creature.age,
            position: creature.position.into(),
            target: creature.target.map(|t| t.into()),
            current_action: Action::Idle,
            state: creature.state,
        }
    }

    pub fn dominant_need(&self) -> Need {
        let mut max_need = Need::Hunger;
        let mut max_value = self.needs[0];

        for (i, &value) in self.needs.iter().enumerate() {
            if value > max_value {
                max_value = value;
                max_need = match i {
                    0 => Need::Hunger,
                    1 => Need::Thirst,
                    2 => Need::Safety,
                    3 => Need::Rest,
                    4 => Need::Reproduction,
                    5 => Need::Territory,
                    6 => Need::ThermalComfort,
                    _ => Need::Hunger,
                };
            }
        }

        max_need
    }

    pub fn is_critical(&self, need: Need) -> bool {
        self.needs[need.index()] > 80.0
    }

    pub fn is_urgent(&self, need: Need) -> bool {
        self.needs[need.index()] > 50.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Idle,
    Wander,
    Flee,
    Hunt,
    Eat,
    Drink,
    Sleep,
    SeekShelter,
    FindMate,
    PatrolTerritory,
    Graze,
}

pub struct WildlifeAI {
    considerations: HashMap<Need, Box<dyn NeedConsideration>>,
    decision_maker: UtilityDecisionMaker,
}

pub trait NeedConsideration: Send + Sync {
    fn score(&self, state: &CreatureState, env: &EnvironmentalFactors, service: &dyn cuii3d_common::WildlifeSimulationService) -> f32;
}

impl WildlifeAI {
    pub fn new() -> Self {
        let mut ai = Self {
            considerations: HashMap::new(),
            decision_maker: UtilityDecisionMaker::new(),
        };
        ai.register_default_considerations();
        ai
    }

    pub fn decision_maker(&self) -> &UtilityDecisionMaker {
        &self.decision_maker
    }

    pub fn decision_maker_mut(&mut self) -> &mut UtilityDecisionMaker {
        &mut self.decision_maker
    }

    fn register_default_considerations(&mut self) {
        self.considerations
            .insert(Need::Hunger, Box::new(HungerConsideration));
        self.considerations
            .insert(Need::Thirst, Box::new(ThirstConsideration));
        self.considerations
            .insert(Need::Safety, Box::new(SafetyConsideration));
        self.considerations
            .insert(Need::Rest, Box::new(RestConsideration));
        self.considerations
            .insert(Need::ThermalComfort, Box::new(ThermalComfortConsideration));
    }

    pub fn decide(&self, state: &CreatureState, env: &EnvironmentalFactors, service: &dyn cuii3d_common::WildlifeSimulationService) -> Action {
        let mut scores: HashMap<Need, f32> = HashMap::new();

        for (need, consideration) in &self.considerations {
            let score = consideration.score(state, env, service);
            scores.insert(*need, score);
        }

        let mut max_score = 0.0;
        let mut best_action = Action::Idle;

        for (need, score) in &scores {
            if *score > max_score {
                max_score = *score;
                best_action = self.need_to_action(*need);
            }
        }

        if state.is_critical(Need::Safety)
            && scores.get(&Need::Safety).copied().unwrap_or(0.0) > 0.7
        {
            best_action = Action::Flee;
        }

        best_action
    }

    fn need_to_action(&self, need: Need) -> Action {
        match need {
            Need::Hunger => Action::Graze,
            Need::Thirst => Action::Drink,
            Need::Safety => Action::SeekShelter,
            Need::Rest => Action::Sleep,
            Need::Reproduction => Action::FindMate,
            Need::Territory => Action::PatrolTerritory,
            Need::ThermalComfort => Action::SeekShelter,
        }
    }

    pub fn execute_action(&self, action: Action, creature: &mut WildlifeCreatureCore, dt: f32, service: &dyn cuii3d_common::WildlifeSimulationService) {
        match action {
            Action::Idle => {
                creature.velocity = Vec3::ZERO.into();
                creature.state = CreatureAIState::Idle;
            }
            Action::Wander => {
                self.wander(creature, dt);
                creature.state = CreatureAIState::Wandering;
            }
            Action::Flee => {
                if let Some(target) = creature.target {
                    let pos: Vec3 = creature.position.into();
                    let target_v: Vec3 = target.into();
                    let flee_dir = (pos - target_v).normalize();
                    creature.velocity = flee_dir.into();
                }
                creature.state = CreatureAIState::Fleeing;
            }
            Action::Sleep => {
                creature.velocity = Vec3::ZERO.into();
                creature.energy += dt * 5.0;
                creature.state = CreatureAIState::Sleeping;
            }
            Action::Eat => {
                service.apply_eat(creature, dt * 10.0);
                creature.state = CreatureAIState::Eating;
            }
            _ => {}
        }

        // Integrate Elastic Locomotion
        let mut osc = ElasticOscillator::new(OscillatorConfig {
            amplitude: creature.locomotion.amplitude,
            frequency: creature.locomotion.frequency,
            modulus: creature.locomotion.modulus,
        });
        osc.phase = creature.locomotion.phase;
        
        let offset = osc.tick(dt);
        creature.locomotion.phase = osc.phase;

        let new_pos: Vec3 = creature.position.into();
        let vel: Vec3 = creature.velocity.into();
        
        // Add organic bobbing to the movement (Y-axis)
        let organic_vel = vel + Vec3::new(0.0, offset * 2.0, 0.0);
        
        creature.position = (new_pos + organic_vel * dt).into();
    }

    fn wander(&self, creature: &mut WildlifeCreatureCore, _dt: f32) {
        let current: Vec3 = creature.position.into();
        if creature.target.is_none() || current.distance(creature.target.unwrap().into()) < 1.0 {
            let offset = Vec3::new(rand_float() * 20.0 - 10.0, 0.0, rand_float() * 20.0 - 10.0);
            creature.target = Some((current + offset).into());
        }

        if let Some(target) = creature.target {
            let target_v: Vec3 = target.into();
            let direction = (target_v - current).normalize();
            creature.velocity = direction.into();
        }
    }
}

impl Default for WildlifeAI {
    fn default() -> Self {
        Self::new()
    }
}

struct HungerConsideration;
impl NeedConsideration for HungerConsideration {
    fn score(&self, state: &CreatureState, _env: &EnvironmentalFactors, _service: &dyn cuii3d_common::WildlifeSimulationService) -> f32 {
        let hunger = state.needs[Need::Hunger.index()];
        hunger / 100.0
    }
}

struct ThirstConsideration;
impl NeedConsideration for ThirstConsideration {
    fn score(&self, state: &CreatureState, _env: &EnvironmentalFactors, _service: &dyn cuii3d_common::WildlifeSimulationService) -> f32 {
        let thirst = state.needs[Need::Thirst.index()];
        thirst / 100.0
    }
}

struct SafetyConsideration;
impl NeedConsideration for SafetyConsideration {
    fn score(&self, state: &CreatureState, env: &EnvironmentalFactors, service: &dyn cuii3d_common::WildlifeSimulationService) -> f32 {
        let safety = state.needs[Need::Safety.index()];
        let base_score = safety / 100.0;

        if service.predator_nearby(env, state.position.into()) {
            (base_score + 0.5).min(1.0)
        } else {
            base_score
        }
    }
}

struct RestConsideration;
impl NeedConsideration for RestConsideration {
    fn score(&self, state: &CreatureState, _env: &EnvironmentalFactors, _service: &dyn cuii3d_common::WildlifeSimulationService) -> f32 {
        if state.energy < 50.0 {
            (50.0 - state.energy) / 50.0
        } else {
            0.0
        }
    }
}

struct ThermalComfortConsideration;
impl NeedConsideration for ThermalComfortConsideration {
    fn score(&self, state: &CreatureState, _env: &EnvironmentalFactors, _service: &dyn cuii3d_common::WildlifeSimulationService) -> f32 {
        let thermal = state.needs[Need::ThermalComfort.index()];
        thermal / 100.0
    }
}

pub struct UtilityDecisionMaker;

impl UtilityDecisionMaker {
    pub fn new() -> Self {
        Self
    }
}

impl Default for UtilityDecisionMaker {
    fn default() -> Self {
        Self::new()
    }
}

thread_local! {
    static RNG: std::cell::UnsafeCell<u64> = std::cell::UnsafeCell::new(7777777);
}

fn rand_float() -> f32 {
    RNG.with(|s| {
        let state = unsafe { &mut *s.get() };
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (*state % 1000000) as f32 / 1000000.0
    })
}
