//! Integration tests for Wildlife AI Locomotion
use crate::wildlife::{WildlifeAI, Action};
use cuii3d_common::wildlife_types::{WildlifeCreatureCore, EnvironmentalFactors};
use glam::Vec3;

// Mock service for testing
struct MockWildlifeService;
impl cuii3d_common::wildlife_types::WildlifeSimulationService for MockWildlifeService {
    fn update(&self, _creature: &mut WildlifeCreatureCore, _dt: f32, _env: &EnvironmentalFactors, _species: &cuii3d_common::wildlife_types::WildlifeSpecies) {}
    fn predator_nearby(&self, _env: &EnvironmentalFactors, _pos: [f32; 3]) -> bool { false }
    fn food_availability(&self, _env: &EnvironmentalFactors, _species_id: &u32) -> f32 { 1.0 }
    fn apply_damage(&self, _creature: &mut WildlifeCreatureCore, _amount: f32) {}
    fn apply_heal(&self, _creature: &mut WildlifeCreatureCore, _amount: f32) {}
    fn apply_eat(&self, _creature: &mut WildlifeCreatureCore, _amount: f32) {}
}

#[test]
fn test_wildlife_locomotion_integration() {
    let ai = WildlifeAI::default();
    let service = MockWildlifeService;
    
    let mut creature = WildlifeCreatureCore {
        id: 1,
        species_id: 1,
        health: 100.0,
        max_health: 100.0,
        hunger: 0.0,
        thirst: 0.0,
        energy: 100.0,
        age: 0.0,
        position: [0.0, 0.0, 0.0],
        velocity: [1.0, 0.0, 0.0], // Moving East
        rotation: [0.0, 0.0, 0.0, 1.0],
        needs: [0.0; 7],
        target: None,
        state: cuii3d_common::wildlife_types::CreatureAIState::Wandering,
        locomotion: cuii3d_common::types::LocomotionState {
            phase: 0.0,
            amplitude: 1.0,
            frequency: 1.0,
            modulus: 0.1,
        },
    };

    let initial_pos = creature.position;
    let initial_phase = creature.locomotion.phase;
    let dt = 0.1;

    // Execute an action (Wander)
    ai.execute_action(Action::Wander, &mut creature, dt, &service);

    // Verify position changed
    assert!(creature.position[0] != initial_pos[0], "Position X should change");
    
    // Verify vertical bobbing occurred (Position Y should not be 0.0)
    assert!(creature.position[1] != 0.0, "Vertical bobbing should be applied to Y axis");
    
    // Verify phase progressed
    assert!(creature.locomotion.phase > initial_phase, "Locomotion phase should increment");
}

#[test]
fn test_thermal_influence_on_locomotion() {
    let ai = WildlifeAI::default();
    let service = MockWildlifeService;
    
    // Creature 1: Smooth (low modulus)
    let mut c_smooth = WildlifeCreatureCore {
        id: 1,
        species_id: 1,
        health: 100.0,
        max_health: 100.0,
        hunger: 0.0,
        thirst: 0.0,
        energy: 100.0,
        age: 0.0,
        position: [0.0, 0.0, 0.0],
        velocity: [1.0, 0.0, 0.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        needs: [0.0; 7],
        target: None,
        state: cuii3d_common::wildlife_types::CreatureAIState::Wandering,
        locomotion: cuii3d_common::types::LocomotionState {
            phase: 0.0,
            amplitude: 1.0,
            frequency: 1.0,
            modulus: 0.0, // Pure sine
        },
    };

    // Creature 2: Stiff (high modulus)
    let mut c_stiff = WildlifeCreatureCore {
        id: 2,
        species_id: 1,
        health: 100.0,
        max_health: 100.0,
        hunger: 0.0,
        thirst: 0.0,
        energy: 100.0,
        age: 0.0,
        position: [0.0, 0.0, 0.0],
        velocity: [1.0, 0.0, 0.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        needs: [0.0; 7],
        target: None,
        state: cuii3d_common::wildlife_types::CreatureAIState::Wandering,
        locomotion: cuii3d_common::types::LocomotionState {
            phase: 0.0,
            amplitude: 1.0,
            frequency: 1.0,
            modulus: 0.9, // Stiff pulse
        },
    };

    let dt = 0.1;
    ai.execute_action(Action::Wander, &mut c_smooth, dt, &service);
    ai.execute_action(Action::Wander, &mut c_stiff, dt, &service);

    // The Y offsets should be different because sn(u|0) != sn(u|0.9)
    assert!((c_smooth.position[1] - c_stiff.position[1]).abs() > 1e-6, "Thermal modulus should change movement pattern");
}
