use glam::Vec3;
use world::AimedFace;
use crate::attire::TabletPresentation;
use crate::menu::ScreenPoint;
use super::catalog::{ChamberAtmosphere, CrucibleSelection};

const FURNACE_LIFT_ORIGIN: f32 = 0.45;

/// Active `ArcFurnace` crucible session pairing selection, live chamber pressure, and world face (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct FurnaceBench {
    selection: CrucibleSelection,
    chamber: ChamberAtmosphere,
    face: AimedFace,
}

impl FurnaceBench {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        selection: CrucibleSelection,
        chamber: ChamberAtmosphere,
        face: AimedFace,
    ) -> Self {
        Self { selection, chamber, face }
    }

    pub(super) const fn selection(self) -> CrucibleSelection {
        self.selection
    }

    pub(super) const fn chamber(self) -> ChamberAtmosphere {
        self.chamber
    }

    pub(super) const fn face(self) -> AimedFace {
        self.face
    }

    pub(super) const fn with_selection(self, selection: CrucibleSelection) -> Self {
        Self::new(selection, self.chamber, self.face)
    }

    pub(super) const fn with_chamber(self, chamber: ChamberAtmosphere) -> Self {
        Self::new(self.selection, chamber, self.face)
    }

    pub(super) fn advanced(self, dt: f32) -> Self {
        Self::new(self.selection.advanced(dt), self.chamber, self.face)
    }

    pub(super) fn probe_point(self) -> Vec3 {
        self.face.surface_point(0.0, 0.0, 0.0)
    }
}

/// Polymorphic open/closed state of `ArcFurnaceOverlay` (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum FurnaceModalState {
    Closed(ScreenPoint),
    Open(FurnaceBench, ScreenPoint, TabletPresentation),
}

impl FurnaceModalState {
    const fn pointer(self) -> ScreenPoint {
        match self {
            Self::Closed(pt) | Self::Open(_, pt, _) => pt,
        }
    }

    pub(super) const fn closed(self) -> Self {
        Self::Closed(self.pointer())
    }

    pub(super) const fn opened(self, chamber: ChamberAtmosphere, face: AimedFace) -> Self {
        let bench = FurnaceBench::new(CrucibleSelection::initial(), chamber, face);
        Self::Open(bench, self.pointer(), TabletPresentation::new(FURNACE_LIFT_ORIGIN))
    }

    pub(super) const fn with_pointer(self, point: ScreenPoint) -> Self {
        match self {
            Self::Closed(_) => Self::Closed(point),
            Self::Open(bench, _, lift) => Self::Open(bench, point, lift),
        }
    }

    pub(super) const fn with_selection(self, selection: CrucibleSelection) -> Self {
        match self {
            Self::Closed(pt) => Self::Closed(pt),
            Self::Open(bench, pt, lift) => Self::Open(bench.with_selection(selection), pt, lift),
        }
    }

    pub(super) const fn with_chamber(self, chamber: ChamberAtmosphere) -> Self {
        match self {
            Self::Closed(pt) => Self::Closed(pt),
            Self::Open(bench, pt, lift) => Self::Open(bench.with_chamber(chamber), pt, lift),
        }
    }

    pub(super) fn stepped(self, dt: f32) -> Self {
        match self {
            Self::Closed(pt) => Self::Closed(pt),
            Self::Open(bench, pt, lift) => Self::Open(bench.advanced(dt), pt, lift.step_toward(true, dt)),
        }
    }
}
