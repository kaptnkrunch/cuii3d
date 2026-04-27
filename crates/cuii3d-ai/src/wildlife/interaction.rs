//! Wildlife Interaction — Player interactions and journal.

use cuii3d_common::wildlife_types::SpeciesId;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WildlifeInteraction {
    Observe,
    Hunt,
    Study,
    Scare,
    Attract,
}

impl WildlifeInteraction {
    pub fn effect_on_creature(&self) -> &'static str {
        match self {
            WildlifeInteraction::Observe => "No effect",
            WildlifeInteraction::Hunt => "Creature flees or fights",
            WildlifeInteraction::Study => "Gather data for journal",
            WildlifeInteraction::Scare => "Creature flees",
            WildlifeInteraction::Attract => "Creature approaches",
        }
    }

    pub fn stealth_required(&self) -> bool {
        matches!(
            self,
            WildlifeInteraction::Observe | WildlifeInteraction::Study
        )
    }
}

#[derive(Debug, Clone)]
pub struct WildlifeJournal {
    pub discovered: HashSet<SpeciesId>,
    pub observed_behaviors: HashSet<BehaviorType>,
    pub population_notes: HashMap<SpeciesId, String>,
    pub sighting_locations: HashMap<SpeciesId, Vec<Sighting>>,
    pub total_observations: u32,
}

impl WildlifeJournal {
    pub fn new() -> Self {
        Self {
            discovered: HashSet::new(),
            observed_behaviors: HashSet::new(),
            population_notes: HashMap::new(),
            sighting_locations: HashMap::new(),
            total_observations: 0,
        }
    }

    pub fn discover_species(&mut self, species_id: SpeciesId) {
        self.discovered.insert(species_id);
    }

    pub fn record_observation(
        &mut self,
        species_id: SpeciesId,
        behavior: BehaviorType,
        location: glam::Vec3,
    ) {
        self.total_observations += 1;
        self.discovered.insert(species_id);
        self.observed_behaviors.insert(behavior);

        let sighting = Sighting {
            position: location,
            behavior,
            timestamp: 0.0,
        };

        self.sighting_locations
            .entry(species_id)
            .or_insert_with(Vec::new)
            .push(sighting);
    }

    pub fn add_note(&mut self, species_id: SpeciesId, note: &str) {
        self.population_notes
            .entry(species_id)
            .or_insert_with(String::new)
            .push_str(note);
        self.population_notes
            .entry(species_id)
            .or_insert_with(String::new)
            .push('\n');
    }

    pub fn discovery_percentage(&self, total_species: usize) -> f32 {
        if total_species == 0 {
            0.0
        } else {
            (self.discovered.len() as f32 / total_species as f32) * 100.0
        }
    }

    pub fn get_sighting_count(&self, species_id: SpeciesId) -> usize {
        self.sighting_locations
            .get(&species_id)
            .map(|s| s.len())
            .unwrap_or(0)
    }

    pub fn recent_sightings(&self, species_id: SpeciesId, count: usize) -> Vec<&Sighting> {
        self.sighting_locations
            .get(&species_id)
            .map(|s| s.iter().rev().take(count).collect())
            .unwrap_or_default()
    }
}

impl Default for WildlifeJournal {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum BehaviorType {
    Idle,
    Wandering,
    Grazing,
    Drinking,
    Fleeing,
    Hunting,
    Sleeping,
    Mating,
    Fighting,
    Calling,
    Flying,
    Swimming,
    Nesting,
    Migrating,
}

impl BehaviorType {
    pub fn display_name(&self) -> &'static str {
        match self {
            BehaviorType::Idle => "Idle",
            BehaviorType::Wandering => "Wandering",
            BehaviorType::Grazing => "Grazing",
            BehaviorType::Drinking => "Drinking",
            BehaviorType::Fleeing => "Fleeing",
            BehaviorType::Hunting => "Hunting",
            BehaviorType::Sleeping => "Sleeping",
            BehaviorType::Mating => "Mating",
            BehaviorType::Fighting => "Fighting",
            BehaviorType::Calling => "Calling",
            BehaviorType::Flying => "Flying",
            BehaviorType::Swimming => "Swimming",
            BehaviorType::Nesting => "Nesting",
            BehaviorType::Migrating => "Migrating",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Sighting {
    pub position: glam::Vec3,
    pub behavior: BehaviorType,
    pub timestamp: f32,
}
