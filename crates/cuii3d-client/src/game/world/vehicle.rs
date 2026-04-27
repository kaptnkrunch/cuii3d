//! Vehicle system - enter/exit, movement, and combat.

use crate::game::weapons::{Collidable, HitLocation};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VehicleType {
    Hoverbike,
    ArmoredCar,
    TransportTruck,
    HoverAPC,
    ScoutDrone,
}

impl VehicleType {
    pub fn max_health(&self) -> f32 {
        match self {
            VehicleType::Hoverbike => 100.0,
            VehicleType::ArmoredCar => 300.0,
            VehicleType::TransportTruck => 400.0,
            VehicleType::HoverAPC => 350.0,
            VehicleType::ScoutDrone => 50.0,
        }
    }

    pub fn speed(&self) -> f32 {
        match self {
            VehicleType::Hoverbike => 30.0,
            VehicleType::ArmoredCar => 18.0,
            VehicleType::TransportTruck => 12.0,
            VehicleType::HoverAPC => 15.0,
            VehicleType::ScoutDrone => 25.0,
        }
    }

    pub fn acceleration(&self) -> f32 {
        match self {
            VehicleType::Hoverbike => 25.0,
            VehicleType::ArmoredCar => 10.0,
            VehicleType::TransportTruck => 5.0,
            VehicleType::HoverAPC => 8.0,
            VehicleType::ScoutDrone => 20.0,
        }
    }

    pub fn handling(&self) -> f32 {
        match self {
            VehicleType::Hoverbike => 0.9,
            VehicleType::ArmoredCar => 0.6,
            VehicleType::TransportTruck => 0.4,
            VehicleType::HoverAPC => 0.5,
            VehicleType::ScoutDrone => 1.0,
        }
    }

    pub fn max_passengers(&self) -> u8 {
        match self {
            VehicleType::Hoverbike => 1,
            VehicleType::ArmoredCar => 3,
            VehicleType::TransportTruck => 8,
            VehicleType::HoverAPC => 5,
            VehicleType::ScoutDrone => 0,
        }
    }

    pub fn ram_damage(&self) -> f32 {
        match self {
            VehicleType::Hoverbike => 30.0,
            VehicleType::ArmoredCar => 80.0,
            VehicleType::TransportTruck => 120.0,
            VehicleType::HoverAPC => 100.0,
            VehicleType::ScoutDrone => 20.0,
        }
    }

    pub fn collision_damage_multiplier(&self) -> f32 {
        match self {
            VehicleType::Hoverbike => 1.5,
            VehicleType::ArmoredCar => 0.8,
            VehicleType::TransportTruck => 0.5,
            VehicleType::HoverAPC => 0.6,
            VehicleType::ScoutDrone => 2.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VehicleSeat {
    Driver,
    Passenger(u8),
    Gunner,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vehicle {
    pub entity_id: u64,
    pub vehicle_type: VehicleType,
    pub position: Vec3,
    pub rotation: Quat,
    pub velocity: Vec3,
    pub angular_velocity: Vec3,
    pub health: f32,
    pub driver: Option<u64>,
    pub passengers: Vec<u64>,
    pub turret_angle: Option<f32>,
    pub is_damaged: bool,
    pub is_destroyed: bool,
    pub spawn_point: Vec3,
    pub respawn_time: f32,
    #[serde(skip)]
    pub respawn_at: Option<std::time::Instant>,
    pub requires_flag: Option<u8>,
}

impl Vehicle {
    pub fn new(entity_id: u64, vehicle_type: VehicleType, position: Vec3, rotation: Quat) -> Self {
        Self {
            entity_id,
            vehicle_type,
            position,
            rotation,
            velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            health: vehicle_type.max_health(),
            driver: None,
            passengers: Vec::new(),
            turret_angle: None,
            is_damaged: false,
            is_destroyed: false,
            spawn_point: position,
            respawn_time: 60.0,
            respawn_at: None,
            requires_flag: None,
        }
    }

    pub fn with_flag_requirement(mut self, flag_team: u8) -> Self {
        self.requires_flag = Some(flag_team);
        self
    }

    pub fn max_passengers(&self) -> u8 {
        self.vehicle_type.max_passengers()
    }

    pub fn total_occupants(&self) -> usize {
        let driver = if self.driver.is_some() { 1 } else { 0 };
        driver + self.passengers.len()
    }

    pub fn is_full(&self) -> bool {
        self.driver.is_some() && self.passengers.len() >= self.max_passengers() as usize
    }

    pub fn has_driver(&self) -> bool {
        self.driver.is_some()
    }

    pub fn enter(&mut self, entity_id: u64, seat: VehicleSeat) -> bool {
        if self.is_destroyed {
            return false;
        }

        match seat {
            VehicleSeat::Driver => {
                if self.driver.is_none() {
                    self.driver = Some(entity_id);
                    true
                } else {
                    false
                }
            }
            VehicleSeat::Passenger(idx) => {
                if self.passengers.len() < self.max_passengers() as usize {
                    if self.passengers.len() <= idx as usize {
                        self.passengers.resize(idx as usize + 1, 0);
                    }
                    self.passengers[idx as usize] = entity_id;
                    true
                } else {
                    false
                }
            }
            VehicleSeat::Gunner => {
                if self.vehicle_type == VehicleType::HoverAPC && self.passengers.len() < 1 {
                    self.passengers.push(entity_id);
                    true
                } else {
                    false
                }
            }
        }
    }

    pub fn exit(&mut self, entity_id: u64) -> bool {
        if self.driver == Some(entity_id) {
            self.driver = None;
            true
        } else if let Some(pos) = self.passengers.iter().position(|&e| e == entity_id) {
            self.passengers.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn exit_all(&mut self) -> Vec<u64> {
        let mut exited = Vec::new();

        if let Some(driver) = self.driver.take() {
            exited.push(driver);
        }

        for passenger in self.passengers.drain(..) {
            exited.push(passenger);
        }

        exited
    }

    pub fn take_damage(&mut self, damage: f32) -> bool {
        if self.is_destroyed {
            return false;
        }

        self.health -= damage;

        if !self.is_damaged && self.health < self.vehicle_type.max_health() * 0.5 {
            self.is_damaged = true;
        }

        if self.health <= 0.0 {
            self.health = 0.0;
            self.is_destroyed = true;
            self.respawn_at = Some(std::time::Instant::now() + std::time::Duration::from_secs_f32(self.respawn_time));
            self.exit_all();
            true
        } else {
            false
        }
    }

    pub fn repair(&mut self, amount: f32) {
        if self.is_destroyed {
            return;
        }

        self.health = (self.health + amount).min(self.vehicle_type.max_health());

        if self.is_damaged && self.health >= self.vehicle_type.max_health() * 0.7 {
            self.is_damaged = false;
        }
    }

    pub fn update(&mut self, _dt: f32) {
        if self.is_destroyed {
            if let Some(at) = self.respawn_at {
                if std::time::Instant::now() >= at {
                    self.respawn();
                }
            }
        }
    }

    pub fn respawn(&mut self) {
        self.position = self.spawn_point;
        self.rotation = Quat::default();
        self.velocity = Vec3::ZERO;
        self.angular_velocity = Vec3::ZERO;
        self.health = self.vehicle_type.max_health();
        self.is_damaged = false;
        self.is_destroyed = false;
        self.driver = None;
        self.passengers.clear();
    }

    pub fn health_percent(&self) -> f32 {
        self.health / self.vehicle_type.max_health()
    }
}

impl Collidable for Vehicle {
    fn take_damage(&mut self, damage: f32, location: HitLocation) -> bool {
        let multiplier = match location {
            HitLocation::Head => 2.5,
            HitLocation::Body => 1.0,
            HitLocation::Legs => 0.75,
        };
        self.take_damage(damage * multiplier)
    }

    fn get_height(&self) -> f32 {
        2.0
    }

    fn get_position(&self) -> Vec3 {
        self.position
    }
}

pub struct VehicleManager {
    vehicles: Vec<Vehicle>,
    spawn_points: Vec<VehicleSpawnPoint>,
    next_id: u64,
}

impl Default for VehicleManager {
    fn default() -> Self {
        Self::new()
    }
}

impl VehicleManager {
    pub fn new() -> Self {
        Self {
            vehicles: Vec::new(),
            spawn_points: Vec::new(),
            next_id: 0,
        }
    }

    pub fn spawn(&mut self, vehicle_type: VehicleType, position: Vec3, rotation: Quat) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let vehicle = Vehicle::new(id, vehicle_type, position, rotation);
        self.vehicles.push(vehicle);
        id
    }

    pub fn register_spawn_point(&mut self, spawn: VehicleSpawnPoint) {
        self.spawn_points.push(spawn);
    }

    pub fn get(&self, entity_id: u64) -> Option<&Vehicle> {
        self.vehicles.iter().find(|v| v.entity_id == entity_id)
    }

    pub fn get_mut(&mut self, entity_id: u64) -> Option<&mut Vehicle> {
        self.vehicles.iter_mut().find(|v| v.entity_id == entity_id)
    }

    pub fn enter(&mut self, vehicle_id: u64, entity_id: u64, seat: VehicleSeat) -> bool {
        if let Some(vehicle) = self.vehicles.iter_mut().find(|v| v.entity_id == vehicle_id) {
            vehicle.enter(entity_id, seat)
        } else {
            false
        }
    }

    pub fn exit(&mut self, vehicle_id: u64, entity_id: u64) -> bool {
        if let Some(vehicle) = self.vehicles.iter_mut().find(|v| v.entity_id == vehicle_id) {
            vehicle.exit(entity_id)
        } else {
            false
        }
    }

    pub fn try_enter_nearest(&mut self, entity_id: u64, position: Vec3, range: f32) -> Option<u64> {
        let nearest = self
            .vehicles
            .iter()
            .filter(|v| !v.is_destroyed && !v.is_full())
            .min_by(|a, b| {
                a.position
                    .distance(position)
                    .partial_cmp(&b.position.distance(position))
                    .unwrap()
            })
            .map(|v| (v.entity_id, v.position.distance(position)));

        if let Some((vehicle_id, dist)) = nearest {
            if dist <= range {
                if let Some(vehicle) = self.get_mut(vehicle_id) {
                    let seat = if vehicle.driver.is_none() {
                        VehicleSeat::Driver
                    } else {
                        VehicleSeat::Passenger(0)
                    };

                    if vehicle.enter(entity_id, seat) {
                        return Some(vehicle_id);
                    }
                }
            }
        }

        None
    }

    pub fn damage(&mut self, vehicle_id: u64, damage: f32) -> bool {
        if let Some(vehicle) = self.vehicles.iter_mut().find(|v| v.entity_id == vehicle_id) {
            vehicle.take_damage(damage)
        } else {
            false
        }
    }

    pub fn update(&mut self, dt: f32) {
        for vehicle in &mut self.vehicles {
            vehicle.update(dt);
        }
    }

    pub fn get_all(&self) -> &[Vehicle] {
        &self.vehicles
    }

    pub fn get_active(&self) -> Vec<&Vehicle> {
        self.vehicles.iter().filter(|v| !v.is_destroyed).collect()
    }

    pub fn get_at_position(&self, position: Vec3, range: f32) -> Vec<&Vehicle> {
        self.vehicles
            .iter()
            .filter(|v| !v.is_destroyed && v.position.distance(position) <= range)
            .collect()
    }

    pub fn clear(&mut self) {
        self.vehicles.clear();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleSpawnPoint {
    pub position: Vec3,
    pub rotation: Quat,
    pub vehicle_type: VehicleType,
    pub respawn_time: f32,
}

impl VehicleSpawnPoint {
    pub fn new(position: Vec3, rotation: Quat, vehicle_type: VehicleType) -> Self {
        Self {
            position,
            rotation,
            vehicle_type,
            respawn_time: 60.0,
        }
    }
}
