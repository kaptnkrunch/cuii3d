//! Input module - bridges winit events to ECS

pub mod movement;

use cuii3d_world::Entity;
use cuii3d_world::World;
use winit::event::{ElementState, MouseButton};
use winit::keyboard::{KeyCode, PhysicalKey};

pub use movement::*;

/// Input state for keyboard and mouse
#[derive(Default)]
pub struct InputState {
    pub pressed_keys: std::collections::HashSet<PhysicalKey>,
    pub mouse_position: (f32, f32),
    pub mouse_delta: (f32, f32),
    pub mouse_buttons: std::collections::HashSet<MouseButton>,
    pub scroll_delta: f32,
    pub touch_count: usize,
}

impl InputState {
    pub fn is_key_pressed(&self, key: PhysicalKey) -> bool {
        self.pressed_keys.contains(&key)
    }

    pub fn is_w_pressed(&self) -> bool {
        self.is_key_pressed(PhysicalKey::Code(KeyCode::KeyW))
    }

    pub fn is_a_pressed(&self) -> bool {
        self.is_key_pressed(PhysicalKey::Code(KeyCode::KeyA))
    }

    pub fn is_s_pressed(&self) -> bool {
        self.is_key_pressed(PhysicalKey::Code(KeyCode::KeyS))
    }

    pub fn is_d_pressed(&self) -> bool {
        self.is_key_pressed(PhysicalKey::Code(KeyCode::KeyD))
    }

    pub fn is_shift_pressed(&self) -> bool {
        self.is_key_pressed(PhysicalKey::Code(KeyCode::ShiftLeft))
            || self.is_key_pressed(PhysicalKey::Code(KeyCode::ShiftRight))
    }

    pub fn is_space_pressed(&self) -> bool {
        self.is_key_pressed(PhysicalKey::Code(KeyCode::Space))
    }

    pub fn is_escape_pressed(&self) -> bool {
        self.is_key_pressed(PhysicalKey::Code(KeyCode::Escape))
    }

    pub fn is_left_mouse_pressed(&self) -> bool {
        self.mouse_buttons.contains(&MouseButton::Left)
    }

    pub fn is_right_mouse_pressed(&self) -> bool {
        self.mouse_buttons.contains(&MouseButton::Right)
    }
}

/// Input component for entities
#[derive(Debug, Clone)]
pub struct InputComponent {
    pub move_forward: bool,
    pub move_backward: bool,
    pub move_left: bool,
    pub move_right: bool,
    pub jump: bool,
    pub sprint: bool,
    pub fire: bool,
    pub aim: bool,
}

impl Default for InputComponent {
    fn default() -> Self {
        Self {
            move_forward: false,
            move_backward: false,
            move_left: false,
            move_right: false,
            jump: false,
            sprint: false,
            fire: false,
            aim: false,
        }
    }
}

/// Input to ECS bridge
pub struct InputBridge {
    state: InputState,
    player_entity: Option<Entity>,
}

impl InputBridge {
    pub fn new() -> Self {
        InputBridge {
            state: InputState::default(),
            player_entity: None,
        }
    }

    /// Set the player entity to receive input
    pub fn set_player(&mut self, entity: Entity) {
        self.player_entity = Some(entity);
    }

    /// Process a keyboard event
    pub fn on_key_event(&mut self, key: KeyCode, state: ElementState) {
        if state == ElementState::Pressed {
            self.state.pressed_keys.insert(PhysicalKey::Code(key));
        } else {
            self.state.pressed_keys.remove(&PhysicalKey::Code(key));
        }
    }

    /// Process mouse motion
    pub fn on_mouse_motion(&mut self, delta: (f32, f32)) {
        self.state.mouse_delta = delta;
    }

    /// Process mouse position
    pub fn on_mouse_position(&mut self, position: (f32, f32)) {
        self.state.mouse_position = position;
    }

    /// Process mouse button
    pub fn on_mouse_button(&mut self, button: MouseButton, state: ElementState) {
        if state == ElementState::Pressed {
            self.state.mouse_buttons.insert(button);
        } else {
            self.state.mouse_buttons.remove(&button);
        }
    }

    /// Process scroll
    pub fn on_scroll(&mut self, delta: f32) {
        self.state.scroll_delta = delta;
    }

    /// Update ECS with current input state
    pub fn update_ecs(&self, world: &mut World) {
        if let Some(entity) = self.player_entity {
            if let Some(input) = world.get_mut::<InputComponent>(entity) {
                input.move_forward = self.state.is_w_pressed();
                input.move_backward = self.state.is_s_pressed();
                input.move_left = self.state.is_a_pressed();
                input.move_right = self.state.is_d_pressed();
                input.jump = self.state.is_space_pressed();
                input.sprint = self.state.is_shift_pressed();
                input.fire = self.state.is_left_mouse_pressed();
                input.aim = self.state.is_right_mouse_pressed();
            }
        }
    }

    /// Get current input state
    pub fn state(&self) -> &InputState {
        &self.state
    }

    /// Clear frame-specific input (call at end of frame)
    pub fn clear_frame_state(&mut self) {
        self.state.mouse_delta = (0.0, 0.0);
        self.state.scroll_delta = 0.0;
    }
}

impl Default for InputBridge {
    fn default() -> Self {
        Self::new()
    }
}

/// Mouse sensitivity setting
#[derive(Debug, Clone, Copy)]
pub struct MouseSettings {
    pub sensitivity: f32,
    pub invert_y: bool,
}

impl Default for MouseSettings {
    fn default() -> Self {
        Self {
            sensitivity: 0.002,
            invert_y: false,
        }
    }
}

/// Keyboard mapping configuration
#[derive(Debug, Clone)]
pub struct KeyBindings {
    pub move_forward: KeyCode,
    pub move_backward: KeyCode,
    pub move_left: KeyCode,
    pub move_right: KeyCode,
    pub jump: KeyCode,
    pub sprint: KeyCode,
    pub fire: KeyCode,
    pub aim: KeyCode,
    pub interact: KeyCode,
    pub inventory: KeyCode,
    pub pause: KeyCode,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self::default_game()
    }
}

impl KeyBindings {
    pub fn default_game() -> Self {
        KeyBindings {
            move_forward: KeyCode::KeyW,
            move_backward: KeyCode::KeyS,
            move_left: KeyCode::KeyA,
            move_right: KeyCode::KeyD,
            jump: KeyCode::Space,
            sprint: KeyCode::ShiftLeft,
            fire: KeyCode::Digit1,
            aim: KeyCode::Digit2,
            interact: KeyCode::KeyE,
            inventory: KeyCode::Tab,
            pause: KeyCode::Escape,
        }
    }
}
