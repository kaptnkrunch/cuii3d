//! Navigation Mesh — Polygon-based pathfinding geometry.
//!
//! A NavMesh represents walkable areas as a set of connected triangles.
//! It provides efficient queries for pathfinding and spatial operations.

use glam::Vec3;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub struct NavVertex {
    pub position: Vec3,
    pub index: u32,
}

impl NavVertex {
    pub fn new(x: f32, y: f32, z: f32, index: u32) -> Self {
        Self {
            position: Vec3::new(x, y, z),
            index,
        }
    }
}

#[derive(Debug, Clone)]
pub struct NavTriangle {
    pub indices: [u32; 3],
    pub centroid: Vec3,
    pub normal: Vec3,
    pub area: f32,
    pub flags: u32,
}

impl NavTriangle {
    pub fn new(i0: u32, i1: u32, i2: u32, vertices: &[NavVertex]) -> Self {
        let v0 = vertices[i0 as usize].position;
        let v1 = vertices[i1 as usize].position;
        let v2 = vertices[i2 as usize].position;

        let edge1 = v1 - v0;
        let edge2 = v2 - v0;
        let normal = edge1.cross(edge2);
        let area = normal.length() * 0.5;
        let normal = if area > 0.0 {
            normal / area
        } else {
            Vec3::ZERO
        };
        let centroid = (v0 + v1 + v2) / 3.0;

        Self {
            indices: [i0, i1, i2],
            centroid,
            normal,
            area,
            flags: 0,
        }
    }

    pub fn contains_point(&self, point: Vec3, vertices: &[NavVertex]) -> bool {
        let v0 = vertices[self.indices[0] as usize].position;
        let v1 = vertices[self.indices[1] as usize].position;
        let v2 = vertices[self.indices[2] as usize].position;

        let edge0 = v1 - v0;
        let edge1 = v2 - v0;
        let edge2 = point - v0;

        let dot00 = edge0.dot(edge0);
        let dot01 = edge0.dot(edge1);
        let dot02 = edge0.dot(edge2);
        let dot11 = edge1.dot(edge1);
        let dot12 = edge1.dot(edge2);

        let inv_denom = 1.0 / (dot00 * dot11 - dot01 * dot01);
        let u = (dot11 * dot02 - dot01 * dot12) * inv_denom;
        let v = (dot00 * dot12 - dot01 * dot02) * inv_denom;

        u >= 0.0 && v >= 0.0 && (u + v) <= 1.0
    }

    pub fn distance_to_point(&self, point: Vec3, _vertices: &[NavVertex]) -> f32 {
        self.centroid.distance(point)
    }

    pub fn edge_center(&self, edge: usize, vertices: &[NavVertex]) -> Vec3 {
        let (i0, i1) = match edge {
            0 => (self.indices[0], self.indices[1]),
            1 => (self.indices[1], self.indices[2]),
            2 => (self.indices[2], self.indices[0]),
            _ => unreachable!(),
        };

        let v0 = vertices[i0 as usize].position;
        let v1 = vertices[i1 as usize].position;
        (v0 + v1) * 0.5
    }
}

#[derive(Debug, Clone)]
pub struct NavMeshConfig {
    pub cell_size: f32,
    pub cell_height: f32,
    pub agent_radius: f32,
    pub agent_height: f32,
    pub max_climb: f32,
    pub max_slope: f32,
    pub min_region_area: f32,
    pub merge_region_area: f32,
}

impl Default for NavMeshConfig {
    fn default() -> Self {
        Self {
            cell_size: 0.3,
            cell_height: 0.2,
            agent_radius: 0.4,
            agent_height: 2.0,
            max_climb: 0.9,
            max_slope: 45.0_f32.to_radians(),
            min_region_area: 8.0,
            merge_region_area: 20.0,
        }
    }
}

pub struct NavMesh {
    vertices: Vec<NavVertex>,
    triangles: Vec<NavTriangle>,
    adjacency: HashMap<u32, Vec<u32>>,
    config: NavMeshConfig,
}

impl Default for NavMesh {
    fn default() -> Self {
        Self::new(NavMeshConfig::default())
    }
}

impl NavMesh {
    pub fn new(config: NavMeshConfig) -> Self {
        Self {
            vertices: Vec::new(),
            triangles: Vec::new(),
            adjacency: HashMap::new(),
            config,
        }
    }

    pub fn config(&self) -> &NavMeshConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut NavMeshConfig {
        &mut self.config
    }

    pub fn from_grid(config: NavMeshConfig, width: usize, height: usize, heights: &[f32]) -> Self {
        let cell_size = config.cell_size;
        let mut mesh = Self::new(config);

        let mut vertices: Vec<NavVertex> = Vec::with_capacity((width + 1) * (height + 1));
        let mut indices: Vec<u32> = Vec::with_capacity(width * height * 6);

        for z in 0..=height {
            for x in 0..=width {
                let idx = z * (width + 1) + x;
                let h = heights.get(idx).copied().unwrap_or(0.0);
                vertices.push(NavVertex::new(
                    x as f32 * cell_size,
                    h,
                    z as f32 * cell_size,
                    vertices.len() as u32,
                ));
            }
        }

        for z in 0..height {
            for x in 0..width {
                let top_left = (z * (width + 1) + x) as u32;
                let top_right = top_left + 1;
                let bottom_left = ((z + 1) * (width + 1) + x) as u32;
                let bottom_right = bottom_left + 1;

                indices.push(top_left);
                indices.push(bottom_left);
                indices.push(top_right);

                indices.push(top_right);
                indices.push(bottom_left);
                indices.push(bottom_right);
            }
        }

        let mut triangles: Vec<NavTriangle> = Vec::with_capacity(indices.len() / 3);
        for chunk in indices.chunks(3) {
            if chunk.len() == 3 {
                triangles.push(NavTriangle::new(chunk[0], chunk[1], chunk[2], &vertices));
            }
        }

        mesh.vertices = vertices;
        mesh.triangles = triangles;
        mesh.build_adjacency();

        mesh
    }

    pub fn from_mesh(config: NavMeshConfig, vertices: Vec<Vec3>, indices: &[u32]) -> Self {
        let mut mesh = Self::new(config);

        let nav_vertices: Vec<NavVertex> = vertices
            .into_iter()
            .enumerate()
            .map(|(i, pos)| NavVertex::new(pos.x, pos.y, pos.z, i as u32))
            .collect();

        let mut triangles: Vec<NavTriangle> = Vec::with_capacity(indices.len() / 3);
        for chunk in indices.chunks(3) {
            if chunk.len() == 3 {
                triangles.push(NavTriangle::new(
                    chunk[0],
                    chunk[1],
                    chunk[2],
                    &nav_vertices,
                ));
            }
        }

        mesh.vertices = nav_vertices;
        mesh.triangles = triangles;
        mesh.build_adjacency();

        mesh
    }

    fn build_adjacency(&mut self) {
        self.adjacency.clear();

        for (i, tri) in self.triangles.iter().enumerate() {
            let tri_idx = i as u32;

            for (j, other) in self.triangles.iter().enumerate().skip(i + 1) {
                let other_idx = j as u32;

                let tri_edges = [
                    (tri.indices[0], tri.indices[1]),
                    (tri.indices[1], tri.indices[2]),
                    (tri.indices[2], tri.indices[0]),
                ];
                let other_edges = [
                    (other.indices[0], other.indices[1]),
                    (other.indices[1], other.indices[2]),
                    (other.indices[2], other.indices[0]),
                ];

                let mut is_adjacent = false;
                for &(a0, a1) in &tri_edges {
                    for &(b0, b1) in &other_edges {
                        if (a0 == b0 && a1 == b1) || (a0 == b1 && a1 == b0) {
                            is_adjacent = true;
                            break;
                        }
                    }
                    if is_adjacent {
                        break;
                    }
                }

                if is_adjacent {
                    self.adjacency.entry(tri_idx).or_default().push(other_idx);
                    self.adjacency.entry(other_idx).or_default().push(tri_idx);
                }
            }
        }
    }

    pub fn triangles(&self) -> &[NavTriangle] {
        &self.triangles
    }

    pub fn vertices(&self) -> &[NavVertex] {
        &self.vertices
    }

    pub fn find_nearest_triangle(&self, point: Vec3) -> Option<u32> {
        let mut nearest = None;
        let mut min_dist = f32::MAX;

        for (i, tri) in self.triangles.iter().enumerate() {
            if tri.contains_point(point, &self.vertices) {
                let dist = tri.distance_to_point(point, &self.vertices);
                if dist < min_dist {
                    min_dist = dist;
                    nearest = Some(i as u32);
                }
            }
        }

        nearest.or_else(|| {
            self.triangles
                .iter()
                .enumerate()
                .map(|(i, tri)| (i as u32, tri.distance_to_point(point, &self.vertices)))
                .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
                .map(|(i, _)| i)
        })
    }

    pub fn get_triangle(&self, index: u32) -> Option<&NavTriangle> {
        self.triangles.get(index as usize)
    }

    pub fn get_neighbors(&self, triangle_index: u32) -> &[u32] {
        self.adjacency
            .get(&triangle_index)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    pub fn centroid(&self, triangle_index: u32) -> Option<Vec3> {
        self.triangles
            .get(triangle_index as usize)
            .map(|t| t.centroid)
    }

    pub fn random_point(&self) -> Option<Vec3> {
        let total_area: f32 = self.triangles.iter().map(|t| t.area).sum();
        if total_area <= 0.0 {
            return None;
        }

        let mut rng = fastrand::f32() * total_area;
        for tri in &self.triangles {
            rng -= tri.area;
            if rng <= 0.0 {
                return Some(self.random_point_in_triangle(tri));
            }
        }

        self.random_point_in_triangle(&self.triangles[self.triangles.len() - 1])
            .into()
    }

    fn random_point_in_triangle(&self, tri: &NavTriangle) -> Vec3 {
        let v0 = self.vertices[tri.indices[0] as usize].position;
        let v1 = self.vertices[tri.indices[1] as usize].position;
        let v2 = self.vertices[tri.indices[2] as usize].position;

        let r1 = fastrand::f32().sqrt();
        let r2 = fastrand::f32();
        let a = 1.0 - r1;
        let b = r1 * (1.0 - r2);
        let c = r1 * r2;

        v0 * a + v1 * b + v2 * c
    }

    pub fn get_portals(&self, path: &[u32]) -> Vec<(Vec3, Vec3)> {
        let mut portals = Vec::new();

        for window in path.windows(2) {
            let tri_a = &self.triangles[window[0] as usize];
            let tri_b = &self.triangles[window[1] as usize];

            for edge in 0..3 {
                let (a0, a1) = match edge {
                    0 => (tri_a.indices[0], tri_a.indices[1]),
                    1 => (tri_a.indices[1], tri_a.indices[2]),
                    2 => (tri_a.indices[2], tri_a.indices[0]),
                    _ => unreachable!(),
                };

                for b_edge in 0..3 {
                    let (b0, b1) = match b_edge {
                        0 => (tri_b.indices[0], tri_b.indices[1]),
                        1 => (tri_b.indices[1], tri_b.indices[2]),
                        2 => (tri_b.indices[2], tri_b.indices[0]),
                        _ => unreachable!(),
                    };

                    if (a0 == b0 && a1 == b1) || (a0 == b1 && a1 == b0) {
                        let p0 = self.vertices[a0 as usize].position;
                        let p1 = self.vertices[a1 as usize].position;
                        portals.push((p0, p1));
                    }
                }
            }
        }

        portals
    }
}

mod fastrand {
    thread_local! {
        static STATE: std::cell::UnsafeCell<u64> = std::cell::UnsafeCell::new(123456789);
    }

    pub fn f32() -> f32 {
        STATE.with(|s| {
            let state = unsafe { &mut *s.get() };
            *state ^= *state << 13;
            *state ^= *state >> 7;
            *state ^= *state << 17;
            (*state % 1000000) as f32 / 1000000.0
        })
    }
}
