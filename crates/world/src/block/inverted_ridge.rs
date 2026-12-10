use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::corner::CornerHeading;
use super::shape::VoxelShape;

/// Upside-down 45° convex stealth corner wedge tapering downward to a single corner vertex.
pub struct InvertedRidge {
    heading: CornerHeading,
}

impl InvertedRidge {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: CornerHeading) -> Self {
        Self { heading }
    }
}

impl VoxelShape for InvertedRidge {
    fn elevation_at(&self, local_u: f32, local_v: f32) -> f32 {
        if self.heading.ridge_elevation(local_u, local_v) > 0.0 {
            GridCell::SPAN
        } else {
            0.0
        }
    }

    fn flat_base_envelope(&self) -> bool {
        false
    }

    fn shape_color(&self) -> Vec3 {
        Vec3::new(0.26, 0.22, 0.28)
    }

    fn rotate_quarter(&mut self) {
        self.heading = self.heading.rotated_ccw();
    }

    fn emit_shape(
        &self,
        cell: GridCell,
        base_elevation: f32,
        frame: &SurfaceFrame,
        color: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let top = base_elevation + GridCell::SPAN;
        let [t0, t1, t2, t3] = cell.corner_points(frame, top);
        let (t_peak, t_1, t_2, w1, w2) = match self.heading {
            CornerHeading::NorthEast => (t2, t1, t3, frame.tangent(), frame.bitangent()),
            CornerHeading::NorthWest => (t3, t2, t0, frame.bitangent(), -frame.tangent()),
            CornerHeading::SouthEast => (t1, t0, t2, -frame.bitangent(), frame.tangent()),
            CornerHeading::SouthWest => (t0, t3, t1, -frame.tangent(), -frame.bitangent()),
        };
        let b_peak = t_peak - frame.normal() * GridCell::SPAN;
        let raw_norm = (t_2 - t_1).cross(b_peak - t_1).normalize_or_zero();
        let slope_norm = if raw_norm.dot(frame.normal()) <= 0.0 { raw_norm } else { -raw_norm };

        target.push_quad(Quad::new(t_1, t_peak, t_2, t_2, frame.normal(), color));
        target.push_quad(Quad::new(t_2, t_1, b_peak, b_peak, slope_norm, color));
        target.push_quad(Quad::new(b_peak, t_peak, t_1, t_1, w1, color));
        target.push_quad(Quad::new(t_2, t_peak, b_peak, b_peak, w2, color));
    }
}
