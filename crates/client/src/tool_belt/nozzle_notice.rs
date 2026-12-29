use std::f32::consts::TAU;
use glam::Vec3;
use world::{AimedFace, BlockMedium, MeshTarget, SatchelManifest, SurfaceCoat};
use crate::attire::DrillBit;
use crate::avatar::Avatar;
use crate::holo_slate::SightCapture;
use crate::menu::{PixelStamp, ScreenBounds};
use super::beam_stream::BeamStream;
use super::coat_action::CoatAction;

const NOTICE_DURATION_SECS: f32 = 5.0;

/// Polymorphic HUD guidance notice explaining which `CoreDrill` bit unlocks an aimed ore block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BitNotice {
    Silent,
    Active {
        ore: BlockMedium,
        required: DrillBit,
        owned: bool,
        remaining: f32,
    },
}

impl BitNotice {
    pub const fn silent() -> Self {
        Self::Silent
    }

    pub fn for_ore(ore: BlockMedium, manifest: &SatchelManifest) -> Self {
        let required = match ore {
            BlockMedium::GoldOre | BlockMedium::TitaniumHull => DrillBit::PlasmaCutter,
            BlockMedium::CrustRock
            | BlockMedium::VitrifiedBasalt
            | BlockMedium::AlloyHull
            | BlockMedium::CarbonSilicate => DrillBit::CarbideBore,
            _ => return Self::Silent,
        };
        Self::Active {
            ore,
            required,
            owned: required.owned_in(manifest),
            remaining: NOTICE_DURATION_SECS,
        }
    }

    pub fn advance(self, dt: f32) -> Self {
        match self {
            Self::Silent => Self::Silent,
            Self::Active { ore, required, owned, remaining } => {
                let next = remaining - dt.max(0.0);
                if next <= 0.0 {
                    Self::Silent
                } else {
                    Self::Active { ore, required, owned, remaining: next }
                }
            }
        }
    }

    pub const fn reconcile_bit(self, mounted: DrillBit) -> Self {
        match self {
            Self::Active { ore, .. } if ore.yields_to(mounted.mining_edge()) => Self::Silent,
            other => other,
        }
    }

    #[cfg(test)]
    pub const fn active(self) -> bool {
        matches!(self, Self::Active { .. })
    }

    fn lines(self, bit_key: &str, satchel_key: &str) -> Option<(String, String)> {
        let Self::Active { ore, required, owned, .. } = self else {
            return None;
        };
        let ore_name = match ore {
            BlockMedium::CrustRock => "CRUST ROCK",
            BlockMedium::VitrifiedBasalt => "VITRIFIED BASALT",
            BlockMedium::AlloyHull => "ALLOY HULL",
            BlockMedium::CarbonSilicate => "CARBON LACE",
            BlockMedium::GoldOre => "GOLD ORE",
            BlockMedium::TitaniumHull => "TITANIUM HULL",
            _ => return None,
        };
        let bit_name = match required {
            DrillBit::CarbideBore => "CARBIDE BORE",
            DrillBit::PlasmaCutter => "PLASMA CUTTER",
            DrillBit::RegolithBit => return None,
        };
        let headline = format!("{bit_name} REQUIRED FOR {ore_name}");
        let action = if owned {
            format!("PRESS [{bit_key}] OR [{satchel_key}] TO MOUNT {bit_name}")
        } else {
            format!("FABRICATE {bit_name} AT ASSEMBLY BENCH")
        };
        Some((headline, action))
    }

    #[cfg(test)]
    pub fn captions(self, bit_key: &str, satchel_key: &str) -> Option<(String, String)> {
        self.lines(bit_key, satchel_key)
    }

    pub fn emit_hud(self, bit_key: &str, satchel_key: &str, target: &mut dyn MeshTarget) {
        let Some((headline, action)) = self.lines(bit_key, satchel_key) else {
            return;
        };
        let pill = ScreenBounds::new(-0.78, -0.58, 0.78, -0.40);
        pill.emit_framed(
            Vec3::new(0.11, 0.04, 0.05),
            Vec3::new(0.96, 0.24, 0.22),
            0.006,
            target,
        );
        PixelStamp::new(0.0044, 0.0078, Vec3::new(1.00, 0.36, 0.32))
            .emit_centered(&headline, 0.0, -0.465, target);
        PixelStamp::new(0.0040, 0.0072, Vec3::new(0.98, 0.86, 0.42))
            .emit_centered(&action, 0.0, -0.525, target);
    }
}

/// Immutable tool-belt operating state uniting `CoatGun` pigment selection, `CoreDrill` stream, bit notice, and chuck spin (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct ToolDeck {
    coat: CoatAction,
    stream: BeamStream,
    notice: BitNotice,
    bit_spin: f32,
}

impl ToolDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_spin(
        coat: CoatAction,
        stream: BeamStream,
        notice: BitNotice,
        bit_spin: f32,
    ) -> Self {
        Self { coat, stream, notice, bit_spin }
    }

    pub const fn ready() -> Self {
        Self::with_spin(
            CoatAction::apply(SurfaceCoat::Charcoal),
            BeamStream::dormant(),
            BitNotice::silent(),
            0.0,
        )
    }

    pub const fn active_coat(self) -> SurfaceCoat {
        self.coat.effective_coat()
    }

    pub const fn toggled_coat_action(self) -> Self {
        Self::with_spin(self.coat.toggled(), self.stream.cease(), self.notice, self.bit_spin)
    }

    pub fn cycled_owned_coat(self, delta: i32, manifest: &SatchelManifest) -> Self {
        Self::with_spin(
            self.coat.cycled_owned(delta, manifest),
            self.stream.cease(),
            self.notice,
            self.bit_spin,
        )
    }

    pub fn reconcile_coat(self, manifest: &SatchelManifest) -> Self {
        Self::with_spin(self.coat.reconciled(manifest), self.stream, self.notice, self.bit_spin)
    }

    pub fn try_pipette(self, origin: &dyn Avatar, world: &dyn world::PlanetaryWorld) -> (Self, bool) {
        let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
        let Some(sampled) = world.aimed_surface_coat(eye, forward) else {
            return (self, false);
        };
        let manifest = origin.snapshot_manifest();
        match self.coat.picked(sampled, &manifest) {
            Some(next) => (Self::with_spin(next, self.stream.cease(), self.notice, self.bit_spin), true),
            None => (self, true),
        }
    }

    pub const fn with_stream(self, face: AimedFace) -> Self {
        Self::with_spin(self.coat, BeamStream::begin(face), self.notice, self.bit_spin)
    }

    pub fn sustained_stream(self, face: AimedFace, dt: f32) -> Self {
        let next_stream = self.stream.sustain(face, dt);
        let next_spin = (self.bit_spin + next_stream.spin_delta(dt)).rem_euclid(TAU);
        Self::with_spin(self.coat, next_stream, self.notice, next_spin)
    }

    pub const fn without_stream(self) -> Self {
        Self::with_spin(self.coat, self.stream.cease(), self.notice, self.bit_spin)
    }

    pub const fn reset(self) -> Self {
        Self::with_spin(self.coat, BeamStream::dormant(), BitNotice::silent(), 0.0)
    }

    pub const fn extracting(self) -> bool {
        self.stream.extracting()
    }

    pub const fn active_face(self) -> Option<(AimedFace, f32)> {
        self.stream.active_face()
    }

    pub const fn bit_spin(self) -> f32 {
        self.bit_spin
    }

    pub fn with_ore_warning(self, ore: BlockMedium, manifest: &SatchelManifest) -> Self {
        Self::with_spin(self.coat, self.stream, BitNotice::for_ore(ore, manifest), self.bit_spin)
    }

    pub fn advanced_notice(self, dt: f32, mounted: DrillBit) -> Self {
        Self::with_spin(
            self.coat,
            self.stream,
            self.notice.reconcile_bit(mounted).advance(dt),
            self.bit_spin,
        )
    }

    pub fn emit_notice(self, bit_key: &str, satchel_key: &str, target: &mut dyn MeshTarget) {
        self.notice.emit_hud(bit_key, satchel_key, target);
    }

    #[cfg(test)]
    pub const fn notice(self) -> BitNotice {
        self.notice
    }
}
