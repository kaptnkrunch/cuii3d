//! Game logic — factions, modes, game state, weapons, snapshots, scorestreaks, lore.

pub mod factions;
pub mod items;
pub mod loadout;
pub mod lore;
pub mod maps;
pub mod matchmaking;
pub mod modes;
pub mod scoreboard;
pub mod scorestreaks;
pub mod simulation;
pub mod snapshot;
pub mod spawn_manager;
pub mod spectator;
pub mod state;
pub mod voting;
pub mod weapons;
pub mod world;

pub use lore::{
    CharacterBio, FactionLore, LoreDatabase, LoreEntry, LoreSignificance, TechEntry, TechTier,
    TerritoryEntry, TerritorySignificance, Timeline, WorldEvent,
};
