use super::*;
use super::super::archive::MemoryBlueprints;

#[test]
fn bundled_blueprints_include_mcrn_dart_and_unn_earth_rockets_when_empty() {
    let archive = BundledBlueprints::new(MemoryBlueprints::empty());
    let saved = archive.load_saved();
    for title in [
        EarthCapsuleBlueprint::TITLE,
        McrnDartBlueprint::TITLE,
        UnnVanguardBlueprint::TITLE,
        UnnAscentPodBlueprint::TITLE,
    ] {
        let entry = saved
            .iter()
            .find(|e| e.title_text() == title)
            .unwrap_or_else(|| panic!("{title} must be shipped as a built-in blueprint"));
        assert!(entry.blueprint().drivable());
        assert!(entry.blueprint().spacefaring());
        assert!(entry.blueprint().attitude_capable());
        assert!(entry.blueprint().thermal_shielded());
        assert!(entry.blueprint().camera_equipped());
        assert!(entry.blueprint().wheel_ground_lift() > 0.20);
    }
}

#[test]
fn bundled_blueprints_do_not_duplicate_saved_mcrn_dart() {
    let mut mem = MemoryBlueprints::empty();
    mem.store(&SavedBlueprint::new(
        McrnDartBlueprint::TITLE.to_owned(),
        McrnDartBlueprint::new().craft(),
    ));
    let archive = BundledBlueprints::new(mem);
    let count = archive
        .load_saved()
        .iter()
        .filter(|e| e.title_text() == McrnDartBlueprint::TITLE)
        .count();
    assert_eq!(count, 1);
}

#[test]
fn full_stack_avatar_perches_on_mcrn_dart_crash_couch_and_engages_wall_console_camera() {
    use glam::Vec3;
    use world::{
        BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, MoldArchetype, PlanetaryWorld,
        WorldEarthworks,
    };
    use crate::attire::{EvaAttire, HeldRelic};
    use crate::avatar::{AirlockAvatar, Avatar, AvatarMotor, AvatarOptics, PlanetaryAvatar};
    use crate::controls::ActionBindings;
    use crate::holo_slate::{HoloSlateAvatar, SightCapture};
    use crate::multi_tool::MultiToolAvatar;

    let mut world = BiomedCubeWorld::barren(16);
    let spot = world.constrain_to_surface(Vec3::new(1.25, 10.0, 1.25), 1.0);
    let rig_eye = spot + Vec3::Y * 1.62;
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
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

    let half = 8.0_f32;
    let backrest_pos = Vec3::new(cu as f32 * 0.5 + 0.25, half + seat_y + 0.95, cv as f32 * 0.5 + 0.25);
    let stand_pos = Vec3::new(cu as f32 * 0.5 + 0.75, half + seat_y, cv as f32 * 0.5 - 0.25);
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm);
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        stand_pos,
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let eye = stand_pos + Vec3::Y * 1.62;
    let to_seat = (backrest_pos - eye).normalize();
    let yaw_deg = to_seat.z.atan2(to_seat.x).to_degrees() + 90.0;
    let pitch_deg = (-to_seat.y).asin().to_degrees();
    inner.rotate_degrees(yaw_deg, pitch_deg);
    let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    let tooled = MultiToolAvatar::wrapping(Box::new(slated), bindings);
    let mut avatar = AirlockAvatar::wrapping(Box::new(tooled));

    assert!(
        avatar.use_left_hand(&mut world),
        "Full Airlock/MultiTool avatar stack must sit on CrashCouch via mouse click with empty hand"
    );
    let seated_pos = SightCapture::from_avatar(&avatar).aim_ray().2;
    assert!(
        (seated_pos.x - (cu as f32 * 0.5 + 0.25)).abs() < 0.05
            && (seated_pos.z - (cv as f32 * 0.5 + 0.25)).abs() < 0.05,
        "Avatar must snap onto CrashCouch center after click-release (got {seated_pos:?})"
    );
    let (screen, _) = avatar
        .cockpit_screen()
        .expect("Seated pilot in MCRN Dart CrashCouch must see wall-to-wall cockpit flatscreen");
    let seated_eye = SightCapture::from_avatar(&avatar).aim_ray().0;
    let corners = screen.corners();
    let center = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
    assert!((screen.width() - 1.45).abs() < 0.03, "expected ~1.45m cockpit flatscreen width, got {}", screen.width());
    assert!((screen.height() - 0.92).abs() < 0.03, "expected ~0.92m landscape cockpit flatscreen height, got {}", screen.height());

    let to_screen = (center - seated_eye).normalize();
    let cur_dir = SightCapture::from_avatar(&avatar).aim_ray().1;
    let mut dyaw = to_screen.z.atan2(to_screen.x) - cur_dir.z.atan2(cur_dir.x);
    while dyaw > std::f32::consts::PI { dyaw -= std::f32::consts::TAU; }
    while dyaw < -std::f32::consts::PI { dyaw += std::f32::consts::TAU; }
    let (cur_pitch, tgt_pitch) = ((-cur_dir.y).asin(), (-to_screen.y).asin());
    avatar.rotate_view(dyaw / 0.0022, (tgt_pitch - cur_pitch) / 0.0022);
    assert!(
        avatar.use_right_hand(&mut world),
        "Clicking center of Cockpit Flatscreen while seated in CrashCouch must engage helm & switch into Nose Camera"
    );
    let mut previews = Vec::new();
    let active_cam = avatar.collect_camera_previews(1.62, &mut previews);
    assert_eq!(previews.len(), 2, "MCRN Dart must expose Nose + Belly exterior RocketCameras");
    assert_eq!(active_cam, 1, "Clicking Flatscreen/WallConsole must switch straight into exterior Nose Camera");
    assert!(avatar.cockpit_screen().is_none(), "Fullscreen exterior Nose Camera must skip 3D cockpit flatscreen pass");
    assert!(avatar.use_right_hand(&mut world), "Releasing helm must return pilot to perched CrashCouch");

    let standing_eye = Vec3::new(cu as f32 * 0.5 + 0.75, half + seat_y + 1.62, cv as f32 * 0.5 + 0.25);
    let wall_dir = (center - standing_eye).normalize();
    let routed = world
        .board_vehicle(standing_eye, wall_dir, false)
        .expect("Clicking flatscreen while standing must route cleanly onto CrashCouch");
    assert!(
        (routed.origin().y - (half + seat_y)).abs() < 0.75,
        "Routed CrashCouch seat must sit inside cockpit near {}, got {}",
        half + seat_y,
        routed.origin().y
    );
}

#[test]
fn crash_couch_high_g_onset_protects_pilot_above_4g_unlike_plain_block() {
    let mut plain = crate::posture::AvatarPosture::crouching();
    let mut couch = crate::posture::AvatarPosture::crouching();
    for _ in 0..90 {
        plain = plain.sustain_high_g(7.5, 4.0, 1.0 / 60.0);
        couch = couch.sustain_high_g(7.5, 8.5, 1.0 / 60.0);
    }
    assert!(plain.cardiac_constriction() > 0.35, "7.5 G on plain block must trigger strong high-G tunnel vision");
    assert!(couch.cardiac_constriction() < 0.01, "7.5 G in gimbaled CrashCouch must stay clear below 8.5 G onset");
}

#[test]
fn unn_rockets_mount_on_separate_crane_towers_and_board_cleanly() {
    use glam::Vec3;
    use world::{
        BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, MoldArchetype, PlanetaryWorld,
        WorldEarthworks,
    };

    let mut world = BiomedCubeWorld::barren(64);
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    for (xz, bp) in [
        ((12.25_f32, -8.25_f32), UnnVanguardBlueprint::new().craft()),
        ((-12.25_f32, -8.25_f32), UnnAscentPodBlueprint::new().craft()),
    ] {
        let ground = world.constrain_to_surface(Vec3::new(xz.0, 40.0, xz.1), 0.0);
        let eye = ground + Vec3::Y * 2.5;
        assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, ground + Vec3::X * 3.0, rig_mold));
        assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &bp));
    }
    let mut snaps = Vec::new();
    world.collect_sector_snapshots(&mut snaps);
    let counts: Vec<usize> = snaps
        .iter()
        .flat_map(|s| s.columns().rigs().iter().map(|r| r.craft_cells().len()))
        .collect();
    assert!(counts.contains(&UnnVanguardBlueprint::new().craft().part_count()));
    assert!(counts.contains(&UnnAscentPodBlueprint::new().craft().part_count()));
}

#[test]
fn tes_world_spawns_with_unn_rockets_on_separate_towers_when_present() {
    use std::path::PathBuf;
    use world::SatchelManifest;
    use crate::world_vault::{DiskWorldVault, RealmPort, WorldArchive, WorldSlug};

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let src = root.join("worlds/tes_world");
    if !src.join("chronicle.wal").exists() {
        return;
    }
    let tmp_root = std::env::temp_dir().join(format!("lc_tes_unn_test_{}", std::process::id()));
    let tmp_w = tmp_root.join("tes_world");
    let _ = std::fs::remove_dir_all(&tmp_root);
    std::fs::create_dir_all(&tmp_w).unwrap();
    for entry in std::fs::read_dir(&src).unwrap().flatten() {
        if entry.path().is_file() {
            std::fs::copy(entry.path(), tmp_w.join(entry.file_name())).unwrap();
        }
    }
    let vault = DiskWorldVault::at_path(tmp_root.clone(), SatchelManifest::empty());
    let target = WorldSlug::new("tes_world".to_owned());
    let Some(spec) = vault.load_roster().into_iter().find(|s| s.same_slug(&target)) else {
        let _ = std::fs::remove_dir_all(&tmp_root);
        return;
    };
    let world = vault.mount_solitary(&spec);
    let mut snaps = Vec::new();
    world.collect_sector_snapshots(&mut snaps);
    let mut masts: Vec<(i32, i32, usize, usize, (i32, i32, i32, i32))> = Vec::new();
    for s in &snaps {
        let sec = s.sector();
        for rig in s.columns().rigs() {
            let (mu, mv) = world::SectorSnapshot::unpack_uv(rig.local_uv(), sec.0, sec.1);
            let wide_bells = rig
                .craft_cells()
                .iter()
                .filter(|(_, _, _, st)| {
                    world::BlockMedium::from_code(st[2]) == world::BlockMedium::RocketNozzle
                        && world::MoldArchetype::from_code(st[0]) == world::MoldArchetype::HullPlate
                })
                .count();
            let (mut u0, mut u1, mut v0, mut v1) = (mu - 2, mu + 1, mv - 2, mv + 1);
            for &(du, dv, _, _) in rig.craft_cells() {
                u0 = u0.min(mu + i32::from(du));
                u1 = u1.max(mu + i32::from(du));
                v0 = v0.min(mv + i32::from(dv));
                v1 = v1.max(mv + i32::from(dv));
            }
            masts.push((mu, mv, rig.craft_cells().len(), wide_bells, (u0, u1, v0, v1)));
        }
    }
    let vanguard_parts = UnnVanguardBlueprint::new().craft().part_count();
    let ascent_parts = UnnAscentPodBlueprint::new().craft().part_count();
    let starter_parts = EarthCapsuleBlueprint::new().craft().part_count();
    let van_mast = masts.iter().find(|&&(_, _, c, _, _)| c == vanguard_parts).copied();
    let asc_mast = masts.iter().find(|&&(_, _, c, _, _)| c == ascent_parts).copied();
    let start_mast = masts.iter().find(|&&(_, _, c, _, _)| c == starter_parts).copied();
    assert!(van_mast.is_some(), "Expected UNN VANGUARD on its own crane tower in tes_world");
    assert!(asc_mast.is_some(), "Expected UNN ASCENT POD on its own crane tower in tes_world");
    assert!(start_mast.is_some(), "Expected EARTH STARTER on its own crane tower in tes_world");
    assert_eq!(van_mast.unwrap().3, 1, "UNN VANGUARD in tes_world must have 1 hull-width chemical engine");
    assert_eq!(asc_mast.unwrap().3, 1, "UNN ASCENT POD in tes_world must have 1 hull-width chemical engine");
    assert_eq!(start_mast.unwrap().3, 1, "EARTH STARTER in tes_world must have 1 hull-width chemical engine");
    assert_ne!((van_mast.unwrap().0, van_mast.unwrap().1), (asc_mast.unwrap().0, asc_mast.unwrap().1));
    assert_ne!((start_mast.unwrap().0, start_mast.unwrap().1), (van_mast.unwrap().0, van_mast.unwrap().1));
    assert_ne!((start_mast.unwrap().0, start_mast.unwrap().1), (asc_mast.unwrap().0, asc_mast.unwrap().1));
    let half = spec.proportions(1.0).earth_blocks() as f32 * 0.25;
    for (label, (_, _, _, _, (u0, u1, v0, v1))) in [
        ("UNN VANGUARD", van_mast.unwrap()),
        ("UNN ASCENT POD", asc_mast.unwrap()),
        ("EARTH STARTER", start_mast.unwrap()),
    ] {
        for u in u0..=u1 {
            for v in v0..=v1 {
                let x = u as f32 * 0.5 + 0.25;
                let z = v as f32 * 0.5 + 0.25;
                let g = world.constrain_to_surface(glam::Vec3::new(x, half + 40.0, z), 0.0);
                for dh in [1.0, 2.5, 4.0, 5.5, 7.0, 9.0] {
                    assert!(
                        world.canopy_drag(g + glam::Vec3::Y * dh) <= 0.01,
                        "{label} cell ({u},{v}) world=({x:.2},{z:.2}) must be clear of tree canopies"
                    );
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&tmp_root);
}
