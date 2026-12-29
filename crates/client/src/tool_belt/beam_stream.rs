use std::f32::consts::TAU;
use world::AimedFace;

/// Angular velocity (rad/s) of the `CoreDrill` rotary chuck during active excavation.
pub const BIT_SPIN_RAD_PER_SEC: f32 = TAU * 1.5;

/// Polymorphic `CoreDrill` excavation stream uniting dormant and active rotary cutting phases.
#[derive(Clone, Copy, Debug)]
pub enum BeamStream {
    Dormant,
    Extracting {
        face: AimedFace,
        phase: f32,
        elapsed_secs: f32,
    },
}

impl BeamStream {
    pub const fn dormant() -> Self {
        Self::Dormant
    }

    pub const fn begin(face: AimedFace) -> Self {
        Self::Extracting { face, phase: 0.0, elapsed_secs: 0.0 }
    }

    pub fn sustain(self, face: AimedFace, dt: f32) -> Self {
        match self {
            Self::Dormant => Self::begin(face),
            Self::Extracting { phase, elapsed_secs, .. } => Self::Extracting {
                face,
                phase: (phase + dt * 2.4) % 1.0,
                elapsed_secs: elapsed_secs + dt,
            },
        }
    }

    pub const fn cease(self) -> Self {
        Self::Dormant
    }

    pub const fn extracting(self) -> bool {
        matches!(self, Self::Extracting { .. })
    }

    pub const fn active_face(self) -> Option<(AimedFace, f32)> {
        match self {
            Self::Extracting { face, phase, .. } => Some((face, phase)),
            Self::Dormant => None,
        }
    }

    /// Rotary chuck rotation delta in radians while actively excavating.
    pub fn spin_delta(self, dt: f32) -> f32 {
        match self {
            Self::Dormant => 0.0,
            Self::Extracting { .. } => BIT_SPIN_RAD_PER_SEC * dt.max(0.0),
        }
    }
}
