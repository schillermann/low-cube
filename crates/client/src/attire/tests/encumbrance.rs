use glam::{Quat, Vec3};
use winit::keyboard::KeyCode;
use world::{ClimateZone, CubePlanet, FacetedReliefFace, NullFace, PlanetaryWorld};
use crate::attire::{
    BeltSatchel, BodyPose, CrewPhysique, EvaAttire, HeldRelic, StrideRhythm,
};
use crate::avatar::{AvatarMotor as _, AvatarOptics as _, PlanetaryAvatar};
use crate::controls::{KeyboardControls, LocomotionTarget};
use crate::server_satchel::StartingSatchel;
use super::QuadLedger;

struct BurdenProvision {
    relic: HeldRelic,
    count: u32,
}

impl StartingSatchel for BurdenProvision {
    fn provision(&self, satchel: BeltSatchel) -> BeltSatchel {
        satchel.with_stowed_relic(self.relic, self.count)
    }
}

struct StrideControls;

impl KeyboardControls for StrideControls {
    fn register_key(&mut self, _code: KeyCode, _pressed: bool) {}
    fn drive_locomotion(&self, _forward: Vec3, right: Vec3, target: &mut dyn LocomotionTarget) {
        target.travel(right);
    }
}

struct LeapControls {
    triggered: bool,
}

impl KeyboardControls for LeapControls {
    fn register_key(&mut self, _code: KeyCode, _pressed: bool) {}
    fn drive_locomotion(&self, _forward: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
        if self.triggered {
            target.jump();
        }
    }
}

fn flat_planet() -> CubePlanet {
    let face = Box::new(FacetedReliefFace::in_zone(ClimateZone::Temperate, 8.0, 16));
    CubePlanet::new(vec![face], Box::new(NullFace))
}

fn measure_stride_distance(relic: HeldRelic, stowed_count: u32) -> f32 {
    let world = flat_planet();
    let start = world.constrain_to_surface(Vec3::new(-2.0, 12.0, 0.25), 1.0);
    let mut avatar = PlanetaryAvatar::at(start)
        .with_starting_satchel(&BurdenProvision { relic, count: stowed_count });
    let controls = StrideControls;
    for _ in 0..45 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    let end_eye = avatar.view_projection_matrix(16.0 / 9.0).inverse().project_point3(Vec3::ZERO);
    end_eye.x - start.x
}

fn measure_peak_leap(relic: HeldRelic, stowed_count: u32) -> f32 {
    let world = flat_planet();
    let start = world.constrain_to_surface(Vec3::new(0.25, 12.0, 0.25), 1.0);
    let mut avatar = PlanetaryAvatar::at(start)
        .with_starting_satchel(&BurdenProvision { relic, count: stowed_count });
    let base_eye_y = avatar.view_projection_matrix(16.0 / 9.0).inverse().project_point3(Vec3::ZERO).y;
    let mut peak_gain = 0.0_f32;
    for step in 0..45 {
        avatar.step_motion(1.0 / 60.0, &LeapControls { triggered: step == 0 }, &world);
        let eye_y = avatar.view_projection_matrix(16.0 / 9.0).inverse().project_point3(Vec3::ZERO).y;
        peak_gain = peak_gain.max(eye_y - base_eye_y);
    }
    peak_gain
}

#[test]
fn test_hanging_sack_at_top_right_slot_tip_bulges_right_and_hangs_lower_with_weight() {
    let pose = BodyPose::new(
        Vec3::new(0.0, 9.0, 0.0),
        Quat::IDENTITY,
        Quat::IDENTITY,
        0.8,
        StrideRhythm::new(0.0, 1.0),
        CrewPhysique::OrbitalCadet,
    );
    let jute_bot = Vec3::new(0.45, 0.33, 0.19);
    let hemp_cord = Vec3::new(0.84, 0.70, 0.46);
    let brass_eyelet = Vec3::new(0.88, 0.70, 0.26);
    let sack_bounds = |count: u32| -> (f32, f32, f32, f32, f32, f32) {
        let mut ledger = QuadLedger::empty();
        BeltSatchel::empty()
            .with_stowed_relic(HeldRelic::ExcavatedEarth, count)
            .with_open(true)
            .emit_for_attire(&pose, EvaAttire::astronaut(), &mut ledger);
        let (mut min_x, mut max_x, mut min_y, mut tip_x) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::INFINITY);
        let (mut cord_min_y, mut cord_max_y) = (f32::INFINITY, f32::NEG_INFINITY);
        for q in &ledger.quads {
            q.transfer(|v0, v1, v2, v3, _, col| {
                if (col - jute_bot).length_squared() < 1e-5 {
                    for v in [v0, v1, v2, v3] {
                        min_x = min_x.min(v.x);
                        max_x = max_x.max(v.x);
                        min_y = min_y.min(v.y);
                    }
                } else if (col - brass_eyelet).length_squared() < 1e-5 {
                    for v in [v0, v1, v2, v3] {
                        tip_x = tip_x.min(v.x);
                    }
                } else if (col - hemp_cord).length_squared() < 1e-5 {
                    for v in [v0, v1, v2, v3] {
                        cord_min_y = cord_min_y.min(v.y);
                        cord_max_y = cord_max_y.max(v.y);
                    }
                }
            });
        }
        (min_x, max_x, min_y, tip_x, cord_max_y - cord_min_y, max_x - min_x)
    };
    let (lx0, x0, y0, tip0, cord0, w0) = sack_bounds(0);
    let (lx5, x5, y5, tip5, cord5, w5) = sack_bounds(5);
    let (lx20, x20, y20, _, cord20, w20) = sack_bounds(20);
    let (lx60, x60, y60, _, cord60, w60) = sack_bounds(60);
    assert!(
        (tip0 - 0.148).abs() < 0.01 && (tip0 - tip5).abs() < 1e-5 && cord0 >= 0.065 && cord5 > cord0 && cord60 >= cord20,
        "Sack must hang via a visible cord from the top-right slot corner (x=0.148): tip0={tip0}, cord=({cord0}, {cord5}, {cord60})"
    );
    for lx in [lx0, lx5, lx20, lx60] {
        assert!(
            (lx - 0.1512).abs() < 0.002,
            "Sack left flank must lean directly in contact with the right slot border (x=0.1512), got left_x={lx}"
        );
    }
    assert!(
        x0 < x5 && x5 < x20 && x20 < x60 && w0 < w5 && w5 < w20 && w20 < w60,
        "Hanging sack must bulge progressively further to the right as weight increases: x=({x0}, {x5}, {x20}, {x60})"
    );
    assert!(
        y0 > y5 && y5 > y20 && y20 > y60,
        "Hanging sack must sag progressively lower along the slot palette: y=({y0}, {y5}, {y20}, {y60})"
    );
}

#[test]
fn test_inventory_weight_reduces_player_speed_without_lowering_jump_height() {
    let dist_free = measure_stride_distance(HeldRelic::EmptyPalm, 0);
    let dist_light = measure_stride_distance(HeldRelic::PlankBlock, 2);
    let dist_mod = measure_stride_distance(HeldRelic::ExcavatedEarth, 3);
    let dist_heavy = measure_stride_distance(HeldRelic::QuarriedStone, 8);
    assert!(
        dist_free > dist_light && dist_light > dist_mod && dist_mod > dist_heavy,
        "Heavier inventory must progressively slow player movement: free={dist_free}, light={dist_light}, mod={dist_mod}, heavy={dist_heavy}"
    );

    let leap_free = measure_peak_leap(HeldRelic::EmptyPalm, 0);
    let leap_light = measure_peak_leap(HeldRelic::PlankBlock, 2);
    let leap_mod = measure_peak_leap(HeldRelic::ExcavatedEarth, 3);
    let leap_heavy = measure_peak_leap(HeldRelic::QuarriedStone, 8);
    assert!(
        (leap_free - leap_light).abs() < 1e-4
            && (leap_free - leap_mod).abs() < 1e-4
            && (leap_free - leap_heavy).abs() < 1e-4,
        "Inventory weight must preserve full jump height: free={leap_free}, light={leap_light}, mod={leap_mod}, heavy={leap_heavy}"
    );

    let held_burden = BeltSatchel::empty()
        .carried_burden(EvaAttire::astronaut().with_relics(HeldRelic::QuarriedStone, HeldRelic::RigWrench));
    assert!(
        held_burden.scale_pace(6.0) < 6.0,
        "Items carried in hands must also contribute to horizontal movement encumbrance"
    );
}

#[test]
fn test_heavily_burdened_miner_clears_one_block_step_inside_dug_chamber() {
    use world::{BiomedCubeWorld, WorldEarthworks as _};
    use crate::controls::KeyMotion;
    use crate::physics::{EarthPhysics, PlanetaryPhysics};
    use crate::server_satchel::{EvaKitSatchel, ParsedSatchel};

    let mut world = BiomedCubeWorld::beveled(64, 1.0);
    let surf_y = world.constrain_to_surface(Vec3::new(2.25, 40.0, 2.25), 0.0).y;
    for &x in &[2.25, 2.75] {
        for &z in &[2.25, 2.75] {
            for _ in 0..6 {
                let fy = world.constrain_to_surface(Vec3::new(x, surf_y + 2.0, z), 0.0).y;
                assert!(world.excavate_surface(Vec3::new(x, fy + 1.0, z), Vec3::NEG_Y));
            }
        }
    }
    let floor_y = world.constrain_to_surface(Vec3::new(2.25, surf_y - 3.0, 2.25), 0.0).y;
    for &x in &[2.25, 2.75] {
        for &(z, start_k) in &[(1.75, 0), (1.25, 0), (0.75, 1), (0.25, 1)] {
            for k in start_k..5 {
                assert!(world.excavate_surface(Vec3::new(x, floor_y + (k as f32) * 0.5 + 0.25, z + 0.5), Vec3::NEG_Z));
            }
        }
    }
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::SuitRadio);
    let mut kits: Vec<Box<dyn StartingSatchel>> = vec![
        Box::new(EvaKitSatchel::new()),
        Box::new(ParsedSatchel::parse("crust_block:80,excavated_earth:60", "test")),
    ];
    for kit in kits.drain(..) {
        let mut miner = PlanetaryAvatar::with_attire(
            Vec3::new(2.50, floor_y + 1.0, 1.50),
            EarthPhysics::new().surface_flight(1.0),
            attire,
        )
        .with_starting_satchel(kit.as_ref());
        let mut ctrl = KeyMotion::idle();
        ctrl.register_key(KeyCode::KeyW, true);
        for _ in 0..30 {
            miner.step_motion(1.0 / 60.0, &ctrl, &world);
        }
        ctrl.register_key(KeyCode::Space, true);
        for frame in 0..90 {
            if frame == 2 {
                ctrl.register_key(KeyCode::Space, false);
            }
            miner.step_motion(1.0 / 60.0, &ctrl, &world);
        }
        let end_eye = miner.view_projection_matrix(1.0).inverse().project_point3(Vec3::ZERO);
        assert!(
            end_eye.z < 0.90 && end_eye.y >= floor_y + 2.25,
            "Burdened miner in 5-block chamber must clear 1-block step on single jump tap, got {end_eye:?} (floor={floor_y})"
        );
    }
}
