mod acoustics;
mod caution;
mod controls;
mod residue;
mod throttle;
mod vitrification;
#[cfg(test)]
mod vitrification_tests;

use glam::{Quat, Vec3};
use world::{AttitudeGuidance, CockpitAxes, OpticMount, PilotOrder, PlanetaryWorld, VehicleAssembly};
use crate::attire::{BodyPose, RocketControls};
use crate::controls::KeyboardControls;
use crate::menu::GuidanceReadout;
use super::helm_chart::{HelmChart, OpticTelemetry, OrrerySnapshot};
use super::pad_stiction::PadStictionStep;
use super::reentry_step::AtmosphericEntryStep;
use super::space_step::{
    ContactStep, GravitationStep, GyroStep, InertialDrift, NozzleThrustStep, SpaceStep, TouchdownStep,
};
use super::transfer_arc::{FlipBurnReadout, NavigationCourse};
use super::{CraftDrive, SEAT_EYE_SUPPORT};
pub use self::caution::LaunchCaution;
use self::caution::SpaceKinematics;
use self::controls::{ConsolePedals, HelmTrim};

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
        Self::new(
            SpaceKinematics::boarded(linear_vel, angular_vel),
            RocketControls::neutral(),
            HelmTrim::pad_engaged(),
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

    fn toggle_retro_flip(&mut self, assembly: &VehicleAssembly) -> bool {
        self.trim.toggle_retro(assembly.attitude_capable(), self.kinematics.moving())
    }

    fn toggle_flight_guidance(&mut self, assembly: &VehicleAssembly) -> bool {
        self.trim.toggle_guidance(assembly.spacefaring())
    }

    fn toggle_landing_gear(&mut self, assembly: &VehicleAssembly) -> bool {
        self.trim.toggle_landing_gear(assembly.spacefaring())
    }

    fn toggle_boarding_ladder(&mut self, assembly: &VehicleAssembly) -> bool {
        self.trim.toggle_boarding_ladder(assembly.spacefaring())
    }

    fn cutoff_throttle(&mut self) -> bool {
        self.trim.cutoff_throttle()
    }

    fn guidance_readout(&self) -> GuidanceReadout {
        self.trim.readout()
    }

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
        let onset_g = if assembly.crash_couch_equipped() { 8.5 } else { 4.0 };
        let g_pair = (self.kinematics.proper_g(), onset_g);
        self.kinematics.transfer(|vel, _| {
            self.chart.optic_telemetry(mount, assembly, vel, &order, (max_accel, g_pair))
        })
    }

    fn advance(
        &mut self,
        assembly: &mut VehicleAssembly,
        dt: f32,
        controls: &dyn KeyboardControls,
        world: &dyn PlanetaryWorld,
    ) -> (Vec3, Vec3, f32) {
        let mut pedals = ConsolePedals::idle();
        controls.drive_locomotion(Vec3::Y, Vec3::X, &mut pedals);
        let throttle = self.trim.adjust_throttle(pedals.throttle_delta(), dt);
        let axes = CockpitAxes::from_pose(assembly.pose());
        let (lin_vel, ang_vel) = self.kinematics.transfer(|l, a| (l, a));
        let omega_local = axes.to_local(ang_vel);
        let order = pedals.to_order(throttle, omega_local, self.trim.attitude_guidance());
        if order.manual_input() {
            self.trim.cancel_flip();
        }
        let flipping = self.kinematics.step_retro_flip(&mut self.trim, assembly, dt);
        let (stick_x, stick_z, vert) = pedals.stick_channels(flipping, throttle);
        let target_controls = RocketControls::clamped(stick_x, stick_z, vert);
        self.controls = self.controls.blended(target_controls, 14.0 * dt);
        let fusion = assembly.fusion_equipped();
        let cargo = self.trim.cargo_ballast();
        self.trim.advance_burn(order, assembly, flipping, dt);

        let aerospace = assembly.aerospace_framed();
        let imp = assembly.sample_loaded_impulse(&order, cargo);
        let thrust_dv = if fusion {
            imp.keel_fusion_velocity_delta(aerospace, dt)
        } else {
            imp.velocity_delta(dt)
        };
        let proper_g = if dt > 1e-5 { thrust_dv.length() / (dt * 9.81) } else { 0.0 };

        let pre = AtmosphericEntryStep::new(
            GyroStep::new(
                NozzleThrustStep::new(
                    GravitationStep::new(
                        InertialDrift::new(assembly.origin(), lin_vel, ang_vel),
                        world,
                    ),
                    imp,
                    (fusion, aerospace),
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
        let fusion_lit = fusion && order.vertical_burn() > 0.35;
        self.trim.residue_mut().note_fusion_exhaust(fusion_lit, next_origin, world);
        self.trim.residue_mut().note_touchdown(next_origin, pre_vel, next_vel, world);

        let gravity = contact.gravity_or(|| world.apply_pull(next_origin, 1.0).length());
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

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use world::{CelestialSystem, CraftPose, GearFold, McrnDartBlueprint, VehicleAssembly, VehicleAxes};
    use crate::controls::KeyMotion;
    use super::super::CraftDrive;
    use super::RocketDrive;

    #[test]
    fn toggle_landing_gear_smoothly_folds_and_redeploys_during_flight() {
        let world = CelestialSystem::barren_authoritative(32, 1.0);
        let pose = CraftPose::parked(Vec3::new(0.0, 22.0, 0.0), VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z);
        let mut ship = VehicleAssembly::from_blueprint(McrnDartBlueprint::new().craft(), pose);
        let mut drive = RocketDrive::boarded(&ship, world.as_ref());
        let idle = KeyMotion::idle();
        assert_eq!(GearFold::from_steer_channel(drive.motion_channels().1).eased(), 0.0);

        assert!(drive.toggle_landing_gear(&ship));
        drive.advance(&mut ship, 0.30, &idle, world.as_ref());
        let mid = GearFold::from_steer_channel(drive.motion_channels().1).eased();
        assert!(mid > 0.15 && mid < 0.85, "Expected intermediate hydraulic fold, got {mid}");

        drive.advance(&mut ship, 0.80, &idle, world.as_ref());
        assert!(GearFold::from_steer_channel(drive.motion_channels().1).stowed_flush());

        assert!(drive.toggle_landing_gear(&ship));
        drive.advance(&mut ship, 0.90, &idle, world.as_ref());
        assert_eq!(GearFold::from_steer_channel(drive.motion_channels().1).eased(), 0.0);
    }
}
