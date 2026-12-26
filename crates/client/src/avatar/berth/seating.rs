use glam::Vec3;
use world::{PlanetaryWorld, VehicleAssembly};
use crate::controls::KeyboardControls;
use crate::drive::{VehiclePilot, WheelRelease};
use crate::posture::AvatarPosture;
use super::super::deck::DeckFooting;
use super::super::sight::AvatarSight;
use super::super::span::BodySpan;
use super::console::CockpitConsole;
use super::seat_allowance::SeatAllowance;
use super::SeatTransition;

/// Focused cockpit seating, helm-release, and driving-step collaborator (`3` fields).
pub(super) struct CockpitSeating<'a> {
    pilot: &'a mut VehiclePilot,
    footing: &'a mut DeckFooting,
    console: &'a mut CockpitConsole,
}

impl<'a> CockpitSeating<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(
        pilot: &'a mut VehiclePilot,
        footing: &'a mut DeckFooting,
        console: &'a mut CockpitConsole,
    ) -> Self {
        Self { pilot, footing, console }
    }

    pub(super) fn board_restored(
        &mut self,
        assembly: VehicleAssembly,
        optic_channel: u8,
        sight_line: &mut AvatarSight,
        world: &dyn PlanetaryWorld,
    ) -> Vec3 {
        let pos = self.mount_with_momentum(assembly, (Vec3::ZERO, Vec3::ZERO), sight_line, world);
        self.console.select_channel(optic_channel);
        pos
    }

    fn mount_with_momentum(
        &mut self,
        assembly: VehicleAssembly,
        momentum: (Vec3, Vec3),
        sight_line: &mut AvatarSight,
        world: &dyn PlanetaryWorld,
    ) -> Vec3 {
        self.footing.reset();
        let (pos, heading) = self.pilot.mount_with_momentum(assembly, momentum.0, momentum.1, world);
        self.console.select_channel(self.pilot.helm_optic_channel());
        let dock = self.pilot.crane_dock_status(world);
        self.console.sync_cues(crate::menu::DeskAimReadout::Absent, dock);
        sight_line.anchor_vehicle_heading(heading);
        if self.pilot.free_look() {
            sight_line.constrain_shoulders(false, 0.0);
        }
        pos
    }

    pub(super) fn interact_seated(
        &mut self,
        eye: Vec3,
        view_dir: Vec3,
        sight_line: &mut AvatarSight,
        world: &mut dyn PlanetaryWorld,
    ) -> Option<SeatTransition> {
        if self.pilot.driving() {
            if let Some(release) = self.pilot.release_wheel(world) {
                self.console.reset();
                return Some(match release {
                    WheelRelease::Perched(perch_pos) => {
                        sight_line.constrain_shoulders(true, 1.42);
                        SeatTransition::Perched(perch_pos)
                    }
                    WheelRelease::Harnessed(seat_pos) => {
                        sight_line.constrain_shoulders(false, 0.0);
                        SeatTransition::Perched(seat_pos)
                    }
                    WheelRelease::FreeDeck { craft, world_pos, local_pos } => {
                        *self.footing = DeckFooting::boarded(craft, local_pos);
                        sight_line.constrain_shoulders(false, 0.0);
                        SeatTransition::ReleasedToDeck(world_pos)
                    }
                });
            }
        }
        if self.pilot.seated() {
            if let Some(assembly) = world.board_vehicle(eye, view_dir, true) {
                let pos = self.mount_with_momentum(assembly, (Vec3::ZERO, Vec3::ZERO), sight_line, world);
                return Some(SeatTransition::Mounted(pos));
            }
        }
        None
    }

    pub(super) fn perch(
        &mut self,
        eye: Vec3,
        view_dir: Vec3,
        allowance: &dyn SeatAllowance,
        sight_line: &mut AvatarSight,
        world: &mut dyn PlanetaryWorld,
    ) -> Option<Vec3> {
        if let Some(momentum) = self.footing.active_flight_momentum(world) {
            if let Some(assembly) = world.board_vehicle(eye, view_dir, true) {
                self.console.reset();
                return Some(self.mount_with_momentum(assembly, momentum, sight_line, world));
            }
        }
        if let Some((craft, local_seat, frame)) = world.board_passenger_seat(eye, view_dir) {
            self.console.reset();
            self.footing.reset();
            let (pos, heading) = self.pilot.mount_passenger(craft, local_seat, frame);
            sight_line.anchor_vehicle_heading(heading);
            return Some(pos);
        }
        if !allowance.admits(eye, view_dir, world) {
            return None;
        }
        let perch = world.board_vehicle(eye, view_dir, false)?;
        self.console.reset();
        Some(self.mount_with_momentum(perch, (Vec3::ZERO, Vec3::ZERO), sight_line, world))
    }

    pub(super) fn step_driving(
        &mut self,
        dt: f32,
        cargo_mass: f32,
        g_vest: bool,
        controls: &dyn KeyboardControls,
        span: BodySpan,
        posture: AvatarPosture,
        sight_line: &mut AvatarSight,
        world: &dyn PlanetaryWorld,
    ) -> Option<(BodySpan, AvatarPosture, bool)> {
        self.pilot.sync_cargo_ballast(cargo_mass);
        let was_riding = self.pilot.riding();
        let flight_controls = self.console.decorate_controls(&self.pilot, controls);
        let (seat_pos, seat_up, steer_px) = self.pilot.step(dt, &flight_controls, world)?;
        let next_span = if was_riding && self.pilot.riding() {
            span.advanced(seat_pos)
        } else {
            BodySpan::anchored(seat_pos)
        };
        let (next_posture, ground_flight) = if self.pilot.standing() {
            self.console.reset();
            sight_line.constrain_shoulders(false, 0.0);
            sight_line.reorient_surface(seat_up, dt);
            if was_riding {
                if let Some(frame) = world.sample_deck_frame(seat_pos, 1.0) {
                    *self.footing = DeckFooting::boarded(frame.craft(), frame.local_pos());
                }
            }
            (posture.stand_up_recovering(dt), true)
        } else {
            sight_line.constrain_shoulders(!self.pilot.free_look(), 1.42);
            if steer_px.abs() > 1e-5 {
                sight_line.steer_vehicle(steer_px);
            }
            sight_line.reorient_cockpit(seat_up, dt);
            let g_load = self.pilot.proper_g_load(world);
            let onset_g = self.pilot.high_g_onset() + if g_vest { 3.5 } else { 0.0 };
            (posture.crouch_down(dt).sustain_high_g(g_load, onset_g, dt), false)
        };
        Some((next_span, next_posture, ground_flight))
    }
}
