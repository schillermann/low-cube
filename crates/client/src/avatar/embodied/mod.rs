mod motion;
mod optics;
mod ports;
mod pose_chain;

use glam::{Mat4, Quat, Vec3};
use world::{MeshTarget, PlanetaryWorld};
use crate::attire::{BodyPose, EvaAttire, SightMode, StrideRhythm};
use crate::controls::{ActionBindings, InputTrigger, KeyboardControls};
use crate::earthworks::{PalmEarthworks, SurfaceReach};
use crate::flight::GravitationalFlight;
use crate::lens::PerspectiveLens;
use crate::orientation::{MouseLook, SensitivityLook, ShaftLook};
use crate::posture::AvatarPosture;
use crate::server_satchel::StartingSatchel;
use super::bearing::AvatarBearing;
use super::body::AvatarBody;
use super::condition::BlackoutStep;
use super::gear::AvatarGear;
use super::sight::AvatarSight;
use super::AvatarMotor;
use self::pose_chain::{AttireScaledPose, HorizonPose, PoseSource, VehicleShapedPose};

/// Core embodied player entity executing unguarded living kinematics, sight, and hand interactions.
pub(in crate::avatar) struct EmbodiedAvatar {
    body: AvatarBody,
    sight_line: AvatarSight,
    bearing: AvatarBearing,
    gear: AvatarGear,
}

impl EmbodiedAvatar {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(in crate::avatar) const fn new(
        body: AvatarBody,
        sight_line: AvatarSight,
        bearing: AvatarBearing,
        gear: AvatarGear,
    ) -> Self {
        Self { body, sight_line, bearing, gear }
    }

    pub(in crate::avatar) fn with_attire_and_bindings(
        initial_position: Vec3,
        flight: Box<dyn GravitationalFlight>,
        attire: EvaAttire,
        bindings: ActionBindings,
    ) -> Self {
        let look_chain = SensitivityLook::calibrated(Box::new(ShaftLook::unobstructed(Box::new(MouseLook::idle()))));
        Self::new(
            AvatarBody::new(initial_position, flight, AvatarPosture::standing()),
            AvatarSight::new(Quat::IDENTITY, Quat::IDENTITY, look_chain, PerspectiveLens::human_eye()),
            AvatarBearing::new(0.0, StrideRhythm::idle(), SightMode::FirstPersonSight),
            AvatarGear::new(attire, PalmEarthworks::empty().reconcile_attire(attire), bindings),
        )
    }

    pub(in crate::avatar) fn provision_satchel(&mut self, provider: &dyn StartingSatchel) {
        self.gear.provision_satchel(provider);
    }

    pub(super) fn pose_at(&self, pos: Vec3) -> BodyPose {
        AttireScaledPose::new(
            VehicleShapedPose::new(
                HorizonPose::new(&self.sight_line, pos, self.body.posture(), self.bearing.rhythm()),
                &self.body,
            ),
            &self.gear,
        )
        .pose()
    }

    fn visual_pose(&self) -> BodyPose {
        self.pose_at(self.body.visual_position())
    }

    pub(super) fn surface_reach(&self) -> SurfaceReach {
        let pos = self.body.position();
        self.sight_line.surface_reach(self.pose_at(pos).eye_origin(), pos, self.body.standing(), self.body.driving())
    }

    pub(super) fn land_from_world(&mut self, world: &mut dyn PlanetaryWorld) {
        use super::landing::{CheckpointLanding, HelmReboardLanding, LandingState, ManifestLanding, SpawnPlinthLanding, WorldLanding as _};
        let mut state = LandingState::new(&mut self.body, &mut self.sight_line, &mut self.gear);
        HelmReboardLanding::new(ManifestLanding::new(CheckpointLanding::new(SpawnPlinthLanding::new()))).land(&mut state, world);
        self.body.trigger_visor_boot();
    }

    pub(super) fn flush_world_notes(&mut self, world: &mut dyn PlanetaryWorld) {
        let _ = self.body.drain_flight_residue(world);
    }

    pub(super) fn tick_ambient(&mut self, dt: f32) {
        self.bearing.step_polaroid(dt);
        self.gear.step_timers(dt);
        self.body.step_console(dt);
    }

    pub(super) fn advance_blackout(&mut self, dt: f32) -> BlackoutStep {
        self.body.cutoff_engine();
        let step = self.body.advance_perish(dt);
        if step == BlackoutStep::Revive {
            return BlackoutStep::Revive;
        }
        self.body.close_controls_tablet();
        self.gear.relinquish_perished();
        self.bearing.step_perish_pulse(dt, step == BlackoutStep::Pulse);
        self.sight_line.transition_perish_lens(self.body.posture(), dt);
        step
    }

    fn gear_stage(&self) -> super::gear::GearStage<'_> {
        self.gear.stage_with_tablet(self.body.controls_tablet_presentation())
    }

    fn emit_active_inspection(&self, pose: &BodyPose, canvas: crate::menu::AspectCanvas, target: &mut dyn MeshTarget) -> bool {
        if self.body.controls_tablet_visible() {
            self.body.emit_controls_tablet(&pose.view_frame(), canvas, self.gear.bindings(), target);
            return true;
        }
        if self.gear.inspection_visible() {
            self.gear_stage().emit_inspection(pose, canvas, target);
            return true;
        }
        false
    }

    fn project_at_sight(
        &self,
        aspect: f32,
        placed: Option<(Vec3, Vec3, Vec3, f32)>,
    ) -> Mat4 {
        let vpos = self.body.visual_position();
        let tilt = self.bearing.tilt_radians();
        self.sight_line.project_placed_or_sight(aspect, tilt, self.body.posture(), vpos, placed)
    }

    fn active_camera_lens(&self) -> Option<(Vec3, Vec3, Vec3, f32)> {
        self.body
            .hull_camera_lens()
            .or_else(|| self.gear.placed_camera_lens().map(|(e, f, u)| (e, f, u, 1.0)))
    }

    fn current_presence(&self) -> world::CompanionPresence {
        let pose = self.pose_at(self.body.visual_position());
        world::CompanionPresence::new(0, pose.capture_kinematics(), self.bearing.rhythm().wire_tuple(), self.gear.presence_attire())
    }
}

impl AvatarMotor for EmbodiedAvatar {
    fn rotate_view(&mut self, dx: f32, dy: f32) {
        self.body.rotate_view(dx, dy, &mut self.sight_line);
    }

    fn act_hand(&mut self, side: f32, world: &mut dyn PlanetaryWorld) -> bool {
        let eye = self.pose_at(self.body.position()).eye_origin();
        if !self.gear.satchel_open() {
            if side < 0.0 && self.body.mark_nose_target(world) {
                self.bearing.calm();
                return true;
            }
            if self.gear.palm_free(side) {
                let dir = self.sight_line.view_direction();
                if let Some(outcome) = self.body.interact_seated_vehicle(eye, dir, &mut self.sight_line, world) {
                    self.bearing.calm();
                    return outcome;
                }
                let cabin = super::berth::CabinSeatAllowance::assembled();
                if self.body.standing()
                    && !self.gear.folio_open()
                    && self.body.perch_vehicle(eye, dir, &cabin, &mut self.sight_line, world)
                {
                    self.bearing.calm();
                    return true;
                }
            }
        }
        self.gear.act_with_hand(side, self.surface_reach(), &mut self.bearing, world)
    }

    fn release_hand(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        let reach = self.surface_reach();
        self.gear.release_hand(reach, &mut self.bearing, world)
    }

    fn step_digging(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.body.reconcile_helm(&mut self.sight_line, world);
        let residue = self.body.drain_flight_residue(world);
        if self.body.driving() {
            return residue;
        }
        let (next_rhythm, changed) = self.gear.continue_digging(self.surface_reach(), self.bearing.rhythm(), world);
        self.bearing.apply_rhythm(next_rhythm);
        changed || residue
    }

    fn adjust_aimed_rig(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        if self.body.driving() {
            return self.body.toggle_crane_dock(trigger, self.gear.bindings(), world);
        }
        let reach = self.surface_reach();
        if self.body.standing()
            && !self.gear.satchel_open()
            && !self.gear.folio_open()
            && self.gear.bindings().matches(crate::controls::ControlAction::Sit, trigger)
        {
            if self.body.perch_vehicle(reach.eye(), reach.view_dir(), &super::berth::AnySurfaceSeat::new(), &mut self.sight_line, world) {
                self.bearing.calm();
                return true;
            }
            return false;
        }
        self.gear.try_adjust_rig(trigger, &mut self.bearing, reach.eye(), reach.view_dir(), world)
    }

    fn cast_triggered_relic(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        if self.body.driving() {
            return false;
        }
        let reach = self.surface_reach();
        self.gear.try_cast_relic(trigger, &mut self.bearing, reach.eye(), reach.view_dir(), world)
    }

    fn step_motion(&mut self, dt: f32, controls: &dyn KeyboardControls, world: &dyn PlanetaryWorld) {
        self.advance_motion(dt, controls, world);
    }

    fn emit_reticle_for_frame(&self, frame: crate::surface::DisplayFrame, target: &mut dyn MeshTarget) {
        let aspect = frame.aspect();
        let vp = self.project_at_sight(aspect, self.body.hull_camera_lens());
        let suit_gear = (self.gear.lamp_illuminated(), self.gear.mounted_nozzle(), self.gear.suit_rig());
        self.body.emit_hud(&self.sight_line, suit_gear, self.gear.bindings(), vp, frame, target);
        self.bearing.emit_polaroid(aspect, target);
    }
}
