//! Neural dynamics provider implementing the NeRD framework.
//!
//! This module provides an ONNX-based inference runtime for predicting robot dynamics.
//!
//! // Rust guideline compliant 2026-02-21

use crate::dynamics::{Control, DynamicsProvider, State};
use glam::{Quat, Vec3};
use tract_onnx::prelude::*;

/// Neural dynamics provider implementing the NeRD framework.
///
/// Uses an ONNX model to predict the next physical state of the system.
#[derive(Debug)]
pub struct NeuralProvider {
    model: TypedRunnableModel<TypedModel>,
    config: crate::config::PhysicsConfig,
}

impl NeuralProvider {
    /// Creates a new `NeuralProvider` from an ONNX model file.
    ///
    /// # Errors
    ///
    /// Returns an error if the model cannot be loaded or optimized.
    pub fn new(model_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let model = tract_onnx::onnx()
            .model_for_path(model_path)?
            .into_optimized()?
            .into_runnable()?;

        Ok(Self { 
            model,
            config: crate::config::PhysicsConfig::default(),
        })
    }

    /// Maps `State` and `Control` to an input tensor.
    fn state_control_to_tensor(&self, state: State, control: Control) -> Tensor {
        let mut input = Vec::with_capacity(19);

        // State (13)
        input.extend_from_slice(&state.position.to_array());
        input.extend_from_slice(&state.rotation.to_array());
        input.extend_from_slice(&state.linear_velocity.to_array());
        input.extend_from_slice(&state.angular_velocity.to_array());

        // Control (6)
        input.extend_from_slice(&control.force.to_array());
        input.extend_from_slice(&control.torque.to_array());

        tensor1(&input)
    }
}

impl DynamicsProvider for NeuralProvider {
    /// Predicts the state of the system after time `dt` given the current `state` and `control`.
    ///
    /// This function executes the ONNX model and converts the result back to a `State`.
    fn predict_next_state(&self, state: State, control: Control, _dt: f32) -> State {
        let input = self.state_control_to_tensor(state, control);

        match self.model.run(tvec!(input.into())) {
            Ok(outputs) => {
                let values = match outputs[0].to_array_view::<f32>() {
                    Ok(v) => v,
                    Err(e) => {
                        log::error!("Neural inference array view failed: {}", e);
                        return state;
                    }
                };
                let slice = values
                    .as_slice()
                    .unwrap_or_else(|| {
                        log::error!("Model output tensor must be contiguous");
                        &[]
                    });

                if slice.is_empty() {
                    return state;
                }

                State {
                    position: Vec3::from_slice(&slice[0..3]),
                    rotation: Quat::from_array(slice[3..7].try_into().unwrap_or_else(|_| {
                        log::error!("Failed to convert slice to array for rotation");
                        [0.0, 0.0, 0.0, 1.0]
                    })),
                    linear_velocity: Vec3::from_slice(&slice[7..10]),
                    angular_velocity: Vec3::from_slice(&slice[10..13]),
                }
            }
            Err(e) => {
                log::error!("Neural inference failed: {}", e);
                state
            }
        }
    }

    /// Applies physical constraints to the state.
    ///
    /// Enforces maximum linear and angular velocities and replaces NaN/Inf with 0.0.
    fn apply_constraints(&self, state: &mut State) {
        let sanitize = |val: f32| {
            if val.is_nan() || val.is_infinite() {
                0.0
            } else {
                val
            }
        };

        state.linear_velocity = Vec3::new(
            sanitize(state.linear_velocity.x),
            sanitize(state.linear_velocity.y),
            sanitize(state.linear_velocity.z),
        )
        .clamp_length_max(self.config.max_linear_velocity);

        state.angular_velocity = Vec3::new(
            sanitize(state.angular_velocity.x),
            sanitize(state.angular_velocity.y),
            sanitize(state.angular_velocity.z),
        )
        .clamp_length_max(self.config.max_angular_velocity);
    }
}
