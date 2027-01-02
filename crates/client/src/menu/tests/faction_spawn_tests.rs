use std::path::PathBuf;
use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BodyId, CosmicFrame, FactionOrigin, SatchelManifest};
use crate::avatar::{Avatar, PlanetaryAvatar};
use crate::menu::{
    EscapeMenu, ModalDirective, ModalKeyboard, ModalPointer, ModalStage, SavedWorldStudio,
    ScreenPoint, WorldLayout, WorldStudio,
};
use crate::world_vault::{DiskWorldVault, RealmPort, WallEpoch, WorldArchive};
use super::{FakeSurface, QuadCapture};

fn temp_faction_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "low_cube_faction_{tag}_{}_{}",
        std::process::id(),
        WallEpoch::new().nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn test_create_world_locks_chosen_faction_and_persists_to_world_toml() {
    let dir = temp_faction_dir("create_lock");
    let vault = DiskWorldVault::at_path(&dir, SatchelManifest::starter_kit());
    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = EscapeMenu::opened_on_worlds(Box::new(SavedWorldStudio::live(vault.clone())));
    let layout = WorldLayout::new();

    // Select MIR (slot 1), enter name, and commit
    let mir_btn = layout.faction_button(1);
    menu.move_cursor(ScreenPoint::new(mir_btn.center_x(), mir_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);

    let create_btn = layout.create_button();
    menu.move_cursor(ScreenPoint::new(create_btn.center_x(), create_btn.center_y()));
    assert!(
        matches!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ActivateWorld(spec) if spec.faction() == FactionOrigin::Mir),
        "Creating world must immediately activate with the locked MIR faction"
    );

    let roster = vault.load_roster();
    assert_eq!(roster.len(), 1);
    assert_eq!(roster[0].faction(), FactionOrigin::Mir);
    assert!(roster[0].roster_button_label(false).contains("[MIR]"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_each_faction_mounts_in_its_dedicated_frame_and_spawn_structure() {
    let dir = temp_faction_dir("spawn_frames");
    let mut vault = DiskWorldVault::at_path(&dir, SatchelManifest::starter_kit());
    let surface = FakeSurface::active();

    for (slot, expected_faction) in FactionOrigin::all().into_iter().enumerate() {
        let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
        let mut menu = EscapeMenu::opened_on_worlds(Box::new(SavedWorldStudio::live(vault.clone())));
        let layout = WorldLayout::new();
        if !vault.load_roster().is_empty() {
            let new_btn = layout.new_world_button();
            menu.move_cursor(ScreenPoint::new(new_btn.center_x(), new_btn.center_y()));
            let _ = menu.press_mouse(&surface, &mut avatar);
        }
        let fbtn = layout.faction_button(slot);
        menu.move_cursor(ScreenPoint::new(fbtn.center_x(), fbtn.center_y()));
        let _ = menu.press_mouse(&surface, &mut avatar);
        let _ = menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar);

        let spec = vault.load_roster().into_iter().next().expect("persisted faction world");
        assert_eq!(spec.faction(), expected_faction);

        let mut world = vault.mount_solitary(&spec);
        match expected_faction {
            FactionOrigin::Utn => {
                assert_eq!(world.cosmic_frame(), CosmicFrame::Body(BodyId::EARTH));
            }
            FactionOrigin::Mir => {
                assert_eq!(world.cosmic_frame(), CosmicFrame::Body(BodyId::MARS));
                let spawn = world.assigned_spawn_point().expect("MIR Mars dome spawn");
                assert!(spawn.y > 4.0, "MIR player must spawn on Mars surface under the habitat dome");
                assert!(world.sample_deck_frame(spawn, 1.0).is_some(), "MIR spawn must stand inside the pressurized dome");
            }
            FactionOrigin::Shard => {
                assert_eq!(world.cosmic_frame(), CosmicFrame::Body(BodyId::CERES));
                let spawn = world.assigned_spawn_point().expect("SHARD Ceres station spawn");
                assert!(spawn.y > 2.0, "SHARD player must spawn on Ceres inside the asteroid station");
                assert!(world.sample_deck_frame(spawn, 1.0).is_some(), "SHARD spawn must stand inside the asteroid station");
            }
            FactionOrigin::Smtc => {
                assert!(
                    matches!(world.cosmic_frame(), CosmicFrame::DeepSpace([x, 0, 0]) if x > 0),
                    "SMTC must spawn in deep space between Mars and Jupiter"
                );
                let spawn = world.assigned_spawn_point().expect("SMTC transit station spawn");
                assert_eq!(spawn, Vec3::new(0.0, 1.0, 0.0));
                assert!(world.sample_deck_frame(spawn, 1.0).is_some(), "SMTC spawn must stand inside the transit station concourse");
            }
        }
        avatar.land_on_world(world.as_mut());
        assert!(vault.erase_world(spec.slug()));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_multiplayer_first_join_selects_and_locks_guest_faction_on_server() {
    use sanctuary::{
        FactionPassport, FixedPassport, HandshakeIdentity, JoinTarget, PassportVault, RemotePlanet,
        SanctuaryHost,
    };
    use world::{Callsign, CelestialSystem, PlanetaryWorld, SolarProportions, VesselPhysics};

    let props = SolarProportions::true_scale(32);
    let host_world = CelestialSystem::heliosphere_for_faction(props, 1.0, FactionOrigin::Utn);
    let host = SanctuaryHost::bind_named_cosmos("127.0.0.1:0", Callsign::host(), host_world, props)
        .expect("bind multiplayer host")
        .spawn_standby();
    let target = JoinTarget::Direct(host.local_addr().expect("host addr"));

    // First join: guest chooses MIR -> server spawns & seals guest under the Mars Habitat Dome.
    let guest_keys = HandshakeIdentity::generate();
    let first_vault: Box<dyn PassportVault> = Box::new(FactionPassport::new(
        Box::new(FixedPassport::pinned(&guest_keys)),
        FactionOrigin::Mir,
    ));
    let mut first_join = RemotePlanet::connect_cosmos_with_vault(target, first_vault, props, 1.0)
        .expect("first MIR join");
    let first_rec = first_join
        .assigned_survivor()
        .and_then(|w| w.restored_record())
        .expect("MIR first-join must receive Mars dome record");
    assert_eq!(first_rec.frame(), CosmicFrame::Body(BodyId::MARS));
    assert!(
        first_join.sample_deck_frame(first_rec.position(), 1.0).is_some(),
        "MIR guest must spawn inside the pressurized Mars Habitat Dome"
    );
    let mut guest_avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    guest_avatar.land_on_world(&mut first_join);
    drop(first_join);

    // Second join with the same passport trying to switch to SMTC -> server keeps MIR locked!
    let retry_vault: Box<dyn PassportVault> = Box::new(FactionPassport::new(
        Box::new(FixedPassport::pinned(&guest_keys)),
        FactionOrigin::Smtc,
    ));
    let second_join = RemotePlanet::connect_cosmos_with_vault(target, retry_vault, props, 1.0)
        .expect("returning guest join");
    let locked_rec = second_join
        .assigned_survivor()
        .and_then(|w| w.restored_record())
        .expect("returning guest must restore locked survivor record");
    assert_eq!(
        locked_rec.frame(),
        CosmicFrame::Body(BodyId::MARS),
        "Returning multiplayer guest must remain locked to their first-join faction (MIR)"
    );
}

#[test]
fn test_faction_showcase_renders_banner_and_hides_extra_world_options_behind_toggle() {
    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = EscapeMenu::opened_on_worlds(Box::new(WorldStudio::empty()));
    let layout = WorldLayout::new();

    // Default Create World screen renders Faction Showcase (banner + rocket backdrop)
    let mut utn_ui = QuadCapture::empty();
    menu.emit_ui(&avatar, &mut utn_ui);
    assert!(utn_ui.count() > 100, "Faction showcase must render banner, crest, rocket, and controls");

    // Switching faction via ArrowRight changes the showcase to MIR
    assert_eq!(menu.handle_key(KeyCode::ArrowRight, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    let mut mir_ui = QuadCapture::empty();
    menu.emit_ui(&avatar, &mut mir_ui);
    assert_ne!(utn_ui.count(), mir_ui.count(), "Each faction showcase must emit its own rocket and banner geometry");

    // Typing while on the Faction Showcase is ignored until WORLD OPTIONS is opened
    menu.handle_text("IGNORED");
    let opt_btn = layout.options_button();
    menu.move_cursor(ScreenPoint::new(opt_btn.center_x(), opt_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);

    let mut options_ui = QuadCapture::empty();
    menu.emit_ui(&avatar, &mut options_ui);
    assert!(
        options_ui.count() < mir_ui.count() / 2,
        "Opening WORLD OPTIONS must swap 3D spacecraft showcase for name/size/seed fields"
    );

    // Clicking BACK inside WORLD OPTIONS returns to Faction Showcase without leaving creation
    let back_btn = layout.create_back_button();
    menu.move_cursor(ScreenPoint::new(back_btn.center_x(), back_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    let mut returned_ui = QuadCapture::empty();
    menu.emit_ui(&avatar, &mut returned_ui);
    assert!(
        returned_ui.count() > options_ui.count() * 2,
        "BACK from WORLD OPTIONS must return to the 3D MIR spacecraft showcase"
    );
}
