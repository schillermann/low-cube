use std::f32::consts::TAU;
use world::{AimedFace, PlannedMount};

/// Duration in seconds for a Construct-mode holo block to rise from floor to full height before solidifying.
pub const CONSTRUCT_BUILD_SECS: f32 = 0.40;
/// Angular velocity (rad/s) of the bayonet nozzle attachment during excavation (`+`) and construction (`-`).
pub const NOZZLE_SPIN_RAD_PER_SEC: f32 = TAU * 1.5;

/// Polymorphic Multi-Tool beam state uniting dormant, excavation, and bottom-to-top construction phases.
#[derive(Clone, Copy, Debug)]
pub enum BeamStream {
    Dormant,
    Extracting {
        face: AimedFace,
        phase: f32,
        elapsed_secs: f32,
    },
    Constructing {
        mount: PlannedMount,
        progress: f32,
    },
}

impl BeamStream {
    pub const fn dormant() -> Self {
        Self::Dormant
    }

    pub const fn begin(face: AimedFace) -> Self {
        Self::Extracting { face, phase: 0.0, elapsed_secs: 0.0 }
    }

    pub const fn begin_construct(mount: PlannedMount) -> Self {
        Self::Constructing { mount, progress: 0.0 }
    }

    pub fn sustain(self, face: AimedFace, dt: f32) -> Self {
        match self {
            Self::Dormant | Self::Constructing { .. } => Self::begin(face),
            Self::Extracting { phase, elapsed_secs, .. } => Self::Extracting {
                face,
                phase: (phase + dt * 2.4) % 1.0,
                elapsed_secs: elapsed_secs + dt,
            },
        }
    }

    pub fn sustain_construct(self, mount: PlannedMount, dt: f32) -> (Self, Option<PlannedMount>) {
        let step = dt.max(0.0) / CONSTRUCT_BUILD_SECS;
        match self {
            Self::Constructing { mount: prev, progress } => {
                let same_cell = prev.cell_coordinates() == mount.cell_coordinates();
                let next = if same_cell { progress + step } else { step };
                if next >= 1.0 {
                    (Self::Dormant, Some(mount))
                } else {
                    (Self::Constructing { mount, progress: next }, None)
                }
            }
            Self::Dormant | Self::Extracting { .. } => (Self::Dormant, None),
        }
    }

    pub const fn cease(self) -> Self {
        Self::Dormant
    }

    pub const fn extracting(self) -> bool {
        matches!(self, Self::Extracting { .. })
    }

    pub const fn constructing(self) -> bool {
        matches!(self, Self::Constructing { .. })
    }

    pub const fn active_face(self) -> Option<(AimedFace, f32)> {
        match self {
            Self::Extracting { face, phase, .. } => Some((face, phase)),
            Self::Dormant | Self::Constructing { .. } => None,
        }
    }

    pub const fn active_build(self) -> Option<(PlannedMount, f32)> {
        match self {
            Self::Constructing { mount, progress } => Some((mount, progress)),
            Self::Dormant | Self::Extracting { .. } => None,
        }
    }

    /// Signed bayonet nozzle rotation delta in radians: positive when excavating, negative when constructing.
    pub fn spin_delta(self, dt: f32) -> f32 {
        match self {
            Self::Dormant => 0.0,
            Self::Extracting { .. } => NOZZLE_SPIN_RAD_PER_SEC * dt.max(0.0),
            Self::Constructing { .. } => -NOZZLE_SPIN_RAD_PER_SEC * dt.max(0.0),
        }
    }
}
