//! Mod dependency resolution
//!
//! Implements topological sorting for determining the correct load order of mods.

use std::collections::{HashMap, HashSet, VecDeque};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DependencyError {
    #[error("Circular dependency detected: {0}")]
    CircularDependency(String),
    #[error("Missing dependency: {0}")]
    MissingDependency(String),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Mod {
    pub name: String,
    pub dependencies: Vec<String>,
}

/// Resolves the load order for a given set of mods using topological sort (Kahn's algorithm).
pub fn resolve_dependencies(mods: &[Mod]) -> Result<Vec<&str>, DependencyError> {
    let mut adj = HashMap::new();
    let mut in_degree = HashMap::new();
    let mut all_mods = HashSet::new();

    for m in mods {
        all_mods.insert(&m.name);
        in_degree.entry(&m.name).or_insert(0);
        for dep in &m.dependencies {
            adj.entry(dep).or_insert_with(Vec::new).push(&m.name);
            *in_degree.entry(&m.name).or_insert(0) += 1;
        }
    }

    // Check for missing dependencies
    for m in mods {
        for dep in &m.dependencies {
            if !all_mods.contains(dep) {
                return Err(DependencyError::MissingDependency(dep.clone()));
            }
        }
    }

    let mut queue = VecDeque::new();
    for (name, degree) in &in_degree {
        if *degree == 0 {
            queue.push_back(*name);
        }
    }

    let mut sorted: Vec<&str> = Vec::new();
    while let Some(u) = queue.pop_front() {
        sorted.push(u.as_str());
        if let Some(neighbors) = adj.get(u) {
            for v in neighbors {
                let degree = in_degree.get_mut(v).unwrap();
                *degree -= 1;
                if *degree == 0 {
                    queue.push_back(v);
                }
            }
        }
    }

    if sorted.len() != mods.len() {
        return Err(DependencyError::CircularDependency(
            "Cycle detected in mod dependencies".to_string(),
        ));
    }

    Ok(sorted)
}

// Rust guideline compliant 2026-02-21
