mod assembly;
#[cfg(test)]
mod tests;

use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::wedge::WedgeHeading;
use self::assembly::{ArmoredShell, ArmrestPods, GelCushions, GimbalPedestal};

const BOARDING_RECLINE_DEG: f32 = 14.0;
const HIGH_G_RECLINE_DEG: f32 = 64.0;
const PIVOT_Y: f32 = -0.02;
const PIVOT_Z: f32 = 0.28;

/// Polymorphic component of an Expanse-inspired gimbaled high-G crash couch.
pub(super) trait CouchPart {
    fn emit(&self, rig: &CouchFrame, target: &mut dyn MeshTarget);
}

/// Immutable orthonormal local frame of a crash couch (`4` private fields).
#[derive(Clone, Copy)]
pub(super) struct CouchFrame {
    origin: Vec3,
    right: Vec3,
    forward: Vec3,
    up: Vec3,
}

impl CouchFrame {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: Vec3, right: Vec3, forward: Vec3, up: Vec3) -> Self {
        Self { origin, right, forward, up }
    }

    pub(super) fn mounted(cell: GridCell, floor_elev: f32, heading: WedgeHeading, frame: &SurfaceFrame) -> Self {
        let (uc, vc) = cell.center();
        let origin = frame.point_at(uc, vc, floor_elev);
        let up = frame.normal().normalize_or_zero();
        let forward = heading.forward_vector(frame).normalize_or_zero();
        let right = forward.cross(up).normalize_or_zero();
        Self::new(origin, right, forward, up)
    }

    /// Returns a reclined child frame pivoted backward around the local right axis (`+rad` tilts backrest down).
    pub(super) fn tilted(&self, pivot_y: f32, pivot_z: f32, recline_rad: f32) -> Self {
        let (sin_r, cos_r) = recline_rad.sin_cos();
        let pivot = self.point(0.0, pivot_y, pivot_z);
        let next_fwd = (self.forward * cos_r + self.up * sin_r).normalize_or_zero();
        let next_up = (self.up * cos_r - self.forward * sin_r).normalize_or_zero();
        Self::new(pivot, self.right, next_fwd, next_up)
    }

    pub(super) fn point(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.origin + self.right * x + self.forward * y + self.up * z
    }

    pub(super) fn emit_prism(&self, min: [f32; 3], max: [f32; 3], color: Vec3, target: &mut dyn MeshTarget) {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        let b0 = self.point(x0, y0, z0);
        let b1 = self.point(x1, y0, z0);
        let b2 = self.point(x1, y1, z0);
        let b3 = self.point(x0, y1, z0);
        let t0 = self.point(x0, y0, z1);
        let t1 = self.point(x1, y0, z1);
        let t2 = self.point(x1, y1, z1);
        let t3 = self.point(x0, y1, z1);

        target.push_quad(Quad::new(t0, t1, t2, t3, self.up, color));
        target.push_quad(Quad::new(b0, b3, b2, b1, -self.up, color));
        target.push_quad(Quad::new(b0, b1, t1, t0, -self.forward, color));
        target.push_quad(Quad::new(b2, b3, t3, t2, self.forward, color));
        target.push_quad(Quad::new(b1, b2, t2, t1, self.right, color));
        target.push_quad(Quad::new(b3, b0, t0, t3, -self.right, color));
    }

    pub(super) fn emit_glow_cap(&self, min: [f32; 3], max: [f32; 3], color: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        let [x0, y0, _] = min;
        let [x1, y1, z1] = max;
        let t0 = self.point(x0, y0, z1 + 0.002);
        let t1 = self.point(x1, y0, z1 + 0.002);
        let t2 = self.point(x1, y1, z1 + 0.002);
        let t3 = self.point(x0, y1, z1 + 0.002);
        target.push_quad(Quad::glowing(t0, t1, t2, t3, self.up, color, glow));
    }

    pub(super) fn emit_strut(&self, a: [f32; 3], b: [f32; 3], half: f32, color: Vec3, target: &mut dyn MeshTarget) {
        let pa = self.point(a[0], a[1], a[2]);
        let pb = self.point(b[0], b[1], b[2]);
        let axis = (pb - pa).normalize_or_zero();
        let ref_v = if axis.dot(self.right).abs() < 0.9 { self.right } else { self.forward };
        let u = axis.cross(ref_v).normalize_or_zero() * half;
        let v = axis.cross(u).normalize_or_zero() * half;
        let ring = |c: Vec3| [c - u - v, c + u - v, c + u + v, c - u + v];
        let (ra, rb) = (ring(pa), ring(pb));
        for i in 0..4 {
            let j = (i + 1) % 4;
            let n = (ra[j] - ra[i]).cross(rb[i] - ra[i]).normalize_or_zero();
            target.push_quad(Quad::new(ra[i], ra[j], rb[j], rb[i], n, color));
        }
    }
}

/// Sculpted Expanse-inspired gimbaled high-G pilot crash couch (`3` private fields).
pub struct CrashCouchMesh {
    heading: WedgeHeading,
    recline_rad: f32,
    lit: bool,
}

impl CrashCouchMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading, recline_rad: f32, lit: bool) -> Self {
        Self { heading, recline_rad, lit }
    }

    /// Parked boarding posture (`14°` ergonomic recline, standby LEDs).
    pub fn parked(heading: WedgeHeading) -> Self {
        Self::new(heading, BOARDING_RECLINE_DEG.to_radians(), false)
    }

    /// Live in-flight posture reclined smoothly from `14°` (idle) to `64°` (full Epstein burn).
    pub fn in_flight(heading: WedgeHeading, throttle: f32) -> Self {
        let clamped = throttle.clamp(0.0, 1.0);
        let deg = BOARDING_RECLINE_DEG + (HIGH_G_RECLINE_DEG - BOARDING_RECLINE_DEG) * clamped;
        Self::new(heading, deg.to_radians(), true)
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let rig = CouchFrame::mounted(cell, floor_elev, self.heading, frame);
        let cradle = rig.tilted(PIVOT_Y, PIVOT_Z, self.recline_rad);
        let assembly = ArmrestPods::new(
            GelCushions::new(
                ArmoredShell::new(GimbalPedestal::new(), cradle),
                cradle,
            ),
            cradle,
            self.lit,
        );
        assembly.emit(&rig, target);
    }
}
