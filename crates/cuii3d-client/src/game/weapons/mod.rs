//! Weapon component and projectile spawning.

use cuii3d_world::{Entity, World};
use cuii3d_physics::CombustionInterface;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Hit location for damage multipliers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitLocation {
    Head,
    Body,
    Legs,
}

/// Trait for entities that can be hit by projectiles
pub trait Collidable {
    fn take_damage(&mut self, damage: f32, location: HitLocation) -> bool;
    fn get_height(&self) -> f32;
    fn get_position(&self) -> Vec3;
}

/// Calculate hit location and damage multiplier based on relative height
pub fn calculate_hit_location(
    hit_point: Vec3,
    entity_pos: Vec3,
    height: f32,
) -> (HitLocation, f32) {
    let relative_height = (hit_point.y - entity_pos.y) / height;
    if relative_height >= 0.85 && relative_height <= 1.0 {
        (HitLocation::Head, 2.5)
    } else if relative_height >= 0.25 && relative_height < 0.85 {
        (HitLocation::Body, 1.0)
    } else {
        (HitLocation::Legs, 0.75)
    }
}

pub mod ammo;
pub mod database;
pub mod grenades;

/// Faction types for weapon attribution
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum WeaponFaction {
    Stormguard,
    Ironclad,
    Shadowtech,
    Universal,
}

impl WeaponFaction {
    /// Calculate asymmetric advantage multiplier when attacking a defender.
    pub fn advantage_vs(&self, defender: WeaponFaction) -> f32 {
        match (self, defender) {
            (WeaponFaction::Stormguard, WeaponFaction::Ironclad) => 1.30,
            (WeaponFaction::Ironclad, WeaponFaction::Shadowtech) => 1.40,
            (WeaponFaction::Shadowtech, WeaponFaction::Stormguard) => 1.25,
            _ => 1.0,
        }
    }
}

/// Weapon tier for rarity/progression
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum WeaponTier {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

/// Weapon category for slot selection
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum WeaponCategory {
    Primary,
    Secondary,
    Melee,
    Ability,
}

/// Main weapon struct
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Weapon {
    pub id: String,
    pub name: String,
    pub damage: f32,
    pub fire_rate: f32,
    pub range: f32,
    pub ammo: u32,
    pub max_ammo: u32,
    pub reload_time: f32,
    pub speed: f32,
    pub category: WeaponCategory,
    pub faction: WeaponFaction,
    pub tier: WeaponTier,
    pub attachments: Vec<WeaponAttachment>,
    pub last_shot: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectiveWeaponStats {
    pub damage: f32,
    pub fire_rate: f32,
    pub range: f32,
    pub accuracy: f32,
    pub mobility: f32,
    pub reload_time: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponError {
    OutOfAmmo,
    TooFast,
}

impl Weapon {
    /// Calculate the current stats of the weapon including attachments.
    pub fn get_effective_stats(&self) -> EffectiveWeaponStats {
        let mut total_mods = AttachmentStats::default();

        for attachment in &self.attachments {
            let mod_stats = match attachment {
                WeaponAttachment::Barrel(b) => b.stats(),
                WeaponAttachment::Scope(s) => s.stats(),
                WeaponAttachment::Magazine(m) => m.stats(),
                WeaponAttachment::Grip(g) => g.stats(),
                WeaponAttachment::Camo(_) => AttachmentStats::default(),
                WeaponAttachment::None => AttachmentStats::default(),
            };
            total_mods = sum_stats(total_mods, mod_stats);
        }

        EffectiveWeaponStats {
            damage: self.damage * total_mods.damage_mod,
            fire_rate: self.fire_rate * total_mods.fire_rate_mod,
            range: self.range * total_mods.range_mod,
            accuracy: 1.0 * total_mods.accuracy_mod, // Base accuracy assumed 1.0
            mobility: 1.0 * total_mods.mobility_mod, // Base mobility assumed 1.0
            reload_time: self.reload_time * total_mods.reload_mod,
        }
    }

    pub fn fire(
        &mut self,
        position: Vec3,
        direction: Vec3,
        owner: Entity,
        world_time: f32,
        projectile_system: &mut ProjectileSystem,
    ) -> Result<u64, WeaponError> {
        if self.category != WeaponCategory::Melee && self.ammo == 0 {
            return Err(WeaponError::OutOfAmmo);
        }

        let fire_interval = 1.0 / self.fire_rate;
        if world_time - self.last_shot < fire_interval {
            return Err(WeaponError::TooFast);
        }

        let stats = self.get_effective_stats();
        let projectile_id =
            projectile_system.spawn(position, direction, self.speed, owner, stats.damage);

        if self.category != WeaponCategory::Melee {
            self.ammo -= 1;
        }
        self.last_shot = world_time;

        Ok(projectile_id)
    }

    pub fn equip_attachment(&mut self, attachment: WeaponAttachment) {
        // Replace existing attachment of the same type
        if let Some(pos) = self
            .attachments
            .iter()
            .position(|a| match (a, &attachment) {
                (WeaponAttachment::Barrel(_), WeaponAttachment::Barrel(_)) => true,
                (WeaponAttachment::Scope(_), WeaponAttachment::Scope(_)) => true,
                (WeaponAttachment::Magazine(_), WeaponAttachment::Magazine(_)) => true,
                (WeaponAttachment::Grip(_), WeaponAttachment::Grip(_)) => true,
                (WeaponAttachment::Camo(_), WeaponAttachment::Camo(_)) => true,
                _ => false,
            })
        {
            self.attachments[pos] = attachment;
        } else {
            self.attachments.push(attachment);
        }
    }

    pub fn stormguard_smg() -> Self {
        Self {
            id: "stormguard_smg".into(),
            name: "VX-7 Storm SMG".into(),
            damage: 18.0,
            fire_rate: 10.0,
            range: 40.0,
            ammo: 30,
            max_ammo: 30,
            reload_time: 2.5,
            speed: 80.0,
            category: WeaponCategory::Primary,
            faction: WeaponFaction::Stormguard,
            tier: WeaponTier::Common,
            attachments: Vec::new(),
            last_shot: 0.0,
        }
    }

    pub fn ironclad_shotgun() -> Self {
        Self {
            id: "ironclad_shotgun".into(),
            name: "VK-12 Breacher".into(),
            damage: 55.0,
            fire_rate: 1.5,
            range: 15.0,
            ammo: 8,
            max_ammo: 8,
            reload_time: 3.0,
            speed: 30.0,
            category: WeaponCategory::Primary,
            faction: WeaponFaction::Ironclad,
            tier: WeaponTier::Common,
            attachments: Vec::new(),
            last_shot: 0.0,
        }
    }

    pub fn shadowtech_sniper() -> Self {
        Self {
            id: "shadowtech_sniper".into(),
            name: "Spectre-7".into(),
            damage: 95.0,
            fire_rate: 0.6,
            range: 200.0,
            ammo: 5,
            max_ammo: 5,
            reload_time: 3.5,
            speed: 200.0,
            category: WeaponCategory::Primary,
            faction: WeaponFaction::Shadowtech,
            tier: WeaponTier::Uncommon,
            attachments: Vec::new(),
            last_shot: 0.0,
        }
    }

    pub fn combat_knife() -> Self {
        Self {
            id: "combat_knife".into(),
            name: "Combat Knife".into(),
            damage: 45.0,
            fire_rate: 2.0,
            range: 2.0,
            ammo: 0,
            max_ammo: 0,
            reload_time: 0.0,
            speed: 100.0,
            category: WeaponCategory::Melee,
            faction: WeaponFaction::Stormguard,
            tier: WeaponTier::Common,
            attachments: Vec::new(),
            last_shot: 0.0,
        }
    }

    pub fn wrench() -> Self {
        Self {
            id: "wrench".into(),
            name: "Heavy Wrench".into(),
            damage: 65.0,
            fire_rate: 1.0,
            range: 2.0,
            ammo: 0,
            max_ammo: 0,
            reload_time: 0.0,
            speed: 60.0,
            category: WeaponCategory::Melee,
            faction: WeaponFaction::Ironclad,
            tier: WeaponTier::Common,
            attachments: Vec::new(),
            last_shot: 0.0,
        }
    }

    pub fn energy_blade() -> Self {
        Self {
            id: "energy_blade".into(),
            name: "Energy Blade".into(),
            damage: 55.0,
            fire_rate: 1.5,
            range: 2.0,
            ammo: 0,
            max_ammo: 0,
            reload_time: 0.0,
            speed: 80.0,
            category: WeaponCategory::Melee,
            faction: WeaponFaction::Shadowtech,
            tier: WeaponTier::Uncommon,
            attachments: Vec::new(),
            last_shot: 0.0,
        }
    }

    pub fn reload(&mut self) {
        self.ammo = self.max_ammo;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cuii3d_world::Entity;
    use glam::Vec3;

    #[test]
    fn test_fire_success() {
        let mut weapon = Weapon::stormguard_smg();
        let mut system = ProjectileSystem::new();
        let owner = 0u32;
        let pos = Vec3::ZERO;
        let dir = Vec3::X;
        let time = 1.0;

        let res = weapon.fire(pos, dir, owner, time, &mut system);
        assert!(res.is_ok());
        assert_eq!(weapon.ammo, 29);
        assert_eq!(system.count(), 1);
    }

    #[test]
    fn test_fire_out_of_ammo() {
        let mut weapon = Weapon::stormguard_smg();
        weapon.ammo = 0;
        let mut system = ProjectileSystem::new();
        let owner = 0u32;
        let pos = Vec3::ZERO;
        let dir = Vec3::X;
        let time = 1.0;

        let res = weapon.fire(pos, dir, owner, time, &mut system);
        assert_eq!(res, Err(WeaponError::OutOfAmmo));
    }

    #[test]
    fn test_fire_too_fast() {
        let mut weapon = Weapon::stormguard_smg();
        let mut system = ProjectileSystem::new();
        let owner = 0u32;
        let pos = Vec3::ZERO;
        let dir = Vec3::X;

        let time1 = 1.0;
        let res1 = weapon.fire(pos, dir, owner, time1, &mut system);
        assert!(res1.is_ok());

        let time2 = 1.01; // Stormguard SMG fire_rate is 10.0, so interval is 0.1s
        let res2 = weapon.fire(pos, dir, owner, time2, &mut system);
        assert_eq!(res2, Err(WeaponError::TooFast));
    }

    #[test]
    fn test_melee_fire_no_ammo_needed() {
        let mut weapon = Weapon::combat_knife();
        let mut system = ProjectileSystem::new();
        let owner = 0u32;
        let pos = Vec3::ZERO;
        let dir = Vec3::X;
        let time = 1.0;

        let res = weapon.fire(pos, dir, owner, time, &mut system);
        assert!(res.is_ok());
        assert_eq!(weapon.ammo, 0);
    }

    #[test]
    fn test_effective_stats() {
        let mut weapon = Weapon::stormguard_smg();
        let base_damage = weapon.damage;

        weapon.equip_attachment(WeaponAttachment::Barrel(BarrelType::Long));
        let stats = weapon.get_effective_stats();

        assert!(stats.damage > base_damage);
    }

    #[test]
    fn test_calculate_hit_location() {
        let entity_pos = Vec3::new(0.0, 0.0, 0.0);
        let height = 2.0;

        // Head shot: 0.9 * 2.0 = 1.8
        let (loc_head, mult_head) =
            calculate_hit_location(Vec3::new(0.0, 1.8, 0.0), entity_pos, height);
        assert_eq!(loc_head, HitLocation::Head);
        assert_eq!(mult_head, 2.5);

        // Body shot: 0.5 * 2.0 = 1.0
        let (loc_body, mult_body) =
            calculate_hit_location(Vec3::new(0.0, 1.0, 0.0), entity_pos, height);
        assert_eq!(loc_body, HitLocation::Body);
        assert_eq!(mult_body, 1.0);

        // Leg shot: 0.1 * 2.0 = 0.2
        let (loc_legs, mult_legs) =
            calculate_hit_location(Vec3::new(0.0, 0.2, 0.0), entity_pos, height);
        assert_eq!(loc_legs, HitLocation::Legs);
        assert_eq!(mult_legs, 0.75);
    }
}

/// Weapon attachment types
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum WeaponAttachment {
    None,
    Barrel(BarrelType),
    Scope(ScopeType),
    Magazine(MagazineType),
    Grip(GripType),
    Camo(CamoType),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum BarrelType {
    Short,
    Long,
    Suppressed,
    Compensator,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ScopeType {
    IronSights,
    RedDot,
    Holographic,
    ACOG,
    Sniper8x,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum MagazineType {
    Standard,
    Extended,
    Drum,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum GripType {
    Standard,
    Angled,
    Vertical,
    Tactical,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum CamoType {
    Default,
    Woodland,
    Desert,
    Arctic,
    Urban,
    Gold,
}

/// Attachment stat modifiers
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AttachmentStats {
    pub damage_mod: f32,
    pub fire_rate_mod: f32,
    pub range_mod: f32,
    pub accuracy_mod: f32,
    pub mobility_mod: f32,
    pub reload_mod: f32,
}

impl Default for AttachmentStats {
    fn default() -> Self {
        Self {
            damage_mod: 1.0,
            fire_rate_mod: 1.0,
            range_mod: 1.0,
            accuracy_mod: 1.0,
            mobility_mod: 1.0,
            reload_mod: 1.0,
        }
    }
}

impl BarrelType {
    pub fn stats(&self) -> AttachmentStats {
        match self {
            BarrelType::Short => AttachmentStats {
                damage_mod: 1.0,
                fire_rate_mod: 1.0,
                range_mod: 0.9,
                accuracy_mod: 0.95,
                mobility_mod: 1.05,
                reload_mod: 1.0,
            },
            BarrelType::Long => AttachmentStats {
                damage_mod: 1.1,
                fire_rate_mod: 0.95,
                range_mod: 1.2,
                accuracy_mod: 1.1,
                mobility_mod: 0.9,
                reload_mod: 1.0,
            },
            BarrelType::Suppressed => AttachmentStats {
                damage_mod: 0.95,
                fire_rate_mod: 1.0,
                range_mod: 0.95,
                accuracy_mod: 1.0,
                mobility_mod: 1.0,
                reload_mod: 1.0,
            },
            BarrelType::Compensator => AttachmentStats {
                damage_mod: 1.0,
                fire_rate_mod: 1.0,
                range_mod: 1.0,
                accuracy_mod: 1.15,
                mobility_mod: 0.95,
                reload_mod: 1.0,
            },
        }
    }
}

impl ScopeType {
    pub fn stats(&self) -> AttachmentStats {
        match self {
            ScopeType::IronSights => AttachmentStats::default(),
            ScopeType::RedDot => AttachmentStats {
                damage_mod: 1.0,
                fire_rate_mod: 1.0,
                range_mod: 1.0,
                accuracy_mod: 1.1,
                mobility_mod: 1.0,
                reload_mod: 1.0,
            },
            ScopeType::Holographic => AttachmentStats {
                damage_mod: 1.0,
                fire_rate_mod: 1.0,
                range_mod: 1.05,
                accuracy_mod: 1.15,
                mobility_mod: 0.98,
                reload_mod: 1.0,
            },
            ScopeType::ACOG => AttachmentStats {
                damage_mod: 1.0,
                fire_rate_mod: 1.0,
                range_mod: 1.2,
                accuracy_mod: 1.2,
                mobility_mod: 0.9,
                reload_mod: 1.0,
            },
            ScopeType::Sniper8x => AttachmentStats {
                damage_mod: 1.0,
                fire_rate_mod: 0.9,
                range_mod: 1.5,
                accuracy_mod: 1.4,
                mobility_mod: 0.75,
                reload_mod: 1.0,
            },
        }
    }
}

impl MagazineType {
    pub fn stats(&self) -> AttachmentStats {
        match self {
            MagazineType::Standard => AttachmentStats::default(),
            MagazineType::Extended => AttachmentStats {
                damage_mod: 1.0,
                fire_rate_mod: 1.0,
                range_mod: 1.0,
                accuracy_mod: 0.9,
                mobility_mod: 0.9,
                reload_mod: 0.8,
            },
            MagazineType::Drum => AttachmentStats {
                damage_mod: 1.0,
                fire_rate_mod: 1.1,
                range_mod: 1.0,
                accuracy_mod: 0.85,
                mobility_mod: 0.8,
                reload_mod: 0.5,
            },
        }
    }
}

impl GripType {
    pub fn stats(&self) -> AttachmentStats {
        match self {
            GripType::Standard => AttachmentStats::default(),
            GripType::Angled => AttachmentStats {
                damage_mod: 1.0,
                fire_rate_mod: 1.0,
                range_mod: 1.0,
                accuracy_mod: 1.05,
                mobility_mod: 1.0,
                reload_mod: 1.0,
            },
            GripType::Vertical => AttachmentStats {
                damage_mod: 1.0,
                fire_rate_mod: 1.0,
                range_mod: 1.0,
                accuracy_mod: 1.1,
                mobility_mod: 0.95,
                reload_mod: 1.0,
            },
            GripType::Tactical => AttachmentStats {
                damage_mod: 1.0,
                fire_rate_mod: 1.05,
                range_mod: 1.0,
                accuracy_mod: 1.0,
                mobility_mod: 1.05,
                reload_mod: 1.0,
            },
        }
    }
}

impl WeaponAttachment {
    pub fn iter(&self) -> Vec<WeaponAttachment> {
        vec![self.clone()]
    }

    pub fn barrel_stats(&self) -> AttachmentStats {
        match self {
            WeaponAttachment::Barrel(b) => b.stats(),
            _ => AttachmentStats::default(),
        }
    }

    pub fn scope_stats(&self) -> AttachmentStats {
        match self {
            WeaponAttachment::Scope(s) => s.stats(),
            _ => AttachmentStats::default(),
        }
    }

    pub fn magazine_stats(&self) -> AttachmentStats {
        match self {
            WeaponAttachment::Magazine(m) => m.stats(),
            _ => AttachmentStats::default(),
        }
    }

    pub fn grip_stats(&self) -> AttachmentStats {
        match self {
            WeaponAttachment::Grip(g) => g.stats(),
            _ => AttachmentStats::default(),
        }
    }

    pub fn total_stats(&self) -> AttachmentStats {
        sum_stats(
            sum_stats(self.barrel_stats(), self.scope_stats()),
            sum_stats(self.magazine_stats(), self.grip_stats()),
        )
    }
}

fn sum_stats(a: AttachmentStats, b: AttachmentStats) -> AttachmentStats {
    AttachmentStats {
        damage_mod: a.damage_mod + b.damage_mod - 1.0,
        fire_rate_mod: a.fire_rate_mod + b.fire_rate_mod - 1.0,
        range_mod: a.range_mod + b.range_mod - 1.0,
        accuracy_mod: a.accuracy_mod + b.accuracy_mod - 1.0,
        mobility_mod: a.mobility_mod + b.mobility_mod - 1.0,
        reload_mod: a.reload_mod + b.reload_mod - 1.0,
    }
}

// ─── Projectile System ─────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Projectile {
    pub id: u64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub owner: Entity,
    pub damage: f32,
    pub lifetime: f32,
    pub max_lifetime: f32,
    pub is_active: bool,
}

impl Projectile {
    pub fn new(
        id: u64,
        position: Vec3,
        direction: Vec3,
        speed: f32,
        owner: Entity,
        damage: f32,
    ) -> Self {
        Self {
            id,
            position,
            velocity: direction.normalize() * speed,
            owner,
            damage,
            lifetime: 0.0,
            max_lifetime: 5.0,
            is_active: true,
        }
    }

    pub fn update(&mut self, dt: f32) {
        if !self.is_active {
            return;
        }
        self.position += self.velocity * dt;
        self.lifetime += dt;
        if self.lifetime >= self.max_lifetime {
            self.is_active = false;
        }
    }

    pub fn distance_traveled(&self) -> f32 {
        self.velocity.normalize().dot(self.position)
    }
}

pub struct ProjectileSystem {
    projectiles: Vec<Projectile>,
    next_id: u64,
}

impl Default for ProjectileSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl ProjectileSystem {
    pub fn new() -> Self {
        Self {
            projectiles: Vec::new(),
            next_id: 0,
        }
    }

    pub fn spawn(
        &mut self,
        position: Vec3,
        direction: Vec3,
        speed: f32,
        owner: Entity,
        damage: f32,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let projectile = Projectile::new(id, position, direction, speed, owner, damage);
        self.projectiles.push(projectile);
        id
    }

    pub fn update(
        &mut self,
        dt: f32,
        destructibles: &mut crate::game::world::destructible::DestructibleManager,
        vehicles: &mut crate::game::world::vehicle::VehicleManager,
        doors: &mut crate::game::world::door::DoorManager,
        _world: &World,
        mut combustion_solver: Option<&mut dyn CombustionInterface>,
    ) {
        for projectile in &mut self.projectiles {
            if !projectile.is_active {
                continue;
            }

            projectile.update(dt);

            let mut hit_entity = None;

            // Check destructibles
            for d in destructibles.get_active_destructibles() {
                if projectile.position.distance(d.get_position()) < 0.5 {
                    hit_entity = Some((d.entity_id, 0)); // 0 for destructibles
                    break;
                }
            }

            if hit_entity.is_none() {
                // Check vehicles
                for v in vehicles.get_active() {
                    if projectile.position.distance(v.get_position()) < 0.5 {
                        hit_entity = Some((v.entity_id, 1)); // 1 for vehicles
                        break;
                    }
                }
            }

            if hit_entity.is_none() {
                // Check doors
                for door in doors.get_all() {
                    if !door.is_open() && projectile.position.distance(door.get_position()) < 0.5 {
                        hit_entity = Some((door.entity_id, 2)); // 2 for doors
                        break;
                    }
                }
            }

            if let Some((id, type_id)) = hit_entity {
                let damage = projectile.damage;
                let hit_pos = projectile.position;

                if let Some(ref mut solver) = combustion_solver {
                     solver.ignite_at(hit_pos.into(), 1000.0);
                }

                match type_id {
                    0 => {
                        if let Some(d) = destructibles.get_mut(id) {
                            let (loc, _) =
                                calculate_hit_location(hit_pos, d.get_position(), d.get_height());
                            Collidable::take_damage(d, damage, loc);
                        }
                    }
                    1 => {
                        if let Some(v) = vehicles.get_mut(id) {
                            let (loc, _) =
                                calculate_hit_location(hit_pos, v.get_position(), v.get_height());
                            Collidable::take_damage(v, damage, loc);
                        }
                    }
                    2 => {
                        if let Some(door) = doors.get_mut(id) {
                            let (loc, _) = calculate_hit_location(
                                hit_pos,
                                door.get_position(),
                                door.get_height(),
                            );
                            Collidable::take_damage(door, damage, loc);
                        }
                    }
                    _ => {}
                }
                projectile.is_active = false;
            }
        }
        self.projectiles.retain(|p| p.is_active);
    }

    pub fn get_active(&self) -> &[Projectile] {
        &self.projectiles
    }

    pub fn get_active_mut(&mut self) -> &mut Vec<Projectile> {
        &mut self.projectiles
    }

    pub fn deactivate(&mut self, id: u64) {
        if let Some(p) = self.projectiles.iter_mut().find(|p| p.id == id) {
            p.is_active = false;
        }
    }

    pub fn deactivate_in_radius(&mut self, position: Vec3, radius: f32) {
        for p in &mut self.projectiles {
            if p.position.distance(position) <= radius {
                p.is_active = false;
            }
        }
    }

    pub fn raycast_hit(
        &self,
        origin: Vec3,
        direction: Vec3,
        max_distance: f32,
    ) -> Option<(Vec3, u64)> {
        let mut closest_t = f32::MAX;
        let mut hit_id = None;

        for p in &self.projectiles {
            if !p.is_active {
                continue;
            }
            let to_proj = p.position - origin;
            let t = to_proj.dot(direction);
            if t > 0.0 && t < max_distance {
                let closest_point = origin + direction * t;
                let distance = closest_point.distance(p.position);
                if distance < 0.5 && t < closest_t {
                    closest_t = t;
                    hit_id = Some(p.id);
                }
            }
        }

        hit_id.map(|id| (origin + direction * closest_t, id))
    }

    pub fn clear(&mut self) {
        self.projectiles.clear();
    }

    pub fn count(&self) -> usize {
        self.projectiles.iter().filter(|p| p.is_active).count()
    }
}
