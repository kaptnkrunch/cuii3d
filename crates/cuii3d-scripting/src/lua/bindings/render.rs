//! Lua Rendering Bindings — Volumetric, Fluid, Post-processing, Color Grading.
//!
//! Exposed as `cuii3d.render.*`:
//! - `cuii3d.render.volumetric.*` — Volumetric fog, god rays
//! - `cuii3d.render.fluid.*` — Fluid simulation, smoke
//! - `cuii3d.render.post.*` — Post-processing effects
//! - `cuii3d.render.color.*` — Color grading, tone mapping

use mlua::{Function, Lua, Result, Table};
use cuii3d_math::render_math;

pub struct RenderBindings;

impl RenderBindings {
    pub fn register(lua: &Lua) -> Result<()> {
        let render = lua.create_table()?;

        Self::register_volumetric(lua, &render)?;
        Self::register_fluid(lua, &render)?;
        Self::register_post(lua, &render)?;
        Self::register_color(lua, &render)?;

        let globals = lua.globals();
        if let Ok(cuii3d) = globals.get::<_, Table>("cuii3d") {
            let _ = cuii3d.set("render", render);
        }

        Ok(())
    }

    fn register_volumetric(lua: &Lua, render: &Table) -> Result<()> {
        let volumetric = lua.create_table()?;

        let fog_density_fn: Function = lua.create_function(|lua_ctx, (x, y, z, base_density): (f32, f32, f32, f32)| {
            let density = render_math::fog_density(x, y, z, base_density);
            Ok(crate::lua_table!(lua_ctx => {
                "density" => density,
                "color_r" => 0.8f32,
                "color_g" => 0.85f32,
                "color_b" => 0.9f32,
                "scattering" => 0.1f32,
            }))
        })?;
        volumetric.set("fog_density", fog_density_fn)?;

        let god_ray_fn: Function = lua.create_function(|lua_ctx, (x, y, z, sun_x, sun_y, sun_z): (f32, f32, f32, f32, f32, f32)| {
            let sun_dir = glam::Vec3::new(sun_x, sun_y, sun_z).normalize();
            let to_point = glam::Vec3::new(x, y, z).normalize();
            let alignment = sun_dir.dot(to_point).max(0.0);
            let intensity = render_math::god_ray_intensity(x, y, z, alignment);
            Ok(crate::lua_table!(lua_ctx => {
                "intensity" => intensity,
                "color_r" => 1.0f32,
                "color_g" => 0.9f32,
                "color_b" => 0.7f32,
                "samples" => 64u32,
            }))
        })?;
        volumetric.set("god_ray", god_ray_fn)?;

        let scattering_fn: Function = lua.create_function(|lua_ctx, (density, ray_length, phase): (f32, f32, f32)| {
            let (transmitted, absorption) = render_math::compute_scattering(density, ray_length, phase);
            Ok(crate::lua_table!(lua_ctx => {
                "scattered" => (density * ray_length * phase).clamp(0.0, 1.0),
                "transmitted" => transmitted,
                "absorption" => absorption,
            }))
        })?;
        volumetric.set("scattering", scattering_fn)?;

        render.set("volumetric", volumetric)?;
        Ok(())
    }

    fn register_fluid(lua: &Lua, render: &Table) -> Result<()> {
        let fluid = lua.create_table()?;

        let density_fn: Function = lua.create_function(|lua_ctx, (x, _y, z, time): (f32, f32, f32, f32)| {
            let density = render_math::fluid_density(x, z, time);
            Ok(crate::lua_table!(lua_ctx => {
                "density" => density,
                "velocity_x" => (time * 0.5).cos() * 0.1,
                "velocity_y" => 0.0f32,
                "velocity_z" => (time * 0.3).sin() * 0.1,
            }))
        })?;
        fluid.set("density", density_fn)?;

        let smoke_fn: Function = lua.create_function(|lua_ctx, (x, y, z, time, emit_x, emit_y, emit_z): (f32, f32, f32, f32, f32, f32, f32)| {
            let density = render_math::smoke_density(x, y, z, time, emit_x, emit_y, emit_z);
            let rise = (time * 2.0).min(y / 10.0);
            Ok(crate::lua_table!(lua_ctx => {
                "density" => density.max(0.0),
                "temperature" => render_math::smoke_temperature(rise),
                "turbulence" => (time * 0.5).sin().abs() * 0.1,
            }))
        })?;
        fluid.set("smoke_density", smoke_fn)?;

        let velocity_fn: Function = lua.create_function(|lua_ctx, (x, y, z, time): (f32, f32, f32, f32)| {
            let (vx, vy, vz) = render_math::fluid_velocity(x, y, z, time);
            Ok(crate::lua_table!(lua_ctx => {
                "x" => vx,
                "y" => vy,
                "z" => vz,
                "divergence" => vx + vy + vz,
            }))
        })?;
        fluid.set("velocity", velocity_fn)?;

        let pressure_fn: Function = lua.create_function(|lua_ctx, (_x, _y, _z, density): (f32, f32, f32, f32)| {
            let pressure = density * 0.4;
            Ok(crate::lua_table!(lua_ctx => {
                "pressure" => pressure,
                "velocity_potential" => pressure * 0.5,
            }))
        })?;
        fluid.set("pressure", pressure_fn)?;

        render.set("fluid", fluid)?;
        Ok(())
    }


    fn register_post(lua: &Lua, render: &Table) -> Result<()> {
        let post = lua.create_table()?;

        let bloom_fn: Function = lua.create_function(|lua_ctx, (brightness, threshold): (f32, f32)| {
            let bloom_amount = render_math::bloom_amount(brightness, threshold);
            Ok(crate::lua_table!(lua_ctx => {
                "bloom" => bloom_amount,
                "threshold" => threshold,
                "knee" => 0.5f32,
            }))
        })?;
        post.set("bloom", bloom_fn)?;

        let dof_fn: Function = lua.create_function(|lua_ctx, (_pixel_x, _pixel_y, _focus_dist, coc): (f32, f32, f32, f32)| {
            let coc_radius = render_math::dof_coc(coc);
            Ok(crate::lua_table!(lua_ctx => {
                "coc_radius" => coc_radius,
                "in_focus" => coc_radius < 0.5,
                "blur_amount" => coc_radius / 20.0,
            }))
        })?;
        post.set("dof", dof_fn)?;

        let vignette_fn: Function = lua.create_function(|lua_ctx, (x, y, width, height, strength): (f32, f32, f32, f32, f32)| {
            let multiplier = render_math::vignette_multiplier(x, y, width, height, strength);
            Ok(crate::lua_table!(lua_ctx => {
                "multiplier" => multiplier,
                "falloff" => render_math::vignette_falloff(x, y, width, height),
            }))
        })?;
        post.set("vignette", vignette_fn)?;

        let chromatic_fn: Function = lua.create_function(|lua_ctx, (x, y, width, height, strength): (f32, f32, f32, f32, f32)| {
            let offset = render_math::chromatic_offset(x, y, width, height, strength);
            Ok(crate::lua_table!(lua_ctx => {
                "r_offset_x" => offset,
                "g_offset_x" => 0.0f32,
                "b_offset_x" => offset * -1.0,
                "r_offset_y" => offset * 0.5,
                "g_offset_y" => 0.0f32,
                "b_offset_y" => offset * -0.5,
            }))
        })?;

        post.set("chromatic_aberration", chromatic_fn)?;

        let film_grain_fn: Function = lua.create_function(|lua_ctx, (x, y, time, strength): (f32, f32, f32, f32)| {
            let grain = render_math::film_grain(x, y, time, strength);
            Ok(crate::lua_table!(lua_ctx => {
                "grain" => grain,
                "grain_colored" => grain * 0.1,
            }))
        })?;
        post.set("film_grain", film_grain_fn)?;

        render.set("post", post)?;
        Ok(())
    }

    fn register_color(lua: &Lua, render: &Table) -> Result<()> {
        let color = lua.create_table()?;

        let exposure_fn: Function = lua.create_function(|lua_ctx, (luminance, exposure_bias): (f32, f32)| {
            let exposed = render_math::exposed_luminance(luminance, exposure_bias);
            Ok(crate::lua_table!(lua_ctx => {
                "exposed" => exposed,
                "ev" => exposure_bias,
            }))
        })?;
        color.set("exposure", exposure_fn)?;

        let gamma_fn: Function = lua.create_function(|lua_ctx, (value, gamma): (f32, f32)| {
            let corrected = render_math::gamma_corrected(value, gamma);
            Ok(crate::lua_table!(lua_ctx => {
                "corrected" => corrected,
                "gamma" => gamma,
            }))
        })?;
        color.set("gamma_correct", gamma_fn)?;

        let tone_map_fn: Function = lua.create_function(|lua_ctx, (luminance, method): (f32, String)| {
            let mapped = match method.as_str() {
                "reinhard" => render_math::tone_map_reinhard(luminance),
                "aces" => render_math::tone_map_aces(luminance),
                "hable" => render_math::tone_map_hable(luminance),
                "uncharted2" => render_math::tone_map_uncharted2(luminance),
                _ => render_math::tone_map_reinhard(luminance),
            };
            Ok(crate::lua_table!(lua_ctx => {
                "mapped" => mapped.clamp(0.0, 1.0),
                "method" => method,
            }))
        })?;
        color.set("tone_map", tone_map_fn)?;

        let color_grading_fn: Function = lua.create_function(|lua_ctx, (r, g, b, lift, gamma, gain, saturation): (f32, f32, f32, f32, f32, f32, f32)| {
            let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let _gray = lum + saturation * (r - lum);
            Ok(crate::lua_table!(lua_ctx => {
                "r" => render_math::color_grade_channel(r, lum, lift, gamma, gain, saturation),
                "g" => render_math::color_grade_channel(g, lum, lift, gamma, gain, saturation),
                "b" => render_math::color_grade_channel(b, lum, lift, gamma, gain, saturation),
                "lift" => lift,
                "gamma" => gamma,
                "gain" => gain,
                "saturation" => saturation,
            }))
        })?;
        color.set("color_grade", color_grading_fn)?;


        let vibrance_fn: Function = lua.create_function(|lua_ctx, (r, g, b, amount): (f32, f32, f32, f32)| {
            let avg = (r + g + b) / 3.0;
            let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let mx = r.max(g).max(b);
            let scale = render_math::vibrance_scale(r, g, b, lum, mx, amount);
            Ok(crate::lua_table!(lua_ctx => {
                "r" => (r + (r - avg) * scale).clamp(0.0, 1.0),
                "g" => (g + (g - avg) * scale).clamp(0.0, 1.0),
                "b" => (b + (b - avg) * scale).clamp(0.0, 1.0),
                "vibrance" => scale,
            }))
        })?;
        color.set("vibrance", vibrance_fn)?;


        render.set("color", color)?;
        Ok(())
    }
}
