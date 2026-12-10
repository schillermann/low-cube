use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::shape::VoxelShape;
use super::wedge::WedgeHeading;

/// Upside-down 45° stealth overhang wedge with a flat walkable top and angled underside.
pub struct InvertedWedge {
    heading: WedgeHeading,
}

impl InvertedWedge {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    fn lower_heights(&self) -> (f32, f32, f32, f32) {
        match self.heading {
            WedgeHeading::North => (0.5, 0.5, 0.0, 0.0),
            WedgeHeading::South => (0.0, 0.0, 0.5, 0.5),
            WedgeHeading::East => (0.5, 0.0, 0.0, 0.5),
            WedgeHeading::West => (0.0, 0.5, 0.5, 0.0),
        }
    }

    fn underside_normal(&self, frame: &SurfaceFrame) -> Vec3 {
        match self.heading {
            WedgeHeading::North => (-frame.normal() - frame.bitangent()).normalize(),
            WedgeHeading::South => (-frame.normal() + frame.bitangent()).normalize(),
            WedgeHeading::East => (-frame.normal() - frame.tangent()).normalize(),
            WedgeHeading::West => (-frame.normal() + frame.tangent()).normalize(),
        }
    }
}

impl VoxelShape for InvertedWedge {
    fn elevation_at(&self, _local_u: f32, _local_v: f32) -> f32 {
        GridCell::SPAN
    }

    fn flat_base_envelope(&self) -> bool {
        false
    }

    fn shape_color(&self) -> Vec3 {
        Vec3::new(0.22, 0.24, 0.28)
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
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        let top = base_elevation + GridCell::SPAN;
        let [t0, t1, t2, t3] = cell.corner_points(frame, top);
        let (h0, h1, h2, h3) = self.lower_heights();
        let l0 = frame.point_at(u0, v0, base_elevation + h0);
        let l1 = frame.point_at(u1, v0, base_elevation + h1);
        let l2 = frame.point_at(u1, v1, base_elevation + h2);
        let l3 = frame.point_at(u0, v1, base_elevation + h3);

        target.push_quad(Quad::new(t0, t1, t2, t3, frame.normal(), color));
        target.push_quad(Quad::new(l0, l3, l2, l1, self.underside_normal(frame), color));

        if h0 < 0.5 || h1 < 0.5 {
            target.push_quad(Quad::new(l0, l1, t1, t0, -frame.bitangent(), color));
        }
        if h2 < 0.5 || h3 < 0.5 {
            target.push_quad(Quad::new(t3, t2, l2, l3, frame.bitangent(), color));
        }
        if h0 < 0.5 || h3 < 0.5 {
            target.push_quad(Quad::new(l3, l0, t0, t3, -frame.tangent(), color));
        }
        if h1 < 0.5 || h2 < 0.5 {
            target.push_quad(Quad::new(l1, l2, t2, t1, frame.tangent(), color));
        }
    }
}
