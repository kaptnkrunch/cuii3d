//! Solver routing for Neural Robot Dynamics (NeRD) framework.
//!
//! This module provides the `SolverRouter` which decides whether to use analytical,
//! neural, or a combination (shadow mode) of both dynamics providers for a given body.
//!
//! // Rust guideline compliant 2026-02-21

use crate::dynamics::{AnalyticalProvider, Control, DynamicsProvider, NeuralProvider, State};
use cuii3d_common::physics_types::ProviderType;
use rapier3d::prelude::RigidBodyHandle;
use std::collections::HashMap;

/// Routes dynamics predictions between different providers.
#[derive(Debug)]
pub struct SolverRouter {
    analytical: AnalyticalProvider,
    neural: Option<NeuralProvider>,
    routing_table: HashMap<RigidBodyHandle, ProviderType>,
}

impl SolverRouter {
    /// Creates a new `SolverRouter` without a neural provider.
    pub fn new() -> Self {
        Self {
            analytical: AnalyticalProvider,
            neural: None,
            routing_table: HashMap::new(),
        }
    }

    /// Loads a neural provider into the router.
    ///
    /// # Errors
    ///
    /// Returns an error if the neural model cannot be loaded.
    pub fn load_neural_provider(
        &mut self,
        model_path: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.neural = Some(NeuralProvider::new(model_path)?);
        Ok(())
    }

    /// Predicts the next state for a given body based on its routing configuration.
    ///
    /// Returns the state to be used for physics and an optional divergence metric for shadow mode.
    pub fn predict(
        &self,
        handle: RigidBodyHandle,
        state: State,
        control: Control,
        dt: f32,
        nerd_enabled: bool,
    ) -> (State, Option<f32>) {
        let provider_type = self
            .routing_table
            .get(&handle)
            .unwrap_or(&ProviderType::Analytical);

        match provider_type {
            ProviderType::Analytical => {
                let next = self.analytical.predict_next_state(state, control, dt);
                (next, None)
            }
            ProviderType::Neural => {
                if nerd_enabled {
                    if let Some(ref neural) = self.neural {
                        let next = neural.predict_next_state(state, control, dt);
                        (next, None)
                    } else {
                        let next = self.analytical.predict_next_state(state, control, dt);
                        (next, None)
                    }
                } else {
                    let next = self.analytical.predict_next_state(state, control, dt);
                    (next, None)
                }
            }
            ProviderType::Shadow => {
                let ana_next = self.analytical.predict_next_state(state, control, dt);
                if nerd_enabled {
                    if let Some(ref neural) = self.neural {
                        let neu_next = neural.predict_next_state(state, control, dt);
                        let divergence = cuii3d_math::spatial::distance::calculate_spatial_l2_distance(
                            cuii3d_math::spatial::distance::SpatialState {
                                position: ana_next.position,
                                rotation: ana_next.rotation,
                                linear_velocity: ana_next.linear_velocity,
                                angular_velocity: ana_next.angular_velocity,
                            },
                            cuii3d_math::spatial::distance::SpatialState {
                                position: neu_next.position,
                                rotation: neu_next.rotation,
                                 linear_velocity: neu_next.linear_velocity,
                                angular_velocity: neu_next.angular_velocity,
                            },
                        );
                        (ana_next, Some(divergence))
                    } else {
                        (ana_next, None)
                    }
                } else {
                    (ana_next, None)
                }
            }
        }
    }

    /// Sets the provider type for a specific rigid body.
    pub fn set_provider_type(&mut self, handle: RigidBodyHandle, provider_type: ProviderType) {
        self.routing_table.insert(handle, provider_type);
    }

    /// Returns the provider type for a given body.
    pub fn get_provider_type(&self, handle: RigidBodyHandle) -> ProviderType {
        *self
            .routing_table
            .get(&handle)
            .unwrap_or(&ProviderType::Analytical)
    }
}

