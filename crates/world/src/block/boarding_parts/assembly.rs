use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::{HatchAperture, LADDER_AMBER, LEAF_DROP_SPAN, LEAF_SLIDE_SPAN, MCRN_ORANGE};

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

/// `HatchAssembly` decorator adding the recessed deck threshold slot and vertical guide tracks (`1` field).
pub(super) struct FloorPocketSlot<H> {
    inner: H,
}

impl<H: HatchAssembly> FloorPocketSlot<H> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: H) -> Self {
        Self { inner }
    }
}

impl<H: HatchAssembly> HatchAssembly for FloorPocketSlot<H> {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(aperture, frame, target);
        aperture.emit_floor_pocket_slot(frame, target);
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

/// 2-phase Expanse plug-pocket phase decoder: Phase 1 (`0..0.35`) retracts inward; Phase 2 (`0.35..1.0`) travels (`1` field).
#[derive(Clone, Copy)]
struct PlugPhase {
    progress: f32,
}

impl PlugPhase {
    const fn new(progress: f32) -> Self {
        Self { progress }
    }

    fn retract_and_travel(self) -> (f32, f32) {
        let p = self.progress.clamp(0.0, 1.0);
        let retract = HermiteCurve::new(p / 0.35).eased() * 0.14;
        let travel = HermiteCurve::new((p - 0.35) / 0.65).eased();
        (retract, travel)
    }

    fn stripe_tone(self) -> glam::Vec3 {
        if self.progress > 0.02 { LADDER_AMBER } else { MCRN_ORANGE }
    }
}

/// `HatchAssembly` decorator driving 2-phase Expanse lateral plug-pocket door kinematics (`2` fields).
pub(super) struct PlugPocketLeaf<H> {
    inner: H,
    progress: f32,
}

impl<H: HatchAssembly> PlugPocketLeaf<H> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: H, progress: f32) -> Self {
        Self { inner, progress }
    }
}

impl<H: HatchAssembly> HatchAssembly for PlugPocketLeaf<H> {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(aperture, frame, target);
        let phase = PlugPhase::new(self.progress);
        let (inward, travel) = phase.retract_and_travel();
        aperture.emit_recessed_panel(inward, travel * LEAF_SLIDE_SPAN, 0.0, phase.stripe_tone(), frame, target);
    }
}

/// `HatchAssembly` decorator retracting a rigid pressure leaf straight inward and sinking it into the floor (`2` fields).
pub(super) struct FloorPocketLeaf<H> {
    inner: H,
    progress: f32,
}

impl<H: HatchAssembly> FloorPocketLeaf<H> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: H, progress: f32) -> Self {
        Self { inner, progress }
    }
}

impl<H: HatchAssembly> HatchAssembly for FloorPocketLeaf<H> {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(aperture, frame, target);
        let phase = PlugPhase::new(self.progress);
        let (inward, travel) = phase.retract_and_travel();
        aperture.emit_recessed_panel(inward, 0.0, travel * LEAF_DROP_SPAN, phase.stripe_tone(), frame, target);
    }
}

/// `HatchAssembly` decorator illuminating the emerald pressure-seal beacon when fully seated (`2` fields).
pub(super) struct SealBeacon<H> {
    inner: H,
    progress: f32,
}

impl<H: HatchAssembly> SealBeacon<H> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: H, progress: f32) -> Self {
        Self { inner, progress }
    }
}

impl<H: HatchAssembly> HatchAssembly for SealBeacon<H> {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(aperture, frame, target);
        if self.progress <= 0.001 {
            aperture.emit_seal_led(frame, target);
        }
    }
}
