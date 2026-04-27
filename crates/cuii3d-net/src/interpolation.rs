//! Interpolation utilities for client-side prediction and smoothing
//!
//! Re-exports from cuii3d-math for network interpolation needs.

pub use cuii3d_math::interpolate::{
    catmull_rom, cubic, extrapolate, extrapolate_accelerated, lerp, lerp_quat, lerp_vec3,
    smoothstep,
};
pub use glam::{Quat, Vec3};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpMode {
    None,
    Linear,
    Smoothstep,
    Cubic,
}

#[derive(Debug)]
pub struct InterpBuffer<T> {
    buffer: super::utils::RingBuffer<(f64, T)>,
}

impl<T> InterpBuffer<T> {
    pub fn new(max_size: usize) -> Self {
        InterpBuffer {
            buffer: super::utils::RingBuffer::new(max_size),
        }
    }

    pub fn push(&mut self, time: f64, value: T) {
        self.buffer.push((time, value));
    }

    pub fn sample(&self, time: f64) -> Option<(&T, &T, f32)> {
        if self.buffer.len() < 2 {
            return None;
        }
        for ((t1, v1), (t2, v2)) in self.buffer.iter().zip(self.buffer.iter().skip(1)) {
            if time >= *t1 && time <= *t2 {
                let t = (time as f32 - *t1 as f32) / (*t2 as f32 - *t1 as f32);
                return Some((v1, v2, t));
            }
        }
        None
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }
}

impl<T: Clone> Clone for InterpBuffer<T> {
    fn clone(&self) -> Self {
        InterpBuffer {
            buffer: self.buffer.clone(),
        }
    }
}