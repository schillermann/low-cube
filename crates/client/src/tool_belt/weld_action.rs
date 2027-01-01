use acoustics::{AcousticWave, MagClampClonk, WeldArcCrackle};
use world::{AimedFace, BlockMedium, BlockMold, HullIntegrity, MeshTarget, PlanetaryWorld};
use crate::attire::{HeldRelic, TorchGrade};
use crate::avatar::Avatar;
use crate::holo_slate::SightCapture;
use super::projection::HoloProjection;
use super::stance::GripManifest;
pub use super::thermal::{FeedstockNotice, FrameVisorCue, ToolThermal, WeldStream};
use super::weld_projection::{
    AlignmentFrameProjection, HandPlaceAcoustic, WeldSeamProjection, WeldTargetBracket,
};

/// Pure-OOP two-class builder & standalone Expanse `WeldTorch` deck (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub struct WeldDeck {
    stream: WeldStream,
    notice: FeedstockNotice,
    thermal: ToolThermal,
    visor: FrameVisorCue,
}

impl WeldDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(stream: WeldStream, notice: FeedstockNotice, thermal: ToolThermal, visor: FrameVisorCue) -> Self {
        Self { stream, notice, thermal, visor }
    }

    pub const fn dormant() -> Self {
        Self::new(WeldStream::dormant(), FeedstockNotice::silent(), ToolThermal::cold(), FrameVisorCue::silent())
    }

    pub const fn cease(self) -> Self {
        Self::new(WeldStream::dormant(), self.notice, self.thermal, self.visor)
    }

    pub fn advance_notice(self, dt: f32) -> Self {
        Self::new(self.stream, self.notice.advance(dt), self.thermal, self.visor)
    }

    pub fn observe_aim(&mut self, origin: &dyn Avatar, world: &dyn PlanetaryWorld) {
        self.visor = match self.stream {
            WeldStream::Welding { face, elapsed, duration } => FrameVisorCue::Welding {
                medium: face.medium(),
                progress: (elapsed / duration.max(1e-3)).clamp(0.0, 1.0),
            },
            _ => FrameVisorCue::observe(origin, world),
        };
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

    fn play_assembly_cue(medium: BlockMedium) {
        if medium.timber_framed() {
            MagClampClonk::hull_lock().thump();
        } else {
            WeldArcCrackle::torch().thump();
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

    fn stow_single_frame_terminal(origin: &mut dyn Avatar, gripped: HeldRelic) {
        let mut manifest = origin.snapshot_manifest();
        if manifest.count_of(gripped.code()) <= 1 {
            let (_, left) = manifest.held_codes();
            manifest.reconcile_hands(0, left);
            origin.commit_manifest(manifest);
        }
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
        Self::stow_single_frame_terminal(origin, gripped);
        MagClampClonk::hull_lock().thump();
        true
    }

    fn ignite_torch(&mut self, origin: &mut dyn Avatar, world: &dyn PlanetaryWorld) -> bool {
        let grade = TorchGrade::from_manifest(&origin.snapshot_manifest());
        if self.thermal.overheated() {
            self.stream = WeldStream::Dormant;
            self.notice = FeedstockNotice::overheated(grade);
            return false;
        }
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
            duration: medium.weld_duration_secs() / grade.speed_factor(),
        };
        origin.turn_bit(1.0);
        Self::play_assembly_cue(medium);
        false
    }

    fn active_target(
        &mut self,
        manifest: &world::SatchelManifest,
        grade: TorchGrade,
        origin: &mut dyn Avatar,
        world: &dyn PlanetaryWorld,
    ) -> Option<(glam::Vec3, glam::Vec3, AimedFace)> {
        if !self.stream.active() {
            return None;
        }
        if self.thermal.overheated() {
            self.stream = WeldStream::Dormant;
            self.notice = FeedstockNotice::overheated(grade);
            origin.turn_bit(0.0);
            return None;
        }
        let grip = GripManifest::new(*manifest);
        if origin.satchel_open() || origin.helm_occupied() || !grip.holds_any(HeldRelic::WeldTorch.code()) {
            self.stream = WeldStream::Dormant;
            origin.turn_bit(0.0);
            return None;
        }
        let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
        let face = world.aimed_surface_face(eye, forward).filter(|_| {
            world.aimed_surface_integrity(eye, forward).is_some_and(HullIntegrity::weldable)
        });
        let Some(face) = face else {
            self.stream = WeldStream::Armed;
            origin.turn_bit(0.0);
            return None;
        };
        if !Self::feedstock_available(origin, face.medium()) {
            self.stream = WeldStream::Dormant;
            self.notice = FeedstockNotice::missing(face.medium());
            origin.turn_bit(0.0);
            return None;
        }
        Some((eye, forward, face))
    }

    /// Advances continuous hold-to-weld progress across one or multiple adjacent skeletons, scaled by `TorchGrade`.
    pub fn step_weld(&mut self, dt: f32, origin: &mut dyn Avatar, world: &mut dyn PlanetaryWorld) -> bool {
        let manifest = origin.snapshot_manifest();
        let grade = TorchGrade::from_manifest(&manifest);
        let Some((eye, forward, face)) = self.active_target(&manifest, grade, origin, world) else {
            self.thermal = self.thermal.cooled(dt, grade);
            return false;
        };
        let medium = face.medium();
        self.thermal = self.thermal.warmed(dt, grade);
        let duration = medium.weld_duration_secs() / grade.speed_factor();
        let next_elapsed = match self.stream {
            WeldStream::Welding { face: prev, elapsed, .. }
                if prev.surface_point(0.0, 0.0, 0.0).distance_squared(face.surface_point(0.0, 0.0, 0.0)) < 0.04 =>
            {
                elapsed + dt.max(0.0)
            }
            _ => {
                Self::play_assembly_cue(medium);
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

    pub fn emit_notice(&self, belt_key: &str, target: &mut dyn MeshTarget) {
        self.notice.emit_or(self.visor, belt_key, target);
    }
}
