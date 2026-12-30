mod acoustics;
mod caution;
mod controls;
mod ignition;
mod overdrive;
#[cfg(test)]
mod overdrive_tests;
mod residue;
mod throttle;
mod vitrification;
#[cfg(test)]
mod vitrification_tests;

use glam::{Quat, Vec3};
use world::{AttitudeGuidance, CockpitAxes, GearFold, OpticMount, PilotOrder, PlanetaryWorld, VehicleAssembly};
use crate::attire::{BodyPose, RocketControls};
use crate::controls::KeyboardControls;
use crate::menu::GuidanceReadout;
use super::helm_chart::{HelmChart, OpticTelemetry, OrrerySnapshot};
use super::pad_stiction::PadStictionStep;
use super::reentry_step::{AtmosphericEntryStep, HullFlightStress};
use super::space_step::{
    ContactStep, GravitationStep, GyroStep, InertialDrift, NozzleThrustStep, PadContact,
    PropulsionEnvelope, SpaceStep, TouchdownStep,
};
use super::transfer_arc::{FlipBurnReadout, NavigationCourse};
use super::{CraftDrive, SEAT_EYE_SUPPORT};
pub use self::caution::LaunchCaution;
use self::caution::SpaceKinematics;
use self::controls::{ConsolePedals, HelmTrim};
pub use self::ignition::EngineIgnition;
pub use self::overdrive::{OverdrivePhase, OverdriveReadout};

/// 6-DOF spacecraft propulsion composing `SpaceKinematics`, cockpit controls, `HelmTrim`, and `HelmChart`.
pub struct RocketDrive {
    kinematics: SpaceKinematics,
    controls: RocketControls,
    trim: HelmTrim,
    chart: HelmChart,
}

impl RocketDrive {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        kinematics: SpaceKinematics,
        controls: RocketControls,
        trim: HelmTrim,
        chart: HelmChart,
    ) -> Self {
        Self { kinematics, controls, trim, chart }
    }

    #[cfg(test)]
    pub fn boarded(assembly: &VehicleAssembly, world: &dyn PlanetaryWorld) -> Self {
        Self::boarded_with_momentum(assembly, Vec3::ZERO, Vec3::ZERO, world)
    }

    pub fn boarded_with_momentum(
        assembly: &VehicleAssembly,
        linear_vel: Vec3,
        angular_vel: Vec3,
        world: &dyn PlanetaryWorld,
    ) -> Self {
        let gear = GearFold::from_steer_channel(assembly.pose().steer_turn());
        Self::new(
            SpaceKinematics::boarded(linear_vel, angular_vel),
            RocketControls::neutral(),
            HelmTrim::boarded(EngineIgnition::for_boarding(linear_vel, angular_vel), gear),
            HelmChart::boarded(assembly, world),
        )
    }

    fn peak_burn_accel(assembly: &VehicleAssembly, cargo_mass: f32) -> f32 {
        let full = PilotOrder::from_channels(Vec3::Y, Vec3::ZERO, Vec3::ZERO, AttitudeGuidance::Engaged);
        let imp = assembly.sample_loaded_impulse(&full, cargo_mass);
        if assembly.fusion_equipped() {
            imp.keel_fusion_velocity_delta(assembly.aerospace_framed(), 1.0).length()
        } else {
            imp.velocity_delta(1.0).length()
        }
    }
}

impl CraftDrive for RocketDrive {
    fn motion_channels(&self) -> (f32, f32) {
        self.trim.pose_channels()
    }

    fn shape_pilot_pose(&self, pose: BodyPose) -> BodyPose {
        pose.with_rocket_controls(self.controls)
    }

    fn free_look(&self) -> bool {
        true
    }

    fn proper_g_load(&self) -> f32 {
        self.kinematics.proper_g()
    }

    fn sync_cargo_ballast(&mut self, cargo_mass: f32) {
        self.trim.sync_cargo_ballast(cargo_mass);
    }

    fn drain_flight_residue(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.trim.residue_mut().drain_into(world)
    }

    fn helm_optic_channel(&self, assembly: &VehicleAssembly) -> u8 {
        u8::from(assembly.camera_equipped())
    }

    fn toggle_retro_flip(&mut self, assembly: &VehicleAssembly) -> super::RetroFlipOutcome {
        self.trim.toggle_retro(assembly.attitude_capable(), self.kinematics.moving())
    }

    fn toggle_flight_guidance(&mut self, assembly: &VehicleAssembly) -> bool {
        self.trim.toggle_guidance(assembly.spacefaring())
    }

    fn toggle_landing_gear(&mut self, assembly: &VehicleAssembly) -> bool {
        self.trim.toggle_landing_gear(assembly.spacefaring())
    }

    fn gear_stowed(&self) -> bool {
        self.trim.gear_stowed()
    }

    fn toggle_engine(&mut self) -> bool { self.trim.toggle_engine() }

    fn cutoff_engine(&mut self) {
        self.trim.cutoff_engine();
        self.kinematics = self.kinematics.with_zero_proper_g();
    }

    fn toggle_overdrive(&mut self, assembly: &VehicleAssembly) -> bool { self.trim.toggle_overdrive(assembly.fusion_equipped()) }
    fn high_g_onset(&self, assembly: &VehicleAssembly) -> f32 { self.trim.onset_g(assembly.crash_couch_equipped()) }
    fn engine_ignition(&self) -> EngineIgnition { self.trim.engine_ignition() }
    fn guidance_readout(&self) -> GuidanceReadout { self.trim.readout() }

    fn flip_burn_readout(&self, assembly: &VehicleAssembly) -> FlipBurnReadout {
        let accel = Self::peak_burn_accel(assembly, self.trim.cargo_ballast());
        self.kinematics.transfer(|vel, _| self.chart.flip_burn_readout(assembly, vel, accel))
    }

    fn launch_caution(&self) -> LaunchCaution {
        self.kinematics.launch_caution()
    }

    fn solar_chart_snapshot(&self, assembly: &VehicleAssembly) -> Option<(OrrerySnapshot, f32, bool)> {
        let accel = Self::peak_burn_accel(assembly, self.trim.cargo_ballast());
        let fusion = assembly.fusion_equipped();
        Some(self.kinematics.transfer(|vel, _| (self.chart.cockpit_snapshot(assembly, vel), accel, fusion)))
    }

    fn install_course(&mut self, course: NavigationCourse) {
        self.chart.install_course(course);
    }

    fn space_velocity(&self) -> Vec3 {
        self.kinematics.transfer(|vel, _| vel)
    }

    fn flight_dynamics(&self, assembly: &VehicleAssembly) -> (Vec3, Vec3, Vec3) {
        let (lin_vel, ang_vel) = self.kinematics.transfer(|l, a| (l, a));
        let proper_accel = assembly.normal().normalize_or_zero() * (self.kinematics.proper_g() * 9.81);
        (lin_vel, ang_vel, proper_accel)
    }

    fn apply_handoff(&mut self, next_vel: Vec3, pos_shift: Vec3, world: &dyn PlanetaryWorld) {
        self.kinematics = self.kinematics.shifted_velocity(next_vel);
        self.chart.shift_frame(pos_shift, world);
    }

    fn mark_nose_target(
        &mut self,
        rays: ((Vec3, Vec3), (Vec3, Vec3)),
        assembly: &VehicleAssembly,
        world: &dyn PlanetaryWorld,
    ) -> bool {
        self.kinematics.transfer(|vel, _| {
            self.chart.mark_target(rays, (assembly.origin(), vel), world)
        })
    }

    fn optic_telemetry(&self, mount: OpticMount, assembly: &VehicleAssembly) -> OpticTelemetry {
        let order = self.trim.active_order();
        let max_accel = Self::peak_burn_accel(assembly, self.trim.cargo_ballast());
        let onset_g = self.trim.onset_g(assembly.crash_couch_equipped());
        let g_pair = (self.kinematics.proper_g(), onset_g);
        let overdrive = self.trim.overdrive_readout();
        self.kinematics.transfer(|vel, _| {
            self.chart.optic_telemetry(mount, assembly, vel, &order, (max_accel, g_pair, overdrive))
        })
    }

    fn advance(
        &mut self,
        assembly: &mut VehicleAssembly,
        dt: f32,
        controls: &dyn KeyboardControls,
        world: &dyn PlanetaryWorld,
    ) -> (Vec3, Vec3, f32) {
        self.trim.advance_ignition(dt);
        let (lin_vel, ang_vel) = self.kinematics.transfer(|l, a| (l, a));
        let (order, flipping, target_controls) = if self.trim.engine_live() {
            let mut pedals = ConsolePedals::idle();
            controls.drive_locomotion(Vec3::Y, Vec3::X, &mut pedals);
            let throttle = self.trim.adjust_throttle(pedals.throttle_delta(), dt);
            let axes = CockpitAxes::from_pose(assembly.pose());
            let omega_local = axes.to_local(ang_vel);
            let order = pedals.to_order(&throttle, omega_local, self.trim.attitude_guidance());
            if order.manual_input() {
                self.trim.cancel_flip();
            }
            let flipping = self.kinematics.step_retro_flip(&mut self.trim, assembly, dt);
            let (stick_x, stick_z, vert) = pedals.stick_channels(flipping, &throttle);
            (order, flipping, RocketControls::clamped(stick_x, stick_z, vert))
        } else {
            (
                PilotOrder::from_channels(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, AttitudeGuidance::Manual),
                false,
                self.trim.engine_ignition().cockpit_controls(),
            )
        };
        self.controls = self.controls.blended(target_controls, 14.0 * dt);
        let fusion = assembly.fusion_equipped();
        let cargo = self.trim.cargo_ballast();
        let aerospace = assembly.aerospace_framed();
        let overdrive = self.trim.overdrive_active();
        let imp = assembly.sample_loaded_impulse(&order, cargo);
        let freefall = GravitationStep::new(
            InertialDrift::new(assembly.origin(), lin_vel, ang_vel),
            world,
        )
        .resolve(dt);
        let freefall_vel = freefall.transfer(|_, v, _, _| v);
        let pre = AtmosphericEntryStep::new(
            GyroStep::new(
                NozzleThrustStep::new(
                    freefall,
                    imp,
                    PropulsionEnvelope::from_hull(fusion, aerospace, overdrive),
                    world,
                ),
                imp,
                order.guidance(),
            ),
            assembly,
            world,
        )
        .resolve(dt);
        let pre_vel = pre.transfer(|_, v, _, _| v);
        let anchor = assembly.origin();
        let (stepped, contact) = PadStictionStep::new(
            TouchdownStep::new(pre, assembly, world),
            anchor,
        )
        .resolve_contact(dt);
        let (next_origin, next_vel, next_omega, step_rot) = stepped.transfer(|o, v, w, r| (o, v, w, r));
        let gravity = contact.gravity_or(|| world.apply_pull(next_origin, 1.0).length());
        let non_grav_dv = if matches!(contact, PadContact::Grounded { .. }) {
            let impact_dv = ((next_vel - pre_vel).length() - gravity * dt).max(0.0);
            (pre_vel - freefall_vel).length().max(impact_dv)
        } else {
            (next_vel - freefall_vel).length()
        };
        let proper_g = if dt > 1e-5 { non_grav_dv / (dt * 9.81) } else { 0.0 };
        self.trim.advance_burn(order, assembly, proper_g, flipping, dt);
        let fusion_lit = fusion && order.vertical_burn() > 0.35;
        self.trim.residue_mut().note_fusion_exhaust(fusion_lit, next_origin, world);
        self.trim.residue_mut().note_touchdown(next_origin, pre_vel, next_vel, world);
        let _ = HullFlightStress::evaluate(assembly, pre_vel, next_vel, contact, world);

        let readiness = assembly.launch_readiness(cargo, gravity);
        self.kinematics = self.kinematics.stepped(
            (next_vel, next_omega, proper_g),
            readiness,
            order.vertical_burn() > 0.15,
            dt,
        );
        if step_rot != Quat::IDENTITY {
            assembly.rotate_3d(step_rot);
        }
        assembly.translate_to(next_origin);
        self.chart.sync_flight(assembly, next_vel, contact, world);
        let next_up = assembly.normal().normalize_or_zero();
        let seat_pos = next_origin + next_up * (SEAT_EYE_SUPPORT + 0.12 + assembly.seat_floor_offset());
        (seat_pos, next_up, 0.0)
    }
}
