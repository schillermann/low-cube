use std::f32::consts::TAU;
use glam::Vec3;
use world::{AimedFace, BlockMedium, MeshTarget, PlannedMount, SatchelManifest};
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

    fn lines(self, slate_key: &str, satchel_key: &str) -> Option<(String, String)> {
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
            ToolNozzle::RegolithNozzle | ToolNozzle::PigmentNozzle => return None,
        };
        let headline = format!("{nozzle_name} REQUIRED FOR {ore_name}");
        let action = if owned {
            format!("PRESS [{satchel_key}] -> SELECT {nozzle_name}")
        } else {
            format!("PRESS [{slate_key}] -> MODS -> CRAFT {nozzle_name} ({recipe})")
        };
        Some((headline, action))
    }

    #[cfg(test)]
    pub fn captions(self, slate_key: &str, satchel_key: &str) -> Option<(String, String)> {
        self.lines(slate_key, satchel_key)
    }

    pub fn emit_hud(self, slate_key: &str, satchel_key: &str, target: &mut dyn MeshTarget) {
        let Some((headline, action)) = self.lines(slate_key, satchel_key) else {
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

/// Immutable Multi-Tool operating state uniting grip posture, beam stream, nozzle notice, and spin (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct ToolDeck {
    posture: ToolPosture,
    stream: BeamStream,
    notice: NozzleNotice,
    nozzle_spin: f32,
}

impl ToolDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_spin(
        posture: ToolPosture,
        stream: BeamStream,
        notice: NozzleNotice,
        nozzle_spin: f32,
    ) -> Self {
        Self { posture, stream, notice, nozzle_spin }
    }

    pub const fn excavating(hand: ToolHand) -> Self {
        Self::with_spin(ToolPosture::excavating(hand), BeamStream::dormant(), NozzleNotice::silent(), 0.0)
    }

    pub const fn stance(self, drawn: bool) -> ToolStance {
        self.posture.stance(drawn)
    }

    pub const fn active_coat(self) -> world::SurfaceCoat {
        self.posture.coat()
    }

    pub const fn toggled_coat_action(self) -> Self {
        Self::with_spin(self.posture.toggled_coat_action(), self.stream.cease(), self.notice, self.nozzle_spin)
    }

    pub fn cycled_owned_coat(self, delta: i32, manifest: &SatchelManifest) -> Self {
        Self::with_spin(
            self.posture.cycled_owned_coat(delta, manifest),
            self.stream.cease(),
            self.notice,
            self.nozzle_spin,
        )
    }

    pub fn reconcile_coat(self, manifest: &SatchelManifest) -> Self {
        Self::with_spin(self.posture.reconciled_coat(manifest), self.stream, self.notice, self.nozzle_spin)
    }

    pub fn pick_coat(self, sampled: world::SurfaceCoat, manifest: &SatchelManifest) -> Option<Self> {
        self.posture
            .picked_coat(sampled, manifest)
            .map(|p| Self::with_spin(p, self.stream.cease(), self.notice, self.nozzle_spin))
    }

    pub fn try_pipette(self, origin: &dyn crate::avatar::Avatar, world: &dyn world::PlanetaryWorld) -> Self {
        let (eye, forward, _, _, _) = crate::holo_slate::SightCapture::from_avatar(origin).aim_ray();
        let manifest = origin.snapshot_manifest();
        world
            .aimed_surface_coat(eye, forward)
            .and_then(|sampled| self.pick_coat(sampled, &manifest))
            .unwrap_or(self)
    }

    pub const fn active_face(self) -> Option<(AimedFace, f32)> {
        self.stream.active_face()
    }

    pub const fn active_build(self) -> Option<(PlannedMount, f32)> {
        self.stream.active_build()
    }

    pub const fn extracting(self) -> bool {
        self.stream.extracting()
    }

    pub const fn constructing(self) -> bool {
        self.stream.constructing()
    }

    pub const fn nozzle_spin(self) -> f32 {
        self.nozzle_spin
    }

    pub const fn with_stream(self, face: AimedFace) -> Self {
        Self::with_spin(self.posture, BeamStream::begin(face), NozzleNotice::silent(), self.nozzle_spin)
    }

    pub const fn with_build(self, mount: PlannedMount) -> Self {
        Self::with_spin(self.posture, BeamStream::begin_construct(mount), NozzleNotice::silent(), self.nozzle_spin)
    }

    pub fn sustained_stream(self, face: AimedFace, dt: f32) -> Self {
        let next_stream = self.stream.sustain(face, dt);
        let next_spin = (self.nozzle_spin + next_stream.spin_delta(dt)) % (TAU * 1024.0);
        Self::with_spin(self.posture, next_stream, self.notice, next_spin)
    }

    pub fn sustained_build(self, mount: PlannedMount, dt: f32) -> (Self, Option<PlannedMount>) {
        let spin_step = self.stream.spin_delta(dt);
        let next_spin = (self.nozzle_spin + spin_step) % (TAU * 1024.0);
        let (next_stream, completed) = self.stream.sustain_construct(mount, dt);
        (Self::with_spin(self.posture, next_stream, self.notice, next_spin), completed)
    }

    pub const fn without_stream(self) -> Self {
        Self::with_spin(self.posture, self.stream.cease(), self.notice, self.nozzle_spin)
    }

    pub fn with_ore_warning(self, ore: BlockMedium, manifest: &SatchelManifest) -> Self {
        Self::with_spin(self.posture, self.stream.cease(), NozzleNotice::for_ore(ore, manifest), self.nozzle_spin)
    }

    pub fn advanced_notice(self, dt: f32, mounted: ToolNozzle) -> Self {
        Self::with_spin(
            self.posture,
            self.stream,
            self.notice.advance(dt).reconcile_nozzle(mounted),
            self.nozzle_spin,
        )
    }

    pub const fn toggled_mode(self) -> Self {
        Self::with_spin(self.posture.toggled_mode(), self.stream.cease(), self.notice, self.nozzle_spin)
    }

    pub const fn entering_construct(self) -> Self {
        Self::with_spin(self.posture.constructing(), self.stream.cease(), self.notice, self.nozzle_spin)
    }

    pub const fn entering_excavate(self) -> Self {
        Self::with_spin(self.posture.reset_excavate(None), self.stream.cease(), self.notice, self.nozzle_spin)
    }

    pub fn toggled_holster(self, grip: GripManifest, tool_code: u8) -> (SatchelManifest, Self, bool) {
        let (updated, next_posture, changed) = self.posture.toggle_in(grip, tool_code);
        (updated, Self::with_spin(next_posture, self.stream.cease(), self.notice, self.nozzle_spin), changed)
    }

    pub const fn reset_excavate(self, observed: Option<ToolHand>) -> Self {
        Self::with_spin(self.posture.reset_excavate(observed), self.stream.cease(), NozzleNotice::silent(), 0.0)
    }

    pub const fn with_observed_hand(self, observed: Option<ToolHand>) -> Self {
        Self::with_spin(self.posture.with_observed_hand(observed), self.stream.cease(), self.notice, self.nozzle_spin)
    }

    pub fn emit_notice(self, slate_key: &str, satchel_key: &str, target: &mut dyn MeshTarget) {
        self.notice.emit_hud(slate_key, satchel_key, target);
    }

    #[cfg(test)]
    pub const fn notice(self) -> NozzleNotice {
        self.notice
    }
}
