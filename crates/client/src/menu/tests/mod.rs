mod beacon_tests;
mod chat_tests;
mod controls_tablet_tests;
mod inspection_tests;
mod pause_nav_tests;
mod pause_tablet_tests;
mod portal_tests;
mod settings_tests;
mod world_tests;

use std::cell::Cell;
use glam::Vec3;
use engine::{GraphicPipeline, Mesh, PointLightCluster, QuadBatch};
use world::{MeshTarget, Quad};
use crate::attire::{AttireProfile, BodyRegion, ComplexionSwatch, EvaAttire, FileAttire, HeldRelic, SightMode, StrideRhythm, Wardrobe};
use crate::aurora_cadence::AuroraCadence;
use crate::aurora_canopy::AuroraCanopy;
use crate::avatar::{Avatar, AvatarPresence as _, PlanetaryAvatar};
use crate::celestial::CelestialCadence;
use crate::controls::ControlAction;
use crate::posture::AvatarPosture;
use crate::surface::PlatformSurface;
use super::{
    AvatarArchetype, ControlLayout, EscapeMenu, ModalDirective, PausePanel, ScreenPoint,
    SessionModal, SettingsPanel, StudioAnimation, TurntableStage, VersionStamp, WardrobePanel,
    WardrobeStudio,
};

pub(super) struct FakeSurface { captured: Cell<bool>, fullscreen: Cell<bool>, ui_scale: Cell<crate::surface::UiScale> }
impl FakeSurface {
    pub(super) fn active() -> Self { Self { captured: Cell::new(true), fullscreen: Cell::new(false), ui_scale: Cell::new(crate::surface::UiScale::Nominal) } }
    pub(super) fn cursor_captured(&self) -> bool { self.captured.get() }
    pub(super) fn fullscreen(&self) -> bool { self.fullscreen.get() }
    pub(super) fn ui_scale(&self) -> crate::surface::UiScale { self.ui_scale.get() }
}

impl PlatformSurface for FakeSurface {
    fn resize(&mut self, _w: u32, _h: u32) {}
    fn fullscreen_active(&self) -> bool { self.fullscreen.get() }
    fn toggle_fullscreen(&self) -> bool { let next = !self.fullscreen.get(); self.fullscreen.set(next); next }
    fn ui_scale(&self) -> crate::surface::UiScale { self.ui_scale.get() }
    fn cycle_ui_scale(&self) -> crate::surface::UiScale { let next = self.ui_scale.get().next(); self.ui_scale.set(next); next }
    fn capture_cursor(&self) { self.captured.set(true); }
    fn release_cursor(&self) { self.captured.set(false); }
    fn normalize_cursor(&self, x: f64, y: f64) -> ScreenPoint { ScreenPoint::new(x as f32, y as f32) }
    fn upload_mesh(&self, _b: &QuadBatch) -> Box<dyn Mesh> { panic!("unused") }
    fn assemble_diurnal_pipeline(&self, _c: Box<dyn CelestialCadence>, _a: Box<dyn AuroraCadence>, _p: Box<dyn AuroraCanopy>) -> Box<dyn GraphicPipeline> { panic!("unused") }
    fn render_frame(&self, _p: &dyn GraphicPipeline, _m: (&dyn Mesh, &dyn Mesh), _l: (&PointLightCluster, engine::RadianceAnchor, world::PerchedOptic), _a: &dyn Avatar, _mo: &dyn SessionModal) {}
}

pub(super) struct QuadCapture { quads: Vec<Quad> }
impl QuadCapture {
    pub(super) fn empty() -> Self { Self { quads: Vec::new() } }
    pub(super) fn count(&self) -> usize { self.quads.len() }
    fn positions(&self) -> Vec<Vec3> { self.quads.iter().map(|q| q.transfer(|v0, _, _, _, _, _| v0)).collect() }
    fn colors(&self) -> Vec<Vec3> { self.quads.iter().map(|q| q.transfer(|_, _, _, _, _, col| col)).collect() }
    fn bust_projection(&self) -> f32 {
        self.quads.iter().flat_map(|q| q.transfer(|v0, v1, v2, v3, _, _| [v0, v1, v2, v3]))
            .filter(|v| (0.26..=0.44).contains(&v.y) && v.x.abs() <= 0.08).map(|v| -v.z).fold(0.0_f32, f32::max)
    }
}

impl MeshTarget for QuadCapture {
    fn push_quad(&mut self, quad: Quad) { self.quads.push(quad); }
}

#[test]
fn test_escape_key_opens_menu_character_stage_and_keybinding_settings() {
    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = EscapeMenu::closed();

    assert!(!menu.open() && surface.cursor_captured());
    let (mut crosshair_ui, mut satchel_ui) = (QuadCapture::empty(), QuadCapture::empty());
    menu.emit_ui(&avatar, &mut crosshair_ui);
    assert!(crosshair_ui.count() >= 14, "Gameplay HUD must render crosshair and HELP shortcut");
    assert!(avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::Tab) && { menu.emit_ui(&avatar, &mut satchel_ui); satchel_ui.count() == 0 } && avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::Tab));
    menu.toggle_escape(&surface);
    assert!(menu.open() && !surface.cursor_captured());

    // Click CHARACTER button to open Character Studio
    let char_btn = PausePanel::new().character_button();
    menu.move_cursor(ScreenPoint::new(char_btn.center_x(), char_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);

    let (attire, stage) = (EvaAttire::astronaut(), TurntableStage::front_showcase());
    let (mut single_figure, mut stage_mesh, mut empty_fem, mut held_fem) = (QuadCapture::empty(), QuadCapture::empty(), QuadCapture::empty(), QuadCapture::empty());
    StudioAnimation::StandingIdle.emit_figure(Vec3::new(0.0, 1.0, 0.0), 0.0, 0.0, &attire, &mut single_figure);
    stage.emit_stage(&attire, &mut stage_mesh);
    assert_eq!(stage_mesh.count(), single_figure.count() + 32, "Turntable stage must display only one single character plus pedestal");

    let vp = stage.view_projection(16.0 / 9.0);
    for v in stage_mesh.positions() {
        let clip = vp * v.extend(1.0);
        let ndc_y = clip.y / clip.w;
        assert!((-0.70..=0.68).contains(&ndc_y), "Entire character height must fit inside studio viewport, got {ndc_y}");
    }

    // Equip an EVA tool in hand, then click FEMALE (-0.59, -0.70) in Character Studio: tool must remain in hand
    menu.move_cursor(ScreenPoint::new(-0.59, -0.70));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    avatar.emit_appearance(&mut empty_fem);
    avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    avatar.emit_appearance(&mut held_fem);
    assert!(held_fem.count() > empty_fem.count(), "Switching gender in Character Studio must preserve EVA tool held in hand");
    menu.move_cursor(ScreenPoint::new(-0.83, -0.70));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);

    // Click BACK button in Character Studio to return to Main Menu, then open SETTINGS -> KEYBINDINGS
    menu.move_cursor(ScreenPoint::new(0.0, -0.89));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    let settings_btn = PausePanel::new().settings_button();
    menu.move_cursor(ScreenPoint::new(settings_btn.center_x(), settings_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    let settings_panel = SettingsPanel::new();
    let keys_btn = settings_panel.keybindings_button();
    menu.move_cursor(ScreenPoint::new(keys_btn.center_x(), keys_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    let mut settings_ui = QuadCapture::empty();
    menu.emit_ui(&avatar, &mut settings_ui);
    assert!(settings_ui.count() > 200, "Keybindings screen must render all 18 single-key action buttons");

    // Click Satchel action button and rebind from Tab to KeyN
    let ctrl_layout = ControlLayout::new();
    let satchel_btn = ctrl_layout.action_bounds(ControlAction::Satchel);
    menu.move_cursor(ScreenPoint::new(satchel_btn.center_x(), satchel_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    assert_eq!(menu.handle_key(winit::keyboard::KeyCode::KeyN, false, &mut avatar), ModalDirective::ContinueSession);
    assert!(!avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::Tab));
    assert!(avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::KeyN));

    // Reset keys, return to Settings submenu -> Main Menu, and click QUIT
    let (reset_btn, back_btn) = (ctrl_layout.reset_button(), ctrl_layout.back_button());
    menu.move_cursor(ScreenPoint::new(reset_btn.center_x(), reset_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::Tab));
    menu.move_cursor(ScreenPoint::new(back_btn.center_x(), back_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    let settings_back = settings_panel.back_button();
    menu.move_cursor(ScreenPoint::new(settings_back.center_x(), settings_back.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ContinueSession);
    let quit_btn = PausePanel::new().quit_button();
    menu.move_cursor(ScreenPoint::new(quit_btn.center_x(), quit_btn.center_y()));
    assert_eq!(menu.press_mouse(&surface, &mut avatar), ModalDirective::ExitGame);
}

#[test]
fn test_single_character_cycles_all_animations_and_archetypes_differ_fundamentally() {
    let (attire, stage_front) = (EvaAttire::astronaut(), TurntableStage::front_showcase());
    let (mut front_quads, mut turned_quads) = (QuadCapture::empty(), QuadCapture::empty());
    stage_front.emit_stage(&attire, &mut front_quads);
    stage_front.rotated(1.2).emit_stage(&attire, &mut turned_quads);
    assert_ne!(front_quads.positions(), turned_quads.positions());

    assert!(
        StudioAnimation::sequence().contains(&StudioAnimation::SeatedDrive)
            && StudioAnimation::sequence().contains(&StudioAnimation::RocketPilot),
        "Character Studio animation sequence must include SeatedDrive and RocketPilot"
    );
    for idx in 0..(StudioAnimation::sequence().len() - 1) {
        let (t0, t1) = ((idx as f32) * 2.2 + 0.35, ((idx + 1) as f32) * 2.2 + 0.35);
        assert_ne!(StudioAnimation::from_elapsed(t0), StudioAnimation::from_elapsed(t1));
        let (mut q0, mut q1) = (QuadCapture::empty(), QuadCapture::empty());
        TurntableStage::new(0.0, t0).emit_stage(&attire, &mut q0);
        TurntableStage::new(0.0, t1).emit_stage(&attire, &mut q1);
        assert_ne!(q0.positions(), q1.positions());
    }

    let pose = AvatarPosture::standing().body_pose(Vec3::ZERO, glam::Quat::IDENTITY, glam::Quat::IDENTITY, StrideRhythm::idle());
    let archetypes = AvatarArchetype::all();
    for i in 0..archetypes.len() {
        assert_ne!(archetypes[i].gender_title(false), archetypes[i].gender_title(true));
        let (mut m_male, mut m_fem) = (QuadCapture::empty(), QuadCapture::empty());
        archetypes[i].attire().emit(&pose, SightMode::LookingGlassSight, &mut m_male);
        archetypes[i].female_attire().emit(&pose, SightMode::LookingGlassSight, &mut m_fem);
        assert!(m_fem.bust_projection() > m_male.bust_projection() + 0.035);
        for other in archetypes.iter().skip(i + 1) {
            let (mut m_j, mut f_j) = (QuadCapture::empty(), QuadCapture::empty());
            other.attire().emit(&pose, SightMode::LookingGlassSight, &mut m_j);
            other.female_attire().emit(&pose, SightMode::LookingGlassSight, &mut f_j);
            assert_ne!(m_male.positions(), m_j.positions());
            assert_ne!(m_fem.positions(), f_j.positions());
        }
    }
}

#[test]
fn test_individual_body_part_size_and_thickness_and_skin_color_selection() {
    let base_attire = EvaAttire::astronaut();
    let pose = AvatarPosture::standing().body_pose(Vec3::ZERO, glam::Quat::IDENTITY, glam::Quat::IDENTITY, StrideRhythm::idle());

    let mut base_mesh = QuadCapture::empty();
    base_attire.emit(&pose, SightMode::LookingGlassSight, &mut base_mesh);

    for region in BodyRegion::all() {
        let (taller, thicker) = (base_attire.with_adjusted_region(region, 2, 0), base_attire.with_adjusted_region(region, 0, 2));
        let (mut taller_mesh, mut thicker_mesh) = (QuadCapture::empty(), QuadCapture::empty());
        taller.emit(&pose, SightMode::LookingGlassSight, &mut taller_mesh);
        thicker.emit(&pose, SightMode::LookingGlassSight, &mut thicker_mesh);
        assert_ne!(base_mesh.positions(), taller_mesh.positions());
        assert_ne!(base_mesh.positions(), thicker_mesh.positions());
        assert_ne!(taller_mesh.positions(), thicker_mesh.positions());
    }

    let ebony_attire = base_attire.with_complexion(ComplexionSwatch::Ebony);
    let mut ebony_mesh = QuadCapture::empty();
    ebony_attire.emit(&pose, SightMode::LookingGlassSight, &mut ebony_mesh);
    assert_ne!(base_mesh.colors(), ebony_mesh.colors());

    let temp_path = std::env::temp_dir().join("test_studio_body_proportions.toml");
    let store = FileAttire::new(temp_path.to_str().unwrap().to_string());
    let custom = AvatarArchetype::Machinist.female_attire().with_complexion(ComplexionSwatch::Bronze).with_adjusted_region(BodyRegion::Crown, 1, -1).with_adjusted_region(BodyRegion::Arms, 2, 2);
    store.save(&custom);
    let loaded = store.load_or_astronaut();
    let _ = std::fs::remove_file(&temp_path);
    assert_eq!(custom, loaded);
    assert!(loaded.feminine());

    let mut raw_avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut avatar: &mut dyn Avatar = &mut raw_avatar;
    let (mut studio, mut male_stage, mut female_stage) = (WardrobeStudio::seeded(), QuadCapture::empty(), QuadCapture::empty());
    studio.emit_stage(&mut male_stage);
    studio.move_pointer(ScreenPoint::new(-0.59, -0.70));
    studio.press_pointer(&mut avatar);
    studio.emit_stage(&mut female_stage);
    assert_ne!(male_stage.positions(), female_stage.positions());
    let mut restored_stage = QuadCapture::empty();
    studio.move_pointer(ScreenPoint::new(-0.83, -0.70));
    studio.press_pointer(&mut avatar);
    studio.emit_stage(&mut restored_stage);
    assert_ne!(female_stage.positions(), restored_stage.positions());
    studio.move_pointer(ScreenPoint::new(0.0, 0.72));
    studio.press_pointer(&mut avatar);
    let mut next_anim_stage = QuadCapture::empty();
    studio.emit_stage(&mut next_anim_stage);
    assert_ne!(restored_stage.positions(), next_anim_stage.positions(), "Clicking animation button in Character Studio must cycle stage animation");
}

#[test]
fn test_open_menu_displays_crate_version_in_bottom_right_corner() {
    let surface = FakeSurface::active();
    let avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = EscapeMenu::closed();

    let mut stamp_only = QuadCapture::empty();
    VersionStamp::current().emit(&mut stamp_only);
    assert!(stamp_only.count() >= 6, "VersionStamp must emit SDF glyph quads for crate version");

    let mut gameplay_ui = QuadCapture::empty();
    menu.emit_ui(&avatar, &mut gameplay_ui);
    let gameplay_positions = gameplay_ui.positions();
    let shows_version_in_gameplay = stamp_only.positions().iter().all(|v| gameplay_positions.contains(v));
    assert!(!shows_version_in_gameplay, "Closed gameplay HUD must display HELP rather than menu version stamp");

    let all_verts: Vec<Vec3> = stamp_only.quads.iter()
        .flat_map(|q| q.transfer(|v0, v1, v2, v3, _, _| [v0, v1, v2, v3]))
        .collect();
    let max_x = all_verts.iter().map(|v| v.x).fold(f32::NEG_INFINITY, f32::max);
    let min_x = all_verts.iter().map(|v| v.x).fold(f32::INFINITY, f32::min);
    let min_y = all_verts.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
    let max_y = all_verts.iter().map(|v| v.y).fold(f32::NEG_INFINITY, f32::max);
    assert!(min_x > 0.75 && max_x <= 1.0 && (max_x - 0.983).abs() < 0.01);
    assert!(min_y >= -1.0 && max_y < -0.90 && (min_y - (-0.976)).abs() < 0.01);

    menu.toggle_escape(&surface);
    let mut pause_ui = QuadCapture::empty();
    menu.emit_ui(&avatar, &mut pause_ui);
    let pause_positions = pause_ui.positions();
    for v in stamp_only.positions() {
        assert!(
            pause_positions.contains(&v),
            "Opening Escape menu must render the version number in the bottom-right corner"
        );
    }
}

#[test]
fn test_cargo_pod_opens_on_free_hand_click_and_ignores_f_key() {
    use world::{BiomedCubeWorld, BlockMedium, BlockMold, PlanetaryWorld as _, WorldEarthworks as _};
    use crate::controls::InputTrigger;
    use crate::holo_slate::SightCapture;

    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = PlanetaryAvatar::at(world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0));
    avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm));
    avatar.rotate_degrees(0.0, 48.0);
    let (eye, fwd, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert!(world.place_molded_surface_block(eye, fwd, foot, BlockMold::cube().in_medium(BlockMedium::CargoPod)));

    let dir = std::env::temp_dir().join("lc_option_a_cargo_test");
    let surface = FakeSurface::active();
    let mut modal = super::CargoPodModal::at_path(EscapeMenu::closed(), dir.join("cargo.toml"));
    assert!(!modal.toggle_gameplay_trigger(InputTrigger::Key(winit::keyboard::KeyCode::KeyF), &surface, &mut avatar, &world));
    assert!(!modal.interact_hand(1.0, &surface, &mut avatar, &world));
    assert!(!modal.open());
    assert!(modal.interact_hand(-1.0, &surface, &mut avatar, &world));
    assert!(modal.open());
    let _ = std::fs::remove_dir_all(&dir);
}
