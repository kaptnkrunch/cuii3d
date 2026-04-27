//! Collider component for ECS

use rapier3d::prelude::*;

/// Collider shape
#[derive(Debug, Clone)]
pub enum ColliderShape {
    Ball {
        radius: f32,
    },
    Cuboid {
        half_extents: glam::Vec3,
    },
    Capsule {
        half_height: f32,
        radius: f32,
    },
    /// Cylinder aligned on the Y axis
    Cylinder {
        half_height: f32,
        radius: f32,
    },
    /// Cone aligned on the Y axis (apex at +Y)
    Cone {
        half_height: f32,
        radius: f32,
    },
    /// Convex hull of an arbitrary point cloud
    ConvexHull {
        points: Vec<glam::Vec3>,
    },
    /// Triangle mesh (static/kinematic only — no dynamic mass)
    Trimesh {
        vertices: Vec<glam::Vec3>,
        indices: Vec<[u32; 3]>,
    },
    /// Heightfield grid (terrain)
    Heightfield {
        /// Row-major height samples.  Length must equal `rows * cols`.
        heights: Vec<f32>,
        rows: usize,
        cols: usize,
        /// World-space scale applied to the grid (x_extent, max_height, z_extent)
        scale: glam::Vec3,
    },
}

impl ColliderShape {
    pub fn to_rapier_shape(&self) -> rapier3d::geometry::SharedShape {
        match self {
            ColliderShape::Ball { radius } => rapier3d::geometry::SharedShape::ball(*radius),
            ColliderShape::Cuboid { half_extents } => rapier3d::geometry::SharedShape::cuboid(
                half_extents.x,
                half_extents.y,
                half_extents.z,
            ),
            ColliderShape::Capsule {
                half_height,
                radius,
            } => rapier3d::geometry::SharedShape::capsule_y(*half_height, *radius),
            ColliderShape::Cylinder {
                half_height,
                radius,
            } => rapier3d::geometry::SharedShape::cylinder(*half_height, *radius),
            ColliderShape::Cone {
                half_height,
                radius,
            } => rapier3d::geometry::SharedShape::cone(*half_height, *radius),
            ColliderShape::ConvexHull { points } => {
                let rapier_pts: Vec<rapier3d::na::Point3<f32>> = points
                    .iter()
                    .map(|p| rapier3d::na::Point3::new(p.x, p.y, p.z))
                    .collect();
                rapier3d::geometry::SharedShape::convex_hull(&rapier_pts)
                    .unwrap_or_else(|| {
                        log::error!("ConvexHull: could not build convex hull");
                        rapier3d::geometry::SharedShape::ball(0.1)
                    })
            }
            ColliderShape::Trimesh { vertices, indices } => {
                let rapier_verts: Vec<rapier3d::na::Point3<f32>> = vertices
                    .iter()
                    .map(|v| rapier3d::na::Point3::new(v.x, v.y, v.z))
                    .collect();
                rapier3d::geometry::SharedShape::trimesh(rapier_verts, indices.clone())
            }
            ColliderShape::Heightfield {
                heights,
                rows,
                cols,
                scale,
            } => {
                use rapier3d::na::{DMatrix, Vector3};
                let matrix = DMatrix::from_fn(*rows, *cols, |r, c| heights[r * cols + c]);
                let rapier_scale = Vector3::new(scale.x, scale.y, scale.z);
                rapier3d::geometry::SharedShape::heightfield(matrix, rapier_scale)
            }
        }
    }
}

/// Collider component for ECS entities
#[derive(Debug, Clone)]
pub struct Collider {
    pub shape: ColliderShape,
    pub friction: f32,
    pub restitution: f32,
    pub sensor: bool,
    pub collision_groups: InteractionGroups,
}

impl Collider {
    pub fn ball(radius: f32) -> Self {
        Collider {
            shape: ColliderShape::Ball { radius },
            friction: 0.5,
            restitution: 0.3,
            sensor: false,
            collision_groups: InteractionGroups::default(),
        }
    }

    pub fn cuboid(half_extents: glam::Vec3) -> Self {
        Collider {
            shape: ColliderShape::Cuboid { half_extents },
            friction: 0.5,
            restitution: 0.3,
            sensor: false,
            collision_groups: InteractionGroups::default(),
        }
    }

    pub fn capsule(half_height: f32, radius: f32) -> Self {
        Collider {
            shape: ColliderShape::Capsule {
                half_height,
                radius,
            },
            friction: 0.5,
            restitution: 0.3,
            sensor: false,
            collision_groups: InteractionGroups::default(),
        }
    }

    pub fn cylinder(half_height: f32, radius: f32) -> Self {
        Collider {
            shape: ColliderShape::Cylinder {
                half_height,
                radius,
            },
            friction: 0.5,
            restitution: 0.3,
            sensor: false,
            collision_groups: InteractionGroups::default(),
        }
    }

    pub fn cone(half_height: f32, radius: f32) -> Self {
        Collider {
            shape: ColliderShape::Cone {
                half_height,
                radius,
            },
            friction: 0.5,
            restitution: 0.3,
            sensor: false,
            collision_groups: InteractionGroups::default(),
        }
    }

    pub fn convex_hull(points: Vec<glam::Vec3>) -> Self {
        Collider {
            shape: ColliderShape::ConvexHull { points },
            friction: 0.5,
            restitution: 0.3,
            sensor: false,
            collision_groups: InteractionGroups::default(),
        }
    }

    pub fn trimesh(vertices: Vec<glam::Vec3>, indices: Vec<[u32; 3]>) -> Self {
        Collider {
            shape: ColliderShape::Trimesh { vertices, indices },
            friction: 0.5,
            restitution: 0.0,
            sensor: false,
            collision_groups: InteractionGroups::default(),
        }
    }

    pub fn heightfield(heights: Vec<f32>, rows: usize, cols: usize, scale: glam::Vec3) -> Self {
        assert_eq!(
            heights.len(),
            rows * cols,
            "Heightfield heights.len() must equal rows * cols"
        );
        Collider {
            shape: ColliderShape::Heightfield {
                heights,
                rows,
                cols,
                scale,
            },
            friction: 0.8,
            restitution: 0.0,
            sensor: false,
            collision_groups: InteractionGroups::default(),
        }
    }

    pub fn with_friction(mut self, friction: f32) -> Self {
        self.friction = friction;
        self
    }

    pub fn with_restitution(mut self, restitution: f32) -> Self {
        self.restitution = restitution;
        self
    }

    pub fn as_sensor(mut self) -> Self {
        self.sensor = true;
        self
    }

    pub fn to_rapier_collider(&self) -> rapier3d::geometry::Collider {
        let shape = self.shape.to_rapier_shape();
        ColliderBuilder::new(shape)
            .friction(self.friction)
            .restitution(self.restitution)
            .sensor(self.sensor)
            .collision_groups(self.collision_groups)
            .build()
    }
}

impl Default for Collider {
    fn default() -> Self {
        Self::ball(0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cylinder_builds() {
        let c = Collider::cylinder(1.0, 0.5);
        let _ = c.to_rapier_collider();
    }

    #[test]
    fn test_cone_builds() {
        let c = Collider::cone(1.0, 0.5);
        let _ = c.to_rapier_collider();
    }

    #[test]
    fn test_convex_hull_builds() {
        let pts = vec![
            glam::Vec3::new(0.0, 0.0, 0.0),
            glam::Vec3::new(1.0, 0.0, 0.0),
            glam::Vec3::new(0.0, 1.0, 0.0),
            glam::Vec3::new(0.0, 0.0, 1.0),
        ];
        let c = Collider::convex_hull(pts);
        let _ = c.to_rapier_collider();
    }

    #[test]
    fn test_trimesh_builds() {
        let verts = vec![
            glam::Vec3::new(0.0, 0.0, 0.0),
            glam::Vec3::new(1.0, 0.0, 0.0),
            glam::Vec3::new(0.0, 0.0, 1.0),
        ];
        let idx = vec![[0u32, 1, 2]];
        let c = Collider::trimesh(verts, idx);
        let _ = c.to_rapier_collider();
    }

    #[test]
    fn test_heightfield_builds() {
        let heights = vec![0.0f32; 4];
        let c = Collider::heightfield(heights, 2, 2, glam::Vec3::new(10.0, 1.0, 10.0));
        let _ = c.to_rapier_collider();
    }
}
