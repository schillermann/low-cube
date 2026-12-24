use std::f32::consts::PI;
use acoustics::{AcousticWave, RetroPcBoot};
use glam::Vec3;
use crate::attire::RocketControls;

/// Duration of the retro-PC BIOS/avionics power-on sequence before rocket nozzles come online.
pub const ENGINE_BOOT_SECONDS: f32 = 1.85;

/// Polymorphic spacecraft engine power and retro-PC POST boot-up state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EngineIgnition {
    Offline,
    Booting(f32),
    Online,
}

impl EngineIgnition {
    /// Starts `Online` when re-boarding a spacecraft already in flight, and `Offline` when parked on a pad.
    pub fn for_boarding(linear_vel: Vec3, angular_vel: Vec3) -> Self {
        if linear_vel.length_squared() > 0.05 || angular_vel.length_squared() > 1e-5 {
            Self::Online
        } else {
            Self::Offline
        }
    }

    pub const fn live(self) -> bool {
        matches!(self, Self::Online)
    }

    pub fn progress(self) -> f32 {
        match self {
            Self::Offline => 0.0,
            Self::Booting(elapsed) => (elapsed / ENGINE_BOOT_SECONDS).clamp(0.0, 1.0),
            Self::Online => 1.0,
        }
    }

    /// Toggles between `Offline -> Booting(0.0)` (playing retro-PC boot) and `Booting|Online -> Offline` (shutdown).
    pub fn toggled(self) -> Self {
        match self {
            Self::Offline => {
                RetroPcBoot::startup().thump();
                Self::Booting(0.0)
            }
            Self::Booting(_) | Self::Online => {
                RetroPcBoot::shutdown().thump();
                Self::Offline
            }
        }
    }

    pub fn advanced(self, dt: f32) -> Self {
        match self {
            Self::Booting(elapsed) => {
                let next = elapsed + dt.max(0.0);
                if next >= ENGINE_BOOT_SECONDS {
                    Self::Online
                } else {
                    Self::Booting(next)
                }
            }
            Self::Offline | Self::Online => self,
        }
    }

    /// Animates the seated pilot's console hands through a pre-flight switch & stick check while booting.
    pub fn cockpit_controls(self) -> RocketControls {
        match self {
            Self::Offline | Self::Online => RocketControls::neutral(),
            Self::Booting(elapsed) => {
                let p = (elapsed / ENGINE_BOOT_SECONDS).clamp(0.0, 1.0);
                let stick_sweep = if p < 0.65 {
                    let u = p / 0.65;
                    (u * 2.0 * PI).sin() * 0.42
                } else {
                    0.0
                };
                let pitch_sweep = if (0.18..0.72).contains(&p) {
                    let u = (p - 0.18) / 0.54;
                    (u * PI).sin() * 0.32
                } else {
                    0.0
                };
                let lever_check = if (0.45..0.85).contains(&p) {
                    let u = (p - 0.45) / 0.40;
                    (u * PI).sin() * 0.25
                } else {
                    0.0
                };
                RocketControls::clamped(stick_sweep, pitch_sweep, lever_check)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use super::{ENGINE_BOOT_SECONDS, EngineIgnition};

    #[test]
    fn offline_boots_through_sequence_to_online_and_shuts_down_cleanly() {
        let mut state = EngineIgnition::for_boarding(Vec3::ZERO, Vec3::ZERO);
        assert_eq!(state, EngineIgnition::Offline);
        assert!(!state.live());

        state = state.toggled();
        assert!(matches!(state, EngineIgnition::Booting(t) if t == 0.0));
        assert!(!state.live());

        state = state.advanced(ENGINE_BOOT_SECONDS * 0.5);
        assert!(state.progress() > 0.45 && state.progress() < 0.55);
        assert!(!state.live());

        state = state.advanced(ENGINE_BOOT_SECONDS * 0.6);
        assert_eq!(state, EngineIgnition::Online);
        assert!(state.live());

        state = state.toggled();
        assert_eq!(state, EngineIgnition::Offline);
        assert!(!state.live());
    }

    #[test]
    fn toggling_mid_boot_aborts_back_to_offline_and_moving_craft_boards_online() {
        let mid = EngineIgnition::Offline.toggled().advanced(0.4);
        assert_eq!(mid.toggled(), EngineIgnition::Offline);
        assert_eq!(
            EngineIgnition::for_boarding(Vec3::new(0.0, 5.0, 0.0), Vec3::ZERO),
            EngineIgnition::Online
        );
    }

    #[test]
    fn toggle_landing_gear_smoothly_folds_and_redeploys_during_flight() {
        use world::{CelestialSystem, CraftPose, GearFold, McrnDartBlueprint, VehicleAssembly, VehicleAxes};
        use crate::controls::KeyMotion;
        use super::super::super::CraftDrive;
        use super::super::RocketDrive;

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

    #[test]
    fn stowed_landing_gear_persists_across_orbital_helm_release_and_reboarding() {
        use world::{
            BiomedCubeWorld, CraftPose, GearFold, McrnDartBlueprint, OrbitalFleetWorld,
            VehicleAssembly, VehicleAxes, VesselDeck, WorldEarthworks,
        };
        use crate::controls::KeyMotion;
        use crate::drive::VehiclePilot;

        let mut world = OrbitalFleetWorld::wrapping(BiomedCubeWorld::barren_beveled(16, 1.0));
        let pose = CraftPose::parked(
            Vec3::new(0.0, 90.0, 0.0),
            VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y),
            Vec3::Z,
        );
        let dart = McrnDartBlueprint::new().craft();
        let craft_id = dart.identity();
        let mut pilot = VehiclePilot::Pedestrian;
        pilot.mount_with_momentum(VehicleAssembly::from_blueprint(dart, pose), Vec3::Y * 12.0, Vec3::ZERO, &world);
        assert!(pilot.toggle_landing_gear());
        let idle = KeyMotion::idle();
        for _ in 0..20 {
            let _ = pilot.step(0.05, &idle, &world);
        }
        assert!(pilot.gear_stowed());

        assert!(pilot.release_wheel(&mut world).is_some());
        let parked_pose = world.resolve_deck_dynamics(craft_id).expect("Orbital craft remains in fleet").0;
        assert!(
            GearFold::from_steer_channel(parked_pose.steer_turn()).stowed_flush(),
            "Parked orbital craft must keep landing gear stowed after helm release"
        );

        let reboarded = world.board_craft_by_id(craft_id, parked_pose.origin()).expect("Re-board orbital craft");
        pilot.mount_with_momentum(reboarded, Vec3::Y * 12.0, Vec3::ZERO, &world);
        assert!(pilot.gear_stowed(), "Re-boarding stowed orbital craft must restore stowed landing gear");
    }
}
