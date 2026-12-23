use core::f32::consts::TAU;
use glam::Vec3;
use crate::{MeshTarget, Quad};
use super::{BulkheadFixture, BulkheadFrame};

const SLATE_FRAME: Vec3 = Vec3::new(0.08, 0.10, 0.13);
const MOUNT_STEEL: Vec3 = Vec3::new(0.15, 0.18, 0.22);
const RAIL_ALLOY: Vec3 = Vec3::new(0.28, 0.32, 0.38);

const BODY_HALF_W: f32 = 0.222;
const BODY_Z_BOT: f32 = 0.055;
const BODY_Z_TOP: f32 = 0.445;
const FACE_Y_BOT: f32 = 0.014;
const FACE_Y_TOP: f32 = 0.054;
const SLAB_DEPTH: f32 = 0.024;
const GLASS_INSET_X: f32 = 0.012;
const GLASS_INSET_Z: f32 = 0.014;

/// Immutable emissive MCRN tactical display ink (`2` private fields).
#[derive(Clone, Copy)]
pub(super) struct GlowInk {
    color: Vec3,
    glow: f32,
}

impl GlowInk {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(color: Vec3, glow: f32) -> Self {
        Self { color, glow }
    }

    pub(super) const fn obsidian(glow: f32) -> Self { Self::new(Vec3::new(0.015, 0.032, 0.068), glow) }
    pub(super) const fn navy(glow: f32) -> Self { Self::new(Vec3::new(0.028, 0.072, 0.155), glow) }
    pub(super) const fn blue(glow: f32) -> Self { Self::new(Vec3::new(0.08, 0.56, 1.00), glow) }
    pub(super) const fn cyan(glow: f32) -> Self { Self::new(Vec3::new(0.24, 0.86, 1.00), glow) }
    pub(super) const fn ice(glow: f32) -> Self { Self::new(Vec3::new(0.66, 0.95, 1.00), glow) }
    pub(super) const fn crimson(glow: f32) -> Self { Self::new(Vec3::new(0.94, 0.22, 0.42), glow) }
    pub(super) const fn amber(glow: f32) -> Self { Self::new(Vec3::new(0.96, 0.52, 0.16), glow) }

    pub(super) fn drive_accent(thrust: f32, guidance: bool) -> Self {
        if thrust > 0.12 {
            Self::crimson(0.98)
        } else if !guidance {
            Self::amber(0.98)
        } else {
            Self::cyan(0.98)
        }
    }

    fn paint_quad(self, corners: [Vec3; 4], normal: Vec3, target: &mut dyn MeshTarget) {
        let [p0, p1, p2, p3] = corners;
        target.push_quad(Quad::glowing(p0, p1, p2, p3, normal, self.color, self.glow));
    }
}

/// Focused 1-method contract for composable MCRN tablet glass display layers.
pub(super) trait TabletDisplay {
    fn paint(&self, surface: &TabletSurface, target: &mut dyn MeshTarget);
}

/// Ergonomically tilted 3D glass plane of a wall-mounted MCRN tactical tablet (`4` private fields).
pub(super) struct TabletSurface {
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    normal: Vec3,
}

impl TabletSurface {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: Vec3, right: Vec3, up: Vec3, normal: Vec3) -> Self {
        Self { origin, right, up, normal }
    }

    pub(super) fn mounted(wall: &BulkheadFrame) -> Self {
        let gx = BODY_HALF_W - GLASS_INSET_X;
        let z0 = BODY_Z_BOT + GLASS_INSET_Z;
        let z1 = BODY_Z_TOP - GLASS_INSET_Z;
        let span = BODY_Z_TOP - BODY_Z_BOT;
        let y0 = FACE_Y_BOT + (FACE_Y_TOP - FACE_Y_BOT) * ((z0 - BODY_Z_BOT) / span);
        let y1 = FACE_Y_BOT + (FACE_Y_TOP - FACE_Y_BOT) * ((z1 - BODY_Z_BOT) / span);
        let bl = wall.point(-gx, y0, z0);
        let br = wall.point(gx, y0, z0);
        let tl = wall.point(-gx, y1, z1);
        let right = br - bl;
        let up = tl - bl;
        let normal = right.cross(up).normalize_or_zero();
        Self::new(bl, right, up, normal)
    }

    fn pt(&self, u: f32, v: f32, lift: f32) -> Vec3 {
        self.origin + self.right * u + self.up * v + self.normal * lift
    }

    pub(super) fn emit_slate_body(&self, wall: &BulkheadFrame, target: &mut dyn MeshTarget) {
        let f0 = wall.point(-BODY_HALF_W, FACE_Y_BOT, BODY_Z_BOT);
        let f1 = wall.point(BODY_HALF_W, FACE_Y_BOT, BODY_Z_BOT);
        let f2 = wall.point(BODY_HALF_W, FACE_Y_TOP, BODY_Z_TOP);
        let f3 = wall.point(-BODY_HALF_W, FACE_Y_TOP, BODY_Z_TOP);
        let back = -self.normal * SLAB_DEPTH;
        let (b0, b1, b2, b3) = (f0 + back, f1 + back, f2 + back, f3 + back);
        let up_n = (f3 - f0).normalize_or_zero();
        let right_n = (f1 - f0).normalize_or_zero();

        target.push_quad(Quad::new(f0, f1, f2, f3, self.normal, SLATE_FRAME));
        target.push_quad(Quad::new(b1, b0, b3, b2, -self.normal, SLATE_FRAME));
        target.push_quad(Quad::new(f3, f2, b2, b3, up_n, MOUNT_STEEL));
        target.push_quad(Quad::new(b0, b1, f1, f0, -up_n, MOUNT_STEEL));
        target.push_quad(Quad::new(f1, b1, b2, f2, right_n, MOUNT_STEEL));
        target.push_quad(Quad::new(b0, f0, f3, b3, -right_n, MOUNT_STEEL));
    }

    pub(super) fn rect(&self, bounds: [f32; 4], lift: f32, ink: GlowInk, target: &mut dyn MeshTarget) {
        let [u0, v0, u1, v1] = bounds;
        let corners = [self.pt(u0, v0, lift), self.pt(u1, v0, lift), self.pt(u1, v1, lift), self.pt(u0, v1, lift)];
        ink.paint_quad(corners, self.normal, target);
    }

    pub(super) fn frame(
        &self,
        bounds: [f32; 4],
        thick_lift: (f32, f32),
        ink: GlowInk,
        target: &mut dyn MeshTarget,
    ) {
        let ([u0, v0, u1, v1], (thick, lift)) = (bounds, thick_lift);
        self.rect([u0, v0, u1, v0 + thick], lift, ink, target);
        self.rect([u0, v1 - thick, u1, v1], lift, ink, target);
        self.rect([u0, v0, u0 + thick, v1], lift, ink, target);
        self.rect([u1 - thick, v0, u1, v1], lift, ink, target);
    }

    pub(super) fn ring(
        &self,
        center_radii: [f32; 4],
        thick_lift: (f32, f32),
        ink: GlowInk,
        target: &mut dyn MeshTarget,
    ) {
        let segs = 12usize;
        let ([cu, cv, rx, ry], (thick, lift)) = (center_radii, thick_lift);
        let (ix, iy) = ((rx - thick).max(0.005), (ry - thick).max(0.005));
        for i in 0..segs {
            let a0 = (i as f32) * TAU / (segs as f32);
            let a1 = ((i + 1) as f32) * TAU / (segs as f32);
            let (c0, s0, c1, s1) = (a0.cos(), a0.sin(), a1.cos(), a1.sin());
            let corners = [
                self.pt(cu + ix * c0, cv + iy * s0, lift),
                self.pt(cu + rx * c0, cv + ry * s0, lift),
                self.pt(cu + rx * c1, cv + ry * s1, lift),
                self.pt(cu + ix * c1, cv + iy * s1, lift),
            ];
            ink.paint_quad(corners, self.normal, target);
        }
    }
}

/// Origin `TabletDisplay` painting the dark obsidian glass backing and combat-blue bezel (`0` fields).
pub(super) struct ObsidianGlass;

impl ObsidianGlass {
    pub(super) const fn new() -> Self {
        Self
    }
}

impl TabletDisplay for ObsidianGlass {
    fn paint(&self, surface: &TabletSurface, target: &mut dyn MeshTarget) {
        surface.rect([0.0, 0.0, 1.0, 1.0], 0.0015, GlowInk::obsidian(0.35), target);
        surface.frame([0.01, 0.01, 0.99, 0.99], (0.014, 0.003), GlowInk::blue(0.92), target);
    }
}

/// `TabletDisplay` layer painting the glowing MCRN top status header bar (`0` fields).
pub(super) struct HeaderStrip;

impl HeaderStrip {
    pub(super) const fn new() -> Self {
        Self
    }
}

impl TabletDisplay for HeaderStrip {
    fn paint(&self, surface: &TabletSurface, target: &mut dyn MeshTarget) {
        surface.rect([0.02, 0.925, 0.98, 0.965], 0.003, GlowInk::navy(0.65), target);
        surface.rect([0.035, 0.938, 0.28, 0.954], 0.0045, GlowInk::cyan(0.96), target);
        surface.rect([0.82, 0.938, 0.87, 0.954], 0.0045, GlowInk::ice(0.98), target);
        surface.rect([0.89, 0.938, 0.96, 0.954], 0.0045, GlowInk::cyan(0.95), target);
    }
}

/// Composite `TabletDisplay` painting an ordered slice of display layers onto one glass plane (`1` field).
pub(super) struct TabletLayers<'a> {
    layers: &'a [&'a dyn TabletDisplay],
}

impl<'a> TabletLayers<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(layers: &'a [&'a dyn TabletDisplay]) -> Self {
        Self { layers }
    }
}

impl TabletDisplay for TabletLayers<'_> {
    fn paint(&self, surface: &TabletSurface, target: &mut dyn MeshTarget) {
        for layer in self.layers {
            layer.paint(surface, target);
        }
    }
}

/// `BulkheadFixture` decorator mounting a tilted MCRN tablet chassis and painting its `TabletDisplay` (`2` fields).
pub(super) struct MountedTablet<P, D> {
    origin: P,
    display: D,
}

impl<P, D> MountedTablet<P, D> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: P, display: D) -> Self {
        Self { origin, display }
    }
}

impl<P: BulkheadFixture, D: TabletDisplay> BulkheadFixture for MountedTablet<P, D> {
    fn emit(&self, wall: &BulkheadFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(wall, target);
        wall.emit_prism([-0.08, 0.055, 0.16], [0.08, 0.125, 0.34], MOUNT_STEEL, target);
        wall.emit_prism([-0.16, 0.085, 0.11], [0.16, 0.125, 0.14], RAIL_ALLOY, target);
        wall.emit_prism([-0.16, 0.085, 0.36], [0.16, 0.125, 0.39], RAIL_ALLOY, target);

        let surface = TabletSurface::mounted(wall);
        surface.emit_slate_body(wall, target);
        self.display.paint(&surface, target);
    }
}
