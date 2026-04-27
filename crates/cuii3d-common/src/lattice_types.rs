//! POD types for Lattice AI.

#[derive(Debug, Clone, PartialEq)]
pub enum LatticeResult {
    GrowthSuccess { cells_grown: u32 },
    GrowthFailed { reason: String },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatticeNeeds {
    pub biomass: f32,
    pub energy: f32,
    pub thermal: f32,
    pub structural: f32,
    pub replication: f32,
    pub thermal_stability: f32,
}

impl Default for LatticeNeeds {
    fn default() -> Self {
        Self {
            biomass: 50.0,
            energy: 50.0,
            thermal: 50.0,
            structural: 50.0,
            replication: 50.0,
            thermal_stability: 50.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatticeEnvironment {
    pub temperature: f32,
    pub humidity: f32,
    pub near_fire: bool,
    pub fire_intensity: f32,
    pub player_within_range: bool,
    pub player_distance: f32,
    pub wildlife_nearby: f32,
    pub precipitation: f32,
    pub neighbor_aggression: f32,
}

impl Default for LatticeEnvironment {
    fn default() -> Self {
        Self {
            temperature: 20.0,
            humidity: 50.0,
            near_fire: false,
            fire_intensity: 0.0,
            player_within_range: false,
            player_distance: 100.0,
            wildlife_nearby: 0.0,
            precipitation: 0.0,
            neighbor_aggression: 0.0,
        }
    }
}

/// Marker trait for events that provide a scalar value.
pub trait ScalarValue {
    fn get_value(&self) -> f32;
}

/// Marker trait for configs that provide a coefficient for an event.
pub trait WeightedCoefficient<E> {
    fn get_coefficient(&self, event: &E) -> f32;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LatticeRewardEvent {
    BiomassConsumed(f32),
    CrystalGrown,
    ThermalStable,
    PlayerHarvested,
    TerritoryExpanded(f32),
    FireEscaped,
    PlayerAggroCaused(f32),
    FireDamaged(f32),
    FreezingDamage(f32),
    OverheatingDamage(f32),
    Starvation,
    ThermalDanger,
    PlayerKilled,
    TerritoryLost(f32),
}

impl ScalarValue for LatticeRewardEvent {
    fn get_value(&self) -> f32 {
        match self {
            LatticeRewardEvent::BiomassConsumed(amt) => *amt,
            LatticeRewardEvent::TerritoryExpanded(amt) => *amt,
            LatticeRewardEvent::PlayerAggroCaused(amt) => *amt,
            LatticeRewardEvent::FireDamaged(amt) => *amt,
            LatticeRewardEvent::FreezingDamage(amt) => *amt,
            LatticeRewardEvent::OverheatingDamage(amt) => *amt,
            LatticeRewardEvent::TerritoryLost(amt) => *amt,
            _ => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatticeRewardConfig {
    pub biomass_consumed: f32,
    pub crystal_grown: f32,
    pub thermal_stable: f32,
    pub player_harvested: f32,
    pub territory_expanded: f32,
    pub fire_escaped: f32,
    pub player_aggro_caused: f32,
    pub fire_damaged: f32,
    pub freezing_damage: f32,
    pub overheating_damage: f32,
    pub starvation: f32,
    pub thermal_danger: f32,
    pub player_killed: f32,
    pub territory_lost: f32,
}

impl Default for LatticeRewardConfig {
    fn default() -> Self {
        Self {
            biomass_consumed: 1.0,
            crystal_grown: 25.0,
            thermal_stable: 0.1,
            player_harvested: 5.0,
            territory_expanded: 0.5,
            fire_escaped: 2.0,
            player_aggro_caused: -1.0,
            fire_damaged: -5.0,
            freezing_damage: -2.0,
            overheating_damage: -2.0,
            starvation: -1.0,
            thermal_danger: -1.0,
            player_killed: 20.0,
            territory_lost: -2.0,
        }
    }
}

impl LatticeRewardConfig {
    pub fn aggressive() -> Self {
        Self {
            biomass_consumed: 2.0,
            crystal_grown: 150.0,
            thermal_stable: 0.0,
            player_harvested: 10.0,
            territory_expanded: 2.0,
            fire_escaped: 1.0,
            player_aggro_caused: 2.0,
            fire_damaged: -2.0,
            freezing_damage: -1.0,
            overheating_damage: -1.0,
            starvation: -2.0,
            thermal_danger: -1.0,
            player_killed: 50.0,
            territory_lost: -5.0,
        }
    }

    pub fn calculate(&self, event: &LatticeRewardEvent) -> f32 {
        match event {
            LatticeRewardEvent::BiomassConsumed(amount) => self.biomass_consumed * *amount,
            LatticeRewardEvent::CrystalGrown => self.crystal_grown,
            LatticeRewardEvent::ThermalStable => self.thermal_stable,
            LatticeRewardEvent::PlayerHarvested => self.player_harvested,
            LatticeRewardEvent::TerritoryExpanded(amount) => self.territory_expanded * *amount,
            LatticeRewardEvent::FireEscaped => self.fire_escaped,
            LatticeRewardEvent::PlayerAggroCaused(amount) => self.player_aggro_caused * *amount,
            LatticeRewardEvent::FireDamaged(amount) => self.fire_damaged * *amount,
            LatticeRewardEvent::FreezingDamage(amount) => self.freezing_damage * *amount,
            LatticeRewardEvent::OverheatingDamage(amount) => self.overheating_damage * *amount,
            LatticeRewardEvent::Starvation => self.starvation,
            LatticeRewardEvent::ThermalDanger => self.thermal_danger,
            LatticeRewardEvent::PlayerKilled => self.player_killed,
            LatticeRewardEvent::TerritoryLost(amount) => self.territory_lost * *amount,
        }
    }
}

impl WeightedCoefficient<LatticeRewardEvent> for LatticeRewardConfig {
    fn get_coefficient(&self, event: &LatticeRewardEvent) -> f32 {
        match event {
            LatticeRewardEvent::BiomassConsumed(_) => self.biomass_consumed,
            LatticeRewardEvent::CrystalGrown => self.crystal_grown,
            LatticeRewardEvent::ThermalStable => self.thermal_stable,
            LatticeRewardEvent::PlayerHarvested => self.player_harvested,
            LatticeRewardEvent::TerritoryExpanded(_) => self.territory_expanded,
            LatticeRewardEvent::FireEscaped => self.fire_escaped,
            LatticeRewardEvent::PlayerAggroCaused(_) => self.player_aggro_caused,
            LatticeRewardEvent::FireDamaged(_) => self.fire_damaged,
            LatticeRewardEvent::FreezingDamage(_) => self.freezing_damage,
            LatticeRewardEvent::OverheatingDamage(_) => self.overheating_damage,
            LatticeRewardEvent::Starvation => self.starvation,
            LatticeRewardEvent::ThermalDanger => self.thermal_danger,
            LatticeRewardEvent::PlayerKilled => self.player_killed,
            LatticeRewardEvent::TerritoryLost(_) => self.territory_lost,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LatticeTransition {
    pub t: f32,
    pub lattice_id: u32,
    pub reward_event: LatticeRewardEvent,
    pub needs: LatticeNeeds,
    pub environment: LatticeEnvironment,
    pub action: LatticeAction,
    pub result: LatticeResult,
    pub reward: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LatticeAction {
    Grow,
    Spread,
    Contract,
    Harvest,
    SeekBiomass,
    Expand,
}