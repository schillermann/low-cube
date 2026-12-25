use glam::Vec3;
use engine::SDF_GLOW_BASE;
use world::{MeshTarget, Quad};
use crate::attire::TabletPresentation;
use crate::avatar::PlanetaryAvatar;
use crate::menu::{
    EscapeMenu, MainMenuTablet, ModalFrame, ModalKeyboard, ModalStage, PausePanel, ScreenPoint,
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

    fn opaque_ui_count(&self) -> usize {
        self.quads
            .iter()
            .filter(|q| {
                !q.holographic()
                    && q.radiate(|g| (g + 1.0).abs() < 1e-4)
                    && q.transfer(|_, _, _, _, n, _| n.z >= 0.999)
            })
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
    let off_button = PausePanel::new().select(ScreenPoint::new(-0.95, 0.95));
    let mut idle = PauseTabletProbe::empty();
    MainMenuTablet::focused(off_button, false, TabletPresentation::raised()).emit(&mut idle);

    assert!(
        idle.glass_count() >= 45,
        "Compact vertical Main Menu tablet must emit crystal plate, bevels, 15-beam LOW CUBE logo, header, obsidian ribbon, and deck well, got {}",
        idle.glass_count()
    );
    assert_eq!(
        idle.opaque_ui_count(),
        23,
        "Idle Main Menu must render all 6 Nostromo button bodies, 6 index rails, 6 code dividers, 4 resting strips, and 1 dossier accent bar as 100% opaque UI quads"
    );
    let logo_beams = idle
        .quads
        .iter()
        .filter(|q| {
            !q.holographic()
                && q.radiate(|g| (-8.48..=-8.36).contains(&g))
                && q.transfer(|v0, _, _, _, _, col| v0.x > 0.10 && v0.y > 0.18 && col.x > 0.65 && col.z > 0.85)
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
    MainMenuTablet::focused(off_button, true, TabletPresentation::raised()).emit(&mut hosted);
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

    let panel = PausePanel::new();
    let char_btn = panel.character_button();
    let mut hovered = PauseTabletProbe::empty();
    MainMenuTablet::focused(
        panel.select(ScreenPoint::new(char_btn.center_x(), char_btn.center_y())),
        false,
        TabletPresentation::raised(),
    )
    .emit(&mut hovered);
    let mut unhovered = PauseTabletProbe::empty();
    MainMenuTablet::focused(
        panel.select(ScreenPoint::new(-0.95, 0.95)),
        false,
        TabletPresentation::raised(),
    )
    .emit(&mut unhovered);

    assert!(
        hovered.emissive_count() > unhovered.emissive_count()
            && hovered.opaque_ui_count() == unhovered.opaque_ui_count() + 7,
        "Focusing a Nostromo button must illuminate its strip and add 4 opaque rim + 4 opaque << cutout quads (-1 resting strip => +7)"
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
    let (half_w, half_h) = crate::attire::ReadingTabletFrame::reference_half_extents();

    for frame in [
        crate::surface::DisplayFrame::new(800, 600, 1.0, 1.0),
        crate::surface::DisplayFrame::new(1280, 720, 1.0, 1.0),
        crate::surface::DisplayFrame::new(1920, 1080, 1.0, 1.0),
        crate::surface::DisplayFrame::new(2560, 1440, 1.0, 1.25),
        crate::surface::DisplayFrame::new(3440, 1440, 1.0, 1.0),
        crate::surface::DisplayFrame::new(3840, 2160, 1.5, 1.0),
    ] {
        let canvas = frame.dialog_canvas();
        let proj = crate::lens::ProjectionLens::projection_matrix(
            &crate::lens::PerspectiveLens::human_eye(),
            frame.aspect(),
        );
        let distance = crate::attire::ReadingTabletFrame::reading_distance(canvas);
        let (sx, sy) = canvas.scale();
        for btn in buttons {
            let world = Vec3::new(btn.center_x() * half_w, btn.center_y() * half_h, -distance);
            let clip = proj * world.extend(1.0);
            let ndc_x = clip.x / clip.w;
            let ndc_y = clip.y / clip.w;
            assert!(
                (ndc_x - btn.center_x() * sx).abs() < 1e-4 && (ndc_y - btn.center_y() * sy).abs() < 1e-4,
                "Frame {frame:?} misaligned button: got ({ndc_x}, {ndc_y}), expected ({}, {})",
                btn.center_x() * sx,
                btn.center_y() * sy
            );
        }
    }
}

#[test]
fn test_main_menu_is_laterally_compact_with_vertically_stacked_buttons_and_contained_ink() {
    let panel = PausePanel::new();
    let ordered = [
        panel.resume_button(),
        panel.worlds_button(),
        panel.multiplayer_button(),
        panel.character_button(),
        panel.settings_button(),
        panel.quit_button(),
    ];

    let (first_x0, _, first_x1, _) = ordered[0].transfer(|x0, y0, x1, y1| (x0, y0, x1, y1));
    assert!(
        first_x1 - first_x0 < 0.60,
        "Stacked main menu buttons must stay laterally compact in NDC width, got {}",
        first_x1 - first_x0
    );

    for pair in ordered.windows(2) {
        let (ax0, ay0, ax1, _) = pair[0].transfer(|x0, y0, x1, y1| (x0, y0, x1, y1));
        let (bx0, _, bx1, by1) = pair[1].transfer(|x0, y0, x1, y1| (x0, y0, x1, y1));
        assert!(
            (ax0 - bx0).abs() < 1e-5 && (ax1 - bx1).abs() < 1e-5,
            "All stacked buttons must share one single vertical column"
        );
        assert!(
            by1 < ay0,
            "Each button must sit strictly below the previous button without overlap ({by1} >= {ay0})"
        );
    }

    for hosted in [false, true] {
        let mut probe = PauseTabletProbe::empty();
        MainMenuTablet::focused(
            panel.select(ScreenPoint::new(-0.95, 0.95)),
            hosted,
            TabletPresentation::raised(),
        )
        .emit(&mut probe);
        let max_abs_x = probe
            .quads
            .iter()
            .map(|q| {
                q.transfer(|v0, v1, v2, v3, _, _| {
                    v0.x.abs().max(v1.x.abs()).max(v2.x.abs()).max(v3.x.abs())
                })
            })
            .fold(0.0_f32, f32::max);
        assert!(
            max_abs_x <= 0.345,
            "Rigid Nostromo menu terminal slab and all SDF ink (hosted={hosted}) must stay within +/-0.345m, got {max_abs_x}"
        );
        let header_ink_outside_pill = probe
            .quads
            .iter()
            .filter(|q| q.radiate(|g| g <= SDF_GLOW_BASE + 0.5))
            .filter(|q| q.transfer(|v0, _, _, _, _, _| v0.y > 0.190))
            .filter(|q| {
                q.transfer(|v0, v1, v2, v3, _, _| {
                    let min_x = v0.x.min(v1.x).min(v2.x).min(v3.x);
                    let max_x = v0.x.max(v1.x).max(v2.x).max(v3.x);
                    min_x < -0.278 || max_x > 0.280
                })
            })
            .count();
        assert_eq!(
            header_ink_outside_pill,
            0,
            "Header banner text (hosted={hosted}) must fit cleanly inside the rigid header pill without touching pips or logo"
        );
        let white_footer_glyphs = probe
            .quads
            .iter()
            .filter(|q| q.radiate(|g| g <= SDF_GLOW_BASE + 0.5))
            .filter(|q| q.transfer(|v0, _, _, _, _, col| v0.y < -0.19 && col.x > 0.99 && col.y > 0.99 && col.z > 0.99))
            .count();
        assert_eq!(
            white_footer_glyphs,
            11,
            "Footer must render 'NAV', '//', and 'SELECT' (11 non-space glyphs) in white"
        );
    }
}
