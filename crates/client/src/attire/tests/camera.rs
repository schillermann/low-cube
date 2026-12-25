use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BlockMold, PlanetaryWorld, WorldEarthworks};
use crate::attire::{BeltSatchel, EvaAttire, HeldRelic, PhotoShutter, SightMode};
use crate::avatar::{
    Avatar as _, AvatarMotor as _, AvatarOptics as _, AvatarPresence as _, PhotoPort as _,
    PlanetaryAvatar, SatchelPort as _,
};
use acoustics::{AcousticWave, ShutterClick};
use crate::controls::{ActionBindings, InputTrigger, KeyMotion, KeyboardControls};
use crate::holo_slate::HoloSlateAvatar;
use crate::multi_tool::MultiToolAvatar;
use crate::photo_plate::PhotoPlate;
use crate::server_satchel::{ArgumentSatchel, EvaKitSatchel, FileSatchel, ParsedSatchel, StartingSatchel};
use super::QuadLedger;

#[test]
fn test_server_satchel_parses_cli_and_custom_inventory_specs() {
    let cadet = EvaAttire::astronaut();
    let test_satchel = EvaKitSatchel::new().provision(BeltSatchel::empty());
    assert_eq!(test_satchel.resource_tally(HeldRelic::CantileverCrane, cadet), 1);
    assert_eq!(test_satchel.resource_tally(HeldRelic::FieldCamera, cadet), 1);
    assert_eq!(test_satchel.resource_tally(HeldRelic::VehicleBlueprint, cadet), 1);
    assert_eq!(test_satchel.resource_tally(HeldRelic::RocketCamera, cadet), 4);
    assert!(HeldRelic::EmptyPalm.parse_token("cross_axle").is_none());
    assert!(HeldRelic::EmptyPalm.parse_token("knightly_sword").is_none());

    let custom = ParsedSatchel::parse("field_camera:2, rig_wrench, car_wheel:4", "test").provision(BeltSatchel::empty());
    assert_eq!(custom.resource_tally(HeldRelic::FieldCamera, cadet), 2);
    assert_eq!(custom.resource_tally(HeldRelic::RigWrench, cadet), 1);
    assert_eq!(custom.resource_tally(HeldRelic::CarWheel, cadet), 4);
    assert_eq!(custom.resource_tally(HeldRelic::FlightConsole, cadet), 0);

    let args = vec!["client".to_string(), "--inventory".to_string(), "camera,suit_radio:1".to_string()];
    let cli_satchel = ArgumentSatchel::from_arguments(&args, Box::new(FileSatchel::server(Box::new(EvaKitSatchel::new()))))
        .provision(BeltSatchel::empty());
    assert_eq!(cli_satchel.resource_tally(HeldRelic::FieldCamera, cadet), 1);
    assert_eq!(cli_satchel.resource_tally(HeldRelic::SuitRadio, cadet), 1);

    let root_toml = format!("{}/../../server.toml", env!("CARGO_MANIFEST_DIR"));
    let root_satchel = FileSatchel::from_path(&root_toml, Box::new(EvaKitSatchel::new()))
        .provision(BeltSatchel::empty());
    assert_eq!(root_satchel.resource_tally(HeldRelic::CantileverCrane, cadet), 1);
    assert_eq!(root_satchel.resource_tally(HeldRelic::FieldCamera, cadet), 1);
    assert_eq!(root_satchel.resource_tally(HeldRelic::VehicleBlueprint, cadet), 1);
    assert_eq!(root_satchel.resource_tally(HeldRelic::RocketCamera, cadet), 4);
    assert_eq!(root_satchel.resource_tally(HeldRelic::FlightConsole, cadet), 1);
    assert_eq!(root_satchel.resource_tally(HeldRelic::RocketNozzle, cadet), 6);

    for code in 1..(HeldRelic::COUNT as u8) {
        let relic = HeldRelic::from_code(code);
        if relic.free_palm() {
            continue;
        }
        if relic.placeable_block() {
            assert_eq!(world::RelicCatalog::from_medium(relic.block_medium()), code);
        } else {
            assert_eq!(world::RelicCatalog::from_find(relic.surface_find()), code);
        }
    }

    let cheated = ParsedSatchel::parse("fusion_torch:99, gold_ore:99", "cheat");
    let server_kit = world::SatchelManifest::parse_server_kit("rig_wrench:1, suit_radio:1", "server");
    let (synced_satchel, synced_attire) = BeltSatchel::empty().apply_manifest(
        server_kit,
        cadet.with_next_shell().with_relics(HeldRelic::FusionTorch, HeldRelic::GoldOre),
    );
    let _ = cheated;
    assert_eq!(synced_satchel.resource_tally(HeldRelic::FusionTorch, synced_attire), 0);
    assert_eq!(synced_satchel.resource_tally(HeldRelic::GoldOre, synced_attire), 0);
    assert_eq!(synced_satchel.resource_tally(HeldRelic::RigWrench, synced_attire), 1);
    assert_eq!(synced_satchel.resource_tally(HeldRelic::SuitRadio, synced_attire), 1);
    assert_eq!(synced_satchel.resource_tally(HeldRelic::CantileverCrane, synced_attire), 1);
}

fn multi_tool_avatar_with_camera(spawn: Vec3) -> MultiToolAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        spawn,
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let mut manifest = inner.snapshot_manifest();
    manifest.credit_code(HeldRelic::FieldCamera.code(), 1);
    inner.commit_manifest(manifest);
    let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    MultiToolAvatar::wrapping(Box::new(slated), bindings)
}

fn place_camera_with_multi_tool(avatar: &mut MultiToolAvatar, world: &mut dyn PlanetaryWorld) {
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    assert_eq!(avatar.selected_satchel_block().map(|(r, _)| r), Some(HeldRelic::FieldCamera));
    assert!(!avatar.use_right_hand(world));
    let mut placed = false;
    for _ in 0..60 {
        if avatar.step_digging(world) {
            placed = true;
            break;
        }
    }
    let _ = avatar.release_hand(world);
    assert!(placed, "Multi-Tool Construct mode must place FieldCamera tripod into the world");
}

#[test]
fn test_field_camera_cannot_be_held_or_used_for_selfies_and_develops_png_plate() {
    let shutter_sound = ShutterClick::mechanical();
    let open_peak = (1..15).map(|ms| shutter_sound.amplitude_at((ms as f32) * 0.001).abs()).fold(0.0f32, f32::max);
    let close_peak = (64..85).map(|ms| shutter_sound.amplitude_at((ms as f32) * 0.001).abs()).fold(0.0f32, f32::max);
    assert!(open_peak > 0.25 && close_peak > 0.20 && shutter_sound.riff_wave().starts_with(b"RIFF"));

    assert!(!HeldRelic::FieldCamera.fits_hand(1.0));
    assert!(!HeldRelic::FieldCamera.fits_hand(-1.0));

    let mut world = world::BiomedCubeWorld::beveled(16, 1.0);
    let spawn = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 1.0);
    let bare = PlanetaryAvatar::at(spawn);
    let mut bare_mesh = QuadLedger::empty();
    bare.emit_appearance(&mut bare_mesh);

    let mut forced = PlanetaryAvatar::at(spawn);
    forced.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::FieldCamera, HeldRelic::EmptyPalm));
    let mut forced_mesh = QuadLedger::empty();
    forced.emit_appearance(&mut forced_mesh);
    assert_eq!(forced_mesh.quads.len(), bare_mesh.quads.len(), "FieldCamera must never render in hand");
    assert!(!forced.dispatch_trigger(InputTrigger::WheelClick), "No handheld/selfie shutter may fire");
    assert_eq!(forced.take_photo_shutter(), PhotoShutter::Idle);
    forced.rotate_degrees(0.0, 58.0);
    assert!(!forced.use_right_hand(&mut world) && !forced.release_hand(&mut world));
    assert!(world.placed_camera_tripod().is_none(), "Direct hand placement must reject FieldCamera");

    let temp_dir = std::env::temp_dir().join("lowcube_test_screenshots");
    let path = PhotoPlate::new(4, 3, vec![180u8; 4 * 3 * 4]).develop_into(temp_dir.to_str().unwrap(), "front");
    let bytes = std::fs::read(&path).expect("PNG screenshot must exist on disk");
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.ends_with(b"IEND\xaeB`\x82"));
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_placed_camera_runs_six_second_white_self_timer_countdown() {
    let mut world = world::BiomedCubeWorld::beveled(16, 1.0);
    let spawn = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 1.0);
    let mut avatar = multi_tool_avatar_with_camera(spawn);

    let mut base_reticle = QuadLedger::empty();
    avatar.emit_reticle(&mut base_reticle);
    avatar.rotate_degrees(0.0, 58.0);
    place_camera_with_multi_tool(&mut avatar, &mut world);

    // Must holster Multi-Tool before clicking the placed camera to trigger its self-timer
    assert!(!avatar.use_left_hand(&mut world));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert!(avatar.use_right_hand(&mut world));
    assert_eq!(avatar.take_photo_shutter(), PhotoShutter::Idle);
    let (mut cd_large, mut cd_small) = (QuadLedger::empty(), QuadLedger::empty());
    avatar.emit_reticle(&mut cd_large);
    avatar.step_motion(0.8, &KeyMotion::idle(), &world);
    avatar.emit_reticle(&mut cd_small);
    let span_y = |l: &QuadLedger| {
        l.quads
            .iter()
            .skip(base_reticle.quads.len())
            .map(|q| q.transfer(|v0, _, v2, _, _, _| v0.y.abs().max(v2.y.abs())))
            .fold(0.0f32, f32::max)
    };
    assert!(cd_large.quads.len() > base_reticle.quads.len() && span_y(&cd_large) > span_y(&cd_small) + 0.04);
    assert_eq!(cd_large.quads.last().unwrap().transfer(|_, _, _, _, _, col| col), Vec3::ONE);
    avatar.step_motion(5.3, &KeyMotion::idle(), &world);
    assert_eq!(avatar.take_photo_shutter(), PhotoShutter::Triggered(SightMode::LookingGlassSight));
    assert!(avatar.polaroid_tilt().abs() > 0.05);
}

#[test]
fn test_camera_on_three_dirt_blocks_photographs_from_tripod_lens_and_picks_up_in_one_click() {
    let mut world = world::BiomedCubeWorld::beveled(16, 1.0);
    let spawn = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 1.0);
    let mut avatar = multi_tool_avatar_with_camera(spawn);
    let g0 = world.constrain_to_surface(Vec3::new(0.25, 22.0, -0.75), 0.0).y;
    for step in 0..3 {
        let eye = Vec3::new(0.25, g0 + 0.75 + (step as f32) * 0.5, -0.75);
        assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spawn, BlockMold::cube().in_medium(HeldRelic::ExcavatedEarth.block_medium())));
    }
    avatar.rotate_degrees(0.0, 18.0);
    place_camera_with_multi_tool(&mut avatar, &mut world);
    let (tripod_hub, _, _) = world.placed_camera_tripod().expect("World must report placed camera tripod hub");
    assert!(tripod_hub.y > spawn.y + 0.7);

    assert!(!avatar.adjust_aimed_rig(InputTrigger::WheelClick, &mut world));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    avatar.rotate_degrees(0.0, -24.0);
    assert!(avatar.use_right_hand(&mut world));
    let mut walked = KeyMotion::idle();
    walked.register_key(KeyCode::KeyS, true);
    walked.register_key(KeyCode::KeyD, true);
    for _ in 0..20 {
        avatar.step_motion(0.05, &walked, &world);
    }
    avatar.rotate_degrees(45.0, 0.0);
    avatar.step_motion(5.1, &KeyMotion::idle(), &world);
    let PhotoShutter::Triggered(sight) = avatar.take_photo_shutter() else {
        panic!("Placed camera self-timer must trigger after 6 seconds");
    };
    let shot_vp = avatar.view_projection_for_sight(16.0 / 9.0, sight);
    let shot_eye = shot_vp.inverse().project_point3(Vec3::new(0.0, 0.0, -1.0));
    assert!((shot_eye - tripod_hub).length() < 0.35);
    let live_eye = avatar.view_projection_matrix(16.0 / 9.0).inverse().project_point3(Vec3::new(0.0, 0.0, -1.0));
    assert!((live_eye - shot_eye).length() > 1.5);

    let mut pickup_avatar = PlanetaryAvatar::at(spawn);
    pickup_avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm));
    pickup_avatar.rotate_degrees(0.0, -6.0);
    assert!(pickup_avatar.use_right_hand(&mut world), "Multi-Tool Excavate must dismantle placed FieldCamera in one click");
    assert!(world.placed_camera_tripod().is_none());
    assert_eq!(pickup_avatar.snapshot_manifest().count_of(HeldRelic::FieldCamera.code()), 1);
    assert_eq!(pickup_avatar.snapshot_manifest().held_codes(), (HeldRelic::RigWrench.code(), 0));
}

#[test]
fn test_glass_slate_prints_field_camera_directly_into_world_via_multi_tool() {
    let mut world = world::BiomedCubeWorld::barren_beveled(16, 1.0);
    let spawn = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 1.0);
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        spawn,
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let mut manifest = inner.snapshot_manifest();
    manifest.credit_code(HeldRelic::CopperOre.code(), 2);
    manifest.credit_code(HeldRelic::GoldOre.code(), 1);
    inner.commit_manifest(manifest);
    inner.rotate_degrees(0.0, 52.0);
    let mut avatar = MultiToolAvatar::wrapping(Box::new(HoloSlateAvatar::wrapping(Box::new(inner), bindings)), bindings);

    // Open Glass Slate (C -> HullParts), switch left to EvaTools (A), move down to FieldCamera (S), arm with Enter
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyA)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyS)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::FieldCamera.code()), 0);
    assert!(avatar.print_armed_blueprint(&mut world), "FieldCamera blueprint must print directly into world");
    assert!(world.placed_camera_tripod().is_some());
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert!(avatar.use_right_hand(&mut world), "Holstered click on printed FieldCamera must arm self-timer shutter");
}
