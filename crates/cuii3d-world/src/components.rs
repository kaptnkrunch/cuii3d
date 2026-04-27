//! Domain components for the world layer.

#[derive(Debug, Clone, Default)]
pub struct PlayerLoadout {
    pub active_slot: u8,
    pub primary_id: u32,
    pub secondary_id: u32,
    pub melee_id: u32,
    pub tactical_id: u32,
    pub ultimate_id: u32,
    pub score: u32,
    pub streak_charge: u32,
}

impl PlayerLoadout {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_primary(mut self, id: u32) -> Self {
        self.primary_id = id;
        self
    }

    pub fn with_secondary(mut self, id: u32) -> Self {
        self.secondary_id = id;
        self
    }

    pub fn add_score(&mut self, points: u32) {
        self.score += points;
        self.streak_charge += points;
    }

    pub fn can_activate_streak(&self, threshold: u32) -> bool {
        self.streak_charge >= threshold
    }

    pub fn consume_streak(&mut self, threshold: u32) -> bool {
        if self.streak_charge >= threshold {
            self.streak_charge -= threshold;
            true
        } else {
            false
        }
    }
}
