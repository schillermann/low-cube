use glam::{Mat4, Quat, Vec2, Vec3};
use world::{BlockMedium, BlockMold, CelestialSystem, MeshTarget, PlanetaryWorld, Quad};
use crate::attire::EvaAttire;
use crate::avatar::{Avatar, AvatarMotor, HandGesture, PlanetaryAvatar};
use crate::controls::{ActionBindings, ControlAction, KeyMotion};
use crate::flight::SurfaceFlight;
use crate::menu::{
    ClosureKinematics, OpticOverlay, PhosphorTone, SilentOverlay, TargetLockOverlay,
    TargetRangeTagOverlay,
};
use crate::zero_g_flight::ZeroGFlight;
use super::{HullClearance, PadClearance};

struct ScaleBandProbe {
    spine_quads: usize,
    peak_quads: usize,
    min_x: f32,
    highest_badge_y: f32,
}

impl ScaleBandProbe {
    const fn empty() -> Self {
        Self { spine_quads: 0, peak_quads: 0, min_x: 2.0, highest_badge_y: -2.0 }
    }
}

impl MeshTarget for ScaleBandProbe {
    fn push_quad(&mut self, quad: Quad) {
        quad.transfer(|v0, v1, v2, v3, _, col| {
            let c = (v0 + v2) * 0.5;
            let q_min_x = v0.x.min(v1.x).min(v2.x).min(v3.x);
            if (0.11..0.38).contains(&c.x) && (-0.26..0.32).contains(&c.y) {
                self.spine_quads += 1;
                self.min_x = self.min_x.min(q_min_x);
                assert!(
                    col.y > col.z && col.z > col.x && ((col.z - col.x) - 0.15 * (col.y - col.x)).abs() < 2e-4,
                    "Every range-scale quad must use the monochromatic 129-deg HUD green hue, got {col:?}"
                );
                if (col - PhosphorTone::PeakPhosphor.color()).length() < 1e-3 {
                    self.peak_quads += 1;
                }
                if (col - PhosphorTone::BadgeWell.color()).length() < 1e-3 {
                    self.highest_badge_y = self.highest_badge_y.max(c.y);
                }
            }
        });
    }
}

struct LaunchpadRocket {
    with_camera: bool,
}

impl LaunchpadRocket {
    const fn new(with_camera: bool) -> Self {
        Self { with_camera }
    }

    fn erect(self, world: &mut dyn PlanetaryWorld) -> f32 {
        let g0 = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 0.0).y;
        let av = Vec3::new(0.25, g0, 1.75);
        let crane_dir = Vec3::new(0.0, -0.8, -0.6).normalize();
        for med in [BlockMedium::CantileverRig, BlockMedium::RocketNozzle] {
            assert!(world.place_molded_surface_block(
                Vec3::new(0.25, g0 + 1.5, 1.25),
                crane_dir,
                av,
                BlockMold::cube().in_medium(med),
            ));
        }
        assert!(world.place_molded_surface_block(
            Vec3::new(1.25, g0 + 2.90, 0.25),
            Vec3::NEG_Y,
            av,
            BlockMold::cube().turn_clockwise().in_medium(BlockMedium::FlightConsole),
        ));
        assert!(world.place_molded_surface_block(
            Vec3::new(1.25, g0 + 1.75, 0.75),
            Vec3::NEG_Z,
            av,
            BlockMold::cube().in_medium(BlockMedium::TitaniumHull),
        ));
        if self.with_camera {
            for (pos, dir, mold) in [
                (Vec3::new(1.25, g0 + 1.75, 1.25), Vec3::NEG_Z, BlockMold::cube().next_form().in_medium(BlockMedium::RocketNozzle)),
                (Vec3::new(1.25, g0 + 1.75, 1.75), Vec3::NEG_Z, BlockMold::cube().in_medium(BlockMedium::RocketCamera)),
                (Vec3::new(1.25, g0 + 0.90, 0.75), Vec3::Y, BlockMold::cube().next_form().in_medium(BlockMedium::RocketCamera)),
            ] {
                assert!(world.place_molded_surface_block(pos, dir, av, mold));
            }
        }
        g0
    }

    fn board(self, world: &mut dyn PlanetaryWorld) -> PlanetaryAvatar {
        self.erect(world);
        let spawn = world.constrain_to_surface(Vec3::new(1.75, 22.0, 0.75), 1.0);
        let mut pilot = PlanetaryAvatar::with_attire_and_bindings(
            spawn,
            Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
            EvaAttire::astronaut(),
            ActionBindings::seeded(),
        );
        pilot.rotate_degrees(-90.0, 10.0);
        assert!(HandGesture::Sit.perform(&mut pilot, world));
        assert!(pilot.use_right_hand(world));
        assert!(pilot.dispatch_trigger(crate::controls::InputTrigger::Key(winit::keyboard::KeyCode::KeyX)));
        let idle = KeyMotion::idle();
        for _ in 0..120 {
            pilot.step_motion(1.0 / 60.0, &idle, world);
        }
        pilot
    }
}

fn capture_reticle_and_scale(pilot: &PlanetaryAvatar) -> (Vec2, Vec<Vec2>, f32) {
    struct AnchorProbe {
        first: Option<Vec2>,
        scale_centers: Vec<Vec2>,
        scale_min_x: f32,
    }
    impl MeshTarget for AnchorProbe {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|v0, v1, v2, v3, _, col| {
                let c = Vec2::new((v0.x + v2.x) * 0.5, (v0.y + v2.y) * 0.5);
                if self.first.is_none() {
                    self.first = Some(c);
                }
                if c.x > -0.34
                    && c.y > -0.60
                    && c.y < 0.70
                    && ((col - PhosphorTone::GlassTint.color()).length() < 1e-3
                        || (col - PhosphorTone::SpineRule.color()).length() < 1e-3
                        || (col - PhosphorTone::BadgeWell.color()).length() < 1e-3)
                {
                    self.scale_centers.push(c);
                    self.scale_min_x = self.scale_min_x.min(v0.x.min(v1.x).min(v2.x).min(v3.x));
                }
            });
        }
    }
    let mut probe = AnchorProbe { first: None, scale_centers: Vec::new(), scale_min_x: 2.0 };
    pilot.emit_reticle_for_aspect(16.0 / 9.0, &mut probe);
    (probe.first.expect("crosshair quad"), probe.scale_centers, probe.scale_min_x)
}

#[test]
fn test_diegetic_target_tag_and_lock_compose_monochromatic_hud_green_without_vertical_bar() {
    let mut silent_probe = ScaleBandProbe::empty();
    SilentOverlay.emit(&mut silent_probe);
    assert_eq!(silent_probe.spine_quads, 0);

    let vp = Mat4::perspective_rh_gl(1.1, 16.0 / 9.0, 0.1, 500.0)
        * Mat4::look_to_rh(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
    let tgt = Vec3::new(0.0, 0.0, -40.0);
    let locked = TargetLockOverlay::new(SilentOverlay, tgt, vp, 0.5625);
    let tagged = TargetRangeTagOverlay::new(
        locked,
        tgt,
        vp,
        ClosureKinematics::new(384.0, -24.0),
        0.5625,
    );

    struct TagCount {
        total: usize,
        below_lock: usize,
    }
    impl MeshTarget for TagCount {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|v0, _, v2, _, _, col| {
                self.total += 1;
                assert!(
                    col.y > col.z && col.z > col.x,
                    "Every diegetic target-tag quad must stay in HUD phosphor green, got {col:?}"
                );
                if (v0.y + v2.y) * 0.5 < -0.06 {
                    self.below_lock += 1;
                }
            });
        }
    }
    let mut probe = TagCount { total: 0, below_lock: 0 };
    tagged.emit(&mut probe);
    assert!(probe.total >= 20 && probe.below_lock >= 12);

    let mut bar_probe = ScaleBandProbe::empty();
    tagged.emit(&mut bar_probe);
    assert_eq!(bar_probe.spine_quads, 0, "Old vertical side-bar spine must no longer be emitted");
}

#[test]
fn test_hull_clearance_resolves_lunar_approach_above_gravity_halo_and_deep_space() {
    let mut world = CelestialSystem::barren_authoritative(32, 1.0);
    let g0 = LaunchpadRocket::new(false).erect(world.as_mut());
    let assembly = world
        .board_vehicle(
            Vec3::new(1.75, g0 + 1.80, 0.75),
            Vec3::new(-0.985, -0.174, 0.0).normalize(),
            false,
        )
        .expect("Rocket perch shell must resolve cleanly from CabinSeat");
    let atlas = world.celestial_atlas();
    let moon_c = CelestialSystem::moon_center(32);

    let lunar_80m = HullClearance::new(
        &assembly,
        moon_c + Vec3::new(0.25, 16.0 + 80.0, 0.25),
        Vec3::new(0.0, -14.0, 0.0),
        Quat::IDENTITY,
    )
    .sample_pad(atlas, world.as_ref());
    lunar_80m.transfer(|in_well, alt, rate| {
        assert!(in_well && (74.0..=84.0).contains(&alt) && (rate + 14.0).abs() < 0.1);
    });

    let deep = HullClearance::new(&assembly, moon_c * 0.5, Vec3::ZERO, Quat::IDENTITY)
        .sample_pad(atlas, world.as_ref());
    assert_eq!(deep, PadClearance::DeepSpace);
}

#[test]
fn test_nose_and_belly_crosshairs_stay_locked_without_moving_with_mouse() {
    let mut world = CelestialSystem::barren_authoritative(32, 1.0);
    let mut pilot = LaunchpadRocket::new(true).board(world.as_mut());

    let (nose_aim_0, _, _) = capture_reticle_and_scale(&pilot);
    let cycle_next = ActionBindings::seeded().trigger_for(ControlAction::MoldRight);
    assert!(pilot.dispatch_trigger(cycle_next));
    let (belly_aim_0, _, _) = capture_reticle_and_scale(&pilot);

    pilot.rotate_degrees(24.0, -14.0);
    let (belly_aim_1, _, _) = capture_reticle_and_scale(&pilot);
    assert!((belly_aim_1 - belly_aim_0).length() < 1e-5, "Belly crosshair must stay locked on mouse nudge");

    let cycle_prev = ActionBindings::seeded().trigger_for(ControlAction::MoldLeft);
    assert!(pilot.dispatch_trigger(cycle_prev));
    pilot.rotate_degrees(-26.0, 12.0);
    let (nose_aim_1, _, _) = capture_reticle_and_scale(&pilot);
    assert!((nose_aim_1 - nose_aim_0).length() < 1e-5, "Nose crosshair must stay locked on mouse nudge");
}
