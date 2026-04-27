//! Map vote system for selecting next map.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapDef {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub size: MapSize,
    pub modes: Vec<&'static str>,
    pub spawn_points: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum MapSize {
    Small,
    Medium,
    Large,
}

impl MapSize {
    pub fn max_players(&self) -> u32 {
        match self {
            MapSize::Small => 8,
            MapSize::Medium => 16,
            MapSize::Large => 32,
        }
    }
}

pub struct MapDatabase;

impl MapDatabase {
    pub fn get(id: &str) -> Option<MapDef> {
        match id {
            "vanguard" => Some(MapDef {
                id: "vanguard",
                name: "Vanguard Platform",
                description: "Orbital station battlefield",
                size: MapSize::Medium,
                modes: vec!["Team Deathmatch", "Capture The Flag"],
                spawn_points: 16,
            }),
            "phantom" => Some(MapDef {
                id: "phantom",
                name: "Phantom Foundry",
                description: "Industrial complex",
                size: MapSize::Small,
                modes: vec!["Free For All", "Team Deathmatch"],
                spawn_points: 8,
            }),
            "arcane" => Some(MapDef {
                id: "arcane",
                name: "Arcane Temple",
                description: "Ancient mystical site",
                size: MapSize::Large,
                modes: vec!["Capture The Flag", "Search And Destroy"],
                spawn_points: 24,
            }),
            _ => None,
        }
    }

    pub fn all_maps() -> Vec<MapDef> {
        vec![
            MapDef {
                id: "vanguard",
                name: "Vanguard Platform",
                description: "Orbital station battlefield",
                size: MapSize::Medium,
                modes: vec!["Team Deathmatch", "Capture The Flag"],
                spawn_points: 16,
            },
            MapDef {
                id: "phantom",
                name: "Phantom Foundry",
                description: "Industrial complex",
                size: MapSize::Small,
                modes: vec!["Free For All", "Team Deathmatch"],
                spawn_points: 8,
            },
            MapDef {
                id: "arcane",
                name: "Arcane Temple",
                description: "Ancient mystical site",
                size: MapSize::Large,
                modes: vec!["Capture The Flag", "Search And Destroy"],
                spawn_points: 24,
            },
        ]
    }

    pub fn for_mode(mode: &str) -> Vec<MapDef> {
        Self::all_maps()
            .into_iter()
            .filter(|m| m.modes.iter().any(|&m| m == mode))
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapVote {
    pub map_options: Vec<String>,
    pub votes: HashMap<u32, u8>,
    pub started_at: u64,
    pub duration_secs: u32,
    pub accepted: bool,
}

impl MapVote {
    pub fn new(options: Vec<String>) -> Self {
        Self {
            map_options: options,
            votes: HashMap::new(),
            started_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs() as u64,
            duration_secs: 15,
            accepted: false,
        }
    }

    pub fn vote(&mut self, client_id: u32, map_index: u8) {
        if (map_index as usize) < self.map_options.len() {
            self.votes.insert(client_id, map_index);
        }
    }

    pub fn is_expired(&self) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as u64;
        now - self.started_at >= self.duration_secs as u64
    }

    pub fn winner(&self) -> Option<&str> {
        if self.votes.is_empty() {
            return None;
        }

        let mut counts: HashMap<u8, u32> = HashMap::new();
        for &vote in self.votes.values() {
            *counts.entry(vote).or_insert(0) += 1;
        }

        let mut sorted: Vec<_> = counts.iter().collect();
        sorted.sort_by(|a, b| b.1.cmp(a.1));

        if let Some((&idx, _)) = sorted.first() {
            self.map_options.get(idx as usize).map(|s| s.as_str())
        } else {
            None
        }
    }

    pub fn tally(&self) -> Vec<(String, u32)> {
        let mut counts: HashMap<u8, u32> = HashMap::new();
        for &vote in self.votes.values() {
            *counts.entry(vote).or_insert(0) += 1;
        }

        let mut result: Vec<_> = counts
            .iter()
            .filter_map(|(&idx, &count)| {
                self.map_options
                    .get(idx as usize)
                    .map(|id| (id.to_string(), count))
            })
            .collect();

        result.sort_by(|a, b| b.1.cmp(&a.1));
        result
    }
}
