//! Atmosphere System — Particles, weather, and fog effects.

pub mod firefly;
pub mod fog;
pub mod manager;
pub mod particles;
pub mod seasonal;
pub mod weather;

pub use firefly::{FireflyBioluminescence, FireflyPattern, FireflySwarmState};
pub use fog::FogSystem;
pub use manager::{AtmosphereParticleManager, ParticleOverride};
pub use particles::{AtmosphericParticles, ParticleEmitter, ParticleType};
pub use seasonal::{LeafColor, LeafParticle, PollenGrain, Season, SeasonalParticleSystem};
pub use weather::WeatherSystem;
