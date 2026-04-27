use cuii3d_common::Faction;

#[derive(Clone, Debug)]
pub enum Action {
    Rush { target: glam::Vec3 },
    Defend { position: glam::Vec3 },
    Flank { target: glam::Vec3 },
    Retreat,
    Idle,
}

pub struct DecisionTree {
    pub faction: Faction,
}

impl DecisionTree {
    pub fn default_for_faction(faction: Faction) -> Self {
        Self { faction }
    }

    pub fn evaluate(&self, influence: f32, health: f32, enemies_nearby: u32) -> Action {
        match self.faction {
            Faction::Stormguard => self.alpha_tree(influence, health, enemies_nearby),
            Faction::Ironclad => self.beta_tree(influence, health, enemies_nearby),
            Faction::Shadowtech => self.gamma_tree(influence, health, enemies_nearby),
            _ => self.beta_tree(influence, health, enemies_nearby),
        }
    }

    fn alpha_tree(&self, _influence: f32, health: f32, enemies: u32) -> Action {
        if health < 0.2 {
            return Action::Retreat;
        }
        if enemies > 0 {
            return Action::Rush {
                target: glam::Vec3::ZERO,
            };
        }
        Action::Flank {
            target: glam::Vec3::ZERO,
        }
    }

    fn beta_tree(&self, _influence: f32, health: f32, enemies: u32) -> Action {
        if health < 0.3 {
            return Action::Retreat;
        }
        if enemies > 2 {
            return Action::Defend {
                position: glam::Vec3::ZERO,
            };
        }
        Action::Idle
    }

    fn gamma_tree(&self, influence: f32, health: f32, enemies: u32) -> Action {
        if influence > 0.5 {
            self.alpha_tree(influence, health, enemies)
        } else {
            self.beta_tree(influence, health, enemies)
        }
    }
}
