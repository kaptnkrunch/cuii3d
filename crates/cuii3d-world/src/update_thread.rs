//! World update thread for decoupled simulation and rendering
//!
//! This module implements a fixed-timestep update loop that runs independently
//! of the render loop, providing interpolated snapshots for smooth visuals.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::collections::VecDeque;
use std::thread;
use crate::snapshot::WorldState;

/// Buffer holding the most recent world state snapshots for interpolation
pub struct WorldStateBuffer {
    snapshots: Mutex<VecDeque<WorldState>>,
    max_snapshots: usize,
}

impl WorldStateBuffer {
    pub fn new(max_snapshots: usize) -> Self {
        Self {
            snapshots: Mutex::new(VecDeque::with_capacity(max_snapshots)),
            max_snapshots,
        }
    }

    /// Push a new snapshot to the buffer
    pub fn push(&self, snapshot: WorldState) {
        let mut snapshots = self.snapshots.lock().unwrap();
        snapshots.push_back(snapshot);
        if snapshots.len() > self.max_snapshots {
            snapshots.pop_front();
        }
    }

    /// Get the two most recent snapshots for interpolation
    pub fn get_interpolation_pair(&self) -> Option<(WorldState, WorldState)> {
        let snapshots = self.snapshots.lock().unwrap();
        if snapshots.len() < 2 {
            return None;
        }
        let len = snapshots.len();
        Some((
            snapshots[len - 2].clone(),
            snapshots[len - 1].clone(),
        ))
    }

    /// Get the latest snapshot
    pub fn latest(&self) -> Option<WorldState> {
        let snapshots = self.snapshots.lock().unwrap();
        snapshots.back().cloned()
    }
}

/// Handle for the world update thread
pub struct WorldUpdateHandle {
    pub stop_signal: Arc<Mutex<bool>>,
}

impl WorldUpdateHandle {
    pub fn stop(&self) {
        let mut stop = self.stop_signal.lock().unwrap();
        *stop = true;
    }
}

/// The actual update loop
pub fn spawn_update_thread(
    mut simulation: Box<dyn FnMut(f32) + Send + 'static>,
    _buffer: Arc<WorldStateBuffer>,
) -> WorldUpdateHandle {
    let stop_signal = Arc::new(Mutex::new(false));
    let stop_signal_clone = Arc::clone(&stop_signal);

    thread::spawn(move || {
        let timestep = Duration::from_secs_f32(1.0 / 60.0);
        let mut last_tick = Instant::now();

        while !*stop_signal_clone.lock().unwrap() {
            let now = Instant::now();
            let elapsed = now.duration_since(last_tick);

            if elapsed >= timestep {
                simulation(timestep.as_secs_f32());
                last_tick = now;
            } else {
                thread::sleep(Duration::from_millis(1));
            }
        }
    });

    WorldUpdateHandle { stop_signal }
}
