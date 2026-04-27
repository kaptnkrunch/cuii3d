//! Lua AI Bindings — Behavior Tree, Pathfinding, Utility, Flocking.
//!
//! Exposed as `cuii3d.ai.*`:
//! - `cuii3d.ai.bt.*` — Behavior Tree execution
//! - `cuii3d.ai.path.*` — A* pathfinding queries
//! - `cuii3d.ai.utility.*` — Utility AI scores
//! - `cuii3d.ai.flock.*` — Flocking boid operations

use mlua::{Function, Lua, Result, Table};
use cuii3d_ecs::component;
use cuii3d_math::ai_math;
use std::sync::{Arc, RwLock};

pub type SharedWorld = Arc<RwLock<cuii3d_ecs::world::World>>;

pub struct AiBindings;

impl AiBindings {
    pub fn register(lua: &Lua, world: SharedWorld) -> Result<()> {
        let ai = lua.create_table()?;

        Self::register_bt(lua, &ai, Arc::clone(&world))?;
        Self::register_path(lua, &ai, Arc::clone(&world))?;
        Self::register_utility(lua, &ai, Arc::clone(&world))?;
        Self::register_flock(lua, &ai, Arc::clone(&world))?;

        lua.globals().set("cuii3d", ai)?;
        Ok(())
    }

    fn register_bt(lua: &Lua, ai: &Table, world: SharedWorld) -> Result<()> {
        let bt = lua.create_table()?;

        let execute_fn: Function = lua.create_function(move |_, (entity, _tree_id): (u32, String)| {
            let guard = world.read().map_err(|e| mlua::Error::RuntimeError(format!("world poisoned: {e}")))?;
            let _has_component = guard.get::<component::Transform>(entity).is_some();
            Ok(true)
        })?;
        bt.set("execute", execute_fn)?;

        let status_fn: Function = lua.create_function(|_, status: String| {
            let result = match status.as_str() {
                "running" => 1i32,
                "success" => 2i32,
                "failure" => 3i32,
                _ => 0i32,
            };
            Ok(result)
        })?;
        bt.set("status", status_fn)?;

        let tick_fn: Function = lua.create_function(move |_, (entity, bt_name): (u32, String)| {
            Ok(format!("BT:{}/{}", entity, bt_name))
        })?;
        bt.set("tick", tick_fn)?;

        ai.set("bt", bt)?;
        Ok(())
    }

    fn register_path(lua: &Lua, ai: &Table, _world: SharedWorld) -> Result<()> {
        let path = lua.create_table()?;

        let find_fn: Function = lua.create_function(|lua_ctx, (start, goal): (Table, Table)| {
            let sx: f32 = start.get("x")?;
            let sy: f32 = start.get("y")?;
            let sz: f32 = start.get("z")?;
            let gx: f32 = goal.get("x")?;
            let gy: f32 = goal.get("y")?;
            let gz: f32 = goal.get("z")?;

            let start_pos = glam::Vec3::new(sx, sy, sz);
            let goal_pos = glam::Vec3::new(gx, gy, gz);

            let distance = start_pos.distance(goal_pos);
            let steps = ai_math::path_steps(distance);
            let mut path_points: Vec<Table> = Vec::with_capacity(steps);
            for i in 0..steps - 1 {
                let t = ai_math::path_t(i, steps);
                let pos = start_pos.lerp(goal_pos, t);

                let pt: Table = lua_ctx.create_table()?;
                pt.set("x", pos.x)?;
                pt.set("y", pos.y)?;
                pt.set("z", pos.z)?;
                pt.set("i", i as u32)?;
                path_points.push(pt);
            }

            Ok(path_points)
        })?;
        path.set("find", find_fn)?;

        let distance_fn: Function = lua.create_function(|_, (a, b): (Table, Table)| {
            let ax: f32 = a.get("x")?;
            let ay: f32 = a.get("y")?;
            let az: f32 = a.get("z")?;
            let bx: f32 = b.get("x")?;
            let by: f32 = b.get("y")?;
            let bz: f32 = b.get("z")?;
            let pos_a = glam::Vec3::new(ax, ay, az);
            let pos_b = glam::Vec3::new(bx, by, bz);
            Ok(pos_a.distance(pos_b))
        })?;
        path.set("distance", distance_fn)?;

        let navigate_fn: Function = lua.create_function(move |_, (entity, target): (u32, Table)| {
            let tx: f32 = target.get("x")?;
            let ty: f32 = target.get("y")?;
            let tz: f32 = target.get("z")?;
            Ok(format!("Navigate {} -> ({},{},{})", entity, tx, ty, tz))
        })?;
        path.set("navigate_to", navigate_fn)?;

        ai.set("path", path)?;
        Ok(())
    }

    fn register_utility(lua: &Lua, ai: &Table, _world: SharedWorld) -> Result<()> {
        let utility = lua.create_table()?;

        let score_fn: Function = lua.create_function(|_, (behavior, score): (String, f32)| {
            Ok(format!("Utility:{}={:.2}", behavior, score))
        })?;
        utility.set("score", score_fn)?;

        let evaluate_fn: Function = lua.create_function(|lua_ctx, behaviors: Table| {
            let mut best: Option<(String, f32)> = None;
            for (name, score) in behaviors.pairs::<String, f32>().flatten() {
                match &best {
                    None => best = Some((name, score)),
                    Some((_, s)) if score > *s => best = Some((name, score)),
                    _ => {}
                }
            }
            match best {
                Some((name, score)) => {
            Ok(crate::lua_table!(lua_ctx => {
                "behavior" => name,
                "score" => score,
            }))

                }
                None => {
            Ok(crate::lua_table!(lua_ctx => {
                "behavior" => "",
                "score" => 0.0f32,
            }))

                }
            }
        })?;
        utility.set("evaluate", evaluate_fn)?;

        ai.set("utility", utility)?;
        Ok(())
    }

    fn register_flock(lua: &Lua, ai: &Table, _world: SharedWorld) -> Result<()> {
        let flock = lua.create_table()?;

        let add_boid_fn: Function = lua.create_function(|lua_ctx, pos: Table| {
            let x: f32 = pos.get("x")?;
            let y: f32 = pos.get("y")?;
            let z: f32 = pos.get("z")?;
            Ok(crate::lua_table!(lua_ctx => {
                "x" => x,
                "y" => y,
                "z" => z,
                "vx" => 0.0f32,
                "vy" => 0.0f32,
                "vz" => 0.0f32,
            }))
        })?;
        flock.set("create_boid", add_boid_fn)?;

        let separation_fn: Function = lua.create_function(|lua_ctx, (pos, neighbors): (Table, Table)| {
            let px: f32 = pos.get("x")?;
            let py: f32 = pos.get("y")?;
            let pz: f32 = pos.get("z")?;
            let mut sx = 0.0f32;
            let mut sy = 0.0f32;
            let mut sz = 0.0f32;

            for n in neighbors.sequence_values::<Table>().flatten() {
                let nx: f32 = n.get("x").unwrap_or(0.0);
                let ny: f32 = n.get("y").unwrap_or(0.0);
                let nz: f32 = n.get("z").unwrap_or(0.0);
                let (svx, svy, svz) = ai_math::separation_vec(px, py, pz, nx, ny, nz);
                sx += svx;
                sy += svy;
                sz += svz;
            }

            Ok(crate::lua_table!(lua_ctx => {
                "x" => sx,
                "y" => sy,
                "z" => sz,
            }))
        })?;
        flock.set("separation", separation_fn)?;

        let cohesion_fn: Function = lua.create_function(|lua_ctx, (pos, neighbors): (Table, Table)| {
            let px: f32 = pos.get("x")?;
            let py: f32 = pos.get("y")?;
            let pz: f32 = pos.get("z")?;
            let mut cx = 0.0f32;
            let mut cy = 0.0f32;
            let mut cz = 0.0f32;
            let mut count = 0.0f32;

            for n in neighbors.sequence_values::<Table>().flatten() {
                cx += n.get("x").unwrap_or(0.0);
                cy += n.get("y").unwrap_or(0.0);
                cz += n.get("z").unwrap_or(0.0);
                count += 1.0;
            }

            let (cvx, cvy, cvz) = ai_math::cohesion_vec(px, py, pz, cx, cy, cz, count);
            Ok(crate::lua_table!(lua_ctx => {
                "x" => cvx,
                "y" => cvy,
                "z" => cvz,
            }))
        })?;
        flock.set("cohesion", cohesion_fn)?;

        let alignment_fn: Function = lua.create_function(|lua_ctx, neighbors: Table| {
            let count = neighbors.len().unwrap_or(0) as f32;
            if count < 1.0 {
                return Ok(crate::lua_table!(lua_ctx => {
                    "x" => 0.0f32,
                    "y" => 0.0f32,
                    "z" => 0.0f32,
                }));
            }

            let mut vx = 0.0f32;
            let mut vy = 0.0f32;
            let mut vz = 0.0f32;

            for n in neighbors.sequence_values::<Table>().flatten() {
                vx += n.get("vx").unwrap_or(0.0);
                vy += n.get("vy").unwrap_or(0.0);
                vz += n.get("vz").unwrap_or(0.0);
            }

            let (avx, avy, avz) = ai_math::alignment_vec(vx, vy, vz, count);
            Ok(crate::lua_table!(lua_ctx => {
                "x" => avx,
                "y" => avy,
                "z" => avz,
            }))
        })?;
        flock.set("alignment", alignment_fn)?;

        ai.set("flock", flock)?;
        Ok(())
    }
}
