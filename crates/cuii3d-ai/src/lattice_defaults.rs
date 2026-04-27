use cuii3d_common::lattice_types::{LatticeNeeds, LatticeEnvironment, LatticeRewardConfig};

pub fn default_lattice_needs() -> LatticeNeeds {
    LatticeNeeds {
        biomass: 50.0,
        energy: 80.0,
        thermal: 0.0,
        structural: 100.0,
        replication: 30.0,
        thermal_stability: 50.0,
    }
}

pub fn default_lattice_environment() -> LatticeEnvironment {
    LatticeEnvironment {
        temperature: 20.0,
        humidity: 50.0,
        near_fire: false,
        fire_intensity: 0.0,
        player_within_range: false,
        player_distance: f32::MAX,
        wildlife_nearby: 0.0,
        precipitation: 0.0,
        neighbor_aggression: 0.0,
    }
}

pub fn default_lattice_reward_config() -> LatticeRewardConfig {
    LatticeRewardConfig {
        biomass_consumed: 0.5,
        crystal_grown: 25.0,
        thermal_stable: 5.0,
        player_harvested: 100.0,
        territory_expanded: 1.0,
        fire_escaped: 30.0,
        player_aggro_caused: -5.0,
        fire_damaged: -20.0,
        freezing_damage: -15.0,
        overheating_damage: -15.0,
        starvation: -50.0,
        thermal_danger: -15.0,
        player_killed: -30.0,
        territory_lost: -2.0,
    }
}

pub fn aggressive_lattice_reward_config() -> LatticeRewardConfig {
    LatticeRewardConfig {
        player_harvested: 150.0,
        biomass_consumed: 1.0,
        fire_damaged: -10.0,
        starvation: -30.0,
        ..default_lattice_reward_config()
    }
}
