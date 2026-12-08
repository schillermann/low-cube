use glam::Vec3;
use world::{AimedFace, BlockMedium, MeshTarget, SatchelManifest};
use crate::attire::ToolNozzle;
use crate::menu::{PixelStamp, ScreenBounds};
use super::beam_stream::BeamStream;
use super::stance::{GripManifest, ToolHand, ToolPosture, ToolStance};

const NOTICE_DURATION_SECS: f32 = 5.0;

/// Polymorphic HUD guidance notice explaining which Multi-Tool nozzle unlocks an aimed ore block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NozzleNotice {
    Silent,
    Active {
        ore: BlockMedium,
        required: ToolNozzle,
        owned: bool,
        remaining: f32,
    },
}

impl NozzleNotice {
    pub const fn silent() -> Self {
        Self::Silent
    }

    pub fn for_ore(ore: BlockMedium, manifest: &SatchelManifest) -> Self {
        let required = match ore {
            BlockMedium::GoldOre => ToolNozzle::PlasmaCutter,
            BlockMedium::CopperOre | BlockMedium::IronOre => ToolNozzle::CarbideBore,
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

    pub const fn reconcile_nozzle(self, mounted: ToolNozzle) -> Self {
        match self {
            Self::Active { ore, .. } if ore.yields_to(mounted.mining_edge()) => Self::Silent,
            other => other,
        }
    }

    #[cfg(test)]
    pub const fn active(self) -> bool {
        matches!(self, Self::Active { .. })
    }

    fn lines(self, slate_key: &str) -> Option<(String, String)> {
        let Self::Active { ore, required, owned, .. } = self else {
            return None;
        };
        let ore_name = match ore {
            BlockMedium::CopperOre => "COPPER ORE",
            BlockMedium::IronOre => "IRON ORE",
            BlockMedium::GoldOre => "GOLD ORE",
            _ => return None,
        };
        let (nozzle_name, recipe) = match required {
            ToolNozzle::CarbideBore => ("CARBIDE BORE", "4 EARTH"),
            ToolNozzle::PlasmaCutter => ("PLASMA CUTTER", "2 IRON + 2 COPPER"),
            ToolNozzle::RegolithNozzle => return None,
        };
        let headline = format!("{nozzle_name} REQUIRED FOR {ore_name}");
        let action = if owned {
            format!("PRESS [{slate_key}] -> MODS -> MOUNT {nozzle_name}")
        } else {
            format!("PRESS [{slate_key}] -> MODS -> CRAFT {nozzle_name} ({recipe})")
        };
        Some((headline, action))
    }

    #[cfg(test)]
    pub fn captions(self, slate_key: &str) -> Option<(String, String)> {
        self.lines(slate_key)
    }

    pub fn emit_hud(self, slate_key: &str, target: &mut dyn MeshTarget) {
        let Some((headline, action)) = self.lines(slate_key) else {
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

/// Immutable Multi-Tool operating state uniting grip posture, extraction beam, and nozzle notice (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct ToolDeck {
    posture: ToolPosture,
    stream: BeamStream,
    notice: NozzleNotice,
}

impl ToolDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(posture: ToolPosture, stream: BeamStream, notice: NozzleNotice) -> Self {
        Self { posture, stream, notice }
    }

    pub const fn excavating(hand: ToolHand) -> Self {
        Self::new(ToolPosture::excavating(hand), BeamStream::dormant(), NozzleNotice::silent())
    }

    pub const fn stance(self, drawn: bool) -> ToolStance {
        self.posture.stance(drawn)
    }

    pub const fn active_face(self) -> Option<(AimedFace, f32)> {
        self.stream.active_face()
    }

    pub const fn extracting(self) -> bool {
        self.stream.extracting()
    }

    pub const fn with_stream(self, face: AimedFace) -> Self {
        Self::new(self.posture, BeamStream::begin(face), NozzleNotice::silent())
    }

    pub fn sustained_stream(self, face: AimedFace, dt: f32) -> Self {
        Self::new(self.posture, self.stream.sustain(face, dt), self.notice)
    }

    pub const fn without_stream(self) -> Self {
        Self::new(self.posture, self.stream.cease(), self.notice)
    }

    pub fn with_ore_warning(self, ore: BlockMedium, manifest: &SatchelManifest) -> Self {
        Self::new(self.posture, self.stream.cease(), NozzleNotice::for_ore(ore, manifest))
    }

    pub fn advanced_notice(self, dt: f32, mounted: ToolNozzle) -> Self {
        Self::new(self.posture, self.stream, self.notice.advance(dt).reconcile_nozzle(mounted))
    }

    pub const fn toggled_mode(self) -> Self {
        Self::new(self.posture.toggled_mode(), self.stream.cease(), self.notice)
    }

    pub fn toggled_holster(self, grip: GripManifest, tool_code: u8) -> (SatchelManifest, Self, bool) {
        let (updated, next_posture, changed) = self.posture.toggle_in(grip, tool_code);
        (updated, Self::new(next_posture, self.stream.cease(), self.notice), changed)
    }

    pub const fn reset_excavate(self, observed: Option<ToolHand>) -> Self {
        Self::new(self.posture.reset_excavate(observed), self.stream.cease(), NozzleNotice::silent())
    }

    pub const fn with_observed_hand(self, observed: Option<ToolHand>) -> Self {
        Self::new(self.posture.with_observed_hand(observed), self.stream.cease(), self.notice)
    }

    pub fn emit_notice(self, slate_key: &str, target: &mut dyn MeshTarget) {
        self.notice.emit_hud(slate_key, target);
    }

    #[cfg(test)]
    pub const fn notice(self) -> NozzleNotice {
        self.notice
    }
}
