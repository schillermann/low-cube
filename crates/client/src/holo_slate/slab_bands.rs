use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::attire::LimbFrame;
use super::slab::{GlassSlab, SlabContour};

const CAPTION_BAND_GLOW: f32 = -8.56;

/// Pure-OOP `GlassSlab` decorator adding a slim smoky-glass header capsule behind top tabs or title (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct HeaderBandSlab<S> {
    origin: S,
    contour: SlabContour,
}

impl<S> HeaderBandSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: S, contour: SlabContour) -> Self {
        Self { origin, contour }
    }
}

impl<S: GlassSlab> GlassSlab for HeaderBandSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(frame);
        let (x0, y0, x1, y1) = (-rx + 0.016, ry - 0.041, rx - 0.016, ry - 0.007);
        target.push_quad(Quad::glowing(
            frame.point(x0, y0, 0.0155),
            frame.point(x1, y0, 0.0155),
            frame.point(x1, y1, 0.0155),
            frame.point(x0, y1, 0.0155),
            normal,
            Vec3::new(0.02, 0.04, 0.06),
            CAPTION_BAND_GLOW,
        ));
    }
}

/// Pure-OOP `GlassSlab` decorator adding a slim smoky-glass footer capsule behind control prompts (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct FooterBandSlab<S> {
    origin: S,
    contour: SlabContour,
}

impl<S> FooterBandSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: S, contour: SlabContour) -> Self {
        Self { origin, contour }
    }
}

impl<S: GlassSlab> GlassSlab for FooterBandSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(frame);
        let (x0, y0, x1, y1) = (-rx + 0.014, -ry + 0.007, rx - 0.036, -ry + 0.030);
        target.push_quad(Quad::glowing(
            frame.point(x0, y0, 0.0155),
            frame.point(x1, y0, 0.0155),
            frame.point(x1, y1, 0.0155),
            frame.point(x0, y1, 0.0155),
            normal,
            Vec3::new(0.02, 0.04, 0.06),
            CAPTION_BAND_GLOW,
        ));
    }
}
