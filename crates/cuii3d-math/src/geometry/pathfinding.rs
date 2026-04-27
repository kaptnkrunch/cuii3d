//! A* Pathfinding — Standard optimal path planning.
//!
//! Implements A* algorithm with configurable heuristics and
//! support for dynamic obstacle avoidance.

use crate::geometry::navmesh::{NavMesh, NavTriangle};
use glam::Vec3;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Heuristic {
    Euclidean,
    Manhattan,
    Chebyshev,
    Octile,
}

impl Heuristic {
    pub fn distance(&self, a: Vec3, b: Vec3) -> f32 {
        match self {
            Heuristic::Euclidean => a.distance(b),
            Heuristic::Manhattan => (a.x - b.x).abs() + (a.y - b.y).abs() + (a.z - b.z).abs(),
            Heuristic::Chebyshev => {
                let dx = (a.x - b.x).abs();
                let dz = (a.z - b.z).abs();
                let dy = (a.y - b.y).abs();
                dx.max(dz).max(dy)
            }
            Heuristic::Octile => {
                let dx = (a.x - b.x).abs();
                let dz = (a.z - b.z).abs();
                let dy = (a.y - b.y).abs();
                let min = dx.min(dz);
                let max = dx.max(dz);
                min * 1.414 + max - min + dy
            }
        }
    }
}

impl Default for Heuristic {
    fn default() -> Self {
        Heuristic::Euclidean
    }
}

#[derive(Debug, Clone)]
pub struct AStarConfig {
    pub heuristic: Heuristic,
    pub diagonal_allowed: bool,
    pub tie_breaking: bool,
    pub smooth_path: bool,
    pub max_iterations: usize,
}

impl Default for AStarConfig {
    fn default() -> Self {
        Self {
            heuristic: Heuristic::Euclidean,
            diagonal_allowed: true,
            tie_breaking: true,
            smooth_path: true,
            max_iterations: 100_000,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PathNode {
    pub triangle_index: u32,
    pub g_cost: f32,
    pub h_cost: f32,
    pub f_cost: f32,
    pub parent: Option<u32>,
}

impl PathNode {
    pub fn new(triangle_index: u32, g_cost: f32, h_cost: f32, parent: Option<u32>) -> Self {
        let f_cost = g_cost + h_cost;
        Self {
            triangle_index,
            g_cost,
            h_cost,
            f_cost,
            parent,
        }
    }
}

impl Eq for PathNode {}

impl PartialEq for PathNode {
    fn eq(&self, other: &Self) -> bool {
        self.f_cost == other.f_cost && self.g_cost == other.g_cost
    }
}

impl Ord for PathNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_cost
            .partial_cmp(&self.f_cost)
            .unwrap_or(Ordering::Equal)
            .then_with(|| {
                other
                    .g_cost
                    .partial_cmp(&self.g_cost)
                    .unwrap_or(Ordering::Equal)
            })
    }
}

impl PartialOrd for PathNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub struct AStar {
    config: AStarConfig,
}

impl Default for AStar {
    fn default() -> Self {
        Self::new(AStarConfig::default())
    }
}

impl AStar {
    pub fn new(config: AStarConfig) -> Self {
        Self { config }
    }

    pub fn find_path(&self, navmesh: &NavMesh, start: Vec3, end: Vec3) -> Option<Path> {
        let start_tri = navmesh.find_nearest_triangle(start)?;
        let end_tri = navmesh.find_nearest_triangle(end)?;

        self.find_path_between(navmesh, start_tri, end_tri, end)
    }

    pub fn find_path_between(
        &self,
        navmesh: &NavMesh,
        start_tri: u32,
        end_tri: u32,
        end_pos: Vec3,
    ) -> Option<Path> {
        let mut open_set: BinaryHeap<PathNode> = BinaryHeap::new();
        let mut came_from: HashMap<u32, u32> = HashMap::new();
        let mut g_score: HashMap<u32, f32> = HashMap::new();
        let mut iterations = 0;

        let start_centroid = navmesh.centroid(start_tri)?;
        let h = self.config.heuristic.distance(start_centroid, end_pos);

        open_set.push(PathNode::new(start_tri, 0.0, h, None));
        g_score.insert(start_tri, 0.0);

        while let Some(current) = open_set.pop() {
            iterations += 1;
            if iterations > self.config.max_iterations {
                break;
            }

            if current.triangle_index == end_tri {
                return Some(self.reconstruct_path(
                    navmesh,
                    came_from,
                    current.triangle_index,
                    start_pos_from_tri(navmesh, start_tri)?,
                    end_pos,
                ));
            }

            let neighbors = navmesh.get_neighbors(current.triangle_index);
            let current_tri = navmesh.get_triangle(current.triangle_index)?;
            let current_pos = current_tri.centroid;

            for &neighbor_idx in neighbors {
                let neighbor_tri = navmesh.get_triangle(neighbor_idx)?;
                let neighbor_pos = neighbor_tri.centroid;

                let edge_cost = if self.config.diagonal_allowed {
                    current_pos.distance(neighbor_pos)
                } else {
                    current_pos.distance(neighbor_pos)
                };

                let tentative_g = current.g_cost + edge_cost;

                let existing_g = g_score.get(&neighbor_idx).copied().unwrap_or(f32::MAX);

                if tentative_g < existing_g {
                    came_from.insert(neighbor_idx, current.triangle_index);
                    g_score.insert(neighbor_idx, tentative_g);

                    let h = self.config.heuristic.distance(neighbor_pos, end_pos);
                    open_set.push(PathNode::new(
                        neighbor_idx,
                        tentative_g,
                        h,
                        Some(current.triangle_index),
                    ));
                }
            }
        }

        None
    }

    fn reconstruct_path(
        &self,
        navmesh: &NavMesh,
        came_from: HashMap<u32, u32>,
        mut current: u32,
        start_pos: Vec3,
        end_pos: Vec3,
    ) -> Path {
        let mut triangle_path = Vec::new();
        let mut position_path = Vec::new();

        position_path.push(end_pos);

        while let Some(&prev) = came_from.get(&current) {
            triangle_path.push(current);
            if let Some(centroid) = navmesh.centroid(current) {
                position_path.push(centroid);
            }
            current = prev;
        }

        triangle_path.push(current);
        if let Some(centroid) = navmesh.centroid(current) {
            position_path.push(centroid);
        }

        position_path.reverse();
        position_path[0] = start_pos;
        triangle_path.reverse();

        let smoothed = if self.config.smooth_path {
            self.smooth_path(position_path)
        } else {
            position_path
        };

        Path {
            triangles: triangle_path,
            waypoints: smoothed,
        }
    }

    fn smooth_path(&self, path: Vec<Vec3>) -> Vec<Vec3> {
        if path.len() < 3 {
            return path;
        }

        let mut smoothed = vec![path[0]];
        let mut current = 0;

        while current < path.len() - 1 {
            let mut furthest = current + 1;

            for target in (current + 2)..path.len() {
                if self.has_line_of_sight(path[current], path[target]) {
                    furthest = target;
                }
            }

            smoothed.push(path[furthest]);
            current = furthest;
        }

        smoothed
    }

    fn has_line_of_sight(&self, a: Vec3, b: Vec3) -> bool {
        let dist = a.distance(b);
        if dist < 0.001 {
            return true;
        }

        let dir = (b - a) / dist;
        let steps = (dist / 0.5) as usize;

        for i in 1..steps {
            let t = i as f32 / steps as f32;
            let p = a + dir * dist * t;

            if p.y < 0.0 || p.y > 10.0 {
                return false;
            }
        }

        true
    }
}

fn start_pos_from_tri(navmesh: &NavMesh, tri: u32) -> Option<Vec3> {
    navmesh.centroid(tri)
}

#[derive(Debug, Clone)]
pub struct Path {
    pub triangles: Vec<u32>,
    pub waypoints: Vec<Vec3>,
}

impl Path {
    pub fn is_empty(&self) -> bool {
        self.waypoints.is_empty()
    }

    pub fn length(&self) -> f32 {
        if self.waypoints.len() < 2 {
            return 0.0;
        }

        let mut total = 0.0f32;
        for window in self.waypoints.windows(2) {
            total += window[0].distance(window[1]);
        }
        total
    }

    pub fn direction_at(&self, index: usize) -> Option<Vec3> {
        if index >= self.waypoints.len() {
            return None;
        }

        if index == self.waypoints.len() - 1 {
            if self.waypoints.len() >= 2 {
                return Some((self.waypoints[index] - self.waypoints[index - 1]).normalize());
            }
            return None;
        }

        Some((self.waypoints[index + 1] - self.waypoints[index]).normalize())
    }

    pub fn remaining_length(&self, from_index: usize) -> f32 {
        if from_index >= self.waypoints.len() {
            return 0.0;
        }

        let mut total = 0.0f32;
        for window in self.waypoints[from_index..].windows(2) {
            total += window[0].distance(window[1]);
        }
        total
    }
}
