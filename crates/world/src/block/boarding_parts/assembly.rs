use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::{HatchAperture, LADDER_AMBER, LEAF_SLIDE_SPAN, MCRN_ORANGE};

/// Polymorphic upright walk-through (`1.00 m` 2-block opening in recessed `1.50 m × 2.45 m` bay) pressure hatch contract.
pub trait HatchAssembly {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget);
}

/// Core recessed pressure bulkhead frame (`0` fields).
pub(super) struct HatchFrame;

impl HatchAssembly for HatchFrame {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        aperture.emit_frame(frame, target);
    }
}

/// `HatchAssembly` decorator framing the recessed bulkhead with an Expanse hull-flush outer reveal collar (`1` field).
pub(super) struct RecessedBay<H> {
    inner: H,
}

impl<H: HatchAssembly> RecessedBay<H> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: H) -> Self {
        Self { inner }
    }
}

impl<H: HatchAssembly> HatchAssembly for RecessedBay<H> {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(aperture, frame, target);
        aperture.emit_recess_collar(frame, target);
    }
}

/// `HatchAssembly` decorator seating the inset sealed pressure door leaf and seal indicator (`1` field).
pub(super) struct SealedHatchLeaf<H> {
    inner: H,
}

impl<H: HatchAssembly> SealedHatchLeaf<H> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: H) -> Self {
        Self { inner }
    }
}

impl<H: HatchAssembly> HatchAssembly for SealedHatchLeaf<H> {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(aperture, frame, target);
        aperture.emit_leaf(0.0, 0.0, MCRN_ORANGE, frame, target);
        aperture.emit_seal_led(frame, target);
    }
}

/// Hermite smooth-step curve over a normalized `[0, 1]` phase (`1` field).
struct HermiteCurve {
    raw: f32,
}

impl HermiteCurve {
    const fn new(raw: f32) -> Self {
        Self { raw }
    }

    fn eased(self) -> f32 {
        let t = self.raw.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

/// `HatchAssembly` decorator driving 2-phase Expanse plug-pocket door kinematics (`2` fields).
pub(super) struct PlugPocketLeaf<H> {
    inner: H,
    progress: f32,
}

impl<H: HatchAssembly> PlugPocketLeaf<H> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: H, progress: f32) -> Self {
        Self { inner, progress }
    }

    /// Expanse 2-phase plug-pocket kinematics: Phase 1 (0..0.35) retracts inward; Phase 2 (0.35..1.0) slides sideways.
    fn offsets(&self) -> (f32, f32) {
        let p = self.progress.clamp(0.0, 1.0);
        let retract_t = HermiteCurve::new(p / 0.35).eased();
        let slide_t = HermiteCurve::new((p - 0.35) / 0.65).eased();
        (retract_t * 0.14, slide_t * LEAF_SLIDE_SPAN)
    }
}

impl<H: HatchAssembly> HatchAssembly for PlugPocketLeaf<H> {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(aperture, frame, target);
        let (inward, slide) = self.offsets();
        let stripe = if self.progress > 0.02 { LADDER_AMBER } else { MCRN_ORANGE };
        aperture.emit_leaf(inward, slide, stripe, frame, target);
    }
}
