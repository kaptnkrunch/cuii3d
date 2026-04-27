//! Firefly Bioluminescence — Night-glow pulsing particle system.

use glam::Vec4;

#[derive(Debug, Clone, Copy)]
pub enum FireflyPattern {
    SyncPulse,
    Wave,
    Random,
    Swarm,
}

#[derive(Debug, Clone)]
pub struct FireflySwarmState {
    pub pattern: FireflyPattern,
    pub pulse_frequency: f32,
    pub pulse_amplitude: f32,
    pub glow_color: Vec4,
    pub time_offset: f32,
}

impl Default for FireflySwarmState {
    fn default() -> Self {
        Self {
            pattern: FireflyPattern::Wave,
            pulse_frequency: 1.5,
            pulse_amplitude: 1.0,
            glow_color: Vec4::new(0.4, 1.0, 0.2, 1.0),
            time_offset: 0.0,
        }
    }
}

pub struct FireflyBioluminescence {
    swarms: Vec<FireflySwarmState>,
    time: f32,
    ambient_light_level: f32,
}

impl FireflyBioluminescence {
    pub fn new() -> Self {
        Self {
            swarms: vec![
                FireflySwarmState {
                    pattern: FireflyPattern::Wave,
                    pulse_frequency: 1.2,
                    glow_color: Vec4::new(0.4, 1.0, 0.2, 1.0),
                    ..Default::default()
                },
                FireflySwarmState {
                    pattern: FireflyPattern::Random,
                    pulse_frequency: 2.5,
                    glow_color: Vec4::new(1.0, 0.9, 0.3, 1.0),
                    time_offset: 1.0,
                    ..Default::default()
                },
                FireflySwarmState {
                    pattern: FireflyPattern::SyncPulse,
                    pulse_frequency: 0.8,
                    glow_color: Vec4::new(0.3, 0.8, 1.0, 1.0),
                    time_offset: 2.0,
                    ..Default::default()
                },
            ],
            time: 0.0,
            ambient_light_level: 1.0,
        }
    }

    pub fn update(&mut self, dt: f32, ambient_light: f32) {
        self.time += dt;
        self.ambient_light_level = ambient_light;
    }

    pub fn glow_intensity(&self, swarm_index: usize, particle_offset: f32) -> f32 {
        if swarm_index >= self.swarms.len() {
            return 0.0;
        }

        if self.ambient_light_level > 0.3 {
            return 0.0;
        }

        let night_factor = (1.0 - self.ambient_light_level / 0.3).clamp(0.0, 1.0);
        let swarm = &self.swarms[swarm_index];

        let phase = self.time * swarm.pulse_frequency + particle_offset + swarm.time_offset;
        let base_pulse = match swarm.pattern {
            FireflyPattern::SyncPulse => (phase * std::f32::consts::TAU).sin().max(0.0),
            FireflyPattern::Wave => (phase * std::f32::consts::TAU).sin().max(0.0),
            FireflyPattern::Random => {
                let noise = fast_noise(particle_offset * 7.3 + swarm.time_offset);
                (noise * 0.5 + 0.5).max(0.0)
            }
            FireflyPattern::Swarm => {
                let wave1 = (phase * std::f32::consts::TAU).sin().max(0.0);
                let wave2 = (phase * 1.7 * std::f32::consts::TAU + 1.0).sin().max(0.0);
                (wave1 + wave2) * 0.5
            }
        };

        base_pulse * swarm.pulse_amplitude * night_factor
    }

    pub fn glow_color(&self, swarm_index: usize) -> Vec4 {
        self.swarms
            .get(swarm_index)
            .map(|s| s.glow_color)
            .unwrap_or(Vec4::new(0.4, 1.0, 0.2, 1.0))
    }

    pub fn swarm_count(&self) -> usize {
        self.swarms.len()
    }

    pub fn set_pattern(&mut self, swarm_index: usize, pattern: FireflyPattern) {
        if swarm_index < self.swarms.len() {
            self.swarms[swarm_index].pattern = pattern;
        }
    }

    pub fn set_glow_color(&mut self, swarm_index: usize, color: Vec4) {
        if swarm_index < self.swarms.len() {
            self.swarms[swarm_index].glow_color = color;
        }
    }

    pub fn spawn_rate_multiplier(&self) -> f32 {
        (1.0 - self.ambient_light_level / 0.3).clamp(0.0, 1.0)
    }
}

impl Default for FireflyBioluminescence {
    fn default() -> Self {
        Self::new()
    }
}

fn fast_noise(seed: f32) -> f32 {
    let x = (seed * 127.1 + 311.7).sin() * 43758.5453;
    x - x.floor()
}
