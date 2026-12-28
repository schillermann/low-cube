use glam::Vec3;
use winit::keyboard::KeyCode;
use shipyard::McrnDartBlueprint;
use world::{
    BlockMedium, BlockMold, Callsign, CardinalTurn, CelestialSystem, CompanionPortal as _,
    CosmicFrame, MoldArchetype, PlanetaryWorld, SatchelManifest,
    SolarProportions, SurvivorLocus, WorldEarthworks as _,
};
use sanctuary::LoopbackPlanet;
use crate::attire::EvaAttire;
use crate::avatar::{
    Avatar as _, AvatarMotor as _, AvatarPresence as _, HandGesture, PlanetaryAvatar,
};
use crate::black_box::PresenceProbe;
use crate::controls::{ActionBindings, KeyMotion, KeyboardControls};
use crate::flight::SurfaceFlight;
use crate::zero_g_flight::ZeroGFlight;

fn avatar_pos(avatar: &PlanetaryAvatar) -> Vec3 {
    let mut probe = PresenceProbe::at_origin();
    avatar.report_presence(&mut probe);
    probe.position()
}

fn temp_journal(tag: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    std::env::temp_dir().join(format!("luma_landing_{tag}_{nanos}.chronicle"))
}

#[test]
fn test_reloading_saved_world_restores_space_position_and_reboards_parked_rocket() {
    let journal = temp_journal("space_reboard");
    let space_pos;
    let props = SolarProportions::compressed(32, 1.0);
    {
        let mut world = LoopbackPlanet::open(
            &journal,
            Callsign::host(),
            props,
            SatchelManifest::starter_kit(),
        )
        .expect("open loopback world");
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
            Vec3::new(1.75, g0 + 2.90, 0.25),
            Vec3::NEG_Y,
            av,
            BlockMold::cube().turn_clockwise().in_medium(BlockMedium::FlightConsole),
        ));
        assert!(world.place_molded_surface_block(
            Vec3::new(1.75, g0 + 1.75, 0.75),
            Vec3::NEG_Z,
            av,
            BlockMold::cube().in_medium(BlockMedium::TitaniumHull),
        ));
        assert!(world.place_molded_surface_block(
            Vec3::new(1.75, g0 + 1.75, 1.25),
            Vec3::NEG_Z,
            av,
            BlockMold::cube().in_medium(BlockMedium::RocketCamera),
        ));

        let spawn = world.constrain_to_surface(Vec3::new(2.25, 22.0, 0.75), 1.0);
        let mut pilot = PlanetaryAvatar::with_attire_and_bindings(
            spawn,
            Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
            EvaAttire::astronaut(),
            ActionBindings::seeded(),
        );
        pilot.rotate_degrees(-90.0, 10.0);
        assert!(HandGesture::Sit.perform(&mut pilot, &mut world));
        assert!(pilot.use_right_hand(&mut world));
        assert!(pilot.adjust_aimed_rig(crate::controls::InputTrigger::Key(KeyCode::KeyK), &mut world));
        assert!(pilot.dispatch_trigger(crate::controls::InputTrigger::Key(KeyCode::KeyX)));

        let mut throttle = KeyMotion::idle();
        throttle.register_key(KeyCode::KeyW, true);
        for _ in 0..600 {
            pilot.step_motion(1.0 / 120.0, &throttle, &world);
            pilot.sync_world_presence(&mut world);
        }
        space_pos = avatar_pos(&pilot);
        assert!(space_pos.y > g0 + 15.0, "Rocket must climb well above launchpad, got {space_pos:?}");

        pilot.seal_world_presence(&mut world);
    }

    let mut reloaded = LoopbackPlanet::open(
        &journal,
        Callsign::host(),
        props,
        SatchelManifest::starter_kit(),
    )
    .expect("reopen loopback world");
    let mut returned = PlanetaryAvatar::with_attire_and_bindings(
        Vec3::ZERO,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
        EvaAttire::astronaut(),
        ActionBindings::seeded(),
    );
    returned.land_on_world(&mut reloaded);

    let restored_pos = avatar_pos(&returned);
    assert!(
        (restored_pos - space_pos).length() < 1.5,
        "Reloaded survivor must return to space checkpoint {space_pos:?}, got {restored_pos:?}"
    );
    assert!(
        returned.helm_occupied(),
        "Reloaded survivor must automatically re-board parked rocket FlightConsole"
    );

    let _ = std::fs::remove_file(&journal);
    let _ = std::fs::remove_file(journal.with_extension("survivors"));
    let _ = std::fs::remove_file(journal.with_extension("survivors.toml"));
}

#[test]
fn test_restored_space_checkpoint_without_parked_craft_spawns_safely_in_eva() {
    let mut world = LoopbackPlanet::ephemeral(
        CelestialSystem::barren_authoritative(32, 1.0),
        Callsign::host(),
        SatchelManifest::starter_kit(),
    );
    let eva_pos = Vec3::new(4.0, 85.0, -12.0);
    world.commit_local_survivor(
        SurvivorLocus::pedestrian(CosmicFrame::earth(), eva_pos),
        SatchelManifest::starter_kit(),
    );

    let mut avatar = PlanetaryAvatar::at(Vec3::ZERO);
    avatar.land_on_world(&mut world);

    assert!((avatar_pos(&avatar) - eva_pos).length() < 0.05);
    assert!(!avatar.helm_occupied());
}

#[test]
fn test_mcrn_dart_nose_cam_quit_reloads_inside_rocket_nose_cam_not_ladder() {
    use crate::attire::HeldRelic;
    use crate::avatar::AvatarOptics as _;
    use crate::holo_slate::SightCapture;

    let journal = temp_journal("mcrn_dart_nose_cam");
    let props = SolarProportions::compressed(32, 1.0);
    let cockpit_pos;
    {
        let mut world = LoopbackPlanet::open(
            &journal,
            Callsign::host(),
            props,
            SatchelManifest::starter_kit(),
        )
        .expect("open loopback world");
        let spot = world.constrain_to_surface(Vec3::new(1.25, 22.0, 1.25), 1.0);
        let rig_eye = spot + Vec3::Y * 1.62;
        let rig_mold =
            BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
        assert!(world.place_molded_surface_block(rig_eye, Vec3::NEG_Y, spot + Vec3::X * 2.0, rig_mold));
        assert!(world.build_rig_blueprint(rig_eye, Vec3::NEG_Y, &McrnDartBlueprint::new().craft()));

        let mut snaps = Vec::new();
        world.collect_sector_snapshots(&mut snaps);
        let (cu, cv, seat_y) = snaps
            .iter()
            .flat_map(|s| {
                let sec = s.sector();
                s.columns().rigs().iter().filter_map(move |rig| {
                    let &(su, sv, sfq, _) = rig
                        .craft_cells()
                        .iter()
                        .find(|(_, _, _, st)| BlockMedium::from_code(st[2]) == BlockMedium::CrashCouch)?;
                    let (mu, mv) = world::SectorSnapshot::unpack_uv(rig.local_uv(), sec.0, sec.1);
                    Some((mu + i32::from(su), mv + i32::from(sv), (rig.arm().0 as f32 + sfq as f32) * 0.25))
                })
            })
            .next()
            .expect("Expected CrashCouch inside mounted MCRN DART");

        let half = props.earth_half();
        let backrest = Vec3::new(cu as f32 * 0.5 + 0.25, half + seat_y + 0.95, cv as f32 * 0.5 + 0.25);
        let stand_pos = Vec3::new(cu as f32 * 0.5 + 0.75, half + seat_y, cv as f32 * 0.5 - 0.25);
        // Seed an earlier checkpoint on the exterior ladder (simulating walking up before entering)
        let ladder_pos = Vec3::new(cu as f32 * 0.5 + 0.25, half + seat_y, cv as f32 * 0.5 - 1.25);
        world.seal_local_survivor(
            SurvivorLocus::pedestrian(CosmicFrame::earth(), ladder_pos),
            SatchelManifest::starter_kit(),
        );

        let mut pilot = PlanetaryAvatar::with_attire_and_bindings(
            stand_pos,
            Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
            EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm),
            ActionBindings::seeded(),
        );
        let to_seat = (backrest - (stand_pos + Vec3::Y * 1.62)).normalize();
        pilot.rotate_degrees(to_seat.z.atan2(to_seat.x).to_degrees() + 90.0, (-to_seat.y).asin().to_degrees());
        assert!(pilot.use_left_hand(&mut world), "Must sit on MCRN Dart CrashCouch");
        pilot.sync_world_presence(&mut world);

        let (screen, _) = pilot.cockpit_screen().expect("Must see MCRN Dart flatscreen");
        let corners = screen.corners();
        let center = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
        let (seated_eye, cur_dir, _, _, _) = SightCapture::from_avatar(&pilot).aim_ray();
        let to_screen = (center - seated_eye).normalize();
        let mut dyaw = to_screen.z.atan2(to_screen.x) - cur_dir.z.atan2(cur_dir.x);
        while dyaw > std::f32::consts::PI { dyaw -= std::f32::consts::TAU; }
        while dyaw < -std::f32::consts::PI { dyaw += std::f32::consts::TAU; }
        let (cur_pitch, tgt_pitch) = ((-cur_dir.y).asin(), (-to_screen.y).asin());
        pilot.rotate_view(dyaw / 0.0022, (tgt_pitch - cur_pitch) / 0.0022);
        assert!(pilot.use_right_hand(&mut world), "Must engage helm & enter Nose Cam");

        let mut previews = Vec::new();
        assert_eq!(pilot.collect_camera_previews(1.62, &mut previews), 1, "Must be in Nose Cam");
        for _ in 0..10 {
            pilot.sync_world_presence(&mut world);
        }
        cockpit_pos = avatar_pos(&pilot);
        pilot.seal_world_presence(&mut world);
    }

    let mut reloaded = LoopbackPlanet::open(
        &journal,
        Callsign::host(),
        props,
        SatchelManifest::starter_kit(),
    )
    .expect("reopen loopback world");
    let mut returned = PlanetaryAvatar::with_attire_and_bindings(
        Vec3::ZERO,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
        EvaAttire::astronaut(),
        ActionBindings::seeded(),
    );
    returned.land_on_world(&mut reloaded);

    assert!(returned.helm_occupied(), "Reloaded MCRN Dart pilot must still occupy the helm");
    let mut previews = Vec::new();
    assert_eq!(
        returned.collect_camera_previews(1.62, &mut previews),
        1,
        "Reloaded MCRN Dart pilot must resume directly in Nose Cam channel 1"
    );
    assert!(
        (avatar_pos(&returned) - cockpit_pos).length() < 1.0,
        "Reloaded pilot must remain in cockpit near {cockpit_pos:?}, got {:?}",
        avatar_pos(&returned)
    );

    let _ = std::fs::remove_file(&journal);
    let _ = std::fs::remove_file(journal.with_extension("survivors"));
    let _ = std::fs::remove_file(journal.with_extension("survivors.toml"));
}
