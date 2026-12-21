use glam::{Vec2, Vec3};
use world::{MeshTarget, Quad};
use crate::attire::LimbFrame;
use super::slab::{GlassSlab, SlabContour};

const OUTER_GLOW: f32 = -8.46;
const INNER_GLOW: f32 = -8.38;
const LOGO_DEPTH: f32 = 0.0146;
/// Cool frosted silver-ice tone matching the laser-etched top-right emblem in `tablet.png`.
const OUTER_COLOR: Vec3 = Vec3::new(0.78, 0.86, 0.94);
const INNER_COLOR: Vec3 = Vec3::new(0.70, 0.80, 0.90);

/// Immutable 2D vector beam segment emitted onto a tablet `LimbFrame` (`4` private fields).
#[derive(Clone, Copy, Debug)]
struct LogoBeam {
    endpoints: (Vec2, Vec2),
    width: f32,
    color: Vec3,
    glow: f32,
}

impl LogoBeam {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(a: Vec2, b: Vec2, width: f32, color: Vec3, glow: f32) -> Self {
        Self { endpoints: (a, b), width, color, glow }
    }

    fn emit(self, frame: &LimbFrame, normal: Vec3, target: &mut dyn MeshTarget) {
        let (a, b) = self.endpoints;
        let dir = b - a;
        let len = dir.length().max(1e-5);
        let perp = Vec2::new(-dir.y / len, dir.x / len) * (self.width * 0.5);
        let (p0, p1, p2, p3) = (a - perp, b - perp, b + perp, a + perp);
        target.push_quad(Quad::glowing(
            frame.point(p0.x, p0.y, LOGO_DEPTH),
            frame.point(p1.x, p1.y, LOGO_DEPTH),
            frame.point(p2.x, p2.y, LOGO_DEPTH),
            frame.point(p3.x, p3.y, LOGO_DEPTH),
            normal,
            self.color,
            self.glow,
        ));
    }
}

/// Pure-OOP `GlassSlab` decorator stamping the 120°-symmetric isometric LOW CUBE logo top-right (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CubeLogoSlab<S> {
    origin: S,
    contour: SlabContour,
    center: (f32, f32),
    radius: f32,
}

impl<S> CubeLogoSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: S, contour: SlabContour, center: (f32, f32), radius: f32) -> Self {
        Self { origin, contour, center, radius }
    }

    /// Standard top-right Expanse badge placement for open-header tablets (Main Menu, Inventory, Controls).
    pub(crate) fn top_right(origin: S, contour: SlabContour) -> Self {
        let (rx, ry) = contour.measure(|x, y| (x, y));
        Self::new(origin, contour, (rx - 0.044, ry - 0.027), 0.016)
    }

    /// Compact top-right placement nested cleanly inside `HeaderBandSlab` (Crafting, Cargo Pod).
    pub(crate) fn in_header_band(origin: S, contour: SlabContour) -> Self {
        let (rx, ry) = contour.measure(|x, y| (x, y));
        Self::new(origin, contour, (rx - 0.036, ry - 0.024), 0.014)
    }
}

impl<S: GlassSlab> GlassSlab for CubeLogoSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let normal = self.contour.normal_on(frame);
        let center = Vec2::new(self.center.0, self.center.1);
        let r = self.radius;
        let (dx, dy) = (r * 0.866_025_4, r * 0.50);

        let v1 = Vec2::new(dx, dy);
        let v3 = Vec2::new(0.0, -r);
        let v5 = Vec2::new(-dx, dy);
        let v0 = v5 + v1;
        let v2 = v1 + v3;
        let v4 = v3 + v5;

        let ring = [
            center + v0,
            center + v1,
            center + v2,
            center + v3,
            center + v4,
            center + v5,
        ];
        for i in 0..ring.len() {
            LogoBeam::new(ring[i], ring[(i + 1) % ring.len()], r * 0.115, OUTER_COLOR, OUTER_GLOW)
                .emit(frame, normal, target);
        }
        for spoke in [v5, v1, v3] {
            LogoBeam::new(center, center + spoke, r * 0.090, INNER_COLOR, INNER_GLOW)
                .emit(frame, normal, target);
        }

        // Three 120°-symmetric detached inner L-chevrons (identical to `docs/images/logo.svg`).
        let (inset_hi, inset_lo) = (0.72_f32, 0.28_f32);
        let inner_w = r * 0.075;
        for (u, w) in [(v5, v1), (v1, v3), (v3, v5)] {
            let start = center + u * inset_lo + w * inset_hi;
            let corner = center + u * inset_hi + w * inset_hi;
            let end = center + u * inset_hi + w * inset_lo;
            LogoBeam::new(start, corner, inner_w, INNER_COLOR, INNER_GLOW).emit(frame, normal, target);
            LogoBeam::new(corner, end, inner_w, INNER_COLOR, INNER_GLOW).emit(frame, normal, target);
        }
    }
}
