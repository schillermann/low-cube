use glam::Vec3;
use engine::SDF_GLOW_BASE;
use world::{MeshTarget, Quad};
use crate::attire::TabletPresentation;
use crate::avatar::PlanetaryAvatar;
use crate::menu::{
    AspectCanvas, EscapeMenu, MainMenuTablet, PausePanel, ScreenPoint, SessionModal,
};
use super::FakeSurface;

struct PauseTabletProbe {
    quads: Vec<Quad>,
}

impl PauseTabletProbe {
    fn empty() -> Self {
        Self { quads: Vec::new() }
    }

    fn mean_y(&self) -> f32 {
        let sum: f32 = self.quads.iter().map(|q| q.transfer(|v0, _, _, _, _, _| v0.y)).sum();
        sum / (self.quads.len().max(1) as f32)
    }

    fn glass_count(&self) -> usize {
        self.quads
            .iter()
            .filter(|q| !q.holographic() && q.radiate(|g| g < -7.5 && g > SDF_GLOW_BASE + 0.5))
            .count()
    }

    fn emissive_count(&self) -> usize {
        self.quads
            .iter()
            .filter(|q| !q.holographic() && q.radiate(|g| g >= 0.90))
            .count()
    }

    fn sdf_count(&self) -> usize {
        self.quads
            .iter()
            .filter(|q| q.radiate(|g| g <= SDF_GLOW_BASE + 0.5))
            .count()
    }

    fn all_steady_daylight_ink(&self) -> bool {
        self.quads
            .iter()
            .filter(|q| q.radiate(|g| g <= SDF_GLOW_BASE + 0.5))
            .all(|q| !q.holographic() && q.transfer(|_, _, _, _, n, _| n.x > 0.5))
    }
}

impl MeshTarget for PauseTabletProbe {
    fn push_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }
}

#[test]
fn test_main_menu_tablet_renders_split_deck_glass_low_cube_emblem_and_daylight_sdf_ink() {
    let off_button = ScreenPoint::new(-0.95, 0.95);
    let mut idle = PauseTabletProbe::empty();
    MainMenuTablet::new(off_button, false, TabletPresentation::raised()).emit(&mut idle);

    assert!(
        idle.glass_count() >= 55,
        "Split-Deck Main Menu tablet must emit crystal plate, bevels, 15-beam LOW CUBE logo, obsidian ribbon, rectangular buttons, and telemetry card, got {}",
        idle.glass_count()
    );
    let logo_beams = idle
        .quads
        .iter()
        .filter(|q| {
            !q.holographic()
                && q.radiate(|g| (-8.48..=-8.36).contains(&g))
                && q.transfer(|v0, _, _, _, _, col| v0.x > 0.24 && v0.y > 0.14 && col.x > 0.65 && col.z > 0.85)
        })
        .count();
    assert_eq!(
        logo_beams,
        15,
        "Top-right CubeLogoSlab must emit 15 beams (6 outer + 3 Y-spokes + 6 symmetrically detached inner L-chevron segments)"
    );
    // 3 edge diodes + 2 glowing accent strips (RESUME & QUIT)
    assert_eq!(
        idle.emissive_count(),
        5,
        "Idle Split-Deck tablet must emit 3 edge diodes and 2 hero/quit accent strips"
    );
    assert!(
        idle.sdf_count() >= 90,
        "Main Menu tablet must emit crisp SDF labels for header, ribbon, rectangular buttons, and footer, got {}",
        idle.sdf_count()
    );
    assert!(idle.all_steady_daylight_ink(), "All Main Menu tablet SDF ink must be steady solid-glass ink with daylight halo");

    let mut hosted = PauseTabletProbe::empty();
    MainMenuTablet::new(off_button, true, TabletPresentation::raised()).emit(&mut hosted);
    assert_eq!(
        hosted.emissive_count(),
        6,
        "Hosted portal must illuminate the MULTIPLAYER accent strip in addition to idle emissives"
    );
    assert!(hosted.sdf_count() > idle.sdf_count(), "Hosted portal must render the LIVE status badge and portal banner");
}

#[test]
fn test_escape_key_animates_main_menu_glass_tablet_upward_and_highlights_hovered_button() {
    let surface = FakeSurface::active();
    let avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = EscapeMenu::closed();

    menu.toggle_escape(&surface);
    let mut start = PauseTabletProbe::empty();
    menu.emit_ui(&avatar, &mut start);

    for _ in 0..20 {
        menu.step(1.0 / 60.0);
    }
    let mut raised = PauseTabletProbe::empty();
    menu.emit_ui(&avatar, &mut raised);

    assert!(
        raised.mean_y() > start.mean_y() + 0.12,
        "Opening Main Menu must smoothly lift the Expanse glass tablet upward into reading position"
    );

    let char_btn = PausePanel::new().character_button();
    let mut hovered = PauseTabletProbe::empty();
    MainMenuTablet::new(
        ScreenPoint::new(char_btn.center_x(), char_btn.center_y()),
        false,
        TabletPresentation::raised(),
    )
    .emit(&mut hovered);
    let mut unhovered = PauseTabletProbe::empty();
    MainMenuTablet::new(ScreenPoint::new(-0.95, 0.95), false, TabletPresentation::raised())
        .emit(&mut unhovered);

    assert!(
        hovered.emissive_count() > unhovered.emissive_count() && hovered.quads.len() > unhovered.quads.len(),
        "Hovering a rectangular Main Menu button must illuminate its top strip and rectangular rim"
    );
}

#[test]
fn test_main_menu_tablet_projection_aligns_buttons_with_aspect_canvas_across_all_monitors() {
    let panel = PausePanel::new();
    let buttons = [
        panel.resume_button(),
        panel.character_button(),
        panel.settings_button(),
        panel.multiplayer_button(),
        panel.worlds_button(),
        panel.quit_button(),
    ];
    let half_h = 0.44 * (31.0_f32.to_radians()).tan();
    let half_w = half_h * AspectCanvas::REFERENCE_ASPECT;

    for aspect in [4.0 / 3.0, 16.0 / 9.0, 3440.0 / 1440.0] {
        let proj = MainMenuTablet::projection(aspect);
        let (sx, sy) = AspectCanvas::new(aspect).scale();
        for btn in buttons {
            let world = Vec3::new(btn.center_x() * half_w, btn.center_y() * half_h, -0.44);
            let clip = proj * world.extend(1.0);
            let ndc_x = clip.x / clip.w;
            let ndc_y = clip.y / clip.w;
            assert!(
                (ndc_x - btn.center_x() * sx).abs() < 1e-4 && (ndc_y - btn.center_y() * sy).abs() < 1e-4,
                "Aspect {aspect} misaligned button: got ({ndc_x}, {ndc_y}), expected ({}, {})",
                btn.center_x() * sx,
                btn.center_y() * sy
            );
        }
    }
}
