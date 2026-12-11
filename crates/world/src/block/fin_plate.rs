use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::shape::VoxelShape;
use super::wedge::WedgeHeading;

const FIN_HALF_THICK: f32 = 0.055;

/// Centered thin vertical aerodynamic fin plate (`0.11 m` thick) for delta wings, canards, and keel spines (`1` field).
pub struct FinPlate {
    heading: WedgeHeading,
}

impl FinPlate {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    fn uv_bounds(&self, cell: GridCell) -> (f32, f32, f32, f32) {
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        let (uc, vc) = cell.center();
        match self.heading {
            WedgeHeading::East | WedgeHeading::West => (u0, u1, vc - FIN_HALF_THICK, vc + FIN_HALF_THICK),
            WedgeHeading::North | WedgeHeading::South => (uc - FIN_HALF_THICK, uc + FIN_HALF_THICK, v0, v1),
        }
    }

    fn centered_band(&self, local_u: f32, local_v: f32) -> bool {
        let half = FIN_HALF_THICK / GridCell::SPAN;
        match self.heading {
            WedgeHeading::East | WedgeHeading::West => (local_v - 0.5).abs() <= half,
            WedgeHeading::North | WedgeHeading::South => (local_u - 0.5).abs() <= half,
        }
    }
}

impl VoxelShape for FinPlate {
    fn elevation_at(&self, local_u: f32, local_v: f32) -> f32 {
        if self.centered_band(local_u, local_v) { GridCell::SPAN } else { 0.0 }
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
        let [b0, b1, b2, b3] = [
            frame.point_at(u0, v0, base_elevation), frame.point_at(u1, v0, base_elevation),
            frame.point_at(u1, v1, base_elevation), frame.point_at(u0, v1, base_elevation),
        ];
        let [t0, t1, t2, t3] = [
            frame.point_at(u0, v0, top), frame.point_at(u1, v0, top),
            frame.point_at(u1, v1, top), frame.point_at(u0, v1, top),
        ];
        target.push_quad(Quad::new(t0, t1, t2, t3, frame.normal(), color));
        target.push_quad(Quad::new(b0, b3, b2, b1, -frame.normal(), color));
        target.push_quad(Quad::new(b0, b1, t1, t0, -frame.bitangent(), color));
        target.push_quad(Quad::new(b2, b3, t3, t2, frame.bitangent(), color));
        target.push_quad(Quad::new(b1, b2, t2, t1, frame.tangent(), color));
        target.push_quad(Quad::new(b3, b0, t0, t3, -frame.tangent(), color));
    }
}

/// Aerodynamic sweep orientation of a centered `FinWedge` (`Leading` upper edge vs. `Trailing` lower edge).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FinSweep {
    Leading,
    Trailing,
}

impl FinSweep {
    const fn tip_elevation(self, base: f32, top: f32) -> f32 {
        match self {
            Self::Leading => base,
            Self::Trailing => top,
        }
    }

    fn slope_normal(self, heading: WedgeHeading, frame: &SurfaceFrame) -> Vec3 {
        let vertical = match self {
            Self::Leading => frame.normal(),
            Self::Trailing => -frame.normal(),
        };
        (vertical - heading.forward_vector(frame)).normalize_or_zero()
    }

    fn emit_caps(
        self,
        lo: [Vec3; 2],
        hi: [Vec3; 2],
        tip: [Vec3; 2],
        slope_n: Vec3,
        frame: &SurfaceFrame,
        color: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        match self {
            Self::Trailing => {
                target.push_quad(Quad::new(hi[0], hi[1], tip[1], tip[0], frame.normal(), color));
                target.push_quad(Quad::new(tip[0], tip[1], lo[1], lo[0], slope_n, color));
            }
            Self::Leading => {
                target.push_quad(Quad::new(lo[1], lo[0], tip[0], tip[1], -frame.normal(), color));
                target.push_quad(Quad::new(tip[0], tip[1], hi[1], hi[0], slope_n, color));
            }
        }
    }
}

/// Centered thin swept triangular fin wedge (`0.11 m` thick) for leading or trailing delta-wing edges (`2` fields).
pub struct FinWedge {
    heading: WedgeHeading,
    sweep: FinSweep,
}

impl FinWedge {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn with_sweep(heading: WedgeHeading, sweep: FinSweep) -> Self {
        Self { heading, sweep }
    }

    /// Swept upper leading-edge fin wedge rising toward `heading`.
    pub const fn leading(heading: WedgeHeading) -> Self {
        Self::with_sweep(heading, FinSweep::Leading)
    }

    /// Swept lower trailing-edge fin wedge hanging from the top and tapering toward `heading`.
    pub const fn trailing(heading: WedgeHeading) -> Self {
        Self::with_sweep(heading, FinSweep::Trailing)
    }
}

impl VoxelShape for FinWedge {
    fn elevation_at(&self, local_u: f32, local_v: f32) -> f32 {
        if !FinPlate::new(self.heading).centered_band(local_u, local_v) {
            return 0.0;
        }
        match self.sweep {
            FinSweep::Trailing => GridCell::SPAN,
            FinSweep::Leading => self.heading.elevation_at(local_u, local_v) * GridCell::SPAN,
        }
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
        let (u0, u1, v0, v1) = FinPlate::new(self.heading).uv_bounds(cell);
        let top = base_elevation + GridCell::SPAN;
        let tip_y = self.sweep.tip_elevation(base_elevation, top);
        let (lo_root, hi_root, tip_edge, n0) = match self.heading {
            WedgeHeading::East => (
                [frame.point_at(u1, v0, base_elevation), frame.point_at(u1, v1, base_elevation)],
                [frame.point_at(u1, v0, top), frame.point_at(u1, v1, top)],
                [frame.point_at(u0, v0, tip_y), frame.point_at(u0, v1, tip_y)],
                -frame.bitangent(),
            ),
            WedgeHeading::West => (
                [frame.point_at(u0, v1, base_elevation), frame.point_at(u0, v0, base_elevation)],
                [frame.point_at(u0, v1, top), frame.point_at(u0, v0, top)],
                [frame.point_at(u1, v1, tip_y), frame.point_at(u1, v0, tip_y)],
                frame.bitangent(),
            ),
            WedgeHeading::North => (
                [frame.point_at(u1, v1, base_elevation), frame.point_at(u0, v1, base_elevation)],
                [frame.point_at(u1, v1, top), frame.point_at(u0, v1, top)],
                [frame.point_at(u1, v0, tip_y), frame.point_at(u0, v0, tip_y)],
                frame.tangent(),
            ),
            WedgeHeading::South => (
                [frame.point_at(u0, v0, base_elevation), frame.point_at(u1, v0, base_elevation)],
                [frame.point_at(u0, v0, top), frame.point_at(u1, v0, top)],
                [frame.point_at(u0, v1, tip_y), frame.point_at(u1, v1, tip_y)],
                -frame.tangent(),
            ),
        };
        let root_n = self.heading.forward_vector(frame);
        let slope_n = self.sweep.slope_normal(self.heading, frame);
        target.push_quad(Quad::new(lo_root[0], lo_root[1], hi_root[1], hi_root[0], root_n, color));
        self.sweep.emit_caps(lo_root, hi_root, tip_edge, slope_n, frame, color, target);
        target.push_quad(Quad::new(lo_root[0], tip_edge[0], hi_root[0], hi_root[0], n0, color));
        target.push_quad(Quad::new(hi_root[1], tip_edge[1], lo_root[1], lo_root[1], -n0, color));
    }
}
