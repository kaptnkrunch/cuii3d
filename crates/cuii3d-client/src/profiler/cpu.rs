use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

const MAX_SAMPLES: usize = 120;

pub struct CpuProfiler {
    scopes: HashMap<String, VecDeque<Duration>>,
    current_scope: Option<ScopeTimer>,
    enabled: bool,
}

struct ScopeTimer {
    name: String,
    start: Instant,
}

impl CpuProfiler {
    pub fn new() -> Self {
        Self {
            scopes: HashMap::new(),
            current_scope: None,
            enabled: true,
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn begin_scope(&mut self, name: &str) {
        if !self.enabled {
            return;
        }

        if self.current_scope.is_some() {
            log::warn!(
                "Nested scope '{}' started while '{}' is active",
                 name,
                 self.current_scope.as_ref().map(|s| s.name.as_str()).unwrap_or("unknown")
             );
            );
        }

        self.current_scope = Some(ScopeTimer {
            name: name.to_string(),
            start: Instant::now(),
        });
    }

    pub fn end_scope(&mut self) -> Option<Duration> {
        if !self.enabled {
            return None;
        }

        let scope = self.current_scope.take()?;
        let duration = scope.start.elapsed();

        let samples = self.scopes.entry(scope.name).or_insert_with(VecDeque::new);
        samples.push_back(duration);
        if samples.len() > MAX_SAMPLES {
            samples.pop_front();
        }

        Some(duration)
    }

    pub fn get_average(&self, name: &str) -> Option<Duration> {
        let samples = self.scopes.get(name)?;
        if samples.is_empty() {
            return None;
        }
        let sum: Duration = samples.iter().sum();
        Some(sum / samples.len() as u32)
    }

    pub fn get_min(&self, name: &str) -> Option<Duration> {
        self.scopes.get(name)?.iter().min().copied()
    }

    pub fn get_max(&self, name: &str) -> Option<Duration> {
        self.scopes.get(name)?.iter().max().copied()
    }

    pub fn get_p95(&self, name: &str) -> Option<Duration> {
        let samples = self.scopes.get(name)?;
        if samples.is_empty() {
            return None;
        }

        super::utils::calculate_percentile(samples, 0.95)
    }

    pub fn all_scopes(&self) -> Vec<(&str, Duration)> {
        self.scopes
            .iter()
            .filter(|(_, samples)| !samples.is_empty())
            .map(|(name, samples)| {
                let avg: Duration = samples.iter().sum::<Duration>() / samples.len() as u32;
                (name.as_str(), avg)
            })
            .collect()
    }

    pub fn clear(&mut self) {
        self.scopes.clear();
        self.current_scope = None;
    }
}

impl Default for CpuProfiler {
    fn default() -> Self {
        Self::new()
    }
}

pub struct CpuTimerScope<'a> {
    profiler: &'a mut CpuProfiler,
}

impl<'a> CpuTimerScope<'a> {
    pub fn new(name: &'a str, profiler: &'a mut CpuProfiler) -> Self {
        profiler.begin_scope(name);
        Self { profiler }
    }
}

impl<'a> Drop for CpuTimerScope<'a> {
    fn drop(&mut self) {
        self.profiler.end_scope();
    }
}
