//! Multi-species combustion simulation for thermal and fluid dynamics.
//!
//! Implements a Gradual Combustion (L3) model that simulates the interaction between
//! fuel, oxygen, and combustion products. The system handles stoichiometric reactions,
//! incomplete combustion (soot production), thermal diffusion, and radiative cooling.
//!
//! The simulation operates on a 3D grid where each cell tracks its chemical composition
//! and temperature, allowing for the emergence of heat plumes and expansion forces.
//!
//! // Rust guideline compliant 2026-02-21

pub mod factory;
pub use factory::*;

use cuii3d_common::MapSdfScene;

use cuii3d_common::combustion_types::CombustionInterface;
use cuii3d_math::spatial::TreeNSearch;
use cuii3d_math::physics::combustion::*;
use crate::traits::Stepper;
use glam::Vec3;

/// Properties of a specific fuel material.
///
/// Defines the chemical and thermal characteristics that govern how
/// the fuel ignites and burns.
///
/// # Examples
/// ```
/// let wood = FuelClass {
///     ignition_temp: 573.15,
///     fuel_density: 0.6,
///     moisture_content: 0.15,
///     heat_release: 1500.0,
///     activation_energy: 600.0,
/// };
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuelClass {
    /// Temperature in Kelvin required to ignite.
    pub ignition_temp: f32,
    /// Amount of fuel per m^3.
    pub fuel_density: f32,
    /// Percentage of water (0.0 to 1.0). Affects ignition delay.
    pub moisture_content: f32,
    /// Energy released per unit of fuel.
    pub heat_release: f32,
    /// Activation energy for the reaction rate.
    pub activation_energy: f32,
    /// Pre-exponential factor for the reaction rate.
    pub pre_exponential: f32,
}

impl Default for FuelClass {
    fn default() -> Self {
        Self {
            ignition_temp: 500.0,
            fuel_density: 1.0,
            moisture_content: 0.0,
            heat_release: 1000.0,
            activation_energy: 500.0,
            pre_exponential: 1.0e10,
        }
    }
}

/// State of combustion in a specific cell or entity.
///
/// Tracks chemical concentrations and temperature used to drive
/// reaction rates and thermal expansion.
///
/// # Examples
/// ```
/// let state = CombustionState {
///     fuel: 1.0,
///     oxygen: 1.0,
///     temperature: 300.0,
///     fuel_class: FuelClass::default(),
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CombustionState {
    /// Amount of fuel available in the cell.
    pub fuel: f32,
    /// Amount of oxygen available in the cell.
    pub oxygen: f32,
    /// Amount of CO2 produced.
    pub co2: f32,
    /// Amount of H2O produced.
    pub h2o: f32,
    /// Amount of soot produced.
    pub soot: f32,
    /// Local temperature in Kelvin.
    pub temperature: f32,
    /// Material properties of the fuel in this cell.
    pub fuel_class: FuelClass,
}

/// Solver for gradual combustion simulation.
///
/// Manages a 3D grid of `CombustionState` and computes chemical reactions
/// and thermal transfer over time.
///
/// # Examples
/// ```
/// let solver = CombustionSolver::new([10, 10, 10], 1.0);
/// ```
pub struct CombustionSolver {
    /// Physics configuration settings.
    pub config: crate::config::PhysicsConfig,
    /// Grid dimensions.
    pub grid_size: [usize; 3],
    /// Cell size in meters.
    pub cell_size: f32,
    /// Simulation states for each cell.
    pub cells: Vec<CombustionState>,
    /// Velocity field for each cell.
    pub velocities: Vec<Vec3>,
    /// Reaction rate constant.
    pub reaction_rate: f32,
    /// Ambient temperature in Kelvin.
    pub ambient_temp: f32,
    /// Ideal fuel-to-oxygen ratio for complete combustion.
    pub stoichiometric_ratio: f32,
    /// Rate at which soot is produced during incomplete combustion.
    pub soot_production_rate: f32,
    /// TreeNSearch for accelerated radiative transfer.
    pub tns: Option<TreeNSearch>,
    /// Ambient pressure in Pascals.
    pub ambient_pressure: f32,
}

impl CombustionInterface for CombustionSolver {
    fn grid_size(&self) -> [usize; 3] {
        self.grid_size
    }

    fn get_index(&self, x: usize, y: usize, z: usize) -> usize {
        self.get_index(x, y, z)
    }

    fn populate_fuel_from_sdf(&mut self, scene: &MapSdfScene) {
        populate_fuel_from_sdf(self, scene);
    }
    
    fn step(&mut self, dt: f32) {
        self.step(dt, None);
    }
    
    fn get_temperature_at(&self, world_pos: [f32; 3]) -> f32 {
        self.get_temperature_at(world_pos)
    }
    
    fn set_scene_spatial(&mut self, scene: &MapSdfScene) {
        self.set_scene_spatial(scene);
    }

    fn ignite_at(&mut self, world_pos: [f32; 3], temperature: f32) {
        let grid_pos = (
            (world_pos[0] / self.cell_size).round() as usize,
            (world_pos[1] / self.cell_size).round() as usize,
            (world_pos[2] / self.cell_size).round() as usize,
        );


        if self.is_valid_cell(grid_pos) {
            let idx = self.get_index(grid_pos.0, grid_pos.1, grid_pos.2);
            self.cells[idx].temperature = self.cells[idx].temperature.max(temperature);
            self.cells[idx].fuel = 1.0;
            self.cells[idx].oxygen = 1.0;
        }
    }
}


/// Factors influencing combustion based on current weather conditions.
pub struct WeatherFactors {
    /// Precipitation amount (0.0 = no rain, 1.0 = heavy rain).
    pub precipitation: f32,
    /// Relative humidity percentage (0-100).
    pub humidity: f32,
    /// Wind velocity vector.
    pub wind: Vec3,
}

impl Stepper for CombustionSolver {
    fn step(&mut self, dt: f32) {
        self.step(dt, None);
    }
}

impl CombustionSolver {
    /// Creates a new combustion solver with the given dimensions.
    pub fn new(grid_size: [usize; 3], cell_size: f32) -> Self {
        let total_cells = (grid_size[0] as u32 * grid_size[1] as u32 * grid_size[2] as u32) as usize;
        let ambient_temp = 293.15;
        let cells = (0..total_cells)
            .map(|_| CombustionState {
                temperature: ambient_temp,
                ..Default::default()
            })
            .collect();

        Self {
            config: crate::config::PhysicsConfig::default(),
            grid_size,
            cell_size,
            cells,
            velocities: vec![Vec3::ZERO; total_cells],
            reaction_rate: 0.1,
            ambient_temp,
            stoichiometric_ratio: 1.0,
            soot_production_rate: 0.05,
            tns: None,
            ambient_pressure: 101325.0,
        }
    }

    /// Updates the velocity field based on buoyancy forces and drag.
    fn update_velocities(&mut self, dt: f32) {
        for x in 0..self.grid_size[0] {
            for y in 0..self.grid_size[1] {
                for z in 0..self.grid_size[2] {
                    let idx = self.get_index(x, y, z);
                    let temp = self.cells[idx].temperature;

                    // Buoyancy force: upward force proportional to temperature difference
                      let current_vel = self.velocities[idx];
                       let buoyancy = calculate_buoyancy(temp, self.ambient_temp, self.config.buoyancy_magnitude);
                       let force = Vec3::new(0.0, buoyancy.max(0.0), 0.0);
                       let drag = current_vel * -self.config.drag;
                       self.velocities[idx] = current_vel + (force + drag) * dt;

                }
            }
        }
    }

    /// Advects the combustion states across the grid using the current velocity field.
    ///
    /// This implements a simple semi-Lagrangian advection scheme.
    fn advect_states(&mut self, dt: f32) {
        let mut next_cells = self.cells.clone();

        for x in 0..self.grid_size[0] {
            for y in 0..self.grid_size[1] {
                for z in 0..self.grid_size[2] {
                    let idx = self.get_index(x, y, z);
                    let vel = self.velocities[idx];

                    // Back-trace to find the source position
                     let src_x = calculate_advection_source(x as f32, vel.x, dt, self.cell_size);
                     let src_y = calculate_advection_source(y as f32, vel.y, dt, self.cell_size);
                     let src_z = calculate_advection_source(z as f32, vel.z, dt, self.cell_size);

                    // Clamp to grid boundaries
                     let clamped_x = src_x.clamp(0.0, self.grid_size[0] as f32 - 1.0);
                     let clamped_y = src_y.clamp(0.0, self.grid_size[1] as f32 - 1.0);
                     let clamped_z = src_z.clamp(0.0, self.grid_size[2] as f32 - 1.0);

                    // Simple nearest-neighbor interpolation for efficiency
                    let src_idx = self.get_index(
                        clamped_x.round() as usize,
                        clamped_y.round() as usize,
                        clamped_z.round() as usize,
                    );

                    next_cells[idx] = self.cells[src_idx];
                }
            }
        }
        self.cells = next_cells;
    }

    /// Creates a new combustion solver with the given dimensions.
    ///
    /// # Examples
    /// ```
    /// let solver = CombustionSolver::new([10, 10, 10], 1.0);
    /// ```

    /// Ignite area with radius.
    pub fn ignite_area(&mut self, center: Vec3, radius: f32, temperature: f32) {
        let grid_radius = (radius / self.cell_size).ceil() as isize;
        let center_grid = (
            (center.x / self.cell_size).round() as isize,
            (center.y / self.cell_size).round() as isize,
            (center.z / self.cell_size).round() as isize,
        );

        for dx in -grid_radius..=grid_radius {
            for dy in -grid_radius..=grid_radius {
                for dz in -grid_radius..=grid_radius {
                        let dist =
                                  Vec3::new(dx as f32, dy as f32, dz as f32).length() * self.cell_size;
                        if dist <= radius {
                        let gx = center_grid.0 + dx;
                        let gy = center_grid.1 + dy;
                        let gz = center_grid.2 + dz;
                        if gx >= 0 && gy >= 0 && gz >= 0 {
                            let world_pos = Vec3::new(
                                 gx as f32 * self.cell_size,
                                 gy as f32 * self.cell_size,
                                 gz as f32 * self.cell_size,
                            );
                              self.ignite_at(world_pos.into(), calculate_ignition_temperature(temperature, dist, radius));
                        }
                    }
                }
            }
        }
    }

    /// Query temperature at world position.
    pub fn get_temperature_at(&self, world_pos: [f32; 3]) -> f32 {
        let grid_pos = (
            (world_pos[0] / self.cell_size).round() as usize,
            (world_pos[1] / self.cell_size).round() as usize,
            (world_pos[2] / self.cell_size).round() as usize,
        );

        if self.is_valid_cell(grid_pos) {
            self.cells[self.get_index(grid_pos.0, grid_pos.1, grid_pos.2)].temperature
        } else {
            self.ambient_temp
        }
    }

    fn is_valid_cell(&self, pos: (usize, usize, usize)) -> bool {
        pos.0 < self.grid_size[0] && pos.1 < self.grid_size[1] && pos.2 < self.grid_size[2]
    }

    /// Updates the spatial acceleration structure from the current scene.
    pub fn set_scene_spatial(&mut self, scene: &MapSdfScene) {
        let points: Vec<Vec3> = scene.primitives.iter().map(|p| {
            let center = p.center;
            Vec3::new(center[0], center[1], center[2])
        }).collect();
        self.tns = Some(TreeNSearch::new(points));
    }

    /// Applies radiative heat transfer from burning cells to nearby vegetation.
    fn apply_radiative_spread(&mut self, dt: f32) {
        let tns: &TreeNSearch = match &self.tns {
            Some(t) => t,
            None => return,
        };

        let sigma = 5.670373e-8;
        let epsilon = 0.9;
        let absorption_coeff = 1.0; // Increased for noticeable effect in simulation

        let mut temp_increases = vec![0.0; self.cells.len()];

        for x in 0..self.grid_size[0] {
            for y in 0..self.grid_size[1] {
                for z in 0..self.grid_size[2] {
                    let idx = self.get_index(x, y, z);
                    let temp = self.cells[idx].temperature;

                    // Only burning cells radiate significant heat
                    if temp < 500.0 {
                        continue;
                    }

                    let pos = Vec3::new(
                        x as f32 * self.cell_size + self.cell_size * 0.5,
                        y as f32 * self.cell_size + self.cell_size * 0.5,
                        z as f32 * self.cell_size + self.cell_size * 0.5,
                    );

                    // Query TreeNSearch for nearby primitives within 10m
                    let nearby_indices = tns.query_radius(pos, 10.0);

                    if !nearby_indices.is_empty() {
                        log::info!(
                            "Cell ({},{},{}) found {} nearby primitives",
                            x,
                            y,
                            z,
                            nearby_indices.len()
                        );
                    }

                    // We need the actual primitives to get centroids and do calculations.
                    // Since TreeNSearch only stores points, we'll need a way to map indices back to primitives.
                    // I'll assume the user wants me to maintain the primitive list in CombustionSolver or pass it in.
                    // For now, I'll use the centroids stored in the TreeNSearch points.

                    for &prim_idx in &nearby_indices {
                        let prim_centroid = tns.points[prim_idx];
                        let dist_sq = (pos - prim_centroid).length_squared();
                        let dist = dist_sq.sqrt();

                        if dist < 0.1 {
                            continue;
                        } // Avoid singularity

                            // q = epsilon * sigma * T^4 / (4 * pi * r^2)
                            let heat_flux = cuii3d_math::calculate_radiative_flux(
                                temp,
                                dist_sq,
                                epsilon,
                                sigma,
                            );
                            let delta_t = heat_flux * absorption_coeff * dt;

                        if delta_t > 0.0 {
                        log::info!(
                            "Applying delta_t {} to prim at {:?}",
                            delta_t, prim_centroid
                        );
                        }

                        // Distribute heat to cells overlapping this primitive
                        let px = (prim_centroid.x / self.cell_size).round() as usize;
                        let py = (prim_centroid.y / self.cell_size).round() as usize;
                        let pz = (prim_centroid.z / self.cell_size).round() as usize;

                        if px < self.grid_size[0]
                            && py < self.grid_size[1]
                            && pz < self.grid_size[2]
                        {
                            let p_idx = self.get_index(px, py, pz);
                            temp_increases[p_idx] += delta_t;
                        }
                    }
                }
            }
        }

        for (idx, &inc) in temp_increases.iter().enumerate() {
            self.cells[idx].temperature += inc;
        }
    }

    /// Gets the index of a cell given its 3D coordinates.
    #[inline]
    pub fn get_index(&self, x: usize, y: usize, z: usize) -> usize {
        calculate_grid_index(x as u32, y as u32, z as u32, self.grid_size) as usize
    }

    /// Steps the combustion simulation.
    ///
    /// Performs combustion reaction, heat transfer, and radiative cooling
    /// for all cells in the grid.
    ///
    /// # Examples
    /// ```
    /// solver.step(0.016, None); // Step 60fps without weather
    /// ```
    ///
    /// # Panics
    /// This method does not panic.
    pub fn step(&mut self, dt: f32, weather: Option<&WeatherFactors>) {
        // 1. Fluid Dynamics: Update velocities and advect states
        self.update_velocities(dt);
        self.advect_states(dt);

        // NEW: Weather fire suppression
        if let Some(weather) = weather {
            let rain_suppression = weather.precipitation * 0.8; // 80% reduction at max rain
            let humidity_factor = 1.0 - (weather.humidity / 100.0) * 0.3;

            for cell in &mut self.cells {
                if cell.temperature > 373.15 {
                    // Above boiling
                    cell.temperature *= 1.0 - rain_suppression * dt * 0.5;
                }
                // Fuel ignition harder in high humidity
                cell.fuel_class.ignition_temp += humidity_factor * dt;
                
                // Apply rain suppression with dt scaling
                let rain_suppression = weather.precipitation * 0.8;
                if cell.temperature > 373.15 {
                    cell.temperature *= (1.0 - rain_suppression * dt * 0.5).max(0.0);
                }
            }
        }

        for x in 0..self.grid_size[0] {
            for y in 0..self.grid_size[1] {
                for z in 0..self.grid_size[2] {
                    let idx = self.get_index(x, y, z);
                    let state = self.cells[idx];

                    // 2. Drying Phase (Moisture removal)
                    let mut next_state = state;
                    if next_state.temperature > 373.15
                        && next_state.fuel_class.moisture_content > 0.0
                    {
                        let drying_rate = 0.1;
                        let moisture_loss =
                            drying_rate * dt * (next_state.temperature - 373.15).max(0.0);
                        let actual_loss = moisture_loss.min(next_state.fuel_class.moisture_content);

                        // Evaporation cost: reduce temperature
                        let evaporation_energy_cost = 50.0;
                        next_state.temperature -= actual_loss * evaporation_energy_cost;
                        next_state.fuel_class.moisture_content -= actual_loss;
                    }

                    // 3. Combustion (Stoichiometric model)
                    let fuel_class = next_state.fuel_class;
                    let mut actual_fuel_burned = 0.0;
                    let mut complete_burn = 0.0;
                    let mut incomplete_burn = 0.0;
                    let mut actual_oxygen_consumed = 0.0;

                    if next_state.temperature > fuel_class.ignition_temp {
                          let rate = self.reaction_rate
                              * next_state.fuel
                              * next_state.oxygen
                              * cuii3d_math::arrhenius_rate(
                                  fuel_class.pre_exponential,
                                  fuel_class.activation_energy,
                                  cuii3d_common::ThermalConstants::R_AIR,
                                  next_state.temperature,
                              );


                        let fuel_requested = rate * dt;
                        let fuel_limited = fuel_requested.min(next_state.fuel);
                        let oxygen_limited_fuel = next_state.oxygen / self.stoichiometric_ratio;
                        actual_fuel_burned = fuel_limited.min(oxygen_limited_fuel);

                        let is_oxygen_limited = oxygen_limited_fuel < fuel_limited;

                        if is_oxygen_limited {
                            let soot_amount = actual_fuel_burned * self.soot_production_rate;
                            complete_burn = actual_fuel_burned - soot_amount;
                            incomplete_burn = soot_amount;
                        } else {
                            complete_burn = actual_fuel_burned;
                            incomplete_burn = 0.0;
                        }

                        actual_oxygen_consumed = actual_fuel_burned * self.stoichiometric_ratio;
                    }

                    next_state.fuel -= actual_fuel_burned;
                    next_state.oxygen -= actual_oxygen_consumed;
                    next_state.temperature += complete_burn * fuel_class.heat_release;
                    next_state.co2 += complete_burn * 0.5;
                    next_state.h2o += complete_burn * 0.5;
                    next_state.soot += incomplete_burn;

                    // 3. Thermodynamics (Heat Transfer & Cooling)
                    let mut avg_temp = 0.0;
                    let mut count = 0;
                    for dx in -1..=1 {
                        for dy in -1..=1 {
                            for dz in -1..=1 {
                                let nx = x as isize + dx;
                                let ny = y as isize + dy;
                                let nz = z as isize + dz;

                                if nx >= 0
                                    && nx < self.grid_size[0] as isize
                                    && ny >= 0
                                    && ny < self.grid_size[1] as isize
                                    && nz >= 0
                                    && nz < self.grid_size[2] as isize
                                {
                                     let weight = if dy > 0 {
                                         self.config.convection_up
                                     } else if dy < 0 {
                                         self.config.convection_down
                                     } else {
                                         self.config.convection_mid
                                     };

                                    avg_temp += self.cells[self.get_index(nx as usize, ny as usize, nz as usize)]
                                        .temperature
                                        * weight;
                                    count += 1;
                                }
                            }
                        }
                    }

                     // Simple diffusion + radiative cooling (simplified Stefan-Boltzmann)
                     let cooling = self.config.radiation_coeff
                         * (state.temperature.powi(4) - self.ambient_temp.powi(4))
                         * dt;
 
                     next_state.temperature += self.config.diffusion_coeff
                         * (avg_temp / count as f32 - next_state.temperature)
                         * dt;
                     next_state.temperature -= cooling;

                    next_state.temperature = next_state.temperature.max(self.ambient_temp);

                    self.cells[idx] = next_state;
                }
            }
        }

        // 1.5 Radiative Spread: Jump fire between vegetation elements
        self.apply_radiative_spread(dt);
    }

    /// Decays temperature when fuel is depleted, simulating cooling to ambient.
    ///
    /// Uses exponential decay: T(t) = T_ambient + (T_initial - T_ambient) * e^(-cooling_rate * t)
    pub fn decay_temperature_on_fuel_depletion(&self, temperature: f32, dt: f32) -> f32 {
        cuii3d_math::exponential_temperature_decay(temperature, self.ambient_temp, self.config.cooling_rate, dt)
    }

    /// Applies rain suppression to temperature based on precipitation intensity.
    pub fn apply_rain_suppression(&self, temperature: f32, precipitation: f32, dt: f32) -> f32 {
        if precipitation <= 0.0 {
            return temperature;
        }
        let rain_suppression = precipitation * 0.8;
        temperature * (1.0 - rain_suppression * dt * 0.5)
    }

    /// Applies humidity effects to ignition temperature.
    pub fn adjust_ignition_temp_for_humidity(&self, ignition_temp: f32, humidity: f32, _dt: f32) -> f32 {
        if humidity <= 0.0 {
            return ignition_temp;
        }
        let humidity_factor = 1.0 - (humidity / 100.0) * 0.3;
        ignition_temp * humidity_factor
    }

    /// Calculates the expansion force for a given position using the temperature gradient.
    ///
    /// Expansion force is proportional to the negative temperature gradient (pushing away from heat).
    /// This includes both thermal expansion and buoyancy effects.
    ///
    /// # Examples
    /// ```
    /// let force = solver.calculate_expansion_force(Vec3::new(1.0, 2.0, 1.0));
    /// ```
    ///
    /// # Panics
    /// This method does not panic.
    pub fn calculate_expansion_force(&self, position: Vec3) -> Vec3 {
        let gx = (position.x / self.cell_size) as isize;
        let gy = (position.y / self.cell_size) as isize;
        let gz = (position.z / self.cell_size) as isize;

        if gx < 1
            || gx >= self.grid_size[0] as isize - 1
            || gy < 1
            || gy >= self.grid_size[1] as isize - 1
            || gz < 1
            || gz >= self.grid_size[2] as isize - 1
        {
            return Vec3::ZERO;
        }

        let ux = gx as usize;
        let uy = gy as usize;
        let uz = gz as usize;

        let tx_plus = self.cells[self.get_index(ux + 1, uy, uz)].temperature;
        let tx_minus = self.cells[self.get_index(ux - 1, uy, uz)].temperature;
        let ty_plus = self.cells[self.get_index(ux, uy + 1, uz)].temperature;
        let ty_minus = self.cells[self.get_index(ux, uy - 1, uz)].temperature;
        let tz_plus = self.cells[self.get_index(ux, uy, uz + 1)].temperature;
        let tz_minus = self.cells[self.get_index(ux, uy, uz - 1)].temperature;

        let gradient = Vec3::new(
            (tx_plus - tx_minus) / (2.0 * self.cell_size),
            (ty_plus - ty_minus) / (2.0 * self.cell_size),
            (tz_plus - tz_minus) / (2.0 * self.cell_size),
        );

         // Expansion force (opposite to gradient)
         let expansion_force = -gradient * self.config.expansion_alpha;
 
         // Buoyancy force: F = rho * g * beta * (T - T_ambient)
         // Simplified: proportional to (T_local - T_ambient) in Y direction
         let local_temp = self.cells[self.get_index(ux, uy, uz)].temperature;
         let buoyancy_magnitude = (local_temp - self.ambient_temp) * self.config.buoyancy_magnitude;
         let buoyancy_force = Vec3::new(0.0, buoyancy_magnitude.max(0.0), 0.0);
 
         expansion_force + buoyancy_force

    }

    
}

/// Populates the combustion grid with fuel derived from SDF vegetation assets.
///
/// For each primitive in the scene, this function identifies overlapping cells
/// and adds fuel based on the volume and density.
pub fn populate_fuel_from_sdf(solver: &mut CombustionSolver, scene: &MapSdfScene) {
    populate_fuel_from_sdf_with_ecology(
        solver,
        scene,
        |_| cuii3d_common::planting::PlantEcology::Forest,
        |_| 50.0,
    );
}

/// Populates the combustion grid with fuel derived from SDF vegetation assets, considering ecology and humidity.
pub fn populate_fuel_from_sdf_with_ecology<E, H>(
    solver: &mut CombustionSolver,
    scene: &MapSdfScene,
    ecology_at_position: E,
    humidity_at_position: H,
) where
    E: Fn(Vec3) -> cuii3d_common::planting::PlantEcology,
    H: Fn(Vec3) -> f32,
{
    let cell_vol = solver.cell_size.powi(3);

    for prim in &scene.primitives {
        let center = Vec3::new(prim.center[0], prim.center[1], prim.center[2]);

        let radius = match prim.kind {
            cuii3d_common::sdf_types::SdfPrimitiveKind::Sphere { radius, .. } => radius,
            cuii3d_common::sdf_types::SdfPrimitiveKind::Cube { half_extents, .. } => half_extents[0].max(half_extents[1]).max(half_extents[2]),
            cuii3d_common::sdf_types::SdfPrimitiveKind::RoundCube { half_extents, .. } => half_extents[0].max(half_extents[1]).max(half_extents[2]),
            cuii3d_common::sdf_types::SdfPrimitiveKind::Capsule { radius, .. } => radius,
            cuii3d_common::sdf_types::SdfPrimitiveKind::Torus { radii, .. } => radii[0] + radii[1],
            cuii3d_common::sdf_types::SdfPrimitiveKind::Cylinder { radius, height, .. } => radius.max(height),
            cuii3d_common::sdf_types::SdfPrimitiveKind::Ellipsoid { radii, .. } => radii[0].max(radii[1]).max(radii[2]),
            cuii3d_common::sdf_types::SdfPrimitiveKind::Plane { .. } => 1.0,
        };

        let min_bound = center - Vec3::splat(radius);
        let max_bound = center + Vec3::splat(radius);

        let min_grid = (min_bound / solver.cell_size).floor().as_ivec3();
        let max_grid = (max_bound / solver.cell_size).ceil().as_ivec3();

        for x in min_grid.x.max(0) as usize..max_grid.x.max(0) as usize {
            if x >= solver.grid_size[0] {
                break;
            }
            for y in min_grid.y.max(0) as usize..max_grid.y.max(0) as usize {
                if y >= solver.grid_size[1] {
                    break;
                }
                for z in min_grid.z.max(0) as usize..max_grid.z.max(0) as usize {
                    if z >= solver.grid_size[2] {
                        break;
                    }

                    let cell_center = Vec3::new(
                        x as f32 * solver.cell_size + solver.cell_size * 0.5,
                        y as f32 * solver.cell_size + solver.cell_size * 0.5,
                        z as f32 * solver.cell_size + solver.cell_size * 0.5,
                    );

                        let dist = cuii3d_math::sdf::packed::eval_prim_cpu(prim, cell_center - center);
                    if dist <= 0.0 {
                        let idx = solver.get_index(x, y, z);
                        let cell = &mut solver.cells[idx];

                        let ecology = ecology_at_position(cell_center);
                        let humidity = humidity_at_position(cell_center);
                        let profile =
                             cuii3d_common::planting::EcologicalMoistureProfile::for_ecology(ecology);

                                let moisture = cuii3d_math::distributions::calculate_linear_interpolation(profile.min_moisture, profile.max_moisture, humidity);

                         let base_density = match prim.kind {
                             cuii3d_common::sdf_types::SdfPrimitiveKind::Sphere { .. } => 1.2,
                             cuii3d_common::sdf_types::SdfPrimitiveKind::Capsule { .. } => 0.8,
                             _ => 1.0,
                         };

                        let fuel_density = base_density * (1.0 - moisture * 0.5);
                        cell.fuel += fuel_density * cell_vol;

                        cell.fuel_class.moisture_content = moisture;
                        cell.fuel_class.ignition_temp = 500.0 - (moisture * 150.0);
                        cell.fuel_class.fuel_density = fuel_density;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ignite_area_attenuation() {
        let mut solver = CombustionSolver::new([20, 20, 20], 1.0);
        let center = Vec3::new(10.0, 10.0, 10.0);
        let radius = 5.0;
        let max_temp = 1000.0;
        solver.ignite_area(center, radius, max_temp);

        // Center should be max temp
        let temp_center = solver.get_temperature_at(center);
        assert_eq!(temp_center, max_temp);

        // Mid point (approx 2.5m away) should be lower than center
        let mid_pos = Vec3::new(12.5, 10.0, 10.0);
        let temp_mid = solver.get_temperature_at(mid_pos);
        assert!(temp_mid < temp_center);

        // Edge point (approx 5m away) should be lower than mid
        let edge_pos = Vec3::new(15.0, 10.0, 10.0);
        let temp_edge = solver.get_temperature_at(edge_pos);
        assert!(temp_edge < temp_mid);
        assert!((temp_edge - solver.ambient_temp).abs() < 100.0);
    }

    #[test]
    fn test_ignite_at() {
        let mut solver = CombustionSolver::new([10, 10, 10], 1.0);
        let pos = Vec3::new(5.0, 5.0, 5.0);
        solver.ignite_at(pos, 1000.0);

        assert_eq!(solver.get_temperature_at(pos), 1000.0);
        let idx = solver.get_index(5, 5, 5);
        assert_eq!(solver.cells[idx].fuel, 1.0);
    }

    #[test]
    fn test_ignite_area() {
        let mut solver = CombustionSolver::new([20, 20, 20], 1.0);
        let center = Vec3::new(10.0, 10.0, 10.0);
        solver.ignite_area(center, 2.0, 1000.0);

        assert_eq!(solver.get_temperature_at(center), 1000.0);
        // Check a point within radius
        assert!(solver.get_temperature_at(Vec3::new(11.0, 10.0, 10.0)) > 0.0);
        // Check a point outside radius
        assert_eq!(
            solver.get_temperature_at(Vec3::new(15.0, 10.0, 10.0)),
            293.15
        );
    }

    #[test]
    fn test_get_temperature_at() {
        let mut solver = CombustionSolver::new([10, 10, 10], 1.0);
        let pos = Vec3::new(5.0, 5.0, 5.0);
        let idx = solver.get_index(5, 5, 5);
        solver.cells[idx].temperature = 800.0;

        assert_eq!(solver.get_temperature_at(pos), 800.0);
        assert_eq!(
            solver.get_temperature_at(Vec3::new(100.0, 100.0, 100.0)),
            293.15
        );
    }

    #[test]
    fn test_combustion_consumption() {
        let mut solver = CombustionSolver::new([1, 1, 1], 1.0);
        solver.cells[0] = CombustionState {
            fuel: 1.0,
            oxygen: 1.0,
            temperature: 1000.0,
            ..Default::default()
        };

        let initial_fuel = solver.cells[0].fuel;
        let initial_oxygen = solver.cells[0].oxygen;
        let initial_temp = solver.cells[0].temperature;

        solver.step(0.1, None);

        assert!(
            solver.cells[0].fuel < initial_fuel,
            "Fuel should be consumed"
        );
        assert!(
            solver.cells[0].oxygen < initial_oxygen,
            "Oxygen should be consumed"
        );
        assert!(
            solver.cells[0].temperature > initial_temp,
            "Temperature should rise"
        );
    }

    #[test]
    fn test_complete_combustion_no_soot() {
        let mut solver = CombustionSolver::new([1, 1, 1], 1.0);
        solver.stoichiometric_ratio = 1.0;
        solver.cells[0] = CombustionState {
            fuel: 0.1,
            oxygen: 1.0, // Excess oxygen
            temperature: 1000.0,
            ..Default::default()
        };

        solver.step(0.1, None);

        assert_eq!(
            solver.cells[0].soot, 0.0,
            "Complete combustion should not produce soot"
        );
        assert!(solver.cells[0].co2 > 0.0, "Should produce CO2");
    }

    #[test]
    fn test_weather_precipitation_suppresses_temperature() {
        let mut solver = CombustionSolver::new([1, 1, 1], 1.0);
        solver.cells[0] = CombustionState {
            temperature: 1000.0,
            ..Default::default()
        };

        let weather = WeatherFactors {
            precipitation: 1.0, // Heavy rain
            humidity: 50.0,
            wind: Vec3::ZERO,
        };

        let initial_temp = solver.cells[0].temperature;
        solver.step(0.1, Some(&weather));

        assert!(solver.cells[0].temperature < initial_temp);
    }

    #[test]
    fn test_weather_humidity_increases_ignition_temp() {
        let mut solver = CombustionSolver::new([1, 1, 1], 1.0);
        solver.cells[0].fuel_class.ignition_temp = 500.0;

        let weather = WeatherFactors {
            precipitation: 0.0,
            humidity: 100.0, // Max humidity
            wind: Vec3::ZERO,
        };

        solver.step(0.1, Some(&weather));
        assert!(solver.cells[0].fuel_class.ignition_temp > 500.0);
    }

    #[test]
    fn test_drying_phase_reduces_moisture() {
        let mut solver = CombustionSolver::new([1, 1, 1], 1.0);
        solver.cells[0] = CombustionState {
            temperature: 500.0, // Above boiling
            fuel_class: FuelClass {
                moisture_content: 0.5,
                ..FuelClass::default()
            },
            ..Default::default()
        };

        let initial_moisture = solver.cells[0].fuel_class.moisture_content;
        let initial_temp = solver.cells[0].temperature;

        solver.step(0.1, None);

        assert!(
            solver.cells[0].fuel_class.moisture_content < initial_moisture,
            "Moisture should decrease during drying phase"
        );
        assert!(
            solver.cells[0].temperature < initial_temp,
            "Temperature should decrease due to evaporation cost"
        );
    }

    #[test]
    fn test_incomplete_combustion_produces_soot() {
        let mut solver = CombustionSolver::new([1, 1, 1], 1.0);
        solver.stoichiometric_ratio = 1.0;
        solver.soot_production_rate = 0.1;
        solver.reaction_rate = 100.0; // Increase rate to make oxygen limiting
        solver.cells[0] = CombustionState {
            fuel: 1.0,
            oxygen: 0.1, // Limiting oxygen
            temperature: 1000.0,
            ..Default::default()
        };

        solver.step(0.1, None);

        assert!(
            solver.cells[0].soot > 0.0,
            "Incomplete combustion should produce soot"
        );
    }

    #[test]
    fn test_combustion_stops_when_fuel_empty() {
        let mut solver = CombustionSolver::new([1, 1, 1], 1.0);
        solver.cells[0] = CombustionState {
            fuel: 0.0,
            oxygen: 1.0,
            temperature: 1000.0,
            ..Default::default()
        };

        let initial_temp = solver.cells[0].temperature;
        solver.step(0.1, None);

        assert_eq!(solver.cells[0].fuel, 0.0);
        assert!(
            solver.cells[0].temperature <= initial_temp,
            "Temperature should not rise without fuel"
        );
    }

    #[test]
    fn test_combustion_stops_when_oxygen_empty() {
        let mut solver = CombustionSolver::new([1, 1, 1], 1.0);
        solver.cells[0] = CombustionState {
            fuel: 1.0,
            oxygen: 0.0,
            temperature: 1000.0,
            ..Default::default()
        };

        let initial_temp = solver.cells[0].temperature;
        solver.step(0.1, None);

        assert_eq!(solver.cells[0].oxygen, 0.0);
        assert!(
            solver.cells[0].temperature <= initial_temp,
            "Temperature should not rise without oxygen"
        );
    }

    #[test]
    fn test_heat_release_complete_vs_incomplete() {
        let mut solver_complete = CombustionSolver::new([1, 1, 1], 1.0);
        solver_complete.reaction_rate = 1000.0; // High rate to ensure fuel/oxygen limitation
        solver_complete.cells[0] = CombustionState {
            fuel: 0.1,
            oxygen: 1.0, // Plenty of oxygen, actual_fuel_burned = 0.1, complete_burn = 0.1
            temperature: 1000.0,
            ..Default::default()
        };

        let mut solver_incomplete = CombustionSolver::new([1, 1, 1], 1.0);
        solver_incomplete.reaction_rate = 1000.0; // High rate to ensure fuel/oxygen limitation
        solver_incomplete.soot_production_rate = 0.5; // High soot production
        solver_incomplete.cells[0] = CombustionState {
            fuel: 0.2,
            oxygen: 0.1, // Limited oxygen, actual_fuel_burned = 0.1, complete_burn = 0.1 - soot
            temperature: 1000.0,
            ..Default::default()
        };

        let initial_temp = 1000.0;
        solver_complete.step(0.1, None);
        solver_incomplete.step(0.1, None);

        let temp_complete = solver_complete.cells[0].temperature - initial_temp;
        let temp_incomplete = solver_incomplete.cells[0].temperature - initial_temp;

        assert!(
            temp_complete > temp_incomplete,
            "Complete combustion should release more heat than incomplete combustion for the same amount of total fuel burned. Complete: {}, Incomplete: {}",
            temp_complete,
            temp_incomplete
        );
    }

    #[test]
    fn test_radiative_spread_ignition() {
        let mut solver = CombustionSolver::new([20, 20, 20], 1.0);
        let mut scene = cuii3d_common::sdf_types::MapSdfScene::new();

        // Place two spheres: one at (5, 5, 5) and one at (15, 5, 5)
        scene.push_world(cuii3d_common::sdf_types::SdfPrimitiveDef::sphere(
            Vec3::new(5.0, 5.0, 5.0),
            1.0,
            Vec3::ZERO,
        ));
        scene.push_world(cuii3d_common::sdf_types::SdfPrimitiveDef::sphere(
            Vec3::new(15.0, 5.0, 5.0),
            1.0,
            Vec3::ZERO,
        ));

        solver.set_scene_spatial(&scene);
        populate_fuel_from_sdf(&mut solver, &scene);

        // Ignite the first sphere with very high temperature
        let idx1 = solver.get_index(5, 5, 5);
        solver.cells[idx1].temperature = 5000.0;
        solver.cells[idx1].fuel = 100.0;
        solver.cells[idx1].oxygen = 100.0;

        // Ensure second sphere is not ignited
        let idx2 = solver.get_index(15, 5, 5);
        let initial_temp2 = solver.cells[idx2].temperature;

        // Step the simulation for a while.
        // Radiative transfer is slow, so we might need a large dt or many steps.
        // For the test, we can increase absorption_coeff or use a very high temperature.
        for _ in 0..100 {
            solver.step(0.1, None);
        }

        log::info!(
            "Final temp of second sphere: {}",
            solver.cells[idx2].temperature
        );
        assert!(
            solver.cells[idx2].temperature > initial_temp2,
            "Second sphere should have received heat via radiative spread. Temp: {}",
            solver.cells[idx2].temperature
        );
    }
}
// Rust guideline compliant 2026-02-21
