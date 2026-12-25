use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{MeshTarget, Quad};
use crate::avatar::{BlackBoxDeck as _, PlanetaryAvatar};
use crate::black_box::{BlackBoxAvatar, SilentTape};
use crate::menu::{
    BlackBoxPanel, EscapeMenu, LobbyGateModal, MemoryClipboard, ModalDirective, PausePanel,
    ModalFrame, ModalKeyboard, ModalPointer, ModalPortalLink, ModalStage, ScreenPoint, WorldStudio,
};
use crate::surface::UiScale;
use crate::world_vault::{ScaleTier, SeedPhrase, WorldSpec, WorldTitle};
use super::FakeSurface;

struct FocusProbe {
    quads: Vec<Quad>,
}

impl FocusProbe {
    fn empty() -> Self {
        Self { quads: Vec::new() }
    }

    fn emissive_count(&self) -> usize {
        self.quads
            .iter()
            .filter(|q| !q.holographic() && q.radiate(|g| g >= 0.90))
            .count()
    }

    fn tablet_xy_span(&self) -> (f32, f32, f32, f32) {
        self.quads
            .iter()
            .filter(|q| q.transfer(|v0, _, _, _, _, _| v0.z < -0.1))
            .fold(
                (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY),
                |(x0, x1, y0, y1), q| {
                    q.transfer(|v0, v1, v2, v3, _, _| {
                        let (mut a, mut b, mut c, mut d) = (x0, x1, y0, y1);
                        for v in [v0, v1, v2, v3] {
                            a = a.min(v.x);
                            b = b.max(v.x);
                            c = c.min(v.y);
                            d = d.max(v.y);
                        }
                        (a, b, c, d)
                    })
                },
            )
    }
}

impl MeshTarget for FocusProbe {
    fn push_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }
}

#[test]
fn test_main_menu_navigates_up_and_down_with_w_and_s_keys_and_activates_with_enter() {
    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = EscapeMenu::closed();

    menu.toggle_escape(&surface);
    assert!(menu.open());

    // Initial focus is RESUME > (hero strip already radiant => 5 emissives); pressing S moves to WORLDS (+1 radiant strip)
    let mut at_resume = FocusProbe::empty();
    menu.emit_ui(&avatar, &mut at_resume);
    assert_eq!(at_resume.emissive_count(), 5);

    assert_eq!(menu.handle_key(KeyCode::KeyS, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    let mut at_worlds = FocusProbe::empty();
    menu.emit_ui(&avatar, &mut at_worlds);
    assert_eq!(
        at_worlds.emissive_count(),
        6,
        "Pressing S must move highlight from RESUME down to WORLDS and illuminate its accent strip"
    );

    // Pressing W moves back to RESUME >, and W again wraps up to QUIT
    assert_eq!(menu.handle_key(KeyCode::KeyW, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::KeyW, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(
        menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar),
        ModalDirective::ExitGame,
        "Wrapping upward from RESUME with W must focus QUIT and activate ExitGame on Enter"
    );

    // Pressing S from QUIT wraps back to RESUME > and Enter closes the pause menu
    assert_eq!(menu.handle_key(KeyCode::KeyS, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(!menu.open(), "Pressing Enter on RESUME must close the main menu into gameplay");
}

#[test]
fn test_main_menu_w_s_steps_from_mouse_hovered_button_and_respects_lobby_gate() {
    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = EscapeMenu::closed();

    menu.toggle_escape(&surface);
    let char_btn = PausePanel::new().character_button();
    menu.move_cursor(ScreenPoint::new(char_btn.center_x(), char_btn.center_y()));

    // Hover CHARACTER -> S steps down to SETTINGS -> S steps down to QUIT
    assert_eq!(menu.handle_key(KeyCode::KeyS, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::KeyS, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar), ModalDirective::ExitGame);

    // Guarded startup LobbyGateModal must remain open if Enter is pressed on RESUME before a world exists
    let mut guarded = LobbyGateModal::guarding(EscapeMenu::opened_on_worlds(Box::new(WorldStudio::empty())));
    let _ = guarded.toggle_escape(&surface);
    assert_eq!(guarded.handle_key(KeyCode::Enter, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(guarded.open(), "LobbyGateModal must keep menu guarded on Enter before a world is entered");
}

#[test]
fn test_opening_submenu_from_main_menu_keeps_tablet_plane_stationary_without_recoil() {
    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = EscapeMenu::closed();
    menu.toggle_escape(&surface);
    for _ in 0..25 {
        menu.step(1.0 / 60.0);
    }

    let mut settled = FocusProbe::empty();
    menu.emit_ui(&avatar, &mut settled);
    let main_span = settled.tablet_xy_span();
    let resting_z = settled
        .quads
        .iter()
        .filter(|q| q.radiate(|g| (g + 1.0).abs() < 1e-4) && q.transfer(|v0, _, _, _, _, _| v0.z < -0.1))
        .map(|q| q.transfer(|v0, _, _, _, _, _| v0.z))
        .fold(f32::INFINITY, f32::min);

    let settings_btn = PausePanel::new().settings_button();
    menu.move_cursor(ScreenPoint::new(settings_btn.center_x(), settings_btn.center_y()));
    let _ = menu.press_mouse(&surface, &mut avatar);
    menu.step(0.08);

    let mut mid_swipe = FocusProbe::empty();
    menu.emit_ui(&avatar, &mut mid_swipe);
    let mid_span = mid_swipe.tablet_xy_span();
    assert!(
        (mid_span.0 - main_span.0).abs() < 1e-4
            && (mid_span.1 - main_span.1).abs() < 1e-4
            && (mid_span.2 - main_span.2).abs() < 1e-4
            && (mid_span.3 - main_span.3).abs() < 1e-4,
        "Tablet silhouette must keep exact Main Menu size mid-swipe to Settings: {mid_span:?} vs {main_span:?}"
    );
    let mut checked = 0usize;
    for q in &mid_swipe.quads {
        if q.radiate(|g| (g + 1.0).abs() < 1e-4) && q.transfer(|v0, _, _, _, _, _| v0.z < -0.1) {
            checked += 1;
            q.transfer(|v0, v1, v2, v3, _, _| {
                let z_min = v0.z.min(v1.z).min(v2.z).min(v3.z);
                let z_max = v0.z.max(v1.z).max(v2.z).max(v3.z);
                assert!(
                    (z_max - z_min) < 1e-5,
                    "Tablet must not yaw or tilt during submenu transition, got z span {}..{}",
                    z_min,
                    z_max
                );
                assert!(
                    (z_min - resting_z).abs() < 0.002,
                    "Tablet depth must remain anchored at resting plane {resting_z}, got {z_min}"
                );
            });
        }
    }
    assert!(checked > 0, "Mid-swipe submenu transition must emit tablet UI quads");

    for _ in 0..25 {
        menu.step(1.0 / 60.0);
    }
    let mut settled_settings = FocusProbe::empty();
    menu.emit_ui(&avatar, &mut settled_settings);
    let settings_span = settled_settings.tablet_xy_span();
    assert!(
        (settings_span.0 - main_span.0).abs() < 1e-4
            && (settings_span.1 - main_span.1).abs() < 1e-4
            && (settings_span.2 - main_span.2).abs() < 1e-4
            && (settings_span.3 - main_span.3).abs() < 1e-4,
        "Settled Settings tablet must match Main Menu size exactly: {settings_span:?} vs {main_span:?}"
    );
}

#[test]
fn test_settings_and_flight_log_submenus_navigate_with_w_s_and_activate_with_enter_and_digits() {
    let surface = FakeSurface::active();
    let mut avatar = BlackBoxAvatar::wrapping(
        Box::new(PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0))),
        Box::new(SilentTape::new()),
    );
    let tmp = std::env::temp_dir();
    let profile = tmp.join("test_nav_blackbox_profile.toml");
    let _ = std::fs::remove_file(&profile);
    let bb = BlackBoxPanel::sandboxed(
        Box::new(MemoryClipboard::seeded("")),
        profile.to_string_lossy().to_string(),
        tmp.to_string_lossy().to_string(),
    );
    let mut menu = EscapeMenu::with_custom_black_box(bb);

    menu.toggle_escape(&surface);
    // Main Menu 05 SETTINGS via keyboard digit 5
    assert_eq!(menu.handle_key(KeyCode::Digit5, false, &surface, &mut avatar), ModalDirective::ContinueSession);

    // Settings starts focused on 01 KEYBINDINGS -> S moves to 02 DISPLAY -> Enter toggles fullscreen on
    assert_eq!(menu.handle_key(KeyCode::KeyS, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(surface.fullscreen(), "W/S + Enter on 02 DISPLAY must toggle fullscreen on");

    // S moves to 03 UI SCALE -> Enter cycles scale to Large; W moves back to 02 DISPLAY -> Enter restores windowed
    assert_eq!(menu.handle_key(KeyCode::KeyS, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(surface.ui_scale(), UiScale::Large);
    assert_eq!(menu.handle_key(KeyCode::KeyW, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(!surface.fullscreen(), "W + Enter must return to 02 DISPLAY and restore windowed mode");

    // Direct numpad digit 3 cycles UI scale to ExtraLarge; digit 4 opens 04 LOG (FlightBlackBox)
    assert_eq!(menu.handle_key(KeyCode::Numpad3, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(surface.ui_scale(), UiScale::ExtraLarge);
    assert_eq!(menu.handle_key(KeyCode::Digit4, false, &surface, &mut avatar), ModalDirective::ContinueSession);

    // Inside Flight Log: 01 toggles logging on via Enter, W wraps to 03 BACK, Enter returns to Settings
    assert!(!avatar.black_box_active());
    assert_eq!(menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(avatar.black_box_active(), "Enter on Flight Log 01 must toggle flight logging on");
    assert_eq!(menu.handle_key(KeyCode::KeyW, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::Enter, false, &surface, &mut avatar), ModalDirective::ContinueSession);

    // Settings digit 5 returns to Main Menu, and Main Menu digit 1 resumes gameplay and captures cursor
    assert_eq!(menu.handle_key(KeyCode::Digit5, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::Digit1, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(!menu.open() && surface.cursor_captured(), "Main Menu digit 1 must resume gameplay");
    let _ = std::fs::remove_file(&profile);
}

#[test]
fn test_numbered_buttons_trigger_across_main_menu_multiplayer_and_world_roster() {
    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));

    let mut menu = EscapeMenu::closed();
    menu.toggle_escape(&surface);
    assert_eq!(menu.handle_key(KeyCode::Digit6, false, &surface, &mut avatar), ModalDirective::ExitGame);

    // Main Menu 03 MULTIPLAYER -> 01 OPEN -> 02 JOIN (accepts_text flips false -> true)
    assert!(!menu.accepts_text());
    assert_eq!(menu.handle_key(KeyCode::Digit3, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::Digit1, false, &surface, &mut avatar), ModalDirective::OpenPortal);
    assert!(!menu.accepts_text());
    assert_eq!(menu.handle_key(KeyCode::Digit2, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(menu.accepts_text(), "Join code input form must accept typed digits");

    // Waiting screen (01..03): digit 3 cancels connection back to MultiplayerHub
    menu.announce_punch_code("ABCD-EFGH-JKMN".to_string());
    assert!(!menu.accepts_text());
    assert_eq!(menu.handle_key(KeyCode::Digit3, false, &surface, &mut avatar), ModalDirective::CancelJoin);
    assert_eq!(menu.handle_key(KeyCode::Digit3, false, &surface, &mut avatar), ModalDirective::ContinueSession);

    // World Roster: digit 2 selects second world, digit 5 launches it, digit 8 returns to Main Menu
    let alpha = WorldSpec::new(
        WorldTitle::sanitized("ALPHA").derive_slug(),
        WorldTitle::sanitized("ALPHA"),
        ScaleTier::clamped(1),
        SeedPhrase::from_input("111"),
    );
    let beta = WorldSpec::new(
        WorldTitle::sanitized("BETA").derive_slug(),
        WorldTitle::sanitized("BETA"),
        ScaleTier::clamped(1),
        SeedPhrase::from_input("222"),
    );
    let mut roster = EscapeMenu::opened_on_worlds(Box::new(WorldStudio::seeded(vec![alpha, beta.clone()])));
    assert_eq!(roster.handle_key(KeyCode::Digit2, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    let ModalDirective::ActivateWorld(launched) =
        roster.handle_key(KeyCode::Digit5, false, &surface, &mut avatar)
    else {
        panic!("Pressing 5 on MY WORLDS must activate the selected world");
    };
    assert!(launched.same_slug(beta.slug()), "Pressing 2 then 5 must launch world slot 02 (BETA)");
}
