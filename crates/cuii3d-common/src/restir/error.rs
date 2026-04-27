//! Error types for the ReSTIR PT Enhanced implementation.

use std::fmt;

/// Result type alias used throughout the crate workspace.
pub type Result<T> = std::result::Result<T, RestirError>;

/// Centralized error type for ReSTIR PT Enhanced.
#[derive(Debug, Clone, PartialEq)]
pub enum RestirError {
    /// Invalid reservoir state (e.g., empty reservoir used for shading).
    InvalidReservoirState(String),

    /// Shift mapping failed (e.g., invertibility check failed, occlusion).
    ShiftMappingFailed(String),

    /// Scene geometry error (e.g., degenerate triangle, NaN normal).
    SceneGeometryError(String),

    /// Invalid pixel or screen-space coordinate.
    InvalidCoordinate(String),

    /// Reconnection criteria not satisfied.
    ReconnectionCriteriaFailed {
        /// The vertex index where criteria failed.
        vertex: usize
    },

    /// Numerical error (e.g., division by zero, NaN/Inf in PDF).
    NumericalError(String),

    /// Temporal reuse failed (e.g., disocclusion detected).
    TemporalReuseFailed(String),

    /// Spatial reuse failed (e.g., neighbor rejected by G-Buffer heuristic).
    SpatialReuseFailed(String),
}

impl fmt::Display for RestirError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RestirError::InvalidReservoirState(s) => write!(f, "Invalid reservoir state: {s}"),
            RestirError::ShiftMappingFailed(s) => write!(f, "Shift mapping failed: {s}"),
            RestirError::SceneGeometryError(s) => write!(f, "Scene geometry error: {s}"),
            RestirError::InvalidCoordinate(s) => write!(f, "Invalid coordinate: {s}"),
            RestirError::ReconnectionCriteriaFailed { vertex } => {
                write!(f, "Reconnection criteria not satisfied at vertex {vertex}")
            }
            RestirError::NumericalError(s) => write!(f, "Numerical error: {s}"),
            RestirError::TemporalReuseFailed(s) => write!(f, "Temporal reuse failed: {s}"),
            RestirError::SpatialReuseFailed(s) => write!(f, "Spatial reuse failed: {s}"),
        }
    }
}

impl std::error::Error for RestirError {}
