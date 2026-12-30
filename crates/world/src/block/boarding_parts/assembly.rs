use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::{HatchAperture, HatchFaction, LADDER_AMBER, LEAF_DROP_SPAN, LEAF_SLIDE_SPAN};

/// Polymorphic upright walk-through (`1.00 m` 2-block opening in recessed `1.50 m × 2.95 m` bay) pressure hatch contract.
pub trait HatchAssembly {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget);
}

/// Core recessed pressure bulkhead frame styled by Expanse faction (`1` field).
pub(super) struct HatchFrame {
    faction: HatchFaction,
}

impl HatchFrame {
    pub(super) const fn new(faction: HatchFaction) -> Self {
        Self { faction }
    }
}

impl HatchAssembly for HatchFrame {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        aperture.sculpture().emit_frame(self.faction.accent_tone(), frame, target);
    }
}

/// `HatchAssembly` part framing the recessed bulkhead with an Expanse hull-flush outer reveal collar (`0` fields).
pub(super) struct RecessedBay;

impl RecessedBay {
    /// Primary constructor initializing the reveal collar part.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl HatchAssembly for RecessedBay {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        aperture.sculpture().emit_recess_collar(frame, target);
    }
}

/// `HatchAssembly` part adding the recessed deck threshold slot and vertical guide tracks (`0` fields).
pub(super) struct FloorPocketSlot;

impl FloorPocketSlot {
    /// Primary constructor initializing the floor-pocket slot part.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl HatchAssembly for FloorPocketSlot {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        aperture.sculpture().emit_floor_pocket_slot(frame, target);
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

    fn stripe_tone(self, faction: HatchFaction) -> glam::Vec3 {
        if self.progress > 0.02 { LADDER_AMBER } else { faction.accent_tone() }
    }
}

/// `HatchAssembly` part driving 2-phase Expanse lateral plug-pocket door kinematics (`2` fields).
pub(super) struct PlugPocketLeaf {
    progress: f32,
    faction: HatchFaction,
}

impl PlugPocketLeaf {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(progress: f32, faction: HatchFaction) -> Self {
        Self { progress, faction }
    }
}

impl HatchAssembly for PlugPocketLeaf {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let phase = PlugPhase::new(self.progress);
        let (inward, travel) = phase.retract_and_travel();
        aperture.sculpture().emit_recessed_panel(inward, travel * LEAF_SLIDE_SPAN, 0.0, phase.stripe_tone(self.faction), frame, target);
    }
}

/// `HatchAssembly` part retracting a rigid pressure leaf straight inward and sinking it into the floor (`2` fields).
pub(super) struct FloorPocketLeaf {
    progress: f32,
    faction: HatchFaction,
}

impl FloorPocketLeaf {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(progress: f32, faction: HatchFaction) -> Self {
        Self { progress, faction }
    }
}

impl HatchAssembly for FloorPocketLeaf {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let phase = PlugPhase::new(self.progress);
        let (inward, travel) = phase.retract_and_travel();
        aperture.sculpture().emit_recessed_panel(inward, 0.0, travel * LEAF_DROP_SPAN, phase.stripe_tone(self.faction), frame, target);
    }
}

/// `HatchAssembly` part illuminating the emerald pressure-seal beacon when fully seated (`1` field).
pub(super) struct SealBeacon {
    progress: f32,
}

impl SealBeacon {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(progress: f32) -> Self {
        Self { progress }
    }
}

impl HatchAssembly for SealBeacon {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        if self.progress <= 0.001 {
            aperture.sculpture().emit_seal_led(frame, target);
        }
    }
}

/// `HatchAssembly` part sculpting the centered 1-block (`0.50 m × 0.50 m`) faction crane/bridge docking collar (`1` field).
pub(super) struct DockingCollar {
    faction: HatchFaction,
}

impl DockingCollar {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(faction: HatchFaction) -> Self {
        Self { faction }
    }
}

impl HatchAssembly for DockingCollar {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        aperture.sculpture().emit_docking_collar(self.faction, frame, target);
    }
}

/// Composite `HatchAssembly` emitting an ordered slice of hatch parts (`1` field).
pub(super) struct HatchParts<'a> {
    parts: &'a [&'a dyn HatchAssembly],
}

impl<'a> HatchParts<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(parts: &'a [&'a dyn HatchAssembly]) -> Self {
        Self { parts }
    }
}

impl HatchAssembly for HatchParts<'_> {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        for part in self.parts {
            part.emit_hatch(aperture, frame, target);
        }
    }
}
