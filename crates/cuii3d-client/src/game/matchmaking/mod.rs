//! Matchmaking module.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Matchmaker {
    queue: Vec<QueueEntry>,
    lobbies: Vec<Lobby>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueEntry {
    pub player_id: u32,
    pub skill_tier: SkillTier,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum SkillTier {
    Bronze,
    Silver,
    Gold,
    Platinum,
    Diamond,
}

impl SkillTier {
    pub fn from_mmr(mmr: u32) -> Self {
        match mmr {
            0..=999 => SkillTier::Bronze,
            1000..=1999 => SkillTier::Silver,
            2000..=2999 => SkillTier::Gold,
            3000..=3999 => SkillTier::Platinum,
            _ => SkillTier::Diamond,
        }
    }

    pub fn mmr_range(&self) -> (u32, u32) {
        match self {
            SkillTier::Bronze => (0, 999),
            SkillTier::Silver => (1000, 1999),
            SkillTier::Gold => (2000, 2999),
            SkillTier::Platinum => (3000, 3999),
            SkillTier::Diamond => (4000, 99999),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lobby {
    pub id: u32,
    pub name: String,
    pub host: u32,
    pub members: Vec<u32>,
    pub max_members: u32,
    pub map_id: Option<String>,
}

impl Matchmaker {
    pub fn new() -> Self {
        Self {
            queue: Vec::new(),
            lobbies: Vec::new(),
        }
    }

    pub fn queue_player(&mut self, player_id: u32, skill: SkillTier) {
        self.queue.push(QueueEntry {
            player_id,
            skill_tier: skill,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs() as u64,
        });
    }

    pub fn dequeue_player(&mut self, player_id: u32) {
        self.queue.retain(|e| e.player_id != player_id);
    }

    pub fn find_match(&mut self) -> Option<Vec<u32>> {
        if self.queue.len() < 2 {
            return None;
        }

        let first = &self.queue[0];
        let skill = first.skill_tier;
        let mut match_players = vec![first.player_id];

        for entry in self.queue.iter().skip(1) {
            if entry.skill_tier == skill && match_players.len() < 8 {
                match_players.push(entry.player_id);
            }
        }

        if match_players.len() >= 2 {
            for p in &match_players {
                self.queue.retain(|e| e.player_id != *p);
            }
            Some(match_players)
        } else {
            None
        }
    }

    pub fn create_lobby(&mut self, host: u32, name: String) -> u32 {
        let id = self.lobbies.len() as u32;
        self.lobbies.push(Lobby {
            id,
            name,
            host,
            members: vec![host],
            max_members: 8,
            map_id: None,
        });
        id
    }

    pub fn join_lobby(&mut self, lobby_id: u32, player: u32) -> bool {
        if let Some(lobby) = self.lobbies.get_mut(lobby_id as usize) {
            if lobby.members.len() < lobby.max_members as usize {
                lobby.members.push(player);
                return true;
            }
        }
        false
    }

    pub fn leave_lobby(&mut self, lobby_id: u32, player: u32) {
        if let Some(lobby) = self.lobbies.get_mut(lobby_id as usize) {
            lobby.members.retain(|&p| p != player);
        }
    }

    pub fn get_lobby(&self, id: u32) -> Option<&Lobby> {
        self.lobbies.get(id as usize)
    }
}

impl Default for Matchmaker {
    fn default() -> Self {
        Self::new()
    }
}
