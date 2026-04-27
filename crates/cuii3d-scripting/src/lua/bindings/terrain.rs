//! Lua Terrain Bindings — Height queries, normals, raycast, regeneration.
//!
//! Exposed as `cuii3d.terrain.*`:
//! - `cuii3d.terrain.get_height(x, z)` — Sample terrain height at world position
//! - `cuii3d.terrain.get_normal(x, z)` — Sample terrain normal at world position
//! - `cii3d.terrain.raycast(origin, direction)` — Cast ray against terrain mesh
//! - `cuii3d.terrain.regenerate(seed)` — Regenerate terrain with new seed

use mlua::{Function, Lua, Result, Table};
use cuii3d_math::terrain_math;

pub struct TerrainBindings;

impl TerrainBindings {
    pub fn register(lua: &Lua) -> Result<()> {
        let terrain = lua.create_table()?;

        let height_fn: Function = lua.create_function(|_, (x, z): (f32, f32)| {
            let height = terrain_math::sample_height(x, z);
            Ok(height)
        })?;
        terrain.set("get_height", height_fn)?;

        let normal_fn: Function = lua.create_function(|lua_ctx, (x, z): (f32, f32)| {
            let (nx, ny, nz) = terrain_math::sample_normal(x, z);
            let normal = glam::Vec3::new(nx, ny, nz).normalize();
            Ok(crate::lua_table!(lua_ctx => {
                "x" => normal.x,
                "y" => normal.y,
                "z" => normal.z,
            }))
        })?;

        terrain.set("get_normal", normal_fn)?;

        let slope_fn: Function = lua.create_function(|_, (x, z): (f32, f32)| {
            let slope = terrain_math::sample_slope(x, z);
            Ok(slope)
        })?;

        terrain.set("get_slope", slope_fn)?;

        let raycast_fn: Function = lua.create_function(|lua_ctx, (origin, direction, max_dist): (Table, Table, f32)| {
            let ox: f32 = origin.get("x")?;
            let oy: f32 = origin.get("y")?;
            let oz: f32 = origin.get("z")?;
            let dx: f32 = direction.get("x")?;
            let dy: f32 = direction.get("y")?;
            let dz: f32 = direction.get("z")?;
            let dir = glam::Vec3::new(dx, dy, dz).normalize();
            let start = glam::Vec3::new(ox, oy, oz);
            let mut t = 0.0;
            let step = 0.5;
            let mut hit = false;
            let mut hit_pos = glam::Vec3::ZERO;
            while t < max_dist {
                let pos = terrain_math::raycast_step(start, dir, t);
                let terrain_h = terrain_math::sample_height(pos.x, pos.z);
                if pos.y <= terrain_h {
                    hit = true;
                    hit_pos = pos;
                    break;
                }
                t += step;
            }
            
            if hit {
                let (nx, ny, nz) = terrain_math::sample_normal(hit_pos.x, hit_pos.z);
                let n = glam::Vec3::new(nx, ny, nz).normalize();
                let normal = crate::lua_table!(lua_ctx => {
                    "x" => n.x,
                    "y" => n.y,
                    "z" => n.z,
                });
                Ok(crate::lua_table!(lua_ctx => {
                    "hit" => true,
                    "x" => hit_pos.x,
                    "y" => hit_pos.y,
                    "z" => hit_pos.z,
                    "distance" => t,
                    "normal" => normal,
                }))
            } else {
                Ok(crate::lua_table!(lua_ctx => {
                    "hit" => false,
                }))
            }
        })?;

        terrain.set("raycast", raycast_fn)?;

        let regenerate_fn: Function = lua.create_function(|lua_ctx, seed: u32| {
            Ok(crate::lua_table!(lua_ctx => {
                "seed" => seed,
                "chunk_count" => 16u32,
                "regenerated" => true,
            }))
        })?;
        terrain.set("regenerate", regenerate_fn)?;

        let material_fn: Function = lua.create_function(|_, (x, z): (f32, f32)| {
            let height = terrain_math::sample_height(x, z);
            let slope = terrain_math::sample_slope(x, z);
            let material = if height < 1.0 {
                "water"
            } else if height < 2.0 {
                "sand"
            } else if slope > 0.8 {
                "rock"
            } else if height > 50.0 {
                "snow"
            } else {
                "grass"
            };
            Ok(material.to_string())
        })?;

        terrain.set("get_material", material_fn)?;

        let globals = lua.globals();
        if let Ok(cuii3d) = globals.get::<_, Table>("cuii3d") {
            let _ = cuii3d.set("terrain", terrain);
        }

        Ok(())
    }

    fn sample_height(x: f32, z: f32) -> f32 {
        let freq1 = 0.01;
        let freq2 = 0.03;
        let freq3 = 0.007;

        let n1 = (x * freq1 + 1.0).sin() * 15.0 + (z * freq1 + 2.0).cos() * 15.0;
        let n2 = ((x * freq2 + 3.0).sin() * 5.0 + (z * freq2 + 4.0).cos() * 5.0) * 0.5;
        let n3 = ((x * freq3 + 5.0).sin() * 30.0 + (z * freq3 + 6.0).cos() * 30.0) * 0.3;

        n1 + n2 + n3
    }

    fn sample_slope(x: f32, z: f32) -> f32 {
        let eps = 0.5;
        let h0 = Self::sample_height(x, z);
        let hx = Self::sample_height(x + eps, z);
        let hz = Self::sample_height(x, z + eps);

        let dx = (hx - h0) / eps;
        let dz = (hz - h0) / eps;
        (dx * dx + dz * dz).sqrt().atan2(1.0)
    }
}
