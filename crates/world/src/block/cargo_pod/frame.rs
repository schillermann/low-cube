use core::f32::consts::TAU;
use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::cell::GridCell;
use super::super::wedge::WedgeHeading;

/// Scalable orthonormal local frame of an Expanse zero-G cargo crate (`4` private fields).
/// Normalized coordinates: `x ∈ [-0.5, 0.5]`, `y ∈ [-0.5, 0.5]`, `z ∈ [0.0, 1.0]`.
#[derive(Clone, Copy)]
pub(super) struct CrateFrame {
    origin: Vec3,
    right: Vec3,
    forward: Vec3,
    up: Vec3,
}

impl CrateFrame {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: Vec3, right: Vec3, forward: Vec3, up: Vec3) -> Self {
        Self { origin, right, forward, up }
    }

    pub(super) fn mounted(cell: GridCell, floor_elev: f32, heading: WedgeHeading, frame: &SurfaceFrame) -> Self {
        let (uc, vc) = cell.center();
        let origin = frame.point_at(uc, vc, floor_elev);
        let up = frame.normal().normalize_or_zero();
        let forward = heading.forward_vector(frame).normalize_or_zero();
        let right = forward.cross(up).normalize_or_zero();
        let s = GridCell::SPAN;
        Self::new(origin, right * s, forward * s, up * s)
    }

    pub(super) fn from_bounds(bounds: [f32; 6], frame: &SurfaceFrame) -> Self {
        let [u0, u1, v0, v1, h0, h1] = bounds;
        let origin = frame.point_at((u0 + u1) * 0.5, (v0 + v1) * 0.5, h0);
        let tan = frame.tangent().normalize_or_zero();
        let bitan = frame.bitangent().normalize_or_zero();
        let up = frame.normal().normalize_or_zero();
        let (du, dv, dh) = ((u1 - u0).max(0.2), (v1 - v0).max(0.2), (h1 - h0).max(0.2));
        if du >= dv {
            Self::new(origin, tan * du, bitan * dv, up * dh)
        } else {
            Self::new(origin, bitan * dv, -tan * du, up * dh)
        }
    }

    pub(super) fn axes(&self) -> (Vec3, Vec3, Vec3, f32) {
        (
            self.right.normalize_or_zero(),
            self.forward.normalize_or_zero(),
            self.up.normalize_or_zero(),
            self.up.length(),
        )
    }

    pub(super) fn point(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.origin + self.right * x + self.forward * y + self.up * z
    }

    pub(super) fn emit_prism(&self, min: [f32; 3], max: [f32; 3], color: Vec3, target: &mut dyn MeshTarget) {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        let (b0, b1, b2, b3) = (
            self.point(x0, y0, z0),
            self.point(x1, y0, z0),
            self.point(x1, y1, z0),
            self.point(x0, y1, z0),
        );
        let (t0, t1, t2, t3) = (
            self.point(x0, y0, z1),
            self.point(x1, y0, z1),
            self.point(x1, y1, z1),
            self.point(x0, y1, z1),
        );
        let (rn, fn_, un, _) = self.axes();
        target.push_quad(Quad::new(t0, t1, t2, t3, un, color));
        target.push_quad(Quad::new(b0, b3, b2, b1, -un, color));
        target.push_quad(Quad::new(b0, b1, t1, t0, -fn_, color));
        target.push_quad(Quad::new(b2, b3, t3, t2, fn_, color));
        target.push_quad(Quad::new(b1, b2, t2, t1, rn, color));
        target.push_quad(Quad::new(b3, b0, t0, t3, -rn, color));
    }

    pub(super) fn emit_ring_disc(
        &self,
        center: [f32; 3],
        axes: (Vec3, Vec3, Vec3),
        radius: f32,
        color: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let (ax, ay, normal) = axes;
        let c = self.point(center[0], center[1], center[2]);
        let segs = 12usize;
        for i in 0..segs {
            let a0 = (i as f32) * TAU / (segs as f32);
            let a1 = ((i + 1) as f32) * TAU / (segs as f32);
            let p0 = c + (ax * a0.cos() + ay * a0.sin()) * radius;
            let p1 = c + (ax * a1.cos() + ay * a1.sin()) * radius;
            let quad = if glow > 0.01 {
                Quad::glowing(c, p0, p1, c, normal, color, glow)
            } else {
                Quad::new(c, p0, p1, c, normal, color)
            };
            target.push_quad(quad);
        }
    }
}
