//! Lua World Bindings — Foliage, Wind, Biome, Atmosphere, Wildlife.
//!
//! Exposed as `cuii3d.world.*`:
//! - `cuii3d.world.foliage.*` — Foliage placement and manipulation
//! - `cuii3d.world.wind.*` — Wind system queries
//! - `cuii3d.world.biome.*` — Biome queries
//! - `cuii3d.world.atmosphere.*` — Weather and particle queries
//! - `cuii3d.world.wildlife.*` — Creature queries

use mlua::{Function, Lua, Result, Table};

pub struct WorldBindings;

impl WorldBindings {
    pub fn register(lua: &Lua) -> Result<()> {
        let world = lua.create_table()?;

        Self::register_foliage(lua, &world)?;
        Self::register_wind(lua, &world)?;
        Self::register_biome(lua, &world)?;
        Self::register_atmosphere(lua, &world)?;
        Self::register_wildlife(lua, &world)?;

        let globals = lua.globals();
        if let Ok(cuii3d) = globals.get::<_, Table>("cuii3d") {
            let _ = cuii3d.set("world", world);
        }

        Ok(())
    }

    fn register_foliage(lua: &Lua, world: &Table) -> Result<()> {
        let foliage = lua.create_table()?;

        let place_fn: Function = lua.create_function(|lua_ctx, (x, z, density): (f32, f32, f32)| {
            Ok(crate::lua_table!(lua_ctx => {
                "x" => x,
                "z" => z,
                "density" => density,
                "count" => foliage_count(density),
            }))
        })?;
        foliage.set("create_cluster", place_fn)?;

        let query_fn: Function = lua.create_function(|lua_ctx, (x, z, radius): (f32, f32, f32)| {
            let density = foliage_density(radius);
            Ok(crate::lua_table!(lua_ctx => {
                "x" => x,
                "z" => z,
                "radius" => radius,
                "density" => density,
                "type" => "grass",
            }))
        })?;
        foliage.set("query", query_fn)?;

        let wind_bend_fn: Function = lua.create_function(|lua_ctx, (x, z, wind_strength): (f32, f32, f32)| {
            let bend_x = wind_bend(wind_strength, x, 0.1, true);
            let bend_z = wind_bend(wind_strength, z, 0.1, false);
            Ok(crate::lua_table!(lua_ctx => {
                "bend_x" => bend_x,
                "bend_z" => bend_z,
                "bend_y" => wind_strength * -0.05,
            }))
        })?;
        foliage.set("wind_bend", wind_bend_fn)?;

        let foliage_types = crate::lua_table!(lua => {
            "grass" => "grass",
            "bush" => "bush",
            "tree_small" => "tree_small",
            "tree_large" => "tree_large",
            "flower" => "flower",
        });
        foliage.set("TYPES", foliage_types)?;

        world.set("foliage", foliage)?;
        Ok(())
    }

    fn register_wind(lua: &Lua, world: &Table) -> Result<()> {
        let wind = lua.create_table()?;

        let direction_fn: Function = lua.create_function(|lua_ctx, time: f32| {
            let angle = time * 0.1;
            Ok(crate::lua_table!(lua_ctx => {
                "x" => angle.cos(),
                "z" => angle.sin(),
                "strength" => wind_strength_sine(time),
            }))
        })?;
        wind.set("get_direction", direction_fn)?;

        let gust_fn: Function = lua.create_function(|lua_ctx, (x, z): (f32, f32)| {
            let gust_strength = gust_strength(x, z);
            Ok(crate::lua_table!(lua_ctx => {
                "active" => gust_strength > 0.8,
                "strength" => gust_strength,
                "direction_x" => 1.0f32,
                "direction_z" => 0.3f32,
            }))
        })?;
        wind.set("get_gust", gust_fn)?;

        let turbulence_fn: Function = lua.create_function(|lua_ctx, (x, y, z, time): (f32, f32, f32, f32)| {
            let turb = turbulence(x, y, z, time);
            Ok(crate::lua_table!(lua_ctx => {
                "x" => turb * 0.3,
                "y" => turb * 0.1,
                "z" => turb * 0.2,
                "intensity" => turb,
            }))
        })?;
        wind.set("turbulence", turbulence_fn)?;

        world.set("wind", wind)?;
        Ok(())
    }

    fn register_biome(lua: &Lua, world: &Table) -> Result<()> {
        let biome = lua.create_table()?;

        let get_at_fn: Function = lua.create_function(|lua_ctx, (x, z): (f32, f32)| {
            let dist_from_center = dist_from_center(x, z);
            let biome_name = if dist_from_center < 50.0 {
                "forest"
            } else if dist_from_center < 150.0 {
                "grassland"
            } else if dist_from_center < 300.0 {
                "desert"
            } else {
                "tundra"
            };

            Ok(crate::lua_table!(lua_ctx => {
                "name" => biome_name,
                "temperature" => temperature_at_dist(dist_from_center),
                "humidity" => humidity_at_dist(dist_from_center),
                "elevation" => elevation_at_dist(dist_from_center),
                "density" => density_at_dist(dist_from_center),
            }))
        })?;
        biome.set("get_at", get_at_fn)?;


        let blend_fn: Function = lua.create_function(|lua_ctx, (biome_a, biome_b, t): (String, String, f32)| {
            Ok(crate::lua_table!(lua_ctx => {
                "a" => biome_a.clone(),
                "b" => biome_b.clone(),
                "blend" => t.clamp(0.0, 1.0),
                "name" => if t < 0.5 { biome_a } else { biome_b },
            }))
        })?;
        biome.set("blend", blend_fn)?;

        let biomes = crate::lua_table!(lua => {
            "grassland" => "grassland",
            "forest" => "forest",
            "desert" => "desert",
            "tundra" => "tundra",
            "wetland" => "wetland",
            "urban" => "urban",
        });
        biome.set("TYPES", biomes)?;

        world.set("biome", biome)?;
        Ok(())
    }

    fn register_atmosphere(lua: &Lua, world: &Table) -> Result<()> {
        let atmosphere = lua.create_table()?;

        let time_of_day_fn: Function = lua.create_function(|lua_ctx, hour: f32| {
            let (phase, light) = if !(5.0..21.0).contains(&hour) {
                ("night", 0.1)
            } else if !(7.0..19.0).contains(&hour) {
                ("dawn_dusk", 0.4)
            } else if !(9.0..17.0).contains(&hour) {
                ("morning_evening", 0.7)
            } else {
                ("day", 1.0)
            };
            Ok(crate::lua_table!(lua_ctx => {
                "phase" => phase,
                "ambient_light" => light,
                "hour" => hour,
                "sun_angle" => sun_angle(hour),
                "fog_density" => if phase == "night" { 0.3 } else { 0.1 },
            }))
        })?;
        atmosphere.set("time_of_day", time_of_day_fn)?;


        let weather_fn: Function = lua.create_function(|lua_ctx, weather_type: String| {
            let (particle_density, fog_density, wind_multiplier) = match weather_type.as_str() {
                "clear" => (0.0f32, 0.1, 1.0),
                "rain" => (1.0, 0.5, 1.5),
                "snow" => (0.8, 0.4, 1.2),
                "fog" => (0.2, 0.8, 0.3),
                "storm" => (0.5, 0.6, 3.0),
                _ => (0.0, 0.1, 1.0),
            };
            Ok(crate::lua_table!(lua_ctx => {
                "particle_density" => particle_density,
                "fog_density" => fog_density,
                "wind_multiplier" => wind_multiplier,
                "type" => weather_type,
            }))
        })?;
        atmosphere.set("weather", weather_fn)?;

        let particle_count_fn: Function = lua.create_function(|_, particle_type: String| {
            match particle_type.as_str() {
                "pollen" => Ok(500i32),
                "dust" => Ok(200i32),
                "firefly" => Ok(100i32),
                "leaf" => Ok(50i32),
                "rain" => Ok(1000i32),
                "snow" => Ok(500i32),
                _ => Ok(0i32),
            }
        })?;
        atmosphere.set("particle_count", particle_count_fn)?;

        world.set("atmosphere", atmosphere)?;
        Ok(())
    }

    fn register_wildlife(lua: &Lua, world: &Table) -> Result<()> {
        let wildlife = lua.create_table()?;

        let species = crate::lua_table!(lua => {
            "rabbit" => "rabbit",
            "deer" => "deer",
            "wolf" => "wolf",
            "bear" => "bear",
            "bird" => "bird",
            "fish" => "fish",
            "insect" => "insect",
        });
        wildlife.set("SPECIES", species)?;

        let spawn_fn: Function = lua.create_function(|lua_ctx, (species, x, z): (String, f32, f32)| {
            Ok(crate::lua_table!(lua_ctx => {
                "species" => species,
                "x" => x,
                "z" => z,
                "y" => 0.0f32,
                "hunger" => 1.0f32,
                "health" => 1.0f32,
            }))
        })?;
        wildlife.set("spawn", spawn_fn)?;

        let population_fn: Function = lua.create_function(|lua_ctx, (species, biome): (String, String)| {
            let base_pop = match species.as_str() {
                "rabbit" => 50,
                "deer" => 20,
                "wolf" => 10,
                "bird" => 100,
                "insect" => 500,
                _ => 10,
            };
            let biome_mod = match biome.as_str() {
                "forest" => 1.5,
                "grassland" => 1.2,
                "desert" => 0.3,
                "tundra" => 0.5,
                "wetland" => 1.0,
                _ => 1.0,
            };
            Ok(crate::lua_table!(lua_ctx => {
                "species" => species,
                "count" => wildlife_pop(base_pop, biome_mod),
                "biome" => biome,
            }))
        })?;
        wildlife.set("population", population_fn)?;

        world.set("wildlife", wildlife)?;
        Ok(())
    }
}

fn foliage_count(density: f32) -> i32 {
    (density * 100.0) as i32
}

fn foliage_density(radius: f32) -> f32 {
    1.0 / (1.0 + radius * 0.1)
}

fn wind_bend(strength: f32, pos: f32, offset: f32, _is_x: bool) -> f32 {
    strength * (pos * 0.1 + offset).sin()
}

fn wind_strength_sine(time: f32) -> f32 {
    (time * 0.2).sin().abs()
}

fn gust_strength(x: f32, z: f32) -> f32 {
    ((x * 0.05).sin() + (z * 0.05).cos()).abs() * 0.5
}

fn turbulence(x: f32, y: f32, z: f32, time: f32) -> f32 {
    ((x + time).sin() + (y + time).cos() + (z + time).sin()).abs() * 0.33
}

fn dist_from_center(x: f32, z: f32) -> f32 {
    (x * x + z * z).sqrt()
}

fn temperature_at_dist(dist: f32) -> f32 {
    20.0 - (dist * 0.01)
}

fn humidity_at_dist(dist: f32) -> f32 {
    0.5 + (dist * 0.005).sin() * 0.2
}

fn elevation_at_dist(dist: f32) -> f32 {
    (dist * 0.01).cos() * 10.0
}

fn density_at_dist(dist: f32) -> f32 {
    1.0 / (1.0 + dist * 0.01)
}

fn sun_angle(hour: f32) -> f32 {
    hour * std::f32::consts::PI / 12.0
}

fn wildlife_pop(base: i32, mod_val: f32) -> i32 {
    (base as f32 * mod_val) as i32
}
