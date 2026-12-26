use std::cell::RefCell;
use std::rc::Rc;
use glam::Vec3;
use winit::keyboard::KeyCode;
use shipyard::McrnDartBlueprint;
use world::{
    BiomedCubeWorld, BlockMedium, CraftPose, OrbitalFleetWorld, SatchelManifest,
    VehicleAssembly, VesselPhysics, WorldEarthworks,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarOptics, PlanetaryAvatar, SatchelPort};
use crate::controls::ActionBindings;
use crate::flight::SurfaceFlight;
use crate::menu::{EscapeMenu, ModalFrame, ModalGameplay, ModalKeyboard, OverlayDeck};
use crate::session::HeadlessSurface;
use super::{CargoPodOverlay, StorageKind};

fn avatar_looking_north_in_cockpit(pose: CraftPose, lift: f32, manifest: SatchelManifest) -> PlanetaryAvatar {
    // Stand on cockpit floor (layer 9 top = 5.0 + lift) facing North (+Z) toward the North-bulkhead CabinCabinet
    let foot = pose.world_point_at(Vec3::new(0.0, 5.0 + lift, 0.45));
    let mut avatar = PlanetaryAvatar::with_attire_and_bindings(
        foot,
        Box::new(SurfaceFlight::terrestrial(1.0)),
        EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm),
        ActionBindings::seeded(),
    );
    avatar.commit_manifest(manifest);
    let eye = foot + Vec3::Y * 1.62;
    let cabinet_target = pose.world_point_at(Vec3::new(0.0, 5.0 + lift + 1.35, 1.00));
    let to_cab = (cabinet_target - eye).normalize();
    let yaw_deg = to_cab.z.atan2(to_cab.x).to_degrees() + 90.0;
    let pitch_deg = (-to_cab.y).asin().to_degrees();
    avatar.rotate_degrees(yaw_deg, pitch_deg);
    avatar
}

#[test]
fn mcrn_dart_north_bulkhead_cabinet_opens_enforces_four_slots_and_travels_with_ship() {
    let dir = std::env::temp_dir().join(format!("lc_dart_cabinet_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let dart = McrnDartBlueprint::new().craft();
    let cabinet_parts = dart
        .parts()
        .iter()
        .filter(|p| p.block_medium() == BlockMedium::CabinCabinet)
        .count();
    assert_eq!(cabinet_parts, 4, "MCRN Dart North bulkhead must mount 4 vertical CabinCabinet layers");

    let lift = dart.wheel_ground_lift();
    let axes = glam::Quat::IDENTITY;
    let earth_pose = CraftPose::parked(Vec3::new(0.0, 12.0, 0.0), axes, Vec3::Z);
    let assembly = VehicleAssembly::from_blueprint(dart, earth_pose);
    let ship_id = assembly.identity();

    let mut world = OrbitalFleetWorld::wrapping(BiomedCubeWorld::barren(16));
    assert!(world.park_vehicle(assembly));

    let mut stock = SatchelManifest::empty();
    for code in [1u8, 4, 5, 16, 17, 18] {
        stock.credit_code(code, 2);
    }
    let mut avatar = avatar_looking_north_in_cockpit(earth_pose, lift, stock);
    let surface = HeadlessSurface::hd(Rc::new(RefCell::new(Vec::new())));
    let mut modal = OverlayDeck::single(Box::new(EscapeMenu::closed()), Box::new(CargoPodOverlay::at_path(dir.join("cargo.toml"))));

    let (eye, gaze_dir) = avatar.sight_cone().gaze(|e, d| (e, d));
    let hit = world.aimed_surface_face(eye, gaze_dir);
    let deck = world.sample_deck_frame(eye, 1.70);
    assert!(
        modal.interact_hand(-1.0, &surface, &mut avatar, &world),
        "Empty-hand click on MCRN Dart North-bulkhead CabinCabinet must open storage tablet (eye={eye:?}, dir={gaze_dir:?}, hit={hit:?}, deck={deck:?}, lift={lift})"
    );
    assert!(modal.open());

    let initial_slots = StorageKind::occupied_slots(&avatar.snapshot_manifest());
    assert!(initial_slots >= 6, "Expected >= 6 satchel stacks before stowing, got {initial_slots}");
    // StowAll into 4-slot CabinCabinet must store strictly 4 distinct stacks and keep overflow in satchel
    modal.handle_key(KeyCode::Digit2, false, &surface, &mut avatar);
    assert_eq!(
        StorageKind::occupied_slots(&avatar.snapshot_manifest()),
        initial_slots - 4,
        "CabinCabinet must cap storage at 4 slots, leaving overflow stacks safely in satchel"
    );
    modal.toggle_escape(&surface);
    assert!(!modal.open());

    // Relocate the exact same spacecraft far away (mirroring boarding -> spaceflight -> parking) and reload modal from disk
    let flown = world
        .board_craft_by_id(ship_id, earth_pose.origin())
        .expect("MCRN Dart must board cleanly by CraftIdentity");
    let deep_pose = CraftPose::parked(Vec3::new(4800.0, 2200.0, -3100.0), axes, Vec3::Z);
    assert!(world.park_vehicle(VehicleAssembly::from_blueprint(flown.blueprint().clone(), deep_pose)));

    let mut empty_avatar = avatar_looking_north_in_cockpit(deep_pose, lift, SatchelManifest::empty());
    let empty_before = StorageKind::occupied_slots(&empty_avatar.snapshot_manifest());
    let mut reloaded = OverlayDeck::single(Box::new(EscapeMenu::closed()), Box::new(CargoPodOverlay::at_path(dir.join("cargo.toml"))));
    assert!(
        reloaded.interact_hand(-1.0, &surface, &mut empty_avatar, &world),
        "Relocated MCRN Dart CabinCabinet must open the same vessel locker"
    );
    reloaded.handle_key(KeyCode::Digit3, false, &surface, &mut empty_avatar);
    let toml_text = std::fs::read_to_string(dir.join("cargo.toml")).unwrap_or_default();
    let deck_earth = deck;
    let (eye2, dir2) = empty_avatar.sight_cone().gaze(|e, d| (e, d));
    let deck_deep = world.sample_deck_frame(eye2, 1.70);
    let hit_deep = world.aimed_surface_face(eye2, dir2);
    assert_eq!(
        StorageKind::occupied_slots(&empty_avatar.snapshot_manifest()),
        empty_before + 4,
        "All 4 stored stacks must travel with the MCRN Dart across spaceflight (toml={toml_text:?}, deck_earth={deck_earth:?}, deck_deep={deck_deep:?}, hit_deep={hit_deep:?})"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn world_2_mcrn_dart_carries_north_bulkhead_cabin_cabinet_when_present() {
    use sanctuary::{FactTape, Lz4VaultTape};
    use std::path::PathBuf;
    let wal = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../worlds/world_2/chronicle.wal");
    if !wal.exists() {
        return;
    }
    let facts = FactTape::new(Lz4VaultTape::new(wal)).read_facts().unwrap();
    let darts_with_cab = facts
        .iter()
        .filter(|f| match f {
            world::WorldFact::CraftCommissioned { blueprint } => {
                blueprint.parts().iter().filter(|p| p.block_medium() == BlockMedium::CabinCabinet).count() == 4
            }
            _ => false,
        })
        .count();
    assert!(
        darts_with_cab >= 1,
        "WORLD 2 commissioned MCRN Dart must mount the 4-layer North-bulkhead CabinCabinet"
    );
}
