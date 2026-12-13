use glam::Vec3;
use crate::{MeshTarget, Quad};
use super::wedge::WedgeHeading;

/// Immutable pigment finish applied onto any solid voxel block (`0` fields, `Copy + Eq`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceCoat {
    Bare,
    Charcoal,
    CeramicWhite,
    SignalRed,
    SafetyOrange,
    HazardYellow,
    HullBlue,
    VerdigrisGreen,
    AlloySlate,
}

impl SurfaceCoat {
    /// Ordered catalog of all 8 craftable spacecraft pigment coats (excluding `Bare`).
    pub const PIGMENTS: [Self; 8] = [
        Self::Charcoal,
        Self::CeramicWhite,
        Self::SignalRed,
        Self::SafetyOrange,
        Self::HazardYellow,
        Self::HullBlue,
        Self::VerdigrisGreen,
        Self::AlloySlate,
    ];

    /// Stable 6-bit wire code packed into the upper bits (`2..8`) of a block stamp's heading byte.
    pub const fn code(self) -> u8 {
        match self {
            Self::Bare => 0,
            Self::Charcoal => 1,
            Self::CeramicWhite => 2,
            Self::SignalRed => 3,
            Self::SafetyOrange => 4,
            Self::HazardYellow => 5,
            Self::HullBlue => 6,
            Self::VerdigrisGreen => 7,
            Self::AlloySlate => 8,
        }
    }

    /// Decodes a wire code back into its surface pigment coat.
    pub const fn from_code(code: u8) -> Self {
        match code {
            1 => Self::Charcoal,
            2 => Self::CeramicWhite,
            3 => Self::SignalRed,
            4 => Self::SafetyOrange,
            5 => Self::HazardYellow,
            6 => Self::HullBlue,
            7 => Self::VerdigrisGreen,
            8 => Self::AlloySlate,
            _ => Self::Bare,
        }
    }

    /// Packs this coat alongside a 2-bit `WedgeHeading` into a single backward-compatible stamp byte.
    pub const fn pack_heading(self, heading: WedgeHeading) -> u8 {
        (self.code() << 2) | (heading.code() & 0x03)
    }

    /// Extracts the `SurfaceCoat` from a packed heading byte (`0` bits yield `Bare`).
    pub const fn from_packed(packed: u8) -> Self {
        Self::from_code(packed >> 2)
    }

    /// True strictly when a pigment coat covers the underlying block material.
    pub const fn painted(self) -> bool {
        !matches!(self, Self::Bare)
    }

    /// Returns the `SatchelManifest` canister item code (`48..=55`) fueling this pigment coat.
    pub const fn canister_code(self) -> Option<u8> {
        match self {
            Self::Bare => None,
            Self::Charcoal => Some(48),
            Self::CeramicWhite => Some(49),
            Self::SignalRed => Some(50),
            Self::SafetyOrange => Some(51),
            Self::HazardYellow => Some(52),
            Self::HullBlue => Some(53),
            Self::VerdigrisGreen => Some(54),
            Self::AlloySlate => Some(55),
        }
    }

    /// Resolves a `SurfaceCoat` from a pigment canister item code (`48..=55`).
    pub const fn from_canister_code(code: u8) -> Option<Self> {
        match code {
            48 => Some(Self::Charcoal),
            49 => Some(Self::CeramicWhite),
            50 => Some(Self::SignalRed),
            51 => Some(Self::SafetyOrange),
            52 => Some(Self::HazardYellow),
            53 => Some(Self::HullBlue),
            54 => Some(Self::VerdigrisGreen),
            55 => Some(Self::AlloySlate),
            _ => None,
        }
    }

    /// Cycles to the next or previous pigment coat setting (excluding `Bare`).
    pub const fn cycled(self, delta: i32) -> Self {
        let len = Self::PIGMENTS.len() as i32;
        let current = match self.code() {
            1..=8 => (self.code() - 1) as i32,
            _ => 0,
        };
        let next = (current + delta).rem_euclid(len) as usize;
        Self::PIGMENTS[next]
    }

    /// Representative RGB swatch tone displayed on the Multi-Tool holo glass and canister band.
    pub const fn swatch_rgb(self) -> Vec3 {
        match self {
            Self::Bare => Vec3::new(0.84, 0.92, 0.98),
            Self::Charcoal => Vec3::new(0.06, 0.07, 0.09),
            Self::CeramicWhite => Vec3::new(0.90, 0.91, 0.93),
            Self::SignalRed => Vec3::new(0.78, 0.14, 0.14),
            Self::SafetyOrange => Vec3::new(0.92, 0.42, 0.10),
            Self::HazardYellow => Vec3::new(0.92, 0.76, 0.14),
            Self::HullBlue => Vec3::new(0.16, 0.42, 0.78),
            Self::VerdigrisGreen => Vec3::new(0.20, 0.58, 0.36),
            Self::AlloySlate => Vec3::new(0.46, 0.50, 0.56),
        }
    }

    /// Subtle beam and target-face tint projected by the Multi-Tool coat nozzle.
    pub const fn beam_tint(self) -> Vec3 {
        match self {
            Self::Bare => Vec3::new(0.88, 0.95, 1.00),
            Self::Charcoal => Vec3::new(0.32, 0.36, 0.44),
            other => other.swatch_rgb(),
        }
    }

    /// Shaded surface pigment color modulating underlying block luminance (`0.0..=1.0`).
    pub fn shaded_rgb(self, luma: f32) -> Vec3 {
        match self {
            Self::Bare => Vec3::splat(luma),
            Self::Charcoal => Vec3::new(0.08, 0.088, 0.102) + Vec3::new(0.10, 0.108, 0.122) * luma,
            other => other.swatch_rgb() * (0.48 + 0.52 * luma),
        }
    }

    /// Concise industrial caption identifying the active coat setting.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Bare => "STRIP COAT",
            Self::Charcoal => "MATTE BLACK",
            Self::CeramicWhite => "CERAMIC WHITE",
            Self::SignalRed => "SIGNAL RED",
            Self::SafetyOrange => "SAFETY ORANGE",
            Self::HazardYellow => "HAZARD YELLOW",
            Self::HullBlue => "COBALT BLUE",
            Self::VerdigrisGreen => "OXIDE GREEN",
            Self::AlloySlate => "ALLOY GREY",
        }
    }
}

const EMISSIVE_ACCENT_THRESHOLD: f32 = 0.08;

/// Pure-OOP `MeshTarget` decorator applying a `SurfaceCoat` pigment finish to emitted block quads (`2` fields).
pub struct CoatedMeshTarget<'a> {
    origin: &'a mut dyn MeshTarget,
    coat: SurfaceCoat,
}

impl<'a> CoatedMeshTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: &'a mut dyn MeshTarget, coat: SurfaceCoat) -> Self {
        Self { origin, coat }
    }
}

impl MeshTarget for CoatedMeshTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        if !self.coat.painted() || glow > EMISSIVE_ACCENT_THRESHOLD {
            self.origin.push_quad(quad);
            return;
        }
        let coat = self.coat;
        let coated = quad.transfer(|v0, v1, v2, v3, n, col| {
            let luma = (col.x * 0.299 + col.y * 0.587 + col.z * 0.114).clamp(0.0, 1.0);
            let shaded = coat.shaded_rgb(luma);
            Quad::glowing(v0, v1, v2, v3, n, shaded, glow)
        });
        self.origin.push_quad(coated);
    }
}
