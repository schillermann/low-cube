use glam::Vec3;
use winit::keyboard::KeyCode;
use shipyard::McrnDartBlueprint;
use world::{
    BiomedCubeWorld, CosmicFrame, CraftPose, HeliosphereWorld, OrbitalFleetWorld, PlanetaryWorld, SolarEphemeris, SolarProportions, VehicleAssembly, WorldEarthworks,
};
use crate::avatar::{Avatar, AvatarMotor, AvatarOptics, PlanetaryAvatar};
use crate::controls::{ActionBindings, ControlAction, InputTrigger, KeyboardControls, LocomotionTarget};
use crate::flight::SurfaceFlight;
use crate::zero_g_flight::ZeroGFlight;

struct WalkKeys(Vec3);

impl KeyboardControls for WalkKeys {
    fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
        target.travel(self.0);
    }
}

struct SneakKeys;

impl KeyboardControls for SneakKeys {
    fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
        target.sneak();
    }
}

struct JumpKeys;

impl KeyboardControls for JumpKeys {
    fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
        target.jump();
    }
}

struct IdleKeys;

impl KeyboardControls for IdleKeys {
    fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, _target: &mut dyn LocomotionTarget) {}
}

struct ForwardKeys;

impl KeyboardControls for ForwardKeys {
    fn drive_locomotion(&self, fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
        target.travel(fwd);
    }
}

fn deep_space_dart(vel: Vec3) -> (OrbitalFleetWorld<HeliosphereWorld>, world::CraftIdentity, CraftPose, f32) {
    let earth = BiomedCubeWorld::barren(16);
    let eph = SolarEphemeris::with_frame(
        SolarProportions::true_scale(16),
        0.0,
        CosmicFrame::DeepSpace([10, 0, 0]),
    );
    let mut world = OrbitalFleetWorld::wrapping(HeliosphereWorld::assembled(earth, eph, true));
    let bp = McrnDartBlueprint::new().craft();
    let ship_id = bp.identity();
    let lift = bp.wheel_ground_lift();
    let pose = CraftPose::parked(Vec3::ZERO, glam::Quat::IDENTITY, Vec3::Z);
    assert!(world.park_moving_vehicle(VehicleAssembly::from_blueprint(bp, pose), vel, Vec3::ZERO, Vec3::ZERO));
    (world, ship_id, pose, lift)
}

fn eye_of(avatar: &PlanetaryAvatar) -> Vec3 {
    avatar.sight_cone().gaze(|eye, _| eye)
}

#[test]
fn mag_boots_action_replaces_boarding_ladder_on_key_b() {
    let bindings = ActionBindings::seeded();
    assert_eq!(bindings.trigger_for(ControlAction::MagBoots), InputTrigger::Key(KeyCode::KeyB));
    assert_eq!(ControlAction::MagBoots.title(), "MAG BOOTS");
    assert_eq!(ControlAction::MagBoots.config_key(), "mag_boots");
}

#[test]
fn free_space_eva_without_hull_contact_has_no_phantom_thrust() {
    let (world, _, pose, lift) = deep_space_dart(Vec3::ZERO);
    let open_space = pose.world_point_at(Vec3::new(6.0, 6.2 + lift, 0.0));
    let mut eva_active = PlanetaryAvatar::with_flight(
        open_space,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    let mut eva_idle = PlanetaryAvatar::with_flight(
        open_space,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    let walk = WalkKeys(Vec3::NEG_X);
    for _ in 0..40 {
        eva_active.step_motion(0.02, &walk, &world);
        eva_idle.step_motion(0.02, &IdleKeys, &world);
    }
    for _ in 0..10 {
        eva_active.step_motion(0.02, &JumpKeys, &world);
        eva_idle.step_motion(0.02, &IdleKeys, &world);
    }
    let delta = (eye_of(&eva_active) - eye_of(&eva_idle)).length();
    assert!(
        delta < 1e-4,
        "Astronaut drifting in empty space without jetpack or hull contact must match pure ballistic idle drift (delta={delta:.4})"
    );
}

#[test]
fn crouching_is_disabled_in_weightless_space() {
    let (world, _, pose, lift) = deep_space_dart(Vec3::ZERO);
    let open_space = pose.world_point_at(Vec3::new(6.0, 6.2 + lift, 0.0));
    let mut eva = PlanetaryAvatar::with_flight(
        open_space,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    let upright_y = eye_of(&eva).y;
    for _ in 0..35 {
        eva.step_motion(0.02, &SneakKeys, &world);
    }
    let after_y = eye_of(&eva).y;
    assert!(
        (after_y - upright_y).abs() < 1e-3,
        "Holding Sneak/Crouch in weightless space must keep astronaut upright (before={upright_y:.3}, after={after_y:.3})"
    );
}

#[test]
fn exterior_handhold_crawls_along_hull_and_space_pushes_off_into_free_drift() {
    let (world, _, pose, lift) = deep_space_dart(Vec3::ZERO);
    // Right beside the smooth East exterior hull wall (z = 0.5, clear of the z = 0 canard fin, within arm's reach).
    let beside_hull = pose.world_point_at(Vec3::new(1.58, 6.0 + lift, 0.5));
    let mut eva = PlanetaryAvatar::with_flight(
        beside_hull,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    eva.rotate_degrees(0.0, -55.0);
    let start_y = eye_of(&eva).y;
    for _ in 0..30 {
        eva.step_motion(0.02, &ForwardKeys, &world);
    }
    let climbed_y = eye_of(&eva).y;
    assert!(
        climbed_y > start_y + 0.35,
        "Hand-over-hand EVA crawl looking upward beside hull must climb toward nose (start={start_y:.2}, climbed={climbed_y:.2})"
    );

    // Push off cleanly with Space away from the East wall (+X), then coast beyond arm's reach.
    eva.step_motion(0.02, &JumpKeys, &world);
    for _ in 0..45 {
        eva.step_motion(0.02, &IdleKeys, &world);
    }
    let drifted_x = eye_of(&eva).x;
    assert!(
        drifted_x > 3.2,
        "Space push-off from exterior hull must launch astronaut into free drift (x={drifted_x:.2})"
    );

    // Once in open space beyond arm's reach, trying to walk back toward -X must not reverse drift.
    let before_try = eye_of(&eva).x;
    let try_back = WalkKeys(Vec3::NEG_X);
    for _ in 0..20 {
        eva.step_motion(0.02, &try_back, &world);
    }
    assert!(
        eye_of(&eva).x > before_try + 0.5,
        "After pushing off into empty vacuum, WASD must not reverse ballistic drift"
    );
}

fn equip_mag_boots(avatar: &mut PlanetaryAvatar) {
    use crate::avatar::SatchelPort;
    let mut m = avatar.snapshot_manifest();
    m.credit_code(world::MAG_BOOTS_CODE, 1);
    assert!(m.equip_suit_code(world::MAG_BOOTS_CODE));
    avatar.commit_manifest(m);
}

#[test]
fn mag_boots_on_key_b_latch_to_zero_g_deck_and_release_on_space() {
    let (world, _, pose, lift) = deep_space_dart(Vec3::ZERO);
    let cabin_floor = pose.world_point_at(Vec3::new(-0.5, 6.02 + lift, 0.0));
    let mut crew = PlanetaryAvatar::with_flight(
        cabin_floor,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    assert!(
        !crew.dispatch_trigger(InputTrigger::Key(KeyCode::KeyB)),
        "KeyB must remain locked until Mag-Boots are equipped"
    );
    equip_mag_boots(&mut crew);
    assert!(
        crew.dispatch_trigger(InputTrigger::Key(KeyCode::KeyB)),
        "Pressing KeyB with equipped Mag-Boots must toggle Mag-Boots armed"
    );
    crew.step_motion(0.02, &IdleKeys, &world);
    let latched_y = eye_of(&crew).y;
    let step_fwd = WalkKeys(Vec3::Z);
    for _ in 0..10 {
        crew.step_motion(0.02, &step_fwd, &world);
    }
    assert!(
        (eye_of(&crew).y - latched_y).abs() < 0.08,
        "Armed Mag-Boots on 0g deck must keep crew grounded without floating upward (before={latched_y:.2}, after={:.2})",
        eye_of(&crew).y
    );

    // Space while Mag-Boots are locked must NOT kick off into 0g float (Expanse-style lock).
    for _ in 0..15 {
        crew.step_motion(0.02, &JumpKeys, &world);
    }
    assert!((eye_of(&crew).y - latched_y).abs() < 0.08, "Space with locked Mag-Boots must stay anchored");

    // Disengaging Mag-Boots with KeyB and pressing Space kicks off into weightless float.
    assert!(crew.dispatch_trigger(InputTrigger::Key(KeyCode::KeyB)));
    for _ in 0..15 {
        crew.step_motion(0.02, &JumpKeys, &world);
    }
    assert!(eye_of(&crew).y > latched_y + 0.15, "KeyB off + Space must kick off into 0g float");
}

#[test]
fn exterior_mag_boots_match_moving_ship_velocity() {
    use world::VesselPhysics;
    let ship_vel = Vec3::new(0.0, 50.0, 0.0);
    let (mut world, ship_id, pose, lift) = deep_space_dart(ship_vel);
    let beside_hull = pose.world_point_at(Vec3::new(1.58, 6.5 + lift, 0.5));
    let mut eva = PlanetaryAvatar::with_flight(
        beside_hull,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    equip_mag_boots(&mut eva);
    assert!(eva.dispatch_trigger(InputTrigger::Key(KeyCode::KeyB)));
    for _ in 0..15 {
        let _ = world.step_surface(0.02);
        eva.step_motion(0.02, &IdleKeys, &world);
    }
    eva.blend_subtick(1.0);
    let mid_pose = world.resolve_deck_dynamics(ship_id).expect("dart live").0;
    let settled_local = mid_pose.local_point_of(eye_of(&eva));

    for _ in 0..25 {
        let _ = world.step_surface(0.02);
        eva.step_motion(0.02, &IdleKeys, &world);
    }
    eva.blend_subtick(1.0);
    let end_pose = world.resolve_deck_dynamics(ship_id).expect("dart live").0;
    let after_local = end_pose.local_point_of(eye_of(&eva));
    let tangential_slip = (after_local.y - settled_local.y).hypot(after_local.z - settled_local.z);
    let normal_settle = (after_local.x - settled_local.x).abs();
    assert!(
        (end_pose.origin().y - mid_pose.origin().y) > 20.0 && tangential_slip < 0.05 && normal_settle < 0.30,
        "Exterior Mag-Boots on a 50 m/s moving ship must lock cleanly onto the hull without slip (tangential={tangential_slip:.4}, normal={normal_settle:.3}, settled={settled_local:?}, after={after_local:?})"
    );
}

#[test]
fn mag_boots_status_updates_in_bottom_right_suit_panel() {
    struct SuitHudProbe {
        quads: usize,
        amber_glyphs: usize,
    }
    impl world::MeshTarget for SuitHudProbe {
        fn push_quad(&mut self, quad: world::Quad) {
            self.quads += 1;
            let glyph = quad.radiate(|g| g <= engine::SDF_GLOW_BASE + 0.5);
            quad.transfer(|v0, _, v2, _, _, col| {
                let c = (v0 + v2) * 0.5;
                if glyph && c.x > 0.40 && c.y < -0.710 && col.x > 0.90 && col.y > 0.60 && col.z < 0.25 {
                    self.amber_glyphs += 1;
                }
            });
        }
    }
    let (world, _, pose, lift) = deep_space_dart(Vec3::ZERO);
    let open_space = pose.world_point_at(Vec3::new(6.0, 6.2 + lift, 0.0));
    let mut eva = PlanetaryAvatar::with_flight(
        open_space,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    equip_mag_boots(&mut eva);
    eva.step_motion(0.02, &IdleKeys, &world);
    let mut off_hud = SuitHudProbe { quads: 0, amber_glyphs: 0 };
    eva.emit_reticle_for_frame(crate::surface::DisplayFrame::hd(), &mut off_hud);
    assert_eq!(off_hud.amber_glyphs, 0, "Disarmed Mag-Boots must not highlight in amber");

    assert!(eva.dispatch_trigger(InputTrigger::Key(KeyCode::KeyB)));
    let mut armed_hud = SuitHudProbe { quads: 0, amber_glyphs: 0 };
    eva.emit_reticle_for_frame(crate::surface::DisplayFrame::hd(), &mut armed_hud);
    assert!(
        armed_hud.quads > off_hud.quads && armed_hud.amber_glyphs == 5,
        "Arming Mag-Boots with KeyB must flip bottom-right panel to ARMED (off={}, armed={}, amber={})",
        off_hud.quads,
        armed_hud.quads,
        armed_hud.amber_glyphs
    );

    assert!(eva.dispatch_trigger(InputTrigger::Key(KeyCode::KeyB)));
    let mut disarmed_hud = SuitHudProbe { quads: 0, amber_glyphs: 0 };
    eva.emit_reticle_for_frame(crate::surface::DisplayFrame::hd(), &mut disarmed_hud);
    assert_eq!(disarmed_hud.quads, off_hud.quads);
    assert_eq!(disarmed_hud.amber_glyphs, 0);
}
