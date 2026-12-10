use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::timber_grain::BlockMedium;
use super::wedge::WedgeHeading;

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
const GUNMETAL: Vec3 = Vec3::new(0.18, 0.20, 0.23);
const STEEL_ROD: Vec3 = Vec3::new(0.62, 0.66, 0.72);
const MCRN_ORANGE: Vec3 = Vec3::new(0.84, 0.28, 0.11);
const VISOR_GLOW: Vec3 = Vec3::new(0.95, 0.56, 0.18);

/// Sculpted MCRN armored tactical visor / recessed nose sensor slit block (`1` field).
pub struct ArmoredViewportMesh {
    heading: WedgeHeading,
}

impl ArmoredViewportMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((u0, u1), (v0, v1), top) = (cell.u_bounds(), cell.v_bounds(), floor_elev + GridCell::SPAN);
        BlockMedium::emit_box(u0, u1, v0, v1, floor_elev, top, frame, CHARCOAL, GUNMETAL, true, target);
        BlockMedium::emit_box(
            u0 + 0.02, u1 - 0.02, v0 + 0.02, v1 - 0.02,
            floor_elev + 0.06, floor_elev + 0.12, frame, MCRN_ORANGE, MCRN_ORANGE, false, target,
        );
        let (p0, p1, p2, p3, n) = match self.heading {
            WedgeHeading::East => (
                frame.point_at(u1 + 0.006, v0 + 0.09, floor_elev + 0.20),
                frame.point_at(u1 + 0.006, v1 - 0.09, floor_elev + 0.20),
                frame.point_at(u1 + 0.006, v1 - 0.09, floor_elev + 0.36),
                frame.point_at(u1 + 0.006, v0 + 0.09, floor_elev + 0.36),
                frame.tangent(),
            ),
            WedgeHeading::West => (
                frame.point_at(u0 - 0.006, v1 - 0.09, floor_elev + 0.20),
                frame.point_at(u0 - 0.006, v0 + 0.09, floor_elev + 0.20),
                frame.point_at(u0 - 0.006, v0 + 0.09, floor_elev + 0.36),
                frame.point_at(u0 - 0.006, v1 - 0.09, floor_elev + 0.36),
                -frame.tangent(),
            ),
            WedgeHeading::North => (
                frame.point_at(u1 - 0.09, v1 + 0.006, floor_elev + 0.20),
                frame.point_at(u0 + 0.09, v1 + 0.006, floor_elev + 0.20),
                frame.point_at(u0 + 0.09, v1 + 0.006, floor_elev + 0.36),
                frame.point_at(u1 - 0.09, v1 + 0.006, floor_elev + 0.36),
                frame.bitangent(),
            ),
            WedgeHeading::South => (
                frame.point_at(u0 + 0.09, v0 - 0.006, floor_elev + 0.20),
                frame.point_at(u1 - 0.09, v0 - 0.006, floor_elev + 0.20),
                frame.point_at(u1 - 0.09, v0 - 0.006, floor_elev + 0.36),
                frame.point_at(u0 + 0.09, v0 - 0.006, floor_elev + 0.36),
                -frame.bitangent(),
            ),
        };
        target.push_quad(Quad::glowing(p0, p1, p2, p3, n, VISOR_GLOW, 0.72));
    }
}

/// Downward ground clearance of a deployed MCRN hydraulic landing strut in meters.
pub const LANDING_LEG_DROP: f32 = 0.24;

/// Polymorphic landing-gear strut geometry contract composed via decorators.
pub trait StrutAssembly {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget);
}

struct StrutHousing {
    heading: WedgeHeading,
}

impl StrutHousing {
    const fn new(heading: WedgeHeading) -> Self { Self { heading } }

    const fn axis_offset(&self) -> (f32, f32) {
        match self.heading {
            WedgeHeading::East => (1.0, 0.0),
            WedgeHeading::West => (-1.0, 0.0),
            WedgeHeading::North => (0.0, 1.0),
            WedgeHeading::South => (0.0, -1.0),
        }
    }
}

impl StrutAssembly for StrutHousing {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((uc, vc), top) = (cell.center(), floor_elev + GridCell::SPAN);
        let (du, dv) = self.axis_offset();
        let (hub_u, hub_v) = (uc - du * 0.14, vc - dv * 0.14);
        BlockMedium::emit_box(
            hub_u - 0.11, hub_u + 0.11, hub_v - 0.11, hub_v + 0.11,
            top - 0.18, top, frame, CHARCOAL, GUNMETAL, true, target,
        );
        BlockMedium::emit_box(
            hub_u - 0.08, hub_u + 0.08, hub_v - 0.08, hub_v + 0.08,
            top - 0.25, top - 0.17, frame, MCRN_ORANGE, MCRN_ORANGE, true, target,
        );
    }
}

struct StrutRod {
    a: Vec3,
    b: Vec3,
    radius: f32,
    color: Vec3,
}

impl StrutRod {
    const fn new(a: Vec3, b: Vec3, radius: f32, color: Vec3) -> Self {
        Self { a, b, radius, color }
    }

    fn emit(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let axis = (self.b - self.a).normalize_or_zero();
        let ref_up = if axis.dot(frame.tangent()).abs() < 0.85 { frame.tangent() } else { frame.bitangent() };
        let side_a = axis.cross(ref_up).normalize_or_zero() * self.radius;
        let side_b = axis.cross(side_a).normalize_or_zero() * self.radius;
        let ring = [side_a + side_b, -side_a + side_b, -side_a - side_b, side_a - side_b];
        for i in 0..4 {
            let j = (i + 1) % 4;
            let (p0, p1, p2, p3) = (self.a + ring[i], self.a + ring[j], self.b + ring[j], self.b + ring[i]);
            let norm = (p1 - p0).cross(p3 - p0).normalize_or_zero();
            target.push_quad(Quad::new(p0, p1, p2, p3, norm, self.color));
        }
    }
}

struct DeployedStrut<S> {
    inner: S,
    heading: WedgeHeading,
}

impl<S: StrutAssembly> DeployedStrut<S> {
    const fn new(inner: S, heading: WedgeHeading) -> Self { Self { inner, heading } }
}

impl<S: StrutAssembly> StrutAssembly for DeployedStrut<S> {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_gear(cell, floor_elev, frame, target);
        let ((uc, vc), top) = (cell.center(), floor_elev + GridCell::SPAN);
        let (du, dv) = StrutHousing::new(self.heading).axis_offset();
        let (hub_u, hub_v) = (uc - du * 0.14, vc - dv * 0.14);
        let (foot_u, foot_v) = (uc + du * 0.16, vc + dv * 0.16);
        let pad_y = floor_elev - LANDING_LEG_DROP;
        let (mid_u, mid_v, mid_y) = ((hub_u + foot_u) * 0.5, (hub_v + foot_v) * 0.5, (top - 0.22 + pad_y + 0.06) * 0.5);
        StrutRod::new(frame.point_at(hub_u, hub_v, top - 0.16), frame.point_at(mid_u, mid_v, mid_y), 0.055, GUNMETAL).emit(frame, target);
        StrutRod::new(frame.point_at(mid_u, mid_v, mid_y + 0.03), frame.point_at(foot_u, foot_v, pad_y + 0.05), 0.036, STEEL_ROD).emit(frame, target);
        StrutRod::new(frame.point_at(hub_u, hub_v, floor_elev + 0.10), frame.point_at(mid_u, mid_v, mid_y - 0.04), 0.028, CHARCOAL).emit(frame, target);
        BlockMedium::emit_box(foot_u - 0.12, foot_u + 0.12, foot_v - 0.12, foot_v + 0.12, pad_y, pad_y + 0.06, frame, CHARCOAL, GUNMETAL, true, target);
    }
}

struct StowedStrut<S> {
    inner: S,
    heading: WedgeHeading,
}

impl<S: StrutAssembly> StowedStrut<S> {
    const fn new(inner: S, heading: WedgeHeading) -> Self { Self { inner, heading } }
}

impl<S: StrutAssembly> StrutAssembly for StowedStrut<S> {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_gear(cell, floor_elev, frame, target);
        let ((uc, vc), top) = (cell.center(), floor_elev + GridCell::SPAN);
        let (du, dv) = StrutHousing::new(self.heading).axis_offset();
        let (hub_u, hub_v) = (uc - du * 0.14, vc - dv * 0.14);
        let (stow_u, stow_v) = (uc - du * 0.06, vc - dv * 0.06);
        StrutRod::new(frame.point_at(hub_u, hub_v, top - 0.18), frame.point_at(stow_u, stow_v, floor_elev + 0.10), 0.048, GUNMETAL).emit(frame, target);
        BlockMedium::emit_box(stow_u - 0.10, stow_u + 0.10, stow_v - 0.10, stow_v + 0.10, floor_elev + 0.04, floor_elev + 0.10, frame, CHARCOAL, GUNMETAL, true, target);
    }
}

/// Sculpted MCRN landing leg composing `StrutHousing` with `DeployedStrut` or `StowedStrut` decorators (`2` fields).
pub struct LandingLegMesh {
    heading: WedgeHeading,
    retracted: bool,
}

impl LandingLegMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_retracted(heading: WedgeHeading, retracted: bool) -> Self {
        Self { heading, retracted }
    }

    pub const fn new(heading: WedgeHeading) -> Self {
        Self::with_retracted(heading, false)
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let housing = StrutHousing::new(self.heading);
        if self.retracted {
            StowedStrut::new(housing, self.heading).emit_gear(cell, floor_elev, frame, target);
        } else {
            DeployedStrut::new(housing, self.heading).emit_gear(cell, floor_elev, frame, target);
        }
    }
}
