//! Elastic Locomotion Oscillator
//! 
//! Uses Jacobi elliptic functions to create organic, non-sinusoidal cyclical 
//! movement patterns for biological entities.

use cuii3d_math::{sn, cn, dn};

/// Configuration for an elastic oscillator.
#[derive(Debug, Clone, Copy)]
pub struct OscillatorConfig {
    pub amplitude: f32,
    pub frequency: f32,
    /// Modulus m (0 <= m <= 1). 
    /// m=0 is a pure sine wave.
    /// m->1 is a "stiff" pulse with long dwells at extremes.
    pub modulus: f32,
}

impl Default for OscillatorConfig {
    fn default() -> Self {
        Self {
            amplitude: 1.0,
            frequency: 1.0,
            modulus: 0.1,
        }
    }
}

/// State of an elastic oscillator.
pub struct ElasticOscillator {
    pub config: OscillatorConfig,
    pub phase: f64,
}

impl ElasticOscillator {
    pub fn new(config: OscillatorConfig) -> Self {
        Self {
            config,
            phase: 0.0,
        }
    }

    /// Ticks the oscillator and returns the current displacement.
    /// Uses the sn(u|m) function for organic oscillation.
    pub fn tick(&mut self, dt: f32) -> f32 {
        // u = frequency * time
        self.phase += (self.config.frequency as f64) * (dt as f64);
        
        // sn(u|m) returns value in [-1, 1]
        let displacement = sn(self.phase, self.config.modulus as f64);
        
        (displacement as f32) * self.config.amplitude
    }

    /// Returns the current "stiffness" or velocity component using cn(u|m).
    pub fn velocity(&self) -> f32 {
        let v = cn(self.phase, self.config.modulus as f64);
        (v as f32) * self.config.amplitude * self.config.frequency
    }

    /// Returns the "tension" or energy component using dn(u|m).
    pub fn tension(&self) -> f32 {
        let t = dn(self.phase, self.config.modulus as f64);
        (t as f32) * self.config.amplitude
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oscillator_basics() {
        let config = OscillatorConfig {
            amplitude: 2.0,
            frequency: 1.0,
            modulus: 0.0, // Sine wave
        };
        let mut osc = ElasticOscillator::new(config);
        
        // At t=0, sn(0|0) = 0
        assert!((osc.tick(0.0)).abs() < 1e-6);
        
        // After some time, it should oscillate
        let v1 = osc.tick(0.1);
        let v2 = osc.tick(0.1);
        assert!(v1 != v2);
    }

    #[test]
    fn test_modulus_influence() {
        // m=0 vs m=0.9
        let mut osc_sine = ElasticOscillator::new(OscillatorConfig { modulus: 0.0, ..Default::default() });
        let mut osc_stiff = ElasticOscillator::new(OscillatorConfig { modulus: 0.9, ..Default::default() });
        
        let t = 0.1;
        let val_sine = osc_sine.tick(t);
        let val_stiff = osc_stiff.tick(t);
        
        // They should differ
        assert!((val_sine - val_stiff).abs() > 1e-6);
    }
}
