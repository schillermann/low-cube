use glam::Vec3;
use crate::block::GridCell;

/// Orthogonal planar coordinate frame of a cubic planetary face or deck (`3` strictly private fields).
#[derive(Clone, Copy, Debug)]
pub struct SurfaceFrame {
    axes: (Vec3, Vec3),
    normal: Vec3,
    half_size: f32,
}

impl SurfaceFrame {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(tangent: Vec3, bitangent: Vec3, normal: Vec3, half_size: f32) -> Self {
        Self { axes: (tangent, bitangent), normal, half_size }
    }

    /// Verifies whether `point` lies inside this face's `90°` pyramid cone.
    pub fn matches_cone(&self, point: Vec3) -> bool {
        let n = point.dot(self.normal);
        let tu = point.dot(self.axes.0).abs();
        let tv = point.dot(self.axes.1).abs();
        n > 0.0 && n >= tu && n >= tv
    }

    /// Evaluates a 3D position given planar coordinates `(u, v)` and elevation above datum.
    pub fn point_at(&self, u: f32, v: f32, elevation: f32) -> Vec3 {
        let (tangent, bitangent) = self.axes;
        self.normal * (self.half_size + elevation) + tangent * u + bitangent * v
    }

    /// Decomposes a 3D position into 2D planar face coordinates `(u, v)`.
    pub fn decompose(&self, point: Vec3) -> (f32, f32) {
        (point.dot(self.axes.0), point.dot(self.axes.1))
    }

    /// Decomposes a free 3D direction vector onto `(tangent, bitangent)`.
    pub fn decompose_vector(&self, vector: Vec3) -> (f32, f32) {
        (vector.dot(self.axes.0), vector.dot(self.axes.1))
    }

    /// Resolves the discrete `0.5 m` grid cell containing `point` on this face.
    pub fn cell_at(&self, point: Vec3) -> GridCell {
        let (u, v) = self.decompose(point);
        GridCell::at_planar(u, v)
    }

    /// Converts discrete `0.5 m` terrace steps into metric elevation above datum.
    pub fn step_elevation(&self, steps: i32) -> f32 {
        (steps as f32) * GridCell::SPAN
    }

    /// Projects normal height from planet center (`half_size + elevation`).
    pub fn height_of(&self, point: Vec3) -> f32 {
        point.dot(self.normal)
    }

    /// Projects elevation above the face datum (`half_size` plane).
    pub fn elevation_of(&self, point: Vec3) -> f32 {
        self.height_of(point) - self.half_size
    }

    /// Local outward surface-up unit vector (`self.normal` on planar faces).
    pub const fn up_at(&self, _point: Vec3) -> Vec3 {
        self.normal
    }

    /// Local unit `(tangent, bitangent)` basis orthogonal to `up_at(point)`.
    pub const fn tangent_at(&self, _point: Vec3) -> (Vec3, Vec3) {
        self.axes
    }

    /// Clamps planar coordinates inside the face perimeter with the given inward margin.
    pub fn clamp_interior(&self, u: f32, v: f32, margin: f32) -> (f32, f32) {
        let limit = (self.half_size - margin).max(0.1);
        (u.clamp(-limit, limit), v.clamp(-limit, limit))
    }

    pub const fn normal(&self) -> Vec3 {
        self.normal
    }

    pub const fn tangent(&self) -> Vec3 {
        self.axes.0
    }

    pub const fn bitangent(&self) -> Vec3 {
        self.axes.1
    }

    /// Exact right-handed `Quat` aligning local `(X, Y, Z)` with `(tangent, normal, tangent × normal)`.
    pub fn orientation(&self) -> glam::Quat {
        let n = self.normal.normalize_or_zero();
        let t = (self.axes.0 - n * self.axes.0.dot(n)).normalize_or_zero();
        let b = t.cross(n).normalize_or_zero();
        glam::Quat::from_mat3(&glam::Mat3::from_cols(t, n, b)).normalize()
    }
}
