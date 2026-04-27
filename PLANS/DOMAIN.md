# DOMAIN.md - L1 Domain Keyword Violations

**Status**: Resolved  
**Last Updated**: 2026.04.25

This document catalogs all domain keyword violations in L1 (cuii3d-math and cuii3d-ecs) and their resolution.

---

## Rule Being Violed

**AGENTS.md Section 2 (Layered Architecture)**:
> L1 must be **PURE math/machinery, no domain**

**AGENTS.md Section 8 (Forbidden Patterns)**:
> L1 domain | Player in math | Move to L2

**Domain Keywords** (from `check_l1_domain.sh`):
```
Player, Wildlife, Faction, Harvest, Killed, Aggro, Hunger, Thirst, 
Fire, Ecosystem, Biome, Combat, Damage, Health, Weapon, Projectile, 
Score, Streak, Kill, Death
```

---

## VIOLATION 1: cuii3d-math/src/lattice.rs

### Location
`crates/cuii3d-math/src/lattice.rs`

### Domain Concept: Game-Specific Reward Events

The `LatticeRewardEvent` enum (defined in `cuii3d-common`) contains variants that are **game-specific** and should not be processed directly in L1 math.

### Current Code

```rust
// Lines 12-21 showing domain keyword variants
LatticeRewardEvent::PlayerHarvested => config.player_harvested,
LatticeRewardEvent::FireEscaped => config.fire_escaped,
LatticeRewardEvent::PlayerAggroCaused(amount) => config.player_aggro_caused * *amount,
LatticeRewardEvent::FireDamaged(amount) => config.fire_damaged * *amount,
// ...
LatticeRewardEvent::PlayerKilled => config.player_killed,
```

### Violating Domain Keywords

| Keyword | Why Domain |
|---------|------------|
| `PlayerHarvested` | Player-specific game action |
| `FireEscaped` | Fire is a game entity type with escape behavior |
| `PlayerAggroCaused` | Player aggression is domain (aggro mechanic) |
| `FireDamaged` | Fire damage is domain (game combat system) |
| `PlayerKilled` | Player death is domain (game state) |

### Correct Location
**L2 (cuii3d-ai)** - Process reward events in the AI service layer where game logic belongs.

---

### Action Steps for Fixing

**Step 1**: Create a new file in L2 (`crates/cuii3d-ai/src/`) for reward calculation:

```rust
// crates/cuii3d-ai/src/reward.rs
use cuii3d_common::lattice_types::{LatticeRewardConfig, LatticeRewardEvent};

pub fn calculate(config: &LatticeRewardConfig, event: &LatticeRewardEvent) -> f32 {
    // Domain-specific reward calculation lives here
    match event {
        LatticeRewardEvent::PlayerHarvested => config.player_harvested,
        // ... all other variants
    }
}
```

**Step 2**: Remove domain-specific match arms from `crates/cuii3d-math/src/lattice.rs`:

```rust
// Replace lines 12-21 with only physics-based events:
pub fn calculate(config: &LatticeRewardConfig, event: &LatticeRewardEvent) -> f32 {
    match event {
        LatticeRewardEvent::BiomassConsumed(amount) => config.biomass_consumed * *amount,
        LatticeRewardEvent::CrystalGrown => config.crystal_grown,
        LatticeRewardEvent::ThermalStable => config.thermal_stable,
        LatticeRewardEvent::TerritoryExpanded(amount) => config.territory_expanded * *amount,
        LatticeRewardEvent::FreezingDamage(amount) => config.freezing_damage * *amount,
        LatticeRewardEvent::OverheatingDamage(amount) => config.overheating_damage * *amount,
        LatticeRewardEvent::Starvation => config.starvation,
        LatticeRewardEvent::ThermalDanger => config.thermal_danger,
        LatticeRewardEvent::TerritoryLost(amount) => config.territory_lost * *amount,
    }
}
```

**Step 3**: Update `crates/cuii3d-math/src/lib.rs` to remove the public re-export.

**Step 4**: Update `MAP/L1.md` to remove affected functions.

**Step 5**: Run verification:
```bash
cd /home/crunch/vault/Cuii3D
bash PLANS/hooks/check_l1_domain.sh
```

---

## VIOLATION 2: cuii3d-ecs/src/ecs_types.rs

### Location
`crates/cuii3d-ecs/src/ecs_types.rs`

### Domain Concept: Game-Specific Loadout System

The `PlayerLoadout` struct contains game-specific loadout configuration tied to player progression, weapon slots, and scoring.

### Current Code

```rust
// Lines 63-72
#[derive(Debug, Clone)]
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
```

### Why This is Domain

| Field | Why Domain |
|-------|------------|
| `active_slot` | UI/selection state (domain) |
| `primary_id`, `secondary_id`, `melee_id` | Weapon types (domain) |
| `tactical_id`, `ultimate_id` | Ability system (domain) |
| `score` | Game scoring (domain) |
| `streak_charge` | Streak mechanic (domain) |

All fields are **game-specific** - loadout systems, weapon slots, and scoring are domain concepts, not ECS machinery.

### Correct Location
**L2 (cuii3d-world)** - In the world/service layer where player progression and loadout systems belong.

---

### Action Steps for Fixing

**Step 1**: Move `PlayerLoadout` to L2:

```rust
// crates/cuii3d-world/src/components.rs (create if not exists)
#[derive(Debug, Clone)]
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
```

**Step 2**: Remove from `crates/cuii3d-ecs/src/ecs_types.rs`:

Delete lines 63-72.

**Step 3**: Add import in L2 crate that needs it:

```rust
use cuii3d_world::PlayerLoadout;
```

**Step 4**: Update `MAP/L1.md` to remove `PlayerLoadout`.

**Step 5**: Run verification:
```bash
cd /home/crunch/vault/Cuii3D
bash PLANS/hooks/check_l1_domain.sh
```

---

## Summary Table

| File | Violation | Keyword(s) | Correct Layer |
|------|----------|-----------|---------------|
| `cuii3d-math/src/lattice.rs` | Reward event variants | PlayerHarvested, FireEscaped, PlayerAggroCaused, FireDamaged, PlayerKilled | L2 (cuii3d-ai) |
| `cuii3d-ecs/src/ecs_types.rs` | PlayerLoadout struct | Player, Weapon, Score, Streak | L2 (cuii3d-world) |

---

## Verification Command

After fixing all violations, run:

```bash
cd /home/crunch/vault/Cuii3D
bash PLANS/hooks/check_l1_domain.sh
```

Expected output: No matches.

---

## Notes

- The `LatticeRewardEvent` enum is defined in L0 (cuii3d-common/lattice_types), which is allowed as it's a raw type
- However, the **matching logic** in L1 that references domain-specific variants violates the rule
- The fix is to move the **processing logic** to L2, not the enum definition
- Generic ECS components (Handle, Velocity, Transform, RenderComponent) in `ecs_types.rs` are valid L1