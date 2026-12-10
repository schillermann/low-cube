use glam::Vec3;
use world::MeshTarget;
use crate::attire::{LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation};
use crate::menu::{HaloInkTarget, PixelStamp};
use super::slab::{BeveledEdgeSlab, CrystalPlate, EdgeDiodeSlab, GlassSlab, SlabContour};
use super::solid_glass::{SteadyInkTarget, SteadyPaneTarget, SteadyRadianceTarget};

const SLAB_INK_Z: f32 = 0.014;

/// Decorator over `PixelStamp` enforcing unified Expanse handheld-tablet typography and daylight halo contrast (`1` private field).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SlabInk {
    stamp: PixelStamp,
}

impl SlabInk {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(stamp: PixelStamp) -> Self {
        Self { stamp }
    }

    /// Unified handheld-tablet heading scale (`0.00210 m` at `0.44 m` reading distance).
    pub(crate) const fn heading(color: Vec3) -> Self {
        Self::new(PixelStamp::new(0.00210, 0.00210, color))
    }

    /// Unified handheld-tablet list/shortcut row scale (`0.00180 m` at `0.44 m` reading distance).
    pub(crate) const fn row(color: Vec3) -> Self {
        Self::new(PixelStamp::new(0.00180, 0.00180, color))
    }

    /// Unified handheld-tablet body/footer copy scale (`0.00165 m` at `0.44 m` reading distance).
    pub(crate) const fn body(color: Vec3) -> Self {
        Self::new(PixelStamp::new(0.00165, 0.00165, color))
    }

    /// Unified handheld-tablet badge/metadata scale (`0.00150 m` at `0.44 m` reading distance).
    pub(crate) const fn meta(color: Vec3) -> Self {
        Self::new(PixelStamp::new(0.00150, 0.00150, color))
    }

    /// Compact two-line preview brief scale fitting the narrow Crafting preview card (`0.00125 m`).
    pub(crate) const fn brief(color: Vec3) -> Self {
        Self::new(PixelStamp::new(0.00125, 0.00125, color))
    }

    pub(crate) fn center(self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let mut ink = HaloInkTarget::daylight(target);
        self.stamp.emit_on_frame(text, x, y, SLAB_INK_Z, frame, &mut ink);
    }

    pub(crate) fn left(self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let mut ink = HaloInkTarget::daylight(target);
        self.stamp.emit_left_on_frame(text, x, y, SLAB_INK_Z, frame, &mut ink);
    }

    pub(crate) fn right(self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let mut ink = HaloInkTarget::daylight(target);
        self.stamp.emit_right_on_frame(text, x, y, SLAB_INK_Z, frame, &mut ink);
    }
}

/// Composed physical Expanse glass slab uniting crystal pane, beveled walls, and edge diodes (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct HandheldGlassSlab {
    contour: SlabContour,
    accent: Vec3,
}

impl HandheldGlassSlab {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(contour: SlabContour, accent: Vec3) -> Self {
        Self { contour, accent }
    }

    /// Unified Expanse handheld slab shared by Inventory, Crafting, and Controls tablets.
    pub(crate) const fn expanse(accent: Vec3) -> Self {
        Self::new(SlabContour::handheld(), accent)
    }
}

impl GlassSlab for HandheldGlassSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        EdgeDiodeSlab::new(
            BeveledEdgeSlab::new(
                CrystalPlate::expanse(self.contour),
                self.contour,
                Vec3::new(0.82, 0.95, 1.0),
            ),
            self.contour,
            self.accent,
        )
        .emit(frame, target);
    }
}

/// Pure-OOP decorator lifting any `GlassSlab` into eye-level reading position on the steady solid-glass pipeline (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct PresentedSlab<S> {
    origin: S,
    presentation: TabletPresentation,
}

impl<S> PresentedSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: S, presentation: TabletPresentation) -> Self {
        Self { origin, presentation }
    }
}

impl<S: GlassSlab> PresentedSlab<S> {
    /// Lifts the wrapped `GlassSlab` along its presentation arc and renders it onto steady solid-glass targets.
    pub(crate) fn present(&self, view_frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let mut glass = SteadyInkTarget::new(SteadyPaneTarget::new(
            SteadyRadianceTarget::new(target),
        ));
        let lifted = LiftedTabletFrame::new(
            ReadingTabletFrame::handheld(*view_frame),
            self.presentation,
        )
        .frame();
        self.origin.emit(&lifted, &mut glass);
    }
}
