use std::path::PathBuf;
use glam::Vec3;
use winit::keyboard::KeyCode;
use crate::attire::TabletPresentation;
use crate::avatar::{AvatarOptics as _, PlanetaryAvatar};
use crate::command_flags::CommandFlags;
use crate::menu::{
    EscapeMenu, LobbyGateModal, MainMenuTablet, MenuPosture, ModalDirective, PausePanel,
    ScreenPoint, SessionModal, WorldLayout, WorldStudio,
};
use crate::portal_config::PortalConfig;
use crate::session::MountedRealm;
use crate::surface::PlatformSurface as _;
use crate::world_vault::{
    DiskWorldVault, MemoryRealmPort, ScaleTier, SeedPhrase, WallEpoch, WorldArchive, WorldSpec,
    WorldTitle,
};
use super::{FakeSurface, QuadCapture};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = WallEpoch::new().nanos();
    std::env::temp_dir().join(format!("lowcube_title_menu_{tag}_{}_{nanos}", std::process::id()))
}

fn spec(name: &str, seed: &str) -> WorldSpec {
    let title = WorldTitle::sanitized(name);
    WorldSpec::new(title.derive_slug(), title, ScaleTier::clamped(1), SeedPhrase::from_input(seed))
}

#[test]
fn test_fresh_arrival_title_menu_opens_create_world_and_join_coop_directly() {
    let surface = FakeSurface::active();
    surface.release_cursor();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = LobbyGateModal::guarding(EscapeMenu::title_screen(Box::new(WorldStudio::empty())));

    assert!(menu.open(), "Cold launch must open on the Title Main Menu");
    assert!(!menu.accepts_text(), "Title Main Menu must not start inside the Create World text form");

    // ESC on Title Main Menu stays cleanly open without capturing cursor
    assert_eq!(menu.toggle_escape(&surface), ModalDirective::ContinueSession);
    assert!(menu.open() && !surface.cursor_captured());

    // 02 JOIN CO-OP jumps straight to PortalJoin and ESC returns straight to Main Menu
    assert_eq!(menu.handle_key(KeyCode::Digit2, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(menu.accepts_text(), "02 JOIN CO-OP in FreshArrival must open PortalJoin directly");
    assert_eq!(menu.toggle_escape(&surface), ModalDirective::ContinueSession);
    assert!(!menu.accepts_text() && menu.open(), "ESC from Title PortalJoin must return to Main Menu");

    // 05 QUIT exits cleanly
    assert_eq!(menu.handle_key(KeyCode::Digit5, false, &surface, &mut avatar), ModalDirective::ExitGame);

    // 01 NEW WORLD opens Create World, and Enter creates & enters the world
    assert_eq!(menu.handle_key(KeyCode::Digit1, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(menu.accepts_text(), "01 NEW WORLD must open the Create World form");
    let ModalDirective::ActivateWorld(_) = menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar) else {
        panic!("Pressing Enter in Create World must emit ActivateWorld");
    };
    assert!(!menu.open() && surface.cursor_captured());
}

#[test]
fn test_returning_title_menu_continues_most_recent_world_in_one_click_and_switches_to_pause_posture() {
    let surface = FakeSurface::active();
    surface.release_cursor();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let alpha = spec("ALPHA BASE", "111");
    let beta = spec("BETA RIDGE", "222");

    // Verify ReturningTitle badge renders cleanly within compact tablet width
    let posture = MenuPosture::ReturningTitle(alpha.continue_badge());
    let focus = PausePanel::new().select_in(&posture, ScreenPoint::new(-0.95, 0.95));
    let mut probe = QuadCapture::empty();
    MainMenuTablet::with_posture(&posture, focus, false, TabletPresentation::raised()).emit(&mut probe);
    assert!(probe.count() > 140, "ReturningTitle Main Menu must render CONTINUE with world badge");

    let mut menu = LobbyGateModal::guarding(EscapeMenu::title_screen(Box::new(WorldStudio::seeded(vec![
        alpha.clone(),
        beta,
    ]))));

    // Initial focus is 01 CONTINUE -> single Enter immediately enters ALPHA BASE
    let ModalDirective::ActivateWorld(launched) = menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar) else {
        panic!("Pressing Enter on ReturningTitle Main Menu must launch most recent world");
    };
    assert!(launched.same_slug(alpha.slug()));
    assert!(!menu.open() && surface.cursor_captured());

    // Opening ESC now uses inhabited Pause posture where Enter on 01 RESUME returns to gameplay
    assert_eq!(menu.toggle_escape(&surface), ModalDirective::ContinueSession);
    assert!(menu.open() && !surface.cursor_captured());
    assert_eq!(menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(!menu.open() && surface.cursor_captured(), "Inhabited Pause 01 RESUME must close back into gameplay");
}

#[test]
fn test_two_step_delete_confirmation_prevents_accidental_erasure_and_disarms_on_selection_change() {
    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let dir = temp_dir("delete_confirm");
    let mut vault = DiskWorldVault::at_path(&dir, world::SatchelManifest::starter_kit());
    let _alpha = vault.persist_world(&spec("ALPHA", "111"));
    let _beta = vault.persist_world(&spec("BETA", "222"));

    let studio = crate::menu::SavedWorldStudio::live(vault.clone());
    let mut menu = EscapeMenu::opened_on_worlds(Box::new(studio));
    let layout = WorldLayout::new();
    let del_btn = layout.delete_button();

    // First click on DELETE arms confirmation without erasing
    menu.move_cursor(ScreenPoint::new(del_btn.center_x(), del_btn.center_y()));
    let mut before_arm = QuadCapture::empty();
    menu.emit_ui(&avatar, &mut before_arm);
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(vault.load_roster().len(), 2, "First click on DELETE must only arm confirmation");
    let mut after_arm = QuadCapture::empty();
    menu.emit_ui(&avatar, &mut after_arm);
    assert_ne!(before_arm.count(), after_arm.count(), "Armed delete button must switch to CONFIRM DELETE?");

    // Switching selection to row 1 disarms the delete guard
    let row1 = layout.slot_row(1);
    menu.move_cursor(ScreenPoint::new(row1.center_x(), row1.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    menu.move_cursor(ScreenPoint::new(del_btn.center_x(), del_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(vault.load_roster().len(), 2, "Changing row must disarm delete so next click only arms row 1");

    // Second consecutive click confirms deletion
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(vault.load_roster().len(), 1, "Second consecutive click must confirm and delete selected world");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_world_vault_last_played_epoch_promotes_continued_world_to_front_of_roster() {
    let dir = temp_dir("recency");
    let mut vault = DiskWorldVault::at_path(&dir, world::SatchelManifest::starter_kit());
    let alpha = vault.persist_world(&spec("ALPHA", "111"));
    let beta = vault.persist_world(&spec("BETA", "222"));

    // Simulate ALPHA created earlier (100) and BETA created later (200), then ALPHA played at 500
    alpha.write_manifest(&dir, 100, 100);
    beta.write_manifest(&dir, 200, 200);
    assert!(vault.most_recent().expect("beta recent").same_slug(beta.slug()));

    alpha.stamp_played(&dir, 500);
    assert!(
        vault.most_recent().expect("alpha promoted").same_slug(alpha.slug()),
        "Stamping last_played_epoch must promote played world to the front for CONTINUE"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_continue_cli_switch_resolves_continue_recent_portal_config() {
    let plain = CommandFlags::from_slice(&["lowcube".to_string()]);
    assert!(matches!(PortalConfig::from_flags(&plain), PortalConfig::Solitary));

    let cont = CommandFlags::from_slice(&["lowcube".to_string(), "--continue".to_string()]);
    assert!(matches!(PortalConfig::from_flags(&cont), PortalConfig::ContinueRecent));
}

#[test]
fn test_title_backdrop_pans_camera_gently_while_ephemeral_pause_holds_still() {
    let mut world = world::BiomedCubeWorld::barren_beveled(16, 1.0);
    let mut title_avatar = PlanetaryAvatar::at(Vec3::new(0.0, 10.0, 0.0));
    let before = title_avatar.sight_cone().gaze(|_, fwd| fwd);
    let title_realm = MountedRealm::title_backdrop(Box::new(MemoryRealmPort::new()));
    title_realm.pan_backdrop(1.0, &mut title_avatar, &mut world);
    let after = title_avatar.sight_cone().gaze(|_, fwd| fwd);
    assert!(
        (after - before).length() > 0.02,
        "TitleBackdrop realm must gently pan the camera across the planet"
    );

    let mut paused_avatar = PlanetaryAvatar::at(Vec3::new(0.0, 10.0, 0.0));
    let paused_before = paused_avatar.sight_cone().gaze(|_, fwd| fwd);
    let paused_realm = MountedRealm::ephemeral(Box::new(MemoryRealmPort::new()));
    paused_realm.pan_backdrop(1.0, &mut paused_avatar, &mut world);
    let paused_after = paused_avatar.sight_cone().gaze(|_, fwd| fwd);
    assert!(
        (paused_after - paused_before).length() < 1e-6,
        "In-world pause must never spin the player's camera"
    );
}
