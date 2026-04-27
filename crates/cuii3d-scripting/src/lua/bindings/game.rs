//! Lua Game Bindings — Spawn, Weapons, Items, Abilities, Chaos.
//!
//! Exposed as `cuii3d.game.*`:
//! - `cuii3d.game.spawn.*` — Entity spawning
//! - `cuii3d.game.weapons.*` — Weapon queries
//! - `cuii3d.game.items.*` — Item pickups
//! - `cuii3d.game.abilities.*` — Ability system
//! - `cuii3d.game.chaos.*` — FreeForAll chaos events

use mlua::{Function, Lua, Result, Table};

pub struct GameBindings;

impl GameBindings {
    pub fn register(lua: &Lua) -> Result<()> {
        let game = lua.create_table()?;

        Self::register_spawn(lua, &game)?;
        Self::register_weapons(lua, &game)?;
        Self::register_items(lua, &game)?;
        Self::register_abilities(lua, &game)?;
        Self::register_chaos(lua, &game)?;

        let globals = lua.globals();
        if let Ok(cuii3d) = globals.get::<_, Table>("cuii3d") {
            let _ = cuii3d.set("game", game);
        }

        Ok(())
    }

    fn register_spawn(lua: &Lua, game: &Table) -> Result<()> {
        let spawn = lua.create_table()?;

        let entity_fn: Function = lua.create_function(|lua_ctx, pos: Table| {
            let x: f32 = pos.get("x").unwrap_or(0.0);
            let y: f32 = pos.get("y").unwrap_or(0.0);
            let z: f32 = pos.get("z").unwrap_or(0.0);
            let mut state = 54321u64;
            let id = rand_range(state, 1000000);
            Ok(crate::lua_table!(lua_ctx => {
                "id" => id,
                "x" => x,
                "y" => y,
                "z" => z,
                "active" => true,
            }))
        })?;

        spawn.set("entity", entity_fn)?;

        let npc_fn: Function = lua.create_function(|lua_ctx, (faction, level): (String, u32)| {
            let mut state = 54321u64;
            let id = rand_range(state, 1000000);
            let hp = level as f32 * 100.0;
            Ok(crate::lua_table!(lua_ctx => {
                "id" => id,
                "faction" => faction.clone(),
                "level" => level,
                "hp" => hp,
                "max_hp" => hp,
                "difficulty" => match faction.as_str() {
                    "stormguard" => "aggressive",
                    "ironclad" => "defensive",
                    "shadowtech" => "stealthy",
                    _ => "neutral",
                },
            }))
        })?;
        spawn.set("npc", npc_fn)?;

        let projectile_fn: Function = lua.create_function(|lua_ctx, (pos, dir, speed): (Table, Table, f32)| {
            let x: f32 = pos.get("x").unwrap_or(0.0);
            let y: f32 = pos.get("y").unwrap_or(0.0);
            let z: f32 = pos.get("z").unwrap_or(0.0);
            let dx: f32 = dir.get("x").unwrap_or(0.0);
            let dy: f32 = dir.get("y").unwrap_or(0.0);
            let dz: f32 = dir.get("z").unwrap_or(0.0);
            let mut state = 54321u64;
            let id = rand_range(state, 1000000);
            Ok(crate::lua_table!(lua_ctx => {
                "id" => id,
                "x" => x,
                "y" => y,
                "z" => z,
                "dx" => dx * speed,
                "dy" => dy * speed,
                "dz" => dz * speed,
                "lifetime" => 5.0f32,
                "damage" => 25.0f32,
            }))
        })?;

        spawn.set("projectile", projectile_fn)?;

        game.set("spawn", spawn)?;
        Ok(())
    }

    fn register_weapons(lua: &Lua, game: &Table) -> Result<()> {
        let weapons = lua.create_table()?;

        let weapons_list = crate::lua_table!(lua => {
            "assault_rifle" => "Assault Rifle",
            "shotgun" => "Shotgun",
            "sniper" => "Sniper Rifle",
            "smg" => "SMG",
            "pistol" => "Pistol",
            "rocket_launcher" => "Rocket Launcher",
            "grenade" => "Grenade",
            "knife" => "Knife",
        });
        weapons.set("LIST", weapons_list)?;

        let damage_fn: Function = lua.create_function(|_, weapon: String| {
            Ok(match weapon.as_str() {
                "assault_rifle" => 30.0f32,
                "shotgun" => 80.0,
                "sniper" => 150.0,
                "smg" => 20.0,
                "pistol" => 25.0,
                "rocket_launcher" => 300.0,
                "grenade" => 100.0,
                "knife" => 50.0,
                _ => 10.0,
            })
        })?;
        weapons.set("damage", damage_fn)?;

        let fire_rate_fn: Function = lua.create_function(|_, weapon: String| {
            Ok(match weapon.as_str() {
                "assault_rifle" => 600.0f32,
                "shotgun" => 60.0,
                "sniper" => 40.0,
                "smg" => 900.0,
                "pistol" => 300.0,
                "rocket_launcher" => 30.0,
                "grenade" => 60.0,
                "knife" => 120.0,
                _ => 100.0,
            })
        })?;
        weapons.set("fire_rate", fire_rate_fn)?;

        let reload_fn: Function = lua.create_function(|_, weapon: String| {
            Ok(match weapon.as_str() {
                "assault_rifle" => 2.5f32,
                "shotgun" => 3.0,
                "sniper" => 3.5,
                "smg" => 2.0,
                "pistol" => 1.5,
                "rocket_launcher" => 4.0,
                _ => 2.0,
            })
        })?;
        weapons.set("reload_time", reload_fn)?;

        let recoil_fn: Function = lua.create_function(|lua_ctx, (weapon, accuracy): (String, f32)| {
            let base_recoil = match weapon.as_str() {
                "assault_rifle" => 0.05,
                "shotgun" => 0.15,
                "sniper" => 0.2,
                "smg" => 0.04,
                "pistol" => 0.03,
                _ => 0.05,
            };
            Ok(crate::lua_table!(lua_ctx => {
                "horizontal" => recoil_horizontal(base_recoil, accuracy),
                "vertical" => recoil_vertical(base_recoil, accuracy),
                "stability_recovery" => 0.5,
            }))
        })?;
        weapons.set("recoil", recoil_fn)?;

        game.set("weapons", weapons)?;
        Ok(())
    }

    fn register_items(lua: &Lua, game: &Table) -> Result<()> {
        let items = lua.create_table()?;

        let item_types = crate::lua_table!(lua => {
            "health_pack" => "Health Pack",
            "ammo" => "Ammo Crate",
            "armor" => "Armor Shard",
            "grenade_item" => "Grenade",
            "ability_charge" => "Ability Charge",
            "power_up" => "Power Up",
        });
        items.set("TYPES", item_types)?;

        let spawn_fn: Function = lua.create_function(|lua_ctx, (item_type, x, y, z): (String, f32, f32, f32)| {
            let value = match item_type.as_str() {
                "health_pack" => 50.0f32,
                "ammo" => 100.0,
                "armor" => 25.0,
                "grenade_item" => 1.0,
                "ability_charge" => 0.25,
                "power_up" => 1.0,
                _ => 0.0,
            };

            Ok(crate::lua_table!(lua_ctx => {
                "type" => item_type,
                "x" => x,
                "y" => y,
                "z" => z,
                "value" => value,
                "respawn_time" => 30.0f32,
            }))
        })?;
        items.set("spawn", spawn_fn)?;

        let pickup_fn: Function = lua.create_function(|_, item_type: String| {
            Ok(match item_type.as_str() {
                "health_pack" => "Restores 50 HP",
                "ammo" => "Restores 100% ammo",
                "armor" => "Adds 25 armor points",
                "grenade_item" => "Grants 1 grenade",
                "ability_charge" => "Adds 25% ability cooldown",
                "power_up" => "Temporary speed/damage boost",
                _ => "Unknown item",
            })
        })?;
        items.set("description", pickup_fn)?;

        game.set("items", items)?;
        Ok(())
    }

    fn register_abilities(lua: &Lua, game: &Table) -> Result<()> {
        let abilities = lua.create_table()?;

        let abilities_list: Table = lua.create_table()?;
        abilities_list.set("dash", "Dash (Stormguard)")?;
        abilities_list.set("shield_wall", "Shield Wall (Ironclad)")?;
        abilities_list.set("cloak", "Cloak (Shadowtech)")?;
        abilities_list.set("replicate", "Replicate (Lattice)")?;
        abilities.set("LIST", abilities_list)?;

        let cooldown_fn: Function = lua.create_function(|_, ability: String| {
            Ok(match ability.as_str() {
                "dash" => 3.0f32,
                "shield_wall" => 8.0,
                "cloak" => 6.0,
                "replicate" => 1.0,
                _ => 5.0,
            })
        })?;
        abilities.set("cooldown", cooldown_fn)?;

        let duration_fn: Function = lua.create_function(|_, ability: String| {
            Ok(match ability.as_str() {
                "dash" => 0.5f32,
                "shield_wall" => 4.0,
                "cloak" => 5.0,
                "replicate" => 0.0,
                _ => 1.0,
            })
        })?;
        abilities.set("duration", duration_fn)?;

        let activate_fn: Function = lua.create_function(|lua_ctx, (entity, ability): (u32, String)| {
            Ok(crate::lua_table!(lua_ctx => {
                "entity" => entity,
                "ability" => ability,
                "activated" => true,
                "timestamp" => std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs_f64())
                    .unwrap_or(0.0),
            }))
        })?;
        abilities.set("activate", activate_fn)?;

        game.set("abilities", abilities)?;
        Ok(())
    }

    fn register_chaos(lua: &Lua, game: &Table) -> Result<()> {
        let chaos = lua.create_table()?;

        let events: Table = lua.create_table()?;
        events.set("meteor_strike", "Meteor Strike")?;
        events.set("gravity_shift", "Gravity Shift")?;
        events.set("mirror_world", "Mirror World")?;
        events.set("time_warp", "Time Warp")?;
        events.set("supply_drop", "Supply Drop Chaos")?;
        events.set("earthquake", "Earthquake")?;
        events.set("darkness", "Total Darkness")?;
        events.set("super_speed", "Super Speed")?;
        chaos.set("EVENTS", events)?;

        let trigger_fn: Function = lua.create_function(|lua_ctx, event: String| {
            let duration = match event.as_str() {
                "meteor_strike" => 10.0f32,
                "gravity_shift" => 15.0,
                "mirror_world" => 20.0,
                "time_warp" => 12.0,
                "supply_drop" => 5.0,
                "earthquake" => 8.0,
                "darkness" => 30.0,
                "super_speed" => 10.0,
                _ => 10.0,
            };

            Ok(crate::lua_table!(lua_ctx => {
                "event" => event,
                "duration" => duration,
                "active" => true,
            }))
        })?;
        chaos.set("trigger", trigger_fn)?;

        let intensity_fn: Function = lua.create_function(|lua_ctx, (event, player_count): (String, u32)| {
            let base = match event.as_str() {
                "meteor_strike" => 5.0f32,
                "gravity_shift" => 3.0,
                "mirror_world" => 4.0,
                "time_warp" => 2.5,
                "earthquake" => 4.0,
                "darkness" => 6.0,
                "super_speed" => 3.0,
                _ => 3.0,
            };
            let scaled = chaos_intensity_scaled(base, player_count);
            Ok(crate::lua_table!(lua_ctx => {
                "damage" => scaled,
                "radius" => chaos_radius(scaled),
                "duration_multiplier" => chaos_duration_mult(player_count),
            }))
        })?;
        chaos.set("intensity", intensity_fn)?;

        game.set("chaos", chaos)?;
        Ok(())
    }
}

thread_local! {
    static RNG: std::cell::UnsafeCell<u64> = const { std::cell::UnsafeCell::new(54321) };
}

fn rand_u32() -> u32 {
    RNG.with(|s| {
        let state = unsafe { &mut *s.get() };
        let next_state = xorshift64(*state);
        *state = next_state;
        rand_range(next_state, 1000000)
    })
}

fn rand_range(state: u64, max: u32) -> u32 {
    (state % max as u64) as u32
}

fn recoil_horizontal(base: f32, accuracy: f32) -> f32 {
    base * (1.0 - accuracy)
}

fn recoil_vertical(base: f32, accuracy: f32) -> f32 {
    base * 1.5 * (1.0 - accuracy)
}

fn chaos_intensity_scaled(base: f32, players: u32) -> f32 {
    base * (1.0 + players as f32 * 0.1)
}

fn chaos_radius(scaled: f32) -> f32 {
    scaled * 10.0
}

fn chaos_duration_mult(players: u32) -> f32 {
    1.0 + players as f32 * 0.05
}

fn xorshift64(mut state: u64) -> u64 {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
}
