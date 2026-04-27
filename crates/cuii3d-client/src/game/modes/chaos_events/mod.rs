//! Chaos events module for FreeForAll CHAOS mode.
//!
//! Provides random events inspired by MMORPG chaos:
//! - Corrupted Blood, Chicken Stampede, Raid Wipe
//! - Insect Storm, Patch Day, Loot Pinata

pub mod impls;

use dyn_clone::DynClone;
use glam::Vec3;
use rand;
use rand::seq::SliceRandom;
use std::any::Any;

// Core traits and types
pub trait ChaosEvent: Send + Sync + DynClone {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn duration(&self) -> f32;
    fn icon(&self) -> &'static str;
    fn on_start(&mut self, ctx: &mut ChaosContext);
    fn tick(&mut self, ctx: &mut ChaosContext, dt: f32);
    fn on_end(&mut self, ctx: &mut ChaosContext);
}

dyn_clone::clone_trait_object!(ChaosEvent);

pub trait AsAny: Any {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Any> AsAny for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChaosPhase {
    Normal,
    EventStart,
    EventPeak,
    EventFade,
    Countdown,
}

impl ChaosPhase {
    pub fn from_time(seconds: f32) -> Self {
        match seconds as u32 {
            0..=300 => ChaosPhase::Normal,
            301..=600 => ChaosPhase::EventStart,
            601..=1200 => ChaosPhase::EventPeak,
            1201..=1500 => ChaosPhase::EventFade,
            _ => ChaosPhase::Countdown,
        }
    }
}

pub struct ChaosContext {
    pub phase: ChaosPhase,
    pub cycle_time: f32,
    pub map_center: Vec3,
    pub player_positions: Vec<(u64, Vec3)>,
    pub messages: Vec<String>,
}

impl ChaosContext {
    pub fn new(map_center: Vec3) -> Self {
        Self {
            phase: ChaosPhase::Normal,
            cycle_time: 0.0,
            map_center,
            player_positions: Vec::new(),
            messages: Vec::new(),
        }
    }

    /// Queue a message to display to all players.
    pub fn add_message(&mut self, msg: &str) {
        self.messages.push(msg.to_string());
        // Keep ring buffer small
        if self.messages.len() > 64 {
            self.messages.remove(0);
        }
    }

    /// Return a random world position within `radius` metres of the map centre.
    pub fn random_map_position(&self, radius: f32) -> Vec3 {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let angle: f32 = rng.gen::<f32>() * std::f32::consts::TAU;
        let dist: f32 = rng.gen::<f32>() * radius;
        Vec3::new(
            self.map_center.x + angle.cos() * dist,
            self.map_center.y,
            self.map_center.z + angle.sin() * dist,
        )
    }

    /// Return a reference to current player positions.
    pub fn player_positions(&self) -> &[(u64, Vec3)] {
        &self.player_positions
    }
}

pub struct ChaosEventManager {
    context: ChaosContext,
    active_event: Option<Box<dyn ChaosEvent>>,
    event_timer: f32,
    cycle_time: f32,
}

impl ChaosEventManager {
    pub fn new(map_center: Vec3) -> Self {
        Self {
            context: ChaosContext::new(map_center),
            active_event: None,
            event_timer: 0.0,
            cycle_time: 0.0,
        }
    }

    pub fn phase(&self) -> ChaosPhase {
        ChaosPhase::from_time(self.cycle_time)
    }

    /// Drain queued HUD messages and return them.
    pub fn get_messages(&mut self) -> Vec<String> {
        std::mem::take(&mut self.context.messages)
    }

    /// Name of the active event, if any.
    pub fn current_event_name(&self) -> Option<&'static str> {
        self.active_event.as_ref().map(|e| e.name())
    }

    /// Seconds until the current event ends, or 0.0 if none active.
    pub fn time_until_next_event(&self) -> f32 {
        self.event_timer.max(0.0)
    }

    pub fn start_event(&mut self, mut event: Box<dyn ChaosEvent>) {
        self.event_timer = event.duration();
        event.on_start(&mut self.context);
        self.active_event = Some(event);
    }

    pub fn end_event(&mut self) {
        if let Some(mut event) = self.active_event.take() {
            event.on_end(&mut self.context);
        }
        self.event_timer = 0.0;
    }

    /// Tick all active events and update player positions.
    pub fn update(&mut self, player_positions: Vec<(u64, Vec3)>, dt: f32) {
        self.context.player_positions = player_positions;

        self.cycle_time += dt;
        if self.cycle_time >= 1800.0 {
            self.cycle_time -= 1800.0;
        }

        // Milestone triggers
        let ct = self.cycle_time;
        if ct >= 300.0 && ct < 300.0 + dt {
            self.context.add_message("📈 Spawn rates doubled!");
        }
        if ct >= 420.0 && ct < 420.0 + dt {
            self.trigger_random_event();
        }
        if ct >= 1200.0 && ct < 1200.0 + dt {
            self.start_event(Box::new(LootPinataEvent::new()));
        }
        if ct >= 1500.0 && ct < 1500.0 + dt {
            self.context
                .add_message("📦 PATCH DAY WARNING: Systems unstable!");
        }
        if ct >= 1680.0 && ct < 1680.0 + dt {
            self.start_event(Box::new(RaidWipeEvent::new()));
        }

        // Tick active event
        if let Some(event) = &mut self.active_event {
            event.tick(&mut self.context, dt);
            self.event_timer -= dt;
            if self.event_timer <= 0.0 {
                self.end_event();
            }
        }
    }

    fn trigger_random_event(&mut self) {
        use crate::game::modes::chaos_events::impls::*;
        let events: Vec<Box<dyn ChaosEvent>> = vec![
            Box::new(CorruptedBloodEvent::new()),
            Box::new(ChickenStampedeEvent::new()),
            Box::new(InsectStormEvent::new()),
            Box::new(PatchDayEvent::new()),
        ];
        if let Some(event) = events.choose(&mut rand::thread_rng()) {
            self.start_event((*event).clone());
        }
    }
}

// Re-exports
pub use impls::{
    ChickenStampedeEvent, CorruptedBloodEvent, InsectStormEvent, LootPinataEvent, PatchDayEvent,
    RaidWipeEvent,
};
