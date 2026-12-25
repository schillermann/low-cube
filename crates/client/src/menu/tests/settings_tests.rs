use glam::Vec3;
use winit::keyboard::KeyCode;
use crate::attire::{AttireProfile, FileAttire};
use crate::avatar::{Avatar, PlanetaryAvatar};
use crate::controls::{ActionBindings, BindingProfile, ControlAction, FileBindings, InputTrigger};
use crate::menu::{
    AspectCanvas, BlackBoxLayout, ControlLayout, ControlPanel, ControlStudio, EscapeMenu, MenuView,
    ModalDirective, ModalFrame, ModalKeyboard, ModalPointer, ModalStage, PausePanel, SavedControls,
    SavedWardrobe, ScreenPoint,
    SettingsPanel, ShortcutDockHud, VersionedView, WardrobePanel, WardrobeStudio,
};
use crate::surface::PlatformSurface;
use super::{FakeSurface, QuadCapture};

#[test]
fn test_settings_submenu_groups_keybindings_and_log_and_resume_closes_menu() {
    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = EscapeMenu::closed();

    menu.toggle_escape(&surface);
    assert!(menu.open() && !surface.cursor_captured());

    let pause = PausePanel::new();
    let settings_btn = pause.settings_button();
    menu.move_cursor(ScreenPoint::new(settings_btn.center_x(), settings_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);

    let mut settings_hub_ui = QuadCapture::empty();
    menu.emit_ui(&avatar, &mut settings_hub_ui);
    assert!(settings_hub_ui.count() > 40, "Settings submenu must render KEYBINDINGS, LOG, and BACK");

    let settings = SettingsPanel::new();
    let log_btn = settings.log_button();
    menu.move_cursor(ScreenPoint::new(log_btn.center_x(), log_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);

    let log_back = BlackBoxLayout::new().back_button();
    menu.move_cursor(ScreenPoint::new(log_back.center_x(), log_back.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);

    let settings_back = settings.back_button();
    menu.move_cursor(ScreenPoint::new(settings_back.center_x(), settings_back.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);

    let resume_btn = pause.resume_button();
    menu.move_cursor(ScreenPoint::new(resume_btn.center_x(), resume_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(!menu.open() && surface.cursor_captured());
}

#[test]
fn test_saved_decorators_persist_profiles_and_view_decorators_compose_quads() {
    let mut raw_avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut avatar: &mut dyn Avatar = &mut raw_avatar;
    let tmp = std::env::temp_dir();
    let ctrl_file = tmp.join("test_saved_controls_decorator.toml");
    let attire_file = tmp.join("test_saved_wardrobe_decorator.toml");
    let _ = std::fs::remove_file(&ctrl_file);
    let _ = std::fs::remove_file(&attire_file);

    let ctrl_path = ctrl_file.to_string_lossy().to_string();
    let mut saved_controls = SavedControls::new(
        Box::new(ControlStudio::seeded()),
        Box::new(FileBindings::new(ctrl_path.clone())),
    );
    let satchel = ControlLayout::new().action_bounds(ControlAction::Satchel);
    saved_controls.move_pointer(ScreenPoint::new(satchel.center_x(), satchel.center_y()));
    saved_controls.press_pointer(&mut avatar);
    assert!(saved_controls.handle_trigger(InputTrigger::Key(KeyCode::KeyM), &mut avatar));
    assert_eq!(
        FileBindings::new(ctrl_path).load_or_seeded().trigger_for(ControlAction::Satchel),
        InputTrigger::Key(KeyCode::KeyM)
    );

    let attire_path = attire_file.to_string_lossy().to_string();
    let mut saved_wardrobe = SavedWardrobe::new(
        Box::new(WardrobeStudio::seeded()),
        Box::new(FileAttire::new(attire_path.clone())),
    );
    saved_wardrobe.move_pointer(ScreenPoint::new(-0.59, -0.70));
    saved_wardrobe.press_pointer(&mut avatar);
    assert!(FileAttire::new(attire_path).load_or_astronaut().feminine());

    let (mut card_only, mut versioned_card) = (QuadCapture::empty(), QuadCapture::empty());
    SettingsPanel::new().view(ScreenPoint::center(), false, crate::surface::DisplayProfile::windowed()).emit(&mut card_only);
    VersionedView::current(SettingsPanel::new().view(ScreenPoint::center(), false, crate::surface::DisplayProfile::windowed())).emit(&mut versioned_card);
    assert!(versioned_card.count() > card_only.count());

    let _ = std::fs::remove_file(&ctrl_file);
    let _ = std::fs::remove_file(&attire_file);
}

#[test]
fn test_settings_toggles_fullscreen_ui_scale_and_ultrawide_canvas_keeps_clicks_aligned() {
    let frame = crate::surface::DisplayFrame::new(3440, 1440, 1.0, 1.0);
    let surface = FakeSurface::with_frame(frame);
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = EscapeMenu::closed();
    let canvas = frame.dialog_canvas();
    let (sx, sy) = canvas.scale();
    assert!((sx - ((16.0 / 9.0) / frame.aspect()) * 0.5).abs() < 1e-4 && (sy - 0.5).abs() < 1e-4);

    menu.sync_viewport(frame, false, crate::surface::UiScale::Nominal);
    menu.toggle_escape(&surface);

    // Click SETTINGS using raw screen NDC mapped through the ultrawide logical dialog canvas
    let settings_btn = PausePanel::new().settings_button();
    let screen_settings = ScreenPoint::new(settings_btn.center_x() * sx, settings_btn.center_y() * sy);
    menu.move_cursor(screen_settings);
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);

    // Toggle DISPLAY: WINDOWED -> DISPLAY: FULLSCREEN and back
    let display_btn = SettingsPanel::new().display_button();
    let screen_display = ScreenPoint::new(display_btn.center_x() * sx, display_btn.center_y() * sy);
    menu.move_cursor(screen_display);
    assert!(!surface.fullscreen());
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(surface.fullscreen(), "Clicking DISPLAY button in Settings must toggle fullscreen on");
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(!surface.fullscreen(), "Clicking DISPLAY button again must restore windowed mode");

    // Cycle UI SCALE: 100% -> 125% -> 150% -> 100% (updating pointer to each new live scale)
    let scale_btn = SettingsPanel::new().ui_scale_button();
    for expected in [
        crate::surface::UiScale::Large,
        crate::surface::UiScale::ExtraLarge,
        crate::surface::UiScale::Nominal,
    ] {
        let (cur_sx, cur_sy) = surface.display_frame().dialog_canvas().scale();
        menu.move_cursor(ScreenPoint::new(scale_btn.center_x() * cur_sx, scale_btn.center_y() * cur_sy));
        assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
        assert_eq!(surface.ui_scale(), expected);
    }

    // Enter KEYBINDINGS studio (full-viewport studio_canvas) and verify BACK click aligns
    let keys_btn = SettingsPanel::new().keybindings_button();
    let (dsx, dsy) = surface.display_frame().dialog_canvas().scale();
    menu.move_cursor(ScreenPoint::new(keys_btn.center_x() * dsx, keys_btn.center_y() * dsy));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    let (ssx, ssy) = surface.display_frame().studio_canvas().scale();
    let back_btn = ControlLayout::new().back_button();
    menu.move_cursor(ScreenPoint::new(back_btn.center_x() * ssx, back_btn.center_y() * ssy));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
}

#[test]
fn test_all_27_keybindings_stay_inside_panel_and_polaroid_preserves_sdf_glyphs() {
    let layout = ControlLayout::new();
    for action in ControlAction::all() {
        let b = layout.action_bounds(action);
        assert!(
            b.center_y() > -0.78 && b.center_y() < 0.72,
            "Keybinding {action:?} overflowed its panel column: center_y={}",
            b.center_y()
        );
    }

    let mut exposure = crate::photo_plate::CameraExposure::idle();
    exposure.trigger(crate::attire::SightMode::FirstPersonSight);
    struct SdfProbe { sdf_quads: usize }
    impl world::MeshTarget for SdfProbe {
        fn push_quad(&mut self, quad: world::Quad) {
            if quad.radiate(|g| g <= engine::SDF_GLOW_BASE + 0.5) {
                self.sdf_quads += 1;
            }
        }
    }
    let mut probe = SdfProbe { sdf_quads: 0 };
    exposure.emit_polaroid(3440.0 / 1440.0, &mut probe);
    assert!(probe.sdf_quads >= 30, "Polaroid overlay must preserve SDF glyph glow codes, got {}", probe.sdf_quads);
}

#[test]
fn test_aspect_canvas_adapts_narrow_windows_and_shortcut_dock_avoids_ultrawide_stretch() {
    let narrow = AspectCanvas::new(4.0 / 3.0);
    let (nx, ny) = narrow.scale();
    assert!((nx - 1.0).abs() < 1e-4 && (ny - 0.75).abs() < 1e-4);
    let round_trip = narrow.unproject(ScreenPoint::new(0.5 * nx, -0.4 * ny));
    round_trip.transfer(|x, y| {
        assert!((x - 0.5).abs() < 1e-4 && (y + 0.4).abs() < 1e-4);
    });

    struct SpanProbe(f32, f32);
    impl world::MeshTarget for SpanProbe {
        fn push_quad(&mut self, quad: world::Quad) {
            quad.transfer(|v0, v1, v2, v3, _, _| {
                for v in [v0, v1, v2, v3] {
                    self.0 = self.0.min(v.x);
                    self.1 = self.1.max(v.x);
                }
            });
        }
    }
    let bindings = ActionBindings::seeded();
    let (mut wide_hd, mut ultrawide) = (SpanProbe(f32::INFINITY, f32::NEG_INFINITY), SpanProbe(f32::INFINITY, f32::NEG_INFINITY));
    ShortcutDockHud::new(&bindings).emit_for_aspect(16.0 / 9.0, &mut wide_hd);
    ShortcutDockHud::new(&bindings).emit_for_aspect(3440.0 / 1440.0, &mut ultrawide);
    assert!((wide_hd.1 - ultrawide.1).abs() < 0.01, "Bottom-right dock must stay anchored on ultrawide");
    assert!(
        (ultrawide.1 - ultrawide.0) < (wide_hd.1 - wide_hd.0) * 0.80,
        "Ultrawide shortcut glyphs must narrow in NDC to avoid horizontal stretching"
    );
}
