use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::holo_slate::{GlassSlab, SlabContour};
use crate::menu::{HaloInkTarget, PixelStamp};
use super::limb::LimbFrame;

const PILL_GLOW: f32 = -8.38;
const ACCENT_PILL_GLOW: f32 = -8.30;
const FRAME_GLOW: f32 = -8.26;
const FOOTER_WELL_GLOW: f32 = -8.52;

/// Immutable glowing glass rectangle positioned in local tablet coordinates (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct GlassTile {
    rect: (f32, f32, f32, f32),
    depth: f32,
    color: Vec3,
    glow: f32,
}

impl GlassTile {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(rect: (f32, f32, f32, f32), depth: f32, color: Vec3, glow: f32) -> Self {
        Self { rect, depth, color, glow }
    }

    pub(super) fn emit(self, frame: &LimbFrame, normal: Vec3, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = self.rect;
        target.push_quad(Quad::glowing(
            frame.point(x0, y0, self.depth),
            frame.point(x1, y0, self.depth),
            frame.point(x1, y1, self.depth),
            frame.point(x0, y1, self.depth),
            normal,
            self.color,
            self.glow,
        ));
    }
}

/// `GlassSlab` decorator layering top-left status pips and the translucent blue Expanse header pill (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct InventoryHeaderSlab<S> {
    origin: S,
    contour: SlabContour,
    accent: Vec3,
}

impl<S> InventoryHeaderSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S, contour: SlabContour, accent: Vec3) -> Self {
        Self { origin, contour, accent }
    }
}

impl<S: GlassSlab> GlassSlab for InventoryHeaderSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(frame);
        let top_mid = ry - 0.027;
        for tile in [
            GlassTile::new((-rx + 0.018, top_mid - 0.007, -rx + 0.032, top_mid + 0.007), 0.0152, Vec3::new(0.76, 0.90, 1.0), ACCENT_PILL_GLOW),
            GlassTile::new((-rx + 0.038, top_mid - 0.007, -rx + 0.052, top_mid + 0.007), 0.0152, Vec3::new(1.0, 0.62, 0.20), ACCENT_PILL_GLOW),
            GlassTile::new((-rx + 0.058, top_mid - 0.007, -rx + 0.072, top_mid + 0.007), 0.0152, self.accent, ACCENT_PILL_GLOW),
            GlassTile::new((-rx + 0.084, top_mid - 0.013, rx - 0.076, top_mid + 0.013), 0.0152, Vec3::new(0.14, 0.46, 0.80), PILL_GLOW),
        ] {
            tile.emit(frame, normal, target);
        }
        let mut ink = HaloInkTarget::daylight(target);
        PixelStamp::new(0.0020, 0.0020, Vec3::new(0.92, 0.98, 1.0)).emit_on_frame(
            "INVENTORY // CARGO MANIFEST",
            0.004,
            top_mid,
            0.014,
            frame,
            &mut ink,
        );
    }
}

/// `GlassSlab` decorator stamping the upper-right octagonal Expanse circular seal emblem (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct InventoryEmblemSlab<S> {
    origin: S,
    contour: SlabContour,
    accent: Vec3,
}

impl<S> InventoryEmblemSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S, contour: SlabContour, accent: Vec3) -> Self {
        Self { origin, contour, accent }
    }
}

impl<S: GlassSlab> GlassSlab for InventoryEmblemSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(frame);
        let (cx, cy) = (rx - 0.044, ry - 0.027);
        let (segments, r_in, r_out) = (8usize, 0.011_f32, 0.015_f32);
        for i in 0..segments {
            let a0 = (i as f32) * std::f32::consts::TAU / (segments as f32);
            let a1 = ((i + 1) as f32) * std::f32::consts::TAU / (segments as f32);
            let (c0, s0, c1, s1) = (a0.cos(), a0.sin(), a1.cos(), a1.sin());
            target.push_quad(Quad::glowing(
                frame.point(cx + c0 * r_in, cy + s0 * r_in, 0.0150),
                frame.point(cx + c0 * r_out, cy + s0 * r_out, 0.0150),
                frame.point(cx + c1 * r_out, cy + s1 * r_out, 0.0150),
                frame.point(cx + c1 * r_in, cy + s1 * r_in, 0.0150),
                normal,
                self.accent * 0.88,
                FRAME_GLOW,
            ));
        }
        GlassTile::new(
            (cx - 0.004, cy - 0.004, cx + 0.004, cy + 0.004),
            0.0148,
            Vec3::new(0.78, 0.95, 1.0),
            ACCENT_PILL_GLOW,
        )
        .emit(frame, normal, target);
    }
}

/// `GlassSlab` decorator adding the bottom Expanse control strip and quick-tag pill (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct InventoryFooterSlab<S> {
    origin: S,
    contour: SlabContour,
}

impl<S> InventoryFooterSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S, contour: SlabContour) -> Self {
        Self { origin, contour }
    }
}

impl<S: GlassSlab> GlassSlab for InventoryFooterSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(frame);
        let (foot_y0, foot_y1) = (-ry + 0.010, -ry + 0.034);
        GlassTile::new((-rx + 0.024, foot_y0, rx - 0.044, foot_y1), 0.0154, Vec3::new(0.02, 0.05, 0.09), FOOTER_WELL_GLOW)
            .emit(frame, normal, target);
        GlassTile::new((-rx + 0.024, foot_y0, -rx + 0.078, foot_y1), 0.0151, Vec3::new(0.20, 0.64, 0.96), ACCENT_PILL_GLOW)
            .emit(frame, normal, target);
        let foot_mid = (foot_y0 + foot_y1) * 0.5;
        let mut ink = HaloInkTarget::daylight(target);
        PixelStamp::new(0.00145, 0.00145, Vec3::new(0.95, 0.99, 1.0))
            .emit_on_frame("CTRL", -rx + 0.051, foot_mid, 0.014, frame, &mut ink);
        PixelStamp::new(0.00150, 0.00150, Vec3::new(0.56, 0.92, 1.0)).emit_left_on_frame(
            "WASD: SELECT   ENTER: MULTI-TOOL HOLOGRAM   ESC: CLOSE",
            -rx + 0.088,
            foot_mid,
            0.014,
            frame,
            &mut ink,
        );
    }
}
