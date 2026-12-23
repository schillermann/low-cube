use glam::Vec3;
use world::MeshTarget;
use crate::attire::{LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation};
use crate::menu::{HaloInkTarget, PixelStamp, TextInk};
use super::slab::{BeveledEdgeSlab, CrystalPlate, EdgeDiodeSlab, GlassSlab, SlabContour, SmokyWellSlab};
use super::slab_bands::{FooterBandSlab, HeaderBandSlab};

const SLAB_INK_Z: f32 = 0.014;

/// Focused contract for aligned Expanse handheld-tablet SDF typography.
pub(crate) trait TabletInk {
    fn center(&self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget);
    fn left(&self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget);
    fn right(&self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget);
}

/// Halo-free razor-sharp Expanse handheld-tablet SDF ink for dark obsidian wells (`1` private field).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SlabInk {
    stamp: PixelStamp,
}

impl SlabInk {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(stamp: PixelStamp) -> Self {
        Self { stamp }
    }

    /// High-legibility inventory dossier description scale (`0.00220 m` at `0.44 m` reading distance).
    pub(crate) const fn dossier(color: Vec3) -> Self {
        Self::new(PixelStamp::new(0.00220, 0.00220, color))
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

    /// Shrinks `nominal_cell` only when `text` would overflow `max_width`, keeping short labels at full crisp scale.
    pub(crate) fn fitted(text: &str, nominal_cell: f32, max_width: f32, color: Vec3) -> Self {
        let measured = PixelStamp::new(nominal_cell, nominal_cell, color).width_of(text);
        let cell = if measured > max_width && measured > 1e-5 {
            (nominal_cell * (max_width / measured)).max(0.00105)
        } else {
            nominal_cell
        };
        Self::new(PixelStamp::new(cell, cell, color))
    }

    /// Measures horizontal advance width of `text` in local tablet meters using the exact same SDF stamp.
    pub(crate) fn width_of(&self, text: &str) -> f32 {
        self.stamp.width_of(text)
    }
}

impl TabletInk for SlabInk {
    fn center(&self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.stamp.emit_on_frame(text, x, y, SLAB_INK_Z, frame, target);
    }

    fn left(&self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.stamp.emit_left_on_frame(text, x, y, SLAB_INK_Z, frame, target);
    }

    fn right(&self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.stamp.emit_right_on_frame(text, x, y, SLAB_INK_Z, frame, target);
    }
}

/// Pure-OOP `TabletInk` decorator layering `HaloInkTarget::daylight` contrast for clear glass panes (`1` private field).
#[derive(Clone, Copy, Debug)]
pub(crate) struct DaylightInk<I> {
    origin: I,
}

impl<I> DaylightInk<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: I) -> Self {
        Self { origin }
    }
}

impl<I: TabletInk> TabletInk for DaylightInk<I> {
    fn center(&self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let mut ink = HaloInkTarget::daylight(target);
        self.origin.center(text, x, y, frame, &mut ink);
    }

    fn left(&self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let mut ink = HaloInkTarget::daylight(target);
        self.origin.left(text, x, y, frame, &mut ink);
    }

    fn right(&self, text: &str, x: f32, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let mut ink = HaloInkTarget::daylight(target);
        self.origin.right(text, x, y, frame, &mut ink);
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

/// Milky frosted glass slab uniting a translucent frost-blue plate, bright ice-glass bevel walls, and diodes (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct NostromoGlassSlab {
    contour: SlabContour,
    accent: Vec3,
}

impl NostromoGlassSlab {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(contour: SlabContour, accent: Vec3) -> Self {
        Self { contour, accent }
    }
}

impl GlassSlab for NostromoGlassSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        EdgeDiodeSlab::new(
            BeveledEdgeSlab::new(
                CrystalPlate::nostromo(self.contour),
                self.contour,
                Vec3::new(0.84, 0.94, 1.00),
            ),
            self.contour,
            self.accent,
        )
        .emit(frame, target);
    }
}

/// Domain envelope composing handheld glass with smoky wells, header band, and footer band (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct BandedGlassSlab {
    contour: SlabContour,
    accent: Vec3,
}

impl BandedGlassSlab {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(contour: SlabContour, accent: Vec3) -> Self {
        Self { contour, accent }
    }

    /// Unified Expanse banded handheld glass slab shared by Crafting and Cargo Pod tablets.
    pub(crate) const fn expanse(accent: Vec3) -> Self {
        Self::new(SlabContour::handheld(), accent)
    }
}

impl GlassSlab for BandedGlassSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let plate = HandheldGlassSlab::new(self.contour, self.accent);
        FooterBandSlab::new(
            HeaderBandSlab::new(SmokyWellSlab::new(plate, self.contour, self.accent), self.contour),
            self.contour,
        )
        .emit(frame, target);
    }
}

/// Composite `GlassSlab` emitting an ordered slice of tablet layers onto one `LimbFrame` (`1` private field).
#[derive(Clone, Copy)]
pub(crate) struct SlabLayers<'a> {
    layers: &'a [&'a dyn GlassSlab],
}

impl<'a> SlabLayers<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(layers: &'a [&'a dyn GlassSlab]) -> Self {
        Self { layers }
    }
}

impl GlassSlab for SlabLayers<'_> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        for layer in self.layers {
            layer.emit(frame, target);
        }
    }
}

/// Lifted glass-slab presentation positioning any `GlassSlab` at eye level on the steady solid-glass pipeline (`2` private fields).
#[derive(Clone, Copy)]
pub(crate) struct PresentedSlab<'a> {
    origin: &'a dyn GlassSlab,
    presentation: TabletPresentation,
}

impl<'a> PresentedSlab<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: &'a dyn GlassSlab, presentation: TabletPresentation) -> Self {
        Self { origin, presentation }
    }

    /// Lifts the wrapped `GlassSlab` along its presentation arc into reading distance for `canvas`.
    pub(crate) fn present_for(
        &self,
        view_frame: &LimbFrame,
        canvas: crate::menu::AspectCanvas,
        target: &mut dyn MeshTarget,
    ) {
        let lifted = LiftedTabletFrame::new(
            ReadingTabletFrame::handheld_for(*view_frame, canvas),
            self.presentation,
        )
        .frame();
        self.origin.emit(&lifted, target);
    }
}
