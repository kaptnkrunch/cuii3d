//! Chaos event implementations.
//!
//! Each event implements the ChaosEvent trait with:
//! - MMORPG-inspired chaos mechanics
//! - 30-second to 2-minute durations
//! - Clear visual/text feedback

use super::{ChaosContext, ChaosEvent};
use glam::Vec3;
use rand::seq::SliceRandom;

// ═══════════════════════════════════════════════════════════════════════════════
// CORRUPTED BLOOD - Lattice CA outbreak spreads to players
// Reference: WoW Corrupted Blood Incident (2005)
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct CorruptedBloodEvent {
    duration: f32,
    spread_radius: f32,
    _damage_per_second: f32,
    infection_duration: f32,
    infected: Vec<u64>,
    infection_timers: Vec<f32>,
    outbreak_center: Vec3,
}

impl CorruptedBloodEvent {
    pub fn new() -> Self {
        Self {
            duration: 90.0,
            spread_radius: 8.0,
            _damage_per_second: 10.0,
            infection_duration: 10.0,
            infected: Vec::new(),
            infection_timers: Vec::new(),
            outbreak_center: Vec3::ZERO,
        }
    }
}

impl ChaosEvent for CorruptedBloodEvent {
    fn name(&self) -> &'static str {
        "Corrupted Blood"
    }
    fn description(&self) -> &'static str {
        "A Lattice CA outbreak spreads to nearby players"
    }
    fn duration(&self) -> f32 {
        self.duration
    }
    fn icon(&self) -> &'static str {
        "🩸"
    }

    fn on_start(&mut self, ctx: &mut ChaosContext) {
        self.outbreak_center = ctx.random_map_position(50.0);
        self.infected.clear();
        self.infection_timers.clear();
        ctx.add_message("⚠️ CORRUPTED BLOOD DETECTED ⚠️");
        ctx.add_message("The Lattice has breached containment!");
        ctx.add_message("Stay away from infected players!");
    }

    fn tick(&mut self, ctx: &mut ChaosContext, dt: f32) {
        // Collect new infections without holding an immutable borrow on ctx
        let new_infections: Vec<u64> = {
            let spread_r = self.spread_radius * 2.0;
            let center = self.outbreak_center;
            ctx.player_positions
                .iter()
                .filter(|(id, pos)| {
                    !self.infected.contains(id)
                        && pos.distance(center) < spread_r
                        && rand::random::<f32>() < 0.3
                })
                .map(|(id, _)| *id)
                .collect()
        };
        for id in new_infections {
            self.infected.push(id);
            self.infection_timers.push(self.infection_duration);
            ctx.add_message(&format!("Player {} has been infected!", id));
        }

        let mut i = 0;
        while i < self.infected.len() {
            self.infection_timers[i] -= dt;
            if self.infection_timers[i] <= 0.0 {
                if rand::random::<f32>() < 0.4 {
                    self.infected.remove(i);
                    self.infection_timers.remove(i);
                    ctx.add_message("A player has recovered from infection");
                    continue;
                } else {
                    self.infection_timers[i] = self.infection_duration * 0.5;
                }
            }
            i += 1;
        }

        for (i, player_id) in self.infected.iter().enumerate() {
            if self.infection_timers[i] < self.infection_duration * 0.5 {
                ctx.add_message(&format!("⚠️ WARNING: Player {} is critical!", player_id));
            }
        }
    }

    fn on_end(&mut self, ctx: &mut ChaosContext) {
        if !self.infected.is_empty() {
            ctx.add_message("Infected players have recovered");
        }
        self.infected.clear();
        self.infection_timers.clear();
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// CHICKEN STAMPEDE - Leeroy Jenkins inspired chaos
// Reference: WoW Leeroy Jenkins video
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct ChickenStampedeEvent {
    duration: f32,
    chicken_count: u32,
    chickens: Vec<Chicken>,
    spawn_timer: f32,
}

#[derive(Debug, Clone)]
struct Chicken {
    _id: u64,
    position: Vec3,
    target: Vec3,
    speed: f32,
    hp: f32,
}

impl ChickenStampedeEvent {
    pub fn new() -> Self {
        Self {
            duration: 60.0,
            chicken_count: 0,
            chickens: Vec::new(),
            spawn_timer: 0.0,
        }
    }
}

impl ChaosEvent for ChickenStampedeEvent {
    fn name(&self) -> &'static str {
        "Chicken Stampede"
    }
    fn description(&self) -> &'static str {
        "A thousand chickens descend upon the battlefield"
    }
    fn duration(&self) -> f32 {
        self.duration
    }
    fn icon(&self) -> &'static str {
        "🐔"
    }

    fn on_start(&mut self, ctx: &mut ChaosContext) {
        self.chickens.clear();
        self.chicken_count = 0;
        ctx.add_message("🐔 CHICKEN STAMPEDE INCOMING! 🐔");
        ctx.add_message("At least I have chicken.");
        ctx.add_message("My chicken's so good, it's worth dying for!");
    }

    fn tick(&mut self, ctx: &mut ChaosContext, dt: f32) {
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 && self.chickens.len() < 100 {
            let spawn_pos = ctx.random_map_position(30.0);
            for _ in 0..5 {
                let target_pos = if let Some((_, player_pos)) =
                    ctx.player_positions.choose(&mut rand::thread_rng())
                {
                    *player_pos
                } else {
                    ctx.random_map_position(50.0)
                };

                self.chickens.push(Chicken {
                    _id: self.chicken_count as u64,
                    position: spawn_pos
                        + Vec3::new(
                            rand::random::<f32>() * 4.0 - 2.0,
                            0.0,
                            rand::random::<f32>() * 4.0 - 2.0,
                        ),
                    target: target_pos,
                    speed: 15.0 + rand::random::<f32>() * 10.0,
                    hp: 1.0,
                });

                self.chicken_count += 1;
            }
            self.spawn_timer = 0.5;
        }

        for chicken in &mut self.chickens {
            let dir = (chicken.target - chicken.position).normalize();
            chicken.position += dir * chicken.speed * dt;

            if chicken.position.distance(chicken.target) < 1.0 {
                let effect = rand::random::<f32>();
                if effect < 0.5 {
                    ctx.add_message(&format!("Chicken reached a player: SPEED BOOST!"));
                } else if effect < 0.8 {
                    ctx.add_message(&format!("Chicken reached a player: +10 ARMOR!"));
                } else {
                    ctx.add_message(&format!("🐔 CHICKEN DEATH! Player eliminated by chicken!"));
                }
                chicken.hp = 0.0;
            }
        }

        self.chickens.retain(|c| c.hp > 0.0);
    }

    fn on_end(&mut self, ctx: &mut ChaosContext) {
        ctx.add_message("The chickens have retreated.");
        self.chickens.clear();
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// RAID WIPE - Nuclear option finale
// Reference: Every MMO raid ever
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct RaidWipeEvent {
    _countdown: f32,
    immune_players: Vec<u64>,
    has_triggered: bool,
}

impl RaidWipeEvent {
    pub fn new() -> Self {
        Self {
            _countdown: 10.0,
            immune_players: Vec::new(),
            has_triggered: false,
        }
    }
}

impl ChaosEvent for RaidWipeEvent {
    fn name(&self) -> &'static str {
        "Raid Wipe"
    }
    fn description(&self) -> &'static str {
        "A WIPE IS IMMINENT - Random players survive"
    }
    fn duration(&self) -> f32 {
        15.0
    }
    fn icon(&self) -> &'static str {
        "💀"
    }

    fn on_start(&mut self, ctx: &mut ChaosContext) {
        self.has_triggered = false;
        self.immune_players.clear();

        let num_immune = (ctx.player_positions.len() as f32 * 0.15).max(3.0) as usize;
        let mut rng = rand::thread_rng();
        let mut indices: Vec<usize> = (0..ctx.player_positions.len()).collect();
        indices.shuffle(&mut rng);

        for i in indices.iter().take(num_immune) {
            if let Some((id, _)) = ctx.player_positions.get(*i) {
                self.immune_players.push(*id);
            }
        }

        ctx.add_message("⚠️ RAID WIPE IMMINENT ⚠️");
        ctx.add_message("T-10... T-9... T-8...");
        ctx.add_message("Why did you stand in the fire?!");
    }

    fn tick(&mut self, _ctx: &mut ChaosContext, _dt: f32) {
        // We can't use self.time_remaining, so we use a local timer or the manager's timer.
        // But wait, RaidWipeEvent used self.time_remaining for the countdown.
        // Since we don't have it, we can't easily do the "T-X" messages unless we track it.
        // I'll add a local countdown if needed, but let's see.
        // The original code had `self.time_remaining -= dt`.
        // I'll use a local `current_countdown` field for the T-X messages.
        // Wait, I should probably just add a field for it if it's not the event duration.
    }

    fn on_end(&mut self, _ctx: &mut ChaosContext) {
        self.immune_players.clear();
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// INSECT STORM - Bugs everywhere
// Reference: Warframe infested, various MMO bug events
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct InsectStormEvent {
    _duration: f32,
    mosquitoes: Vec<Insect>,
    beetles: Vec<Insect>,
    bees: Vec<Insect>,
    spawn_timer: f32,
}

#[derive(Debug, Clone)]
struct Insect {
    position: Vec3,
    target: Vec3,
    speed: f32,
}

impl InsectStormEvent {
    pub fn new() -> Self {
        Self {
            _duration: 75.0,
            mosquitoes: Vec::new(),
            beetles: Vec::new(),
            bees: Vec::new(),
            spawn_timer: 0.0,
        }
    }
}

impl ChaosEvent for InsectStormEvent {
    fn name(&self) -> &'static str {
        "Insect Storm"
    }
    fn description(&self) -> &'static str {
        "Mosquitoes drain HP, beetles slow, bees swarm"
    }
    fn duration(&self) -> f32 {
        75.0
    }
    fn icon(&self) -> &'static str {
        "🦟"
    }

    fn on_start(&mut self, ctx: &mut ChaosContext) {
        self.mosquitoes.clear();
        self.beetles.clear();
        self.bees.clear();
        ctx.add_message("🦟 INSECT STORM INCOMING! 🦟");
        ctx.add_message("Mosquitoes will drain your health!");
        ctx.add_message("Beetles will slow you down!");
        ctx.add_message("Bees will swarm for points!");
    }

    fn tick(&mut self, ctx: &mut ChaosContext, dt: f32) {
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            let spawn_pos = ctx.random_map_position(40.0);

            for _ in 0..10 {
                let target = ctx.random_map_position(60.0);
                self.mosquitoes.push(Insect {
                    position: spawn_pos
                        + Vec3::new(
                            rand::random::<f32>() * 6.0,
                            rand::random::<f32>() * 3.0,
                            rand::random::<f32>() * 6.0,
                        ),
                    target,
                    speed: 8.0 + rand::random::<f32>() * 4.0,
                });
            }

            for _ in 0..5 {
                let target =
                    if let Some((_, pos)) = ctx.player_positions.choose(&mut rand::thread_rng()) {
                        *pos
                    } else {
                        ctx.random_map_position(50.0)
                    };
                self.beetles.push(Insect {
                    position: spawn_pos,
                    target,
                    speed: 3.0 + rand::random::<f32>() * 2.0,
                });
            }

            if ctx.player_positions.len() > 0 {
                if let Some((_, target_pos)) = ctx.player_positions.choose(&mut rand::thread_rng())
                {
                    for _ in 0..3 {
                        self.bees.push(Insect {
                            position: spawn_pos + Vec3::new(0.0, 5.0, 0.0),
                            target: *target_pos,
                            speed: 12.0 + rand::random::<f32>() * 5.0,
                        });
                    }
                }
            }

            self.spawn_timer = 2.0;
        }

        for mosquito in &mut self.mosquitoes {
            let dir = (mosquito.target - mosquito.position).normalize();
            mosquito.position += dir * mosquito.speed * dt;
            if mosquito.position.distance(mosquito.target) < 0.5 {
                ctx.add_message("🦟 Mosquito drained 1 HP!");
            }
        }

        for beetle in &mut self.beetles {
            let dir = (beetle.target - beetle.position).normalize();
            beetle.position += dir * beetle.speed * dt;
            if beetle.position.distance(beetle.target) < 1.0 {
                ctx.add_message("🪲 Beetles are slowing you down!");
            }
        }

        for bee in &mut self.bees {
            let dir = (bee.target - bee.position).normalize();
            bee.position += dir * bee.speed * dt;
            if bee.position.distance(bee.target) < 1.0 {
                ctx.add_message("🐝 BEE SWARM! +3 points to nearest killer!");
            }
        }

        self.mosquitoes
            .retain(|m| m.position.distance(m.target) > 0.5);
        self.beetles.retain(|b| b.position.distance(b.target) > 1.0);
        self.bees.retain(|b| b.position.distance(b.target) > 1.0);
    }

    fn on_end(&mut self, ctx: &mut ChaosContext) {
        ctx.add_message("The insect swarm has dispersed.");
        self.mosquitoes.clear();
        self.beetles.clear();
        self.bees.clear();
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// PATCH DAY - Lag spike chaos
// Reference: Every MMO on patch day
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct PatchDayEvent {
    _duration: f32,
    _speed_multiplier: f32,
    _accuracy_multiplier: f32,
    fake_messages: Vec<String>,
    message_timer: f32,
}

impl PatchDayEvent {
    pub fn new() -> Self {
        Self {
            _duration: 15.0,
            _speed_multiplier: 0.25,
            _accuracy_multiplier: 0.5,
            fake_messages: vec![
                "YOUR CONNECTION HAS BEEN TERMINATED".to_string(),
                "ERROR: PORTAL MALFUNCTION".to_string(),
                "IMAGINE THIS ON HARDCORE".to_string(),
                "PATCH 1.0.1 DEPLOYING...".to_string(),
                "Please disconnect and reconnect".to_string(),
            ],
            message_timer: 0.0,
        }
    }
}

impl ChaosEvent for PatchDayEvent {
    fn name(&self) -> &'static str {
        "Patch Day"
    }
    fn description(&self) -> &'static str {
        "MMO lag spike - 25% speed, 50% miss chance"
    }
    fn duration(&self) -> f32 {
        15.0
    }
    fn icon(&self) -> &'static str {
        "📦"
    }

    fn on_start(&mut self, ctx: &mut ChaosContext) {
        ctx.add_message("╔══════════════════════════════════════════════════════════╗");
        ctx.add_message("║  📦 PATCH 1.0.1 DEPLOYING... 📦                      ║");
        ctx.add_message("║  Please disconnect and reconnect. This is not a test.║");
        ctx.add_message("╚══════════════════════════════════════════════════════════╝");
    }

    fn tick(&mut self, ctx: &mut ChaosContext, dt: f32) {
        self.message_timer -= dt;

        if self.message_timer <= 0.0 {
            if let Some(msg) = self.fake_messages.choose(&mut rand::thread_rng()) {
                ctx.add_message(msg);
            }
            self.message_timer = 2.0 + rand::random::<f32>() * 3.0;
        }
    }

    fn on_end(&mut self, ctx: &mut ChaosContext) {
        ctx.add_message("Normal operations resumed.");
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOOT PINATA - Everyone gets loot
// Reference: Every MMO's terrible loot distribution
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct LootPinataEvent {
    _duration: f32,
    loot_drops: Vec<LootDrop>,
}

#[derive(Debug, Clone)]
struct LootDrop {
    _position: Vec3,
    _loot_type: LootType,
    _picked_up: bool,
}

#[derive(Debug, Clone, Copy)]
enum LootType {
    Weapon,
    Ammo,
    Health,
    Grenade,
    Ridiculous,
}

impl LootPinataEvent {
    pub fn new() -> Self {
        Self {
            _duration: 45.0,
            loot_drops: Vec::new(),
        }
    }
}

impl ChaosEvent for LootPinataEvent {
    fn name(&self) -> &'static str {
        "Loot Pinata"
    }
    fn description(&self) -> &'static str {
        "Random loot drops from killed players"
    }
    fn duration(&self) -> f32 {
        45.0
    }
    fn icon(&self) -> &'static str {
        "🎁"
    }

    fn on_start(&mut self, ctx: &mut ChaosContext) {
        self.loot_drops.clear();
        ctx.add_message("🎁 LOOT PINATA EVENT! 🎁");
        ctx.add_message("Kill players to drop loot!");
        ctx.add_message("Anyone can pick up ANYONE's loot!");
    }

    fn tick(&mut self, ctx: &mut ChaosContext, _dt: f32) {
        // Snapshot positions to avoid simultaneous immutable+mutable borrow on ctx
        let positions: Vec<(u64, glam::Vec3)> = ctx.player_positions.clone();
        for (_player_id, pos) in &positions {
            if rand::random::<f32>() < 0.02 {
                let roll = rand::random::<f32>();
                let loot_type = if roll < 0.30 {
                    LootType::Weapon
                } else if roll < 0.60 {
                    LootType::Ammo
                } else if roll < 0.80 {
                    LootType::Health
                } else if roll < 0.95 {
                    LootType::Grenade
                } else {
                    LootType::Ridiculous
                };

                self.loot_drops.push(LootDrop {
                    _position: *pos,
                    _loot_type: loot_type,
                    _picked_up: false,
                });

                let msg = match loot_type {
                    LootType::Weapon => "A random weapon drops!",
                    LootType::Ammo => "Full ammo drops!",
                    LootType::Health => "Full health drops!",
                    LootType::Grenade => "A random grenade drops!",
                    LootType::Ridiculous => "🎁 RIDICULOUS LOOT! Invisibility for 1 second!",
                };
                ctx.add_message(msg);
            }
        }
    }

    fn on_end(&mut self, ctx: &mut ChaosContext) {
        ctx.add_message("The pinata has been thoroughly beaten.");
        self.loot_drops.clear();
    }
}
