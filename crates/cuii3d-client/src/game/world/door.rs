//! Door system - state machine for openable/closable doors.

use crate::game::weapons::{Collidable, HitLocation};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DoorState {
    Closed,
    Opening,
    Open,
    Closing,
    Locked,
    Broken,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DoorKind {
    Standard,
    Keycard,
    Timed,
    Pressure,
    Breakable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeycardType {
    Blue,
    Red,
    Yellow,
    Master,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Door {
    pub entity_id: u64,
    pub state: DoorState,
    pub kind: DoorKind,
    pub position: Vec3,
    pub current_angle: f32,
    pub open_angle: f32,
    pub hinge_position: Vec3,
    pub facing: Vec3,
    pub require_keycard: Option<KeycardType>,
    pub linked_doors: Vec<u64>,
    pub auto_close_time: f32,
    #[serde(skip)]
    pub auto_close_at: Option<Instant>,
    pub time_to_open: f32,
    pub time_to_close: f32,
    pub health: Option<f32>,
    pub max_health: Option<f32>,
}

impl Door {
    pub fn new(
        entity_id: u64,
        position: Vec3,
        hinge_position: Vec3,
        facing: Vec3,
        open_angle: f32,
    ) -> Self {
        Self {
            entity_id,
            state: DoorState::Closed,
            kind: DoorKind::Standard,
            position,
            current_angle: 0.0,
            open_angle,
            hinge_position,
            facing,
            require_keycard: None,
            linked_doors: Vec::new(),
            auto_close_time: 5.0,
            auto_close_at: None,
            time_to_open: 0.5,
            time_to_close: 0.5,
            health: None,
            max_health: None,
        }
    }

    pub fn with_keycard(mut self, keycard: KeycardType) -> Self {
        self.require_keycard = Some(keycard);
        self.kind = DoorKind::Keycard;
        self
    }

    pub fn with_auto_close(mut self, seconds: f32) -> Self {
        self.auto_close_time = seconds;
        self
    }

    pub fn with_health(mut self, health: f32) -> Self {
        self.health = Some(health);
        self.max_health = Some(health);
        self.kind = DoorKind::Breakable;
        self
    }

    pub fn with_linked(mut self, door_ids: Vec<u64>) -> Self {
        self.linked_doors = door_ids;
        self
    }

    pub fn link_door(&mut self, door_id: u64) {
        if !self.linked_doors.contains(&door_id) {
            self.linked_doors.push(door_id);
        }
    }

    pub fn is_open(&self) -> bool {
        matches!(self.state, DoorState::Open | DoorState::Opening)
    }

    pub fn is_closed(&self) -> bool {
        matches!(self.state, DoorState::Closed | DoorState::Locked)
    }

    pub fn can_open(&self) -> bool {
        match self.state {
            DoorState::Closed | DoorState::Closing => true,
            DoorState::Opening | DoorState::Open => false,
            DoorState::Locked | DoorState::Broken => false,
        }
    }

    pub fn try_open(&mut self) -> bool {
        if !self.can_open() {
            return false;
        }

        if matches!(self.state, DoorState::Locked) {
            return false;
        }

        self.state = DoorState::Opening;
        self.auto_close_at = Some(Instant::now() + Duration::from_secs_f32(self.auto_close_time));
        true
    }

    pub fn try_close(&mut self) -> bool {
        if !matches!(self.state, DoorState::Open | DoorState::Closing) {
            return false;
        }

        self.state = DoorState::Closing;
        true
    }

    pub fn lock(&mut self) {
        if self.is_open() {
            self.try_close();
        }
        self.state = DoorState::Locked;
    }

    pub fn unlock(&mut self) {
        if matches!(self.state, DoorState::Locked) {
            self.state = DoorState::Closed;
        }
    }

    pub fn try_unlock_with_keycard(&self, keycard: KeycardType) -> bool {
        match &self.require_keycard {
            Some(required) => match (required, keycard) {
                (KeycardType::Master, _) => true,
                (_, k) if *required == k => true,
                _ => false,
            },
            None => true,
        }
    }

    pub fn take_damage(&mut self, damage: f32) -> bool {
        if self.kind != DoorKind::Breakable {
            return false;
        }

        if let Some(health) = &mut self.health {
            *health -= damage;

            if *health <= 0.0 {
                self.state = DoorState::Broken;
                return true;
            }
        }

        false
    }

    pub fn repair(&mut self, amount: f32) {
        if self.kind != DoorKind::Breakable {
            return;
        }

        if let (Some(health), Some(max)) = (&mut self.health, &mut self.max_health) {
            *health = (*health + amount).min(*max);

            if matches!(self.state, DoorState::Broken) && *health > *max * 0.5 {
                self.state = DoorState::Closed;
            }
        }
    }

    pub fn update(&mut self, dt: f32) {
        match self.state {
            DoorState::Opening => {
                let progress = dt / self.time_to_open;
                self.current_angle += progress * self.open_angle;

                if self.current_angle >= self.open_angle {
                    self.current_angle = self.open_angle;
                    self.state = DoorState::Open;
                }
            }
            DoorState::Closing => {
                let progress = dt / self.time_to_close;
                self.current_angle -= progress * self.open_angle;

                if self.current_angle <= 0.0 {
                    self.current_angle = 0.0;
                    self.state = DoorState::Closed;
                }
            }
            DoorState::Open => {
                if self.auto_close_time > 0.0 {
                    if let Some(at) = self.auto_close_at {
                        if Instant::now() >= at {
                            self.try_close();
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn get_collision_box(&self) -> (Vec3, Vec3) {
        let half_width = 1.0;
        let height = 2.5;

        let angle_rad = self.current_angle.to_radians();
        let _rotated_facing = Vec3::new(
            self.facing.x * angle_rad.cos() - self.facing.z * angle_rad.sin(),
            0.0,
            self.facing.x * angle_rad.sin() + self.facing.z * angle_rad.cos(),
        );

        let min = self.position - Vec3::new(half_width, 0.0, half_width);
        let max = self.position + Vec3::new(half_width, height, half_width);

        (min, max)
    }
}

impl Collidable for Door {
    fn take_damage(&mut self, damage: f32, location: HitLocation) -> bool {
        let multiplier = match location {
            HitLocation::Head => 2.5,
            HitLocation::Body => 1.0,
            HitLocation::Legs => 0.75,
        };
        self.take_damage(damage * multiplier)
    }

    fn get_height(&self) -> f32 {
        2.5
    }

    fn get_position(&self) -> Vec3 {
        self.position
    }
}

pub struct DoorManager {
    doors: Vec<Door>,
    next_id: u64,
}

impl Default for DoorManager {
    fn default() -> Self {
        Self::new()
    }
}

impl DoorManager {
    pub fn new() -> Self {
        Self {
            doors: Vec::new(),
            next_id: 0,
        }
    }

    pub fn spawn(
        &mut self,
        position: Vec3,
        hinge_position: Vec3,
        facing: Vec3,
        open_angle: f32,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let door = Door::new(id, position, hinge_position, facing, open_angle);
        self.doors.push(door);
        id
    }

    pub fn spawn_keycard_door(
        &mut self,
        position: Vec3,
        hinge_position: Vec3,
        facing: Vec3,
        open_angle: f32,
        keycard: KeycardType,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let door =
            Door::new(id, position, hinge_position, facing, open_angle).with_keycard(keycard);
        self.doors.push(door);
        id
    }

    pub fn get(&self, entity_id: u64) -> Option<&Door> {
        self.doors.iter().find(|d| d.entity_id == entity_id)
    }

    pub fn get_mut(&mut self, entity_id: u64) -> Option<&mut Door> {
        self.doors.iter_mut().find(|d| d.entity_id == entity_id)
    }

    pub fn try_open(&mut self, entity_id: u64) -> bool {
        let mut linked_ids = Vec::new();
        let mut result = false;
        if let Some(door) = self.doors.iter_mut().find(|d| d.entity_id == entity_id) {
            result = door.try_open();
            if result {
                linked_ids = door.linked_doors.clone();
            }
        }

        if result {
            for linked_id in linked_ids {
                if let Some(linked) = self.doors.iter_mut().find(|d| d.entity_id == linked_id) {
                    linked.try_open();
                }
            }
        }
        result
    }

    pub fn try_close(&mut self, entity_id: u64) -> bool {
        if let Some(door) = self.doors.iter_mut().find(|d| d.entity_id == entity_id) {
            door.try_close()
        } else {
            false
        }
    }

    pub fn unlock_with_keycard(&mut self, entity_id: u64, keycard: KeycardType) -> bool {
        if let Some(door) = self.doors.iter_mut().find(|d| d.entity_id == entity_id) {
            if door.try_unlock_with_keycard(keycard) {
                door.unlock();
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn lock(&mut self, entity_id: u64) -> bool {
        if let Some(door) = self.doors.iter_mut().find(|d| d.entity_id == entity_id) {
            door.lock();
            true
        } else {
            false
        }
    }

    pub fn damage(&mut self, entity_id: u64, damage: f32) -> bool {
        if let Some(door) = self.doors.iter_mut().find(|d| d.entity_id == entity_id) {
            door.take_damage(damage)
        } else {
            false
        }
    }

    pub fn update(&mut self, dt: f32) {
        for door in &mut self.doors {
            door.update(dt);
        }
    }

    pub fn get_all(&self) -> &[Door] {
        &self.doors
    }

    pub fn get_open_doors(&self) -> Vec<&Door> {
        self.doors.iter().filter(|d| d.is_open()).collect()
    }

    pub fn is_blocking(&self, position: Vec3, radius: f32) -> bool {
        self.doors
            .iter()
            .any(|d| !d.is_open() && d.position.distance(position) <= radius)
    }

    pub fn clear(&mut self) {
        self.doors.clear();
    }
}
