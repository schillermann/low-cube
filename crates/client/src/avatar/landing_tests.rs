use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{
    BlockMedium, BlockMold, Callsign, CelestialSystem, CompanionPortal as _, CosmicFrame,
    PlanetaryWorld, SatchelManifest, SolarProportions, WorldEarthworks as _,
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
        assert!(world.place_molded_surface_block(
            Vec3::new(1.25, g0 + 1.75, 1.25),
            Vec3::NEG_Z,
            av,
            BlockMold::cube().in_medium(BlockMedium::RocketCamera),
        ));

        let spawn = world.constrain_to_surface(Vec3::new(1.75, 22.0, 0.75), 1.0);
        let mut pilot = PlanetaryAvatar::with_attire_and_bindings(
            spawn,
            Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
            EvaAttire::astronaut(),
            ActionBindings::seeded(),
        );
        pilot.rotate_degrees(-90.0, 10.0);
        assert!(HandGesture::Sit.perform(&mut pilot, &mut world));
        assert!(pilot.use_right_hand(&mut world));

        let mut throttle = KeyMotion::idle();
        throttle.register_key(KeyCode::KeyW, true);
        for _ in 0..360 {
            pilot.step_motion(1.0 / 120.0, &throttle, &world);
        }
        space_pos = avatar_pos(&pilot);
        assert!(space_pos.y > g0 + 15.0, "Rocket must climb well above launchpad, got {space_pos:?}");

        pilot.park_helmed_craft(&mut world);
        pilot.sync_world_presence(&mut world);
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
    world.commit_local_survivor(CosmicFrame::earth(), eva_pos, SatchelManifest::starter_kit());

    let mut avatar = PlanetaryAvatar::at(Vec3::ZERO);
    avatar.land_on_world(&mut world);

    assert!((avatar_pos(&avatar) - eva_pos).length() < 0.05);
    assert!(!avatar.helm_occupied());
}
