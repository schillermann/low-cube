use acoustics::{AcousticWave, MagClampClonk, WeldArcCrackle};
use glam::Vec3;
use world::{AimedFace, BlockMedium, BlockMold, HullIntegrity, MeshTarget, PlanetaryWorld};
use crate::attire::HeldRelic;
use crate::avatar::Avatar;
use crate::holo_slate::SightCapture;
use crate::menu::{PixelStamp, ScreenBounds};
use super::projection::HoloProjection;
use super::stance::GripManifest;
use super::weld_projection::{
    AlignmentFrameProjection, HandPlaceAcoustic, WeldSeamProjection, WeldTargetBracket,
};

const FEEDSTOCK_NOTICE_SECS: f32 = 3.5;

/// Polymorphic live electric arc-welding stream driven by the standalone Expanse `WeldTorch` (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum WeldStream {
    Dormant,
    Armed,
    Welding {
        face: AimedFace,
        elapsed: f32,
        duration: f32,
    },
}

impl WeldStream {
    pub const fn dormant() -> Self { Self::Dormant }
    pub const fn active(self) -> bool { !matches!(self, Self::Dormant) }
}

/// Polymorphic Fail-Fast visor alert displayed when welding lacks required hull/machine feedstock (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FeedstockNotice {
    Silent,
    Missing { medium: BlockMedium, remaining: f32 },
}

impl FeedstockNotice {
    pub const fn silent() -> Self { Self::Silent }
    pub const fn missing(medium: BlockMedium) -> Self {
        Self::Missing { medium, remaining: FEEDSTOCK_NOTICE_SECS }
    }

    #[cfg(test)]
    pub const fn active(self) -> bool { matches!(self, Self::Missing { .. }) }

    pub fn advance(self, dt: f32) -> Self {
        match self {
            Self::Silent => Self::Silent,
            Self::Missing { medium, remaining } => {
                let next = remaining - dt.max(0.0);
                if next <= 0.0 { Self::Silent } else { Self::Missing { medium, remaining: next } }
            }
        }
    }

    pub fn emit_hud(self, target: &mut dyn MeshTarget) {
        let Self::Missing { medium, .. } = self else { return };
        let title = HeldRelic::from_medium(medium).title();
        let headline = format!("WELD HALTED  //  NEED FEEDSTOCK: {title}");
        let sub = "SMELT OR STOW COMPONENT IN SATCHEL BEFORE WELDING";
        let pill = ScreenBounds::new(-0.74, -0.58, 0.74, -0.42);
        pill.emit_framed(Vec3::new(0.14, 0.05, 0.03), Vec3::new(0.98, 0.42, 0.16), 0.006, target);
        PixelStamp::new(0.0044, 0.0076, Vec3::new(1.00, 0.56, 0.22)).emit_centered(&headline, 0.0, -0.472, target);
        PixelStamp::new(0.0038, 0.0068, Vec3::new(0.96, 0.88, 0.54)).emit_centered(sub, 0.0, -0.530, target);
    }
}

/// Pure-OOP two-class builder & standalone Expanse `WeldTorch` deck (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct WeldDeck {
    stream: WeldStream,
    notice: FeedstockNotice,
}

impl WeldDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(stream: WeldStream, notice: FeedstockNotice) -> Self {
        Self { stream, notice }
    }

    pub const fn dormant() -> Self {
        Self::new(WeldStream::dormant(), FeedstockNotice::silent())
    }

    pub const fn cease(self) -> Self {
        Self::new(WeldStream::dormant(), self.notice)
    }

    pub fn advance_notice(self, dt: f32) -> Self {
        Self::new(self.stream, self.notice.advance(dt))
    }

    #[cfg(test)]
    pub const fn feedstock_notice(self) -> FeedstockNotice { self.notice }
    #[cfg(test)]
    pub const fn active_weld_progress(self) -> Option<f32> {
        match self.stream {
            WeldStream::Welding { elapsed, duration, .. } if duration > 0.0 => Some((elapsed / duration).min(1.0)),
            _ => None,
        }
    }

    fn feedstock_available(origin: &dyn Avatar, medium: BlockMedium) -> bool {
        let code = HeldRelic::from_medium(medium).code();
        origin.snapshot_manifest().count_of(code) >= 1
    }

    fn spend_feedstock(origin: &mut dyn Avatar, medium: BlockMedium) {
        let mut manifest = origin.snapshot_manifest();
        manifest.deduct_medium_if_present(medium);
        origin.commit_manifest(manifest);
    }

    /// Handles 1-click placement of held blocks (natural = finished block; structural = open `Frame` skeleton)
    /// and trigger ignition of the standalone Expanse `WeldTorch`.
    pub fn try_act_hand(
        &mut self,
        side: f32,
        origin: &mut dyn Avatar,
        world: &mut dyn PlanetaryWorld,
    ) -> Option<bool> {
        if origin.satchel_open() || origin.helm_occupied() {
            return None;
        }
        let manifest = origin.snapshot_manifest();
        let gripped = GripManifest::new(manifest).held_on_side(side);
        if gripped.welding_torch() {
            return Some(self.ignite_torch(origin, world));
        }
        if gripped.placeable_block() && gripped != HeldRelic::VehicleBlueprint {
            return Some(self.place_gripped_block(gripped, origin, world));
        }
        None
    }

    fn place_gripped_block(
        &mut self,
        gripped: HeldRelic,
        origin: &mut dyn Avatar,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let (eye, forward, foot_pos, _, _) = SightCapture::from_avatar(origin).aim_ray();
        let medium = gripped.block_medium();
        let mold = BlockMold::cube().in_medium(medium);
        let Some(planned) = world.plan_molded_block(eye, forward, foot_pos, mold) else {
            return false;
        };
        if planned.obstructed() {
            return false;
        }
        if medium.hand_placed()
            || matches!(
                gripped,
                HeldRelic::FieldCamera | HeldRelic::BlackBoxPod | HeldRelic::CantileverCrane
            )
        {
            if !planned.mount_into(world) {
                return false;
            }
            Self::spend_feedstock(origin, medium);
            HandPlaceAcoustic::new(medium).play();
            return true;
        }
        if !planned.as_frame().mount_into(world) {
            return false;
        }
        MagClampClonk::hull_lock().thump();
        true
    }

    fn ignite_torch(&mut self, origin: &mut dyn Avatar, world: &dyn PlanetaryWorld) -> bool {
        let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
        let Some(face) = world.aimed_surface_face(eye, forward) else {
            self.stream = WeldStream::Armed;
            return false;
        };
        if !world.aimed_surface_integrity(eye, forward).is_some_and(HullIntegrity::weldable) {
            self.stream = WeldStream::Armed;
            return false;
        }
        let medium = face.medium();
        if !Self::feedstock_available(origin, medium) {
            self.stream = WeldStream::Dormant;
            self.notice = FeedstockNotice::missing(medium);
            return false;
        }
        self.notice = FeedstockNotice::Silent;
        self.stream = WeldStream::Welding {
            face,
            elapsed: 0.0,
            duration: medium.weld_duration_secs(),
        };
        origin.turn_bit(1.0);
        WeldArcCrackle::torch().thump();
        false
    }

    /// Advances continuous hold-to-weld progress across one or multiple adjacent skeletons (`0.32s` hull / `1.75s` machine).
    pub fn step_weld(&mut self, dt: f32, origin: &mut dyn Avatar, world: &mut dyn PlanetaryWorld) -> bool {
        if !self.stream.active() {
            return false;
        }
        let grip = GripManifest::new(origin.snapshot_manifest());
        if origin.satchel_open() || origin.helm_occupied() || !grip.holds_any(HeldRelic::WeldTorch.code()) {
            self.stream = WeldStream::Dormant;
            origin.turn_bit(0.0);
            return false;
        }
        let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
        let Some(face) = world.aimed_surface_face(eye, forward) else {
            self.stream = WeldStream::Armed;
            origin.turn_bit(0.0);
            return false;
        };
        if !world.aimed_surface_integrity(eye, forward).is_some_and(HullIntegrity::weldable) {
            self.stream = WeldStream::Armed;
            origin.turn_bit(0.0);
            return false;
        }
        let medium = face.medium();
        if !Self::feedstock_available(origin, medium) {
            self.stream = WeldStream::Dormant;
            self.notice = FeedstockNotice::missing(medium);
            origin.turn_bit(0.0);
            return false;
        }
        let duration = medium.weld_duration_secs();
        let next_elapsed = match self.stream {
            WeldStream::Welding { face: prev, elapsed, .. }
                if prev.surface_point(0.0, 0.0, 0.0).distance_squared(face.surface_point(0.0, 0.0, 0.0)) < 0.04 =>
            {
                elapsed + dt.max(0.0)
            }
            _ => {
                WeldArcCrackle::torch().thump();
                dt.max(0.0)
            }
        };
        origin.turn_bit(1.0);
        if next_elapsed >= duration {
            if let Some(welded_med) = world.weld_frame(eye, forward) {
                Self::spend_feedstock(origin, welded_med);
                MagClampClonk::hull_lock().thump();
                self.stream = WeldStream::Armed;
                return true;
            }
        }
        self.stream = WeldStream::Welding { face, elapsed: next_elapsed, duration };
        false
    }

    /// Emits austere alignment lines for hand-held blocks or hot orange-white welding sparks for `WeldTorch`.
    pub fn project(&self, origin: &dyn Avatar, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) -> bool {
        let grip = GripManifest::new(origin.snapshot_manifest());
        let (eye, forward, foot_pos, _, _) = SightCapture::from_avatar(origin).aim_ray();

        if grip.holds_any(HeldRelic::WeldTorch.code()) {
            if let WeldStream::Welding { face, elapsed, duration, .. } = self.stream {
                let tip = origin.tool_muzzle().unwrap_or(eye + forward * 0.45);
                WeldSeamProjection::new(face, tip, elapsed / duration.max(1e-3), elapsed).project(target);
                return true;
            }
            if let Some(face) = world.aimed_surface_face(eye, forward) {
                if world.aimed_surface_integrity(eye, forward).is_some_and(HullIntegrity::weldable) {
                    WeldTargetBracket::new(face).project(target);
                    return true;
                }
            }
        }

        // Austere amber/red alignment lines for any block physically held in left or right hand
        for side in [-1.0_f32, 1.0_f32] {
            let held = grip.held_on_side(side);
            if held.placeable_block() && held != HeldRelic::VehicleBlueprint {
                let mold = BlockMold::cube().in_medium(held.block_medium());
                if let Some(planned) = world.plan_molded_block(eye, forward, foot_pos, mold) {
                    AlignmentFrameProjection::new(planned).project(target);
                    return true;
                }
            }
        }
        false
    }

    pub fn emit_notice(&self, target: &mut dyn MeshTarget) {
        self.notice.emit_hud(target);
    }
}
