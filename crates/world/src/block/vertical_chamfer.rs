use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::corner::CornerHeading;
use super::shape::VoxelShape;

/// Full-height vertical 45° triangular corner chamfer for octagonal and faceted stealth hulls.
pub struct VerticalChamfer {
    heading: CornerHeading,
}

impl VerticalChamfer {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: CornerHeading) -> Self {
        Self { heading }
    }
}

impl VoxelShape for VerticalChamfer {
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
        Vec3::new(0.20, 0.26, 0.30)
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
        let [b0, b1, b2, b3] = cell.corner_points(frame, base_elevation);
        let [t0, t1, t2, t3] = cell.corner_points(frame, base_elevation + GridCell::SPAN);
        let ((b_pk, b_1, b_2), (t_pk, t_1, t_2), w1, w2) = match self.heading {
            CornerHeading::NorthEast => ((b2, b1, b3), (t2, t1, t3), frame.tangent(), frame.bitangent()),
            CornerHeading::NorthWest => ((b3, b2, b0), (t3, t2, t0), frame.bitangent(), -frame.tangent()),
            CornerHeading::SouthEast => ((b1, b0, b2), (t1, t0, t2), -frame.bitangent(), frame.tangent()),
            CornerHeading::SouthWest => ((b0, b3, b1), (t0, t3, t1), -frame.tangent(), -frame.bitangent()),
        };
        let diag_norm = (-(w1 + w2)).normalize_or_zero();

        target.push_quad(Quad::new(t_1, t_pk, t_2, t_2, frame.normal(), color));
        target.push_quad(Quad::new(b_2, b_pk, b_1, b_1, -frame.normal(), color));
        target.push_quad(Quad::new(b_1, b_pk, t_pk, t_1, w1, color));
        target.push_quad(Quad::new(b_pk, b_2, t_2, t_pk, w2, color));
        target.push_quad(Quad::new(b_2, b_1, t_1, t_2, diag_norm, color));
    }
}
