use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{MeshTarget, Quad};
use crate::avatar::PlanetaryAvatar;
use crate::menu::{
    EscapeMenu, LobbyGateModal, ModalDirective, PausePanel, ScreenPoint, SessionModal, WorldStudio,
};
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

    assert_eq!(menu.handle_key(KeyCode::KeyS, false, &mut avatar), ModalDirective::ContinueSession);
    let mut at_worlds = FocusProbe::empty();
    menu.emit_ui(&avatar, &mut at_worlds);
    assert_eq!(
        at_worlds.emissive_count(),
        6,
        "Pressing S must move highlight from RESUME down to WORLDS and illuminate its accent strip"
    );

    // Pressing W moves back to RESUME >, and W again wraps up to QUIT
    assert_eq!(menu.handle_key(KeyCode::KeyW, false, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::KeyW, false, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(
        menu.handle_key(KeyCode::Enter, false, &mut avatar),
        ModalDirective::ExitGame,
        "Wrapping upward from RESUME with W must focus QUIT and activate ExitGame on Enter"
    );

    // Pressing S from QUIT wraps back to RESUME > and Enter closes the pause menu
    assert_eq!(menu.handle_key(KeyCode::KeyS, false, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::Enter, false, &mut avatar), ModalDirective::ContinueSession);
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
    assert_eq!(menu.handle_key(KeyCode::KeyS, false, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::KeyS, false, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(KeyCode::Enter, false, &mut avatar), ModalDirective::ExitGame);

    // Guarded startup LobbyGateModal must remain open if Enter is pressed on RESUME before a world exists
    let mut guarded = LobbyGateModal::guarding(EscapeMenu::opened_on_worlds(Box::new(WorldStudio::empty())));
    let _ = guarded.toggle_escape(&surface);
    assert_eq!(guarded.handle_key(KeyCode::Enter, false, &mut avatar), ModalDirective::ContinueSession);
    assert!(guarded.open(), "LobbyGateModal must keep menu guarded on Enter before a world is entered");
}
