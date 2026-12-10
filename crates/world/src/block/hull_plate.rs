use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::shape::VoxelShape;
use super::wedge::WedgeHeading;

const PLATE_THICKNESS: f32 = 0.125;

/// Thin vertical armor plate flush against one cell face for stealth fins, shrouds, and hollow cockpit walls.
pub struct HullPlate {
    heading: WedgeHeading,
}

impl HullPlate {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    fn uv_bounds(&self, cell: GridCell) -> (f32, f32, f32, f32) {
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        match self.heading {
            WedgeHeading::North => (u0, u1, v1 - PLATE_THICKNESS, v1),
            WedgeHeading::South => (u0, u1, v0, v0 + PLATE_THICKNESS),
            WedgeHeading::East => (u1 - PLATE_THICKNESS, u1, v0, v1),
            WedgeHeading::West => (u0, u0 + PLATE_THICKNESS, v0, v1),
        }
    }
}

impl VoxelShape for HullPlate {
    fn elevation_at(&self, local_u: f32, local_v: f32) -> f32 {
        let inside = match self.heading {
            WedgeHeading::North => local_v >= 0.75,
            WedgeHeading::South => local_v <= 0.25,
            WedgeHeading::East => local_u >= 0.75,
            WedgeHeading::West => local_u <= 0.25,
        };
        if inside { GridCell::SPAN } else { 0.0 }
    }

    fn flat_base_envelope(&self) -> bool {
        false
    }

    fn shape_color(&self) -> Vec3 {
        Vec3::new(0.24, 0.27, 0.32)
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
        let (u0, u1, v0, v1) = self.uv_bounds(cell);
        let top = base_elevation + GridCell::SPAN;
        let b0 = frame.point_at(u0, v0, base_elevation);
        let b1 = frame.point_at(u1, v0, base_elevation);
        let b2 = frame.point_at(u1, v1, base_elevation);
        let b3 = frame.point_at(u0, v1, base_elevation);
        let t0 = frame.point_at(u0, v0, top);
        let t1 = frame.point_at(u1, v0, top);
        let t2 = frame.point_at(u1, v1, top);
        let t3 = frame.point_at(u0, v1, top);

        target.push_quad(Quad::new(t0, t1, t2, t3, frame.normal(), color));
        target.push_quad(Quad::new(b0, b3, b2, b1, -frame.normal(), color));
        target.push_quad(Quad::new(b0, b1, t1, t0, -frame.bitangent(), color));
        target.push_quad(Quad::new(b2, b3, t3, t2, frame.bitangent(), color));
        target.push_quad(Quad::new(b1, b2, t2, t1, frame.tangent(), color));
        target.push_quad(Quad::new(b3, b0, t0, t3, -frame.tangent(), color));
    }
}
