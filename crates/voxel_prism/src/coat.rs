use glam::Vec3;
use crate::{MeshTarget, Quad, WedgeHeading};

/// Pigment composition used by the Multi-Tool Coat Nozzle to spray a `SurfaceCoat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoatBlend {
    Strip,
    Primary(SurfaceCoat),
    Mixed(SurfaceCoat, SurfaceCoat),
}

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
    DeepViolet,
    IceCyan,
    MidnightNavy,
    MarsCrimson,
    CoralRose,
    OliveDrab,
    SandCream,
}

impl SurfaceCoat {
    /// Ordered catalog of all 15 spacecraft pigment coats (5 primaries + 10 nozzle-mixed blends).
    pub const PIGMENTS: [Self; 15] = [
        Self::Charcoal, Self::CeramicWhite, Self::SignalRed, Self::SafetyOrange, Self::HazardYellow,
        Self::HullBlue, Self::VerdigrisGreen, Self::AlloySlate, Self::DeepViolet, Self::IceCyan,
        Self::MidnightNavy, Self::MarsCrimson, Self::CoralRose, Self::OliveDrab, Self::SandCream,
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
            Self::DeepViolet => 9,
            Self::IceCyan => 10,
            Self::MidnightNavy => 11,
            Self::MarsCrimson => 12,
            Self::CoralRose => 13,
            Self::OliveDrab => 14,
            Self::SandCream => 15,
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
            9 => Self::DeepViolet,
            10 => Self::IceCyan,
            11 => Self::MidnightNavy,
            12 => Self::MarsCrimson,
            13 => Self::CoralRose,
            14 => Self::OliveDrab,
            15 => Self::SandCream,
            _ => Self::Bare,
        }
    }

    /// Packs this coat alongside a 2-bit `WedgeHeading` into a single backward-compatible stamp byte.
    pub const fn pack_heading(self, heading: WedgeHeading) -> u8 {
        (self.code() << 2) | (heading.code() & 0x03)
    }

    /// Extracts the `SurfaceCoat` from bits `2..=5` of a packed heading byte (`0` bits yield `Bare`).
    pub const fn from_packed(packed: u8) -> Self {
        Self::from_code((packed >> 2) & 0x0F)
    }

    /// True strictly when a pigment coat covers the underlying block material.
    pub const fn painted(self) -> bool {
        !matches!(self, Self::Bare)
    }

    /// Base pigment cartridge(s) blended on the fly by the Multi-Tool Coat Nozzle.
    pub const fn blend(self) -> CoatBlend {
        match self {
            Self::Bare => CoatBlend::Strip,
            Self::Charcoal => CoatBlend::Primary(Self::Charcoal),
            Self::CeramicWhite => CoatBlend::Primary(Self::CeramicWhite),
            Self::SignalRed => CoatBlend::Primary(Self::SignalRed),
            Self::HazardYellow => CoatBlend::Primary(Self::HazardYellow),
            Self::HullBlue => CoatBlend::Primary(Self::HullBlue),
            Self::SafetyOrange => CoatBlend::Mixed(Self::SignalRed, Self::HazardYellow),
            Self::VerdigrisGreen => CoatBlend::Mixed(Self::HullBlue, Self::HazardYellow),
            Self::AlloySlate => CoatBlend::Mixed(Self::Charcoal, Self::CeramicWhite),
            Self::DeepViolet => CoatBlend::Mixed(Self::SignalRed, Self::HullBlue),
            Self::IceCyan => CoatBlend::Mixed(Self::HullBlue, Self::CeramicWhite),
            Self::MidnightNavy => CoatBlend::Mixed(Self::HullBlue, Self::Charcoal),
            Self::MarsCrimson => CoatBlend::Mixed(Self::SignalRed, Self::Charcoal),
            Self::CoralRose => CoatBlend::Mixed(Self::SignalRed, Self::CeramicWhite),
            Self::OliveDrab => CoatBlend::Mixed(Self::HazardYellow, Self::Charcoal),
            Self::SandCream => CoatBlend::Mixed(Self::HazardYellow, Self::CeramicWhite),
        }
    }

    /// Returns the direct `SatchelManifest` canister item code (`48..=55`) when one exists.
    pub const fn canister_code(self) -> Option<u8> {
        match self {
            Self::Charcoal => Some(48),
            Self::CeramicWhite => Some(49),
            Self::SignalRed => Some(50),
            Self::SafetyOrange => Some(51),
            Self::HazardYellow => Some(52),
            Self::HullBlue => Some(53),
            Self::VerdigrisGreen => Some(54),
            Self::AlloySlate => Some(55),
            _ => None,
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
            1..=15 => (self.code() - 1) as i32,
            _ => 0,
        };
        Self::PIGMENTS[(current + delta).rem_euclid(len) as usize]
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
            Self::DeepViolet => Vec3::new(0.48, 0.22, 0.68),
            Self::IceCyan => Vec3::new(0.46, 0.78, 0.94),
            Self::MidnightNavy => Vec3::new(0.11, 0.17, 0.34),
            Self::MarsCrimson => Vec3::new(0.44, 0.10, 0.12),
            Self::CoralRose => Vec3::new(0.90, 0.54, 0.56),
            Self::OliveDrab => Vec3::new(0.38, 0.42, 0.18),
            Self::SandCream => Vec3::new(0.92, 0.86, 0.62),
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
            Self::DeepViolet => "DEEP VIOLET",
            Self::IceCyan => "ICE CYAN",
            Self::MidnightNavy => "MIDNIGHT NAVY",
            Self::MarsCrimson => "MARS CRIMSON",
            Self::CoralRose => "CORAL ROSE",
            Self::OliveDrab => "OLIVE DRAB",
            Self::SandCream => "SAND CREAM",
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
        if !self.coat.painted() {
            self.origin.push_quad(quad);
            return;
        }
        let coat = self.coat;
        let coated = quad.tinted(EMISSIVE_ACCENT_THRESHOLD, |col| {
            let luma = (col.x * 0.299 + col.y * 0.587 + col.z * 0.114).clamp(0.0, 1.0);
            coat.shaded_rgb(luma)
        });
        self.origin.push_quad(coated);
    }
}
