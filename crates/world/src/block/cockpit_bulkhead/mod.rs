mod cabinet;
mod fixtures;
mod overlays;
mod tablet;
#[cfg(test)]
mod tests;

use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::wedge::WedgeHeading;

pub use self::cabinet::CabinCabinetMesh;
pub use self::fixtures::{CabinLightMesh, CabinPanelMesh, WallConsoleMesh};

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);

/// Polymorphic interior bulkhead fixture mounted flush inside a `0.50 m` hull wall cell.
pub(in crate::block) trait BulkheadFixture {
    fn emit(&self, wall: &BulkheadFrame, target: &mut dyn MeshTarget);
}

/// Immutable orthonormal local frame of a hull bulkhead (`4` private fields).
/// `outward` points toward the exterior hull skin (`+0.25 m`); `-outward` faces into the cockpit.
#[derive(Clone, Copy)]
pub(in crate::block) struct BulkheadFrame {
    origin: Vec3,
    right: Vec3,
    outward: Vec3,
    up: Vec3,
}

impl BulkheadFrame {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(in crate::block) const fn new(origin: Vec3, right: Vec3, outward: Vec3, up: Vec3) -> Self {
        Self { origin, right, outward, up }
    }

    pub(in crate::block) fn mounted(cell: GridCell, floor_elev: f32, heading: WedgeHeading, frame: &SurfaceFrame) -> Self {
        let (uc, vc) = cell.center();
        let origin = frame.point_at(uc, vc, floor_elev);
        let up = frame.normal().normalize_or_zero();
        let outward = heading.forward_vector(frame).normalize_or_zero();
        let right = outward.cross(up).normalize_or_zero();
        Self::new(origin, right, outward, up)
    }

    pub(in crate::block) fn point(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.origin + self.right * x + self.outward * y + self.up * z
    }

    pub(in crate::block) fn emit_prism(&self, min: [f32; 3], max: [f32; 3], color: Vec3, target: &mut dyn MeshTarget) {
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
        target.push_quad(Quad::new(b0, b1, t1, t0, -self.outward, color));
        target.push_quad(Quad::new(b2, b3, t3, t2, self.outward, color));
        target.push_quad(Quad::new(b1, b2, t2, t1, self.right, color));
        target.push_quad(Quad::new(b3, b0, t0, t3, -self.right, color));
    }

    pub(in crate::block) fn emit_inward_glow(
        &self,
        x0: f32,
        x1: f32,
        y_face: f32,
        z0: f32,
        z1: f32,
        color: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let p0 = self.point(x0, y_face - 0.002, z0);
        let p1 = self.point(x1, y_face - 0.002, z0);
        let p2 = self.point(x1, y_face - 0.002, z1);
        let p3 = self.point(x0, y_face - 0.002, z1);
        target.push_quad(Quad::glowing(p0, p1, p2, p3, -self.outward, color, glow));
    }

    pub(in crate::block) fn emit_outward_glow(
        &self,
        x0: f32,
        x1: f32,
        y_face: f32,
        z0: f32,
        z1: f32,
        color: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let p0 = self.point(x1, y_face + 0.004, z0);
        let p1 = self.point(x0, y_face + 0.004, z0);
        let p2 = self.point(x0, y_face + 0.004, z1);
        let p3 = self.point(x1, y_face + 0.004, z1);
        target.push_quad(Quad::glowing(p0, p1, p2, p3, self.outward, color, glow));
    }
}

/// Airtight `0.125 m` exterior MCRN titanium hull plate backing any recessed cockpit fixture (`0` fields).
pub(in crate::block) struct ArmorBulkhead;

impl ArmorBulkhead {
    pub(in crate::block) const fn new() -> Self {
        Self
    }
}

impl BulkheadFixture for ArmorBulkhead {
    fn emit(&self, wall: &BulkheadFrame, target: &mut dyn MeshTarget) {
        wall.emit_prism([-0.25, 0.125, 0.00], [0.25, 0.25, 0.50], CHARCOAL, target);
    }
}
