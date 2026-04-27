//! Path representation for ReSTIR PT.
//!
//! A path `x̄ = [x₀, x₁, x₂, ..., x_d]` is a sequence of vertices starting
//! from the camera. Each vertex stores position, normal, BSDF lobe,
//! and the random numbers used to generate it.

use cuii3d_math::restir::vec::Vec3;
use cuii3d_math::restir::geometry::HitInfo;
use cuii3d_math::restir::bsdf::BsdfLobe;
use cuii3d_math::restir::footprint::RayFootprint;
use cuii3d_common::restir::sample::TechniqueTag;

/// A complete light path from camera to light source.
///
/// # Path Space
///
/// The path space integral is `∫ f(x̄) dx̄` where `f(x̄)` contains BSDF,
/// geometry, sensor, and emitter terms.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    /// Path vertices starting from camera hit (x₁).
    pub vertices: Vec<PathVertex>,
    /// Sampling technique for the final vertex (NEE or BSDF).
    pub technique: TechniqueTag,
    /// Primary sample space random numbers that generated this path.
    pub random_numbers: Vec<f32>,
    /// Path length (number of segments).
    pub path_length: u32,
    /// The reconnection vertex index (if precomputed).
    pub reconnection_index: Option<usize>,
}

impl Path {
    /// Creates a new empty path.
    pub fn new(technique: TechniqueTag) -> Self {
        Self {
            vertices: Vec::new(),
            technique,
            random_numbers: Vec::new(),
            path_length: 0,
            reconnection_index: None,
        }
    }

    /// Adds a vertex to the path.
    pub fn push_vertex(&mut self, vertex: PathVertex) {
        self.vertices.push(vertex);
        self.path_length += 1;
    }

    /// Returns the vertex at the given index (0 = primary hit).
    pub fn vertex(&self, index: usize) -> Option<&PathVertex> {
        self.vertices.get(index)
    }

    /// Returns the last vertex (light source or NEE point).
    pub fn last_vertex(&self) -> Option<&PathVertex> {
        self.vertices.last()
    }

    /// Returns the primary hit (first surface intersection).
    pub fn primary_hit(&self) -> Option<&PathVertex> {
        self.vertices.first()
    }

    /// Computes the path space PDF for this path.
    ///
    /// This is the product of all vertex sampling PDFs along the path.
    pub fn path_space_pdf(&self) -> PathSpacePdf {
        let mut pdf = 1.0;
        for vertex in &self.vertices {
            pdf *= vertex.sampled_pdf.max(1e-12);
        }
        PathSpacePdf(pdf)
    }

    /// Returns the segment from vertex `i-1` to vertex `i`.
    pub fn segment(&self, i: usize) -> Option<(Vec3, Vec3)> {
        if i == 0 || i >= self.vertices.len() {
            return None;
        }
        let from = self.vertices[i - 1].position;
        let to = self.vertices[i].position;
        Some((from, to))
    }

    /// Returns the direction vector from vertex `i-1` to `i`.
    pub fn direction_to(&self, i: usize) -> Option<Vec3> {
        self.segment(i).map(|(from, to)| (to - from).normalize_or(Vec3::Z))
    }
}

/// A single vertex on a light path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathVertex {
    /// World-space position.
    pub position: Vec3,
    /// Surface normal at this vertex.
    pub normal: Vec3,
    /// Incoming direction (from previous vertex).
    pub wi: Vec3,
    /// Outgoing direction (to next vertex).
    pub wo: Vec3,
    /// BSDF lobe sampled at this vertex.
    pub lobe: BsdfLobe,
    /// BSDF throughput up to this vertex.
    pub throughput: Vec3,
    /// PDF of sampling the outgoing direction.
    pub sampled_pdf: f32,
    /// Geometry term G(x_{i-1} ↔ x_i).
    pub geometry_term: f32,
    /// Ray footprint at this vertex.
    pub footprint: RayFootprint,
    /// Hit information (for accessing primitive/material data).
    pub hit: HitInfo,
    /// Accumulated path throughput (including all previous vertices).
    pub accumulated_throughput: Vec3,
}

impl PathVertex {
    /// Creates a new path vertex.
    pub fn new(
        position: Vec3,
        normal: Vec3,
        wi: Vec3,
        wo: Vec3,
        lobe: BsdfLobe,
        throughput: Vec3,
        sampled_pdf: f32,
        hit: HitInfo,
    ) -> Self {
        let distance = (position - (position - wi)).length(); // approximate
        let geometry_term = normal.dot(wo).abs().max(1e-6) / distance.max(1e-6).powi(2);
        Self {
            position,
            normal,
            wi,
            wo,
            lobe,
            throughput,
            sampled_pdf,
            geometry_term,
            footprint: RayFootprint::new(0.0, 0.0, distance),
            hit,
            accumulated_throughput: throughput,
        }
    }
}

/// Path space PDF value (product of vertex PDFs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathSpacePdf(pub f32);

impl PathSpacePdf {
    /// Returns the reciprocal (used for MIS weighting).
    pub fn reciprocal(&self) -> f32 {
        1.0 / self.0.max(1e-12)
    }
}
