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

/// Downward ground clearance of a deployed MCRN telescopic hydraulic landing strut in meters.
pub const LANDING_LEG_DROP: f32 = 0.88;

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
        let (hub_u, hub_v) = (uc - du * 0.06, vc - dv * 0.06);
        // Tall armored MCRN gear fairing pod bolted onto the lower booster flank
        BlockMedium::emit_box(
            hub_u - 0.16, hub_u + 0.16, hub_v - 0.16, hub_v + 0.16,
            floor_elev + 0.14, top + 0.58, frame, CHARCOAL, GUNMETAL, true, target,
        );
        BlockMedium::emit_box(
            hub_u - 0.13, hub_u + 0.13, hub_v - 0.13, hub_v + 0.13,
            top + 0.58, top + 0.80, frame, GUNMETAL, CHARCOAL, true, target,
        );
        BlockMedium::emit_box(
            hub_u - 0.17, hub_u + 0.17, hub_v - 0.17, hub_v + 0.17,
            floor_elev + 0.22, floor_elev + 0.30, frame, MCRN_ORANGE, MCRN_ORANGE, false, target,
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
        let (lu, lv) = (-dv, du);
        let (hub_u, hub_v) = (uc - du * 0.04, vc - dv * 0.04);
        let (foot_u, foot_v) = (uc + du * 0.78, vc + dv * 0.78);
        let pad_y = floor_elev - LANDING_LEG_DROP;
        let (mid_u, mid_v, mid_y) = (
            hub_u * 0.45 + foot_u * 0.55,
            hub_v * 0.45 + foot_v * 0.55,
            (top + 0.16) * 0.48 + (pad_y + 0.10) * 0.52,
        );
        // Heavy upper telescopic cylinder + lower chrome piston
        StrutRod::new(frame.point_at(hub_u, hub_v, top + 0.18), frame.point_at(mid_u, mid_v, mid_y), 0.082, GUNMETAL).emit(frame, target);
        StrutRod::new(frame.point_at(mid_u, mid_v, mid_y + 0.05), frame.point_at(foot_u, foot_v, pad_y + 0.08), 0.052, STEEL_ROD).emit(frame, target);
        // Twin A-frame diagonal stabilizer struts from inner engine skirt to ankle & mid-joint
        let (skirt_u, skirt_v, skirt_y) = (uc - du * 0.24, vc - dv * 0.24, floor_elev + 0.08);
        StrutRod::new(
            frame.point_at(skirt_u + lu * 0.11, skirt_v + lv * 0.11, skirt_y),
            frame.point_at(foot_u + lu * 0.06, foot_v + lv * 0.06, pad_y + 0.12),
            0.032, STEEL_ROD,
        ).emit(frame, target);
        StrutRod::new(
            frame.point_at(skirt_u - lu * 0.11, skirt_v - lv * 0.11, skirt_y),
            frame.point_at(foot_u - lu * 0.06, foot_v - lv * 0.06, pad_y + 0.12),
            0.032, STEEL_ROD,
        ).emit(frame, target);
        // Wide articulated MCRN landing footpad
        BlockMedium::emit_box(
            foot_u - 0.19, foot_u + 0.19, foot_v - 0.19, foot_v + 0.19,
            pad_y, pad_y + 0.075, frame, CHARCOAL, GUNMETAL, true, target,
        );
        BlockMedium::emit_box(
            foot_u - 0.09, foot_u + 0.09, foot_v - 0.09, foot_v + 0.09,
            pad_y + 0.075, pad_y + 0.15, frame, GUNMETAL, MCRN_ORANGE, false, target,
        );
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
        let (hub_u, hub_v) = (uc - du * 0.04, vc - dv * 0.04);
        let (stow_u, stow_v) = (uc + du * 0.08, vc + dv * 0.08);
        StrutRod::new(frame.point_at(hub_u, hub_v, top + 0.16), frame.point_at(stow_u, stow_v, floor_elev + 0.06), 0.064, GUNMETAL).emit(frame, target);
        BlockMedium::emit_box(
            stow_u - 0.14, stow_u + 0.14, stow_v - 0.14, stow_v + 0.14,
            floor_elev, floor_elev + 0.07, frame, CHARCOAL, GUNMETAL, true, target,
        );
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
