use world::AimedFace;

/// Polymorphic Multi-Tool excavation beam state avoiding `active: bool` flags and dummy coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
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
            Self::Dormant => None,
            Self::Extracting { face, phase, .. } => Some((face, phase)),
        }
    }
}
