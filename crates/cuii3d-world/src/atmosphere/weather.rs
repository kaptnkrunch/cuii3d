//! Weather System — Dynamic weather transitions and effects.

use super::super::biome::WeatherState;
use glam::Vec3;
use std::collections::VecDeque;
use crate::noise::rng::rand_float;

pub struct WeatherSystem {
    current: WeatherState,
    target: WeatherState,
    transition_progress: f32,
    transition_duration: f32,
    weather_history: VecDeque<WeatherState>,
    time_of_day: f32,
    day_length: f32,
    precipitation: f32,
    wind_override: Option<Vec3>,
}

impl WeatherSystem {
    pub fn new() -> Self {
        Self {
            current: WeatherState::Clear,
            target: WeatherState::Clear,
            transition_progress: 1.0,
            transition_duration: 60.0,
            weather_history: VecDeque::new(),
            time_of_day: 0.0,
            day_length: 300.0,
            precipitation: 0.0,
            wind_override: None,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.time_of_day += dt;
        if self.time_of_day >= self.day_length {
            self.time_of_day -= self.day_length;
        }

        if self.transition_progress < 1.0 {
            self.transition_progress += dt / self.transition_duration;

            if self.transition_progress >= 1.0 {
                self.transition_progress = 1.0;
                self.weather_history.push_back(self.current);
                if self.weather_history.len() > 10 {
                    self.weather_history.pop_front();
                }
                self.current = self.target.clone();
            }
        }

        self.update_precipitation(dt);
    }

    fn update_precipitation(&mut self, dt: f32) {
        let target_precip = match &self.current {
            WeatherState::Rain { intensity } => *intensity,
            WeatherState::Storm { .. } => 1.0,
            WeatherState::Snow { .. } => 1.0,
            _ => 0.0,
        };

        let target_target = match &self.target {
            WeatherState::Rain { intensity } => *intensity,
            WeatherState::Storm { .. } => 1.0,
            WeatherState::Snow { .. } => 1.0,
            _ => 0.0,
        };

        let interpolated = target_precip * self.transition_progress
            + target_target * (1.0 - self.transition_progress);

        self.precipitation += (interpolated - self.precipitation) * dt * 2.0;
    }

    pub fn set_weather(&mut self, weather: WeatherState, duration: f32) {
        if self.transition_progress < 1.0 {
            self.current =
                self.interpolate_weather(&self.current, &self.target, self.transition_progress);
        }

        self.target = weather;
        self.transition_progress = 0.0;
        self.transition_duration = duration;
    }

    fn interpolate_weather(&self, a: &WeatherState, b: &WeatherState, t: f32) -> WeatherState {
        match (a, b) {
            (WeatherState::Rain { intensity: i1 }, WeatherState::Rain { intensity: i2 }) => {
                WeatherState::Rain {
                    intensity: *i1 * (1.0 - t) + *i2 * t,
                }
            }
            (WeatherState::Fog { density: d1 }, WeatherState::Fog { density: d2 }) => {
                WeatherState::Fog {
                    density: *d1 * (1.0 - t) + *d2 * t,
                }
            }
            (WeatherState::Snow { accumulation: a1 }, WeatherState::Snow { accumulation: a2 }) => {
                WeatherState::Snow {
                    accumulation: *a1 * (1.0 - t) + *a2 * t,
                }
            }
            (WeatherState::Storm { lightning: l1 }, WeatherState::Storm { lightning: l2 }) => {
                let lightning = if rand_float() > t { *l1 } else { *l2 };
                WeatherState::Storm { lightning }
            }
            _ => {
                if t > 0.5 {
                    b.clone()
                } else {
                    a.clone()
                }
            }
        }
    }

    pub fn get_current_weather(&self) -> &WeatherState {
        if self.transition_progress < 1.0 {
            &self.target
        } else {
            &self.current
        }
    }

    pub fn get_weather_at(&self, _x: f32, _y: f32, _z: f32) -> WeatherState {
        if self.transition_progress < 1.0 {
            self.interpolate_weather(&self.current, &self.target, self.transition_progress)
        } else {
            self.current.clone()
        }
    }

    pub fn precipitation_intensity(&self) -> f32 {
        self.precipitation
    }

    pub fn wind_at_position(&self, base_wind: Vec3, _x: f32, _y: f32, _z: f32) -> Vec3 {
        self.wind_override.unwrap_or(base_wind)
    }

    pub fn set_wind_override(&mut self, wind: Option<Vec3>) {
        self.wind_override = wind;
    }

    pub fn time_of_day_normalized(&self) -> f32 {
        self.time_of_day / self.day_length
    }

    pub fn is_daytime(&self) -> bool {
        let t = self.time_of_day_normalized();
        t > 0.2 && t < 0.8
    }

    pub fn get_ambient_light_color(&self) -> Vec3 {
        let _t = self.time_of_day_normalized();

        let base = if self.is_daytime() {
            Vec3::new(1.0, 0.98, 0.9)
        } else {
            Vec3::new(0.2, 0.25, 0.4)
        };

        match &self.current {
            WeatherState::Cloudy => base * 0.7,
            WeatherState::Rain { .. } => base * 0.5,
            WeatherState::Storm {
                lightning: true, ..
            } => base * 0.3 + Vec3::new(0.7, 0.7, 0.7),
            WeatherState::Fog { .. } => base * 0.8,
            _ => base,
        }
    }

    pub fn get_visibility(&self) -> f32 {
        self.current.visibility_modifier()
    }

    pub fn weather_transition_factor(&self) -> f32 {
        self.transition_progress
    }
}

impl Default for WeatherSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for WeatherSystem {
    fn clone(&self) -> Self {
        Self {
            current: self.current.clone(),
            target: self.target.clone(),
            transition_progress: self.transition_progress,
            transition_duration: self.transition_duration,
            weather_history: self.weather_history.clone(),
            time_of_day: self.time_of_day,
            day_length: self.day_length,
            precipitation: self.precipitation,
            wind_override: self.wind_override,
        }
    }
}
