use glam::Vec3;
use world::{BiomedCubeWorld, BlockMedium, BlockMold, MeshTarget, PlanetaryWorld as _, Quad, WorldEarthworks as _};
use crate::attire::{EvaAttire, HeldRelic, LimbFrame, ReadingTabletFrame, TabletPresentation};
use crate::avatar::{Avatar, PlanetaryAvatar};
use crate::controls::{ActionBindings, InputTrigger};
use crate::holo_slate::SightCapture;
use crate::lens::{PerspectiveLens, ProjectionLens};
use crate::menu::{
    CargoPodModal, ControlsTablet, EscapeMenu, MainMenuTablet, PausePanel, PunchBeacon,
    ScreenPoint, SessionModal, SlateContext, VersionStamp,
};
use crate::surface::DisplayFrame;
use super::FakeSurface;

struct BoundsProbe {
    min: (f32, f32),
    max: (f32, f32),
    count: usize,
}

impl BoundsProbe {
    fn empty() -> Self {
        Self { min: (f32::INFINITY, f32::INFINITY), max: (f32::NEG_INFINITY, f32::NEG_INFINITY), count: 0 }
    }
}

impl MeshTarget for BoundsProbe {
    fn push_quad(&mut self, quad: Quad) {
        self.count += 1;
        quad.transfer(|v0, v1, v2, v3, _, _| {
            for v in [v0, v1, v2, v3] {
                self.min = (self.min.0.min(v.x), self.min.1.min(v.y));
                self.max = (self.max.0.max(v.x), self.max.1.max(v.y));
            }
        });
    }
}

#[test]
fn test_all_3d_hand_tablets_keep_constant_physical_height_under_human_eye_lens() {
    let measure_projected_px = |quads: &[Quad], frame: DisplayFrame, h_px: f32| {
        let proj = PerspectiveLens::human_eye().projection_matrix(frame.aspect());
        let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
        for q in quads {
            q.transfer(|v0, v1, v2, v3, _, _| {
                for v in [v0, v1, v2, v3] {
                    let clip = proj * v.extend(1.0);
                    let ny = clip.y / clip.w;
                    min_y = min_y.min(ny);
                    max_y = max_y.max(ny);
                }
            });
        }
        (max_y - min_y) * 0.5 * h_px
    };

    struct QuadList(Vec<Quad>);
    impl MeshTarget for QuadList {
        fn push_quad(&mut self, quad: Quad) { self.0.push(quad); }
    }

    let pause_px = |frame: DisplayFrame, h_px: f32| {
        let mut out = QuadList(Vec::new());
        let idle = PausePanel::new().select(ScreenPoint::new(-0.95, 0.95));
        MainMenuTablet::focused(idle, false, TabletPresentation::raised())
            .emit_for_canvas(frame.dialog_canvas(), &mut out);
        measure_projected_px(&out.0, frame, h_px)
    };
    let hd = DisplayFrame::new(1280, 720, 1.0, 1.0);
    let fhd = DisplayFrame::new(1920, 1080, 1.0, 1.0);
    let qhd = DisplayFrame::new(2560, 1440, 1.0, 1.0);
    let uw = DisplayFrame::new(3440, 1440, 1.0, 1.0);
    let qhd_large = DisplayFrame::new(2560, 1440, 1.0, 1.25);

    let (hd_px, fhd_px, qhd_px, uw_px) = (pause_px(hd, 720.0), pause_px(fhd, 1080.0), pause_px(qhd, 1440.0), pause_px(uw, 1440.0));
    assert!(
        (hd_px - fhd_px).abs() < 2.0 && (hd_px - qhd_px).abs() < 2.0 && (hd_px - uw_px).abs() < 2.0,
        "Main Menu 3D hand-tablet must keep constant physical height under 65° human-eye lens: {hd_px} vs {fhd_px} vs {qhd_px} vs {uw_px}"
    );
    assert!(
        (pause_px(qhd_large, 1440.0) - hd_px * 1.25).abs() < 3.0,
        "UI SCALE 125% must move 3D hand-tablet physically closer to camera on 1440p"
    );

    // ControlsTablet (in-world 3D hand-tablet) uses the exact same ReadingTabletFrame distance law
    let bindings = ActionBindings::seeded();
    let origin = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
    let (mut ctrl_hd, mut ctrl_qhd) = (QuadList(Vec::new()), QuadList(Vec::new()));
    ControlsTablet::new(&bindings, SlateContext::Pedestrian, TabletPresentation::raised())
        .emit_for_canvas(&origin, hd.dialog_canvas(), &mut ctrl_hd);
    ControlsTablet::new(&bindings, SlateContext::Pedestrian, TabletPresentation::raised())
        .emit_for_canvas(&origin, qhd.dialog_canvas(), &mut ctrl_qhd);
    let ctrl_hd_px = measure_projected_px(&ctrl_hd.0, hd, 720.0);
    let ctrl_qhd_px = measure_projected_px(&ctrl_qhd.0, qhd, 1440.0);
    assert!(
        (ctrl_hd_px - ctrl_qhd_px).abs() < 2.0,
        "Controls 3D hand-tablet must also keep constant physical height on 1440p fullscreen: {ctrl_hd_px} vs {ctrl_qhd_px}"
    );
}

#[test]
fn test_viewport_edge_chrome_stays_pinned_to_real_screen_edges_on_fullscreen_ultrawide() {
    let uw = DisplayFrame::new(3440, 1440, 1.0, 1.0);
    let mut stamp = BoundsProbe::empty();
    VersionStamp::current().emit_for_frame(uw, &mut stamp);
    assert!(stamp.count >= 6);
    assert!(
        (stamp.max.0 - 0.981).abs() < 0.01 && (stamp.min.1 - (-0.973)).abs() < 0.01,
        "VersionStamp must remain anchored to bottom-right screen corner on 3440x1440, got x={:?} y={:?}",
        (stamp.min.0, stamp.max.0),
        (stamp.min.1, stamp.max.1)
    );

    let mut beacon = BoundsProbe::empty();
    PunchBeacon::open("Z08G-QYHW-AJ86".to_string()).emit_hud_banner_for_frame(uw, &mut beacon);
    assert!(beacon.count > 40);
    assert!(
        (beacon.max.1 - 0.963).abs() < 0.01 && beacon.min.1 > 0.86,
        "BeaconHud must stay pinned to top edge at logical 720p height on 3440x1440, got y={:?}",
        (beacon.min.1, beacon.max.1)
    );
}

#[test]
fn test_cargo_pod_opens_on_free_hand_click_and_scales_clicks_on_fullscreen_ultrawide() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = PlanetaryAvatar::at(world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0));
    avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm));
    avatar.rotate_degrees(0.0, 48.0);
    let (eye, fwd, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert!(world.place_molded_surface_block(eye, fwd, foot, BlockMold::cube().in_medium(BlockMedium::CargoPod)));

    let dir = std::env::temp_dir().join("lc_option_a_cargo_test");
    let frame = DisplayFrame::new(3440, 1440, 1.0, 1.0);
    let surface = FakeSurface::with_frame(frame);
    let mut modal = CargoPodModal::at_path(EscapeMenu::closed(), dir.join("cargo.toml"));
    modal.sync_viewport(frame, true, crate::surface::UiScale::Nominal);
    assert!(!modal.toggle_gameplay_trigger(InputTrigger::Key(winit::keyboard::KeyCode::KeyF), &surface, &mut avatar, &world));
    assert!(!modal.interact_hand(1.0, &surface, &mut avatar, &world));
    assert!(!modal.open());
    assert!(modal.interact_hand(-1.0, &surface, &mut avatar, &world));
    assert!(modal.open());

    // Click CLOSE button (slot 3) projected through the ultrawide dialog_canvas under 65° human-eye lens
    let (sx, sy) = frame.dialog_canvas().scale();
    let (half_w, half_h) = ReadingTabletFrame::reference_half_extents();
    let close_x = (0.214 / half_w) * sx;
    let close_y = (-0.141 / half_h) * sy;
    modal.move_cursor(ScreenPoint::new(close_x, close_y));
    let _ = modal.press_mouse(&surface, &mut avatar);
    assert!(!modal.open(), "Clicking CLOSE button on CargoPod tablet must close on 3440x1440 fullscreen");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_submenu_swipes_left_on_nostromo_tablet_clipped_inside_bezel_and_morphs_width() {
    struct TabletBounds {
        quads: Vec<Quad>,
    }
    impl TabletBounds {
        fn empty() -> Self { Self { quads: Vec::new() } }
        fn x_span_on_tablet(&self) -> (f32, f32) {
            self.quads
                .iter()
                .filter(|q| q.transfer(|v0, _, _, _, _, _| v0.z < -0.1))
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), q| {
                    q.transfer(|v0, v1, v2, v3, _, _| {
                        let mut a = lo;
                        let mut b = hi;
                        for v in [v0, v1, v2, v3] {
                            a = a.min(v.x);
                            b = b.max(v.x);
                        }
                        (a, b)
                    })
                })
        }
        fn mean_opaque_x(&self) -> f32 {
            let mut sum = 0.0_f32;
            let mut n = 0usize;
            for q in &self.quads {
                if q.transfer(|v0, _, _, _, _, _| v0.z < -0.1) && q.radiate(|g| (g + 1.0).abs() < 1e-4) {
                    q.transfer(|v0, v1, v2, v3, _, _| {
                        sum += (v0.x + v1.x + v2.x + v3.x) * 0.25;
                        n += 1;
                    });
                }
            }
            sum / (n.max(1) as f32)
        }
    }
    impl MeshTarget for TabletBounds {
        fn push_quad(&mut self, quad: Quad) { self.quads.push(quad); }
    }

    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut menu = EscapeMenu::closed();
    menu.toggle_escape(&surface);
    for _ in 0..25 {
        menu.step(1.0 / 60.0);
    }

    // Open SETTINGS from Main Menu -> triggers left-swipe across the 3D Nostromo tablet
    let settings_btn = PausePanel::new().settings_button();
    menu.move_cursor(ScreenPoint::new(settings_btn.center_x(), settings_btn.center_y()));
    let _ = menu.press_mouse(&surface, &mut avatar);

    menu.step(0.008);
    let mut early_swipe = TabletBounds::empty();
    menu.emit_ui(&avatar, &mut early_swipe);
    let (mid_min_x, mid_max_x) = early_swipe.x_span_on_tablet();

    menu.step(0.092);
    let mut late_swipe = TabletBounds::empty();
    menu.emit_ui(&avatar, &mut late_swipe);

    for _ in 0..25 {
        menu.step(1.0 / 60.0);
    }
    let mut settled_settings = TabletBounds::empty();
    menu.emit_ui(&avatar, &mut settled_settings);
    let (set_min_x, set_max_x) = settled_settings.x_span_on_tablet();

    assert!(
        early_swipe.mean_opaque_x() < -0.02,
        "Early left-swipe must slide departing Main Menu buttons leftward, got mean_x={}",
        early_swipe.mean_opaque_x()
    );
    assert!(
        late_swipe.mean_opaque_x() > settled_settings.mean_opaque_x() + 0.012,
        "Arriving Settings page must glide in from the right toward settled position, got late={} settled={}",
        late_swipe.mean_opaque_x(),
        settled_settings.mean_opaque_x()
    );
    assert!(
        mid_min_x >= -0.185 && mid_max_x <= 0.185,
        "Sliding page quads must stay cleanly clipped inside the Nostromo tablet bezel, got ({mid_min_x}, {mid_max_x})"
    );
    assert!(
        (set_min_x + set_max_x).abs() < 0.01 && set_min_x >= -0.180 && set_max_x <= 0.180,
        "Settled Settings page must sit centered inside its Nostromo tablet contour, got ({set_min_x}, {set_max_x})"
    );

    // Return to Main Menu with ESC, then open WORLDS -> smoothly widens Nostromo tablet while swiping left
    let _ = menu.toggle_escape(&surface);
    for _ in 0..25 {
        menu.step(1.0 / 60.0);
    }
    let worlds_btn = PausePanel::new().worlds_button();
    menu.move_cursor(ScreenPoint::new(worlds_btn.center_x(), worlds_btn.center_y()));
    let _ = menu.press_mouse(&surface, &mut avatar);
    menu.step(0.05);
    let mut widening = TabletBounds::empty();
    menu.emit_ui(&avatar, &mut widening);
    let (_, wide_mid_x) = widening.x_span_on_tablet();
    for _ in 0..25 {
        menu.step(1.0 / 60.0);
    }
    let mut wide_done = TabletBounds::empty();
    menu.emit_ui(&avatar, &mut wide_done);
    let (_, wide_done_x) = wide_done.x_span_on_tablet();
    assert!(
        wide_mid_x > 0.175 && wide_mid_x < wide_done_x - 0.02 && wide_done_x > 0.31,
        "Entering Worlds submenu must smoothly expand Nostromo tablet width during the left-swipe: mid={wide_mid_x}, done={wide_done_x}"
    );
}

#[test]
fn test_nostromo_button_numbers_are_blue_except_hazard_red_button() {
    let mut main_quads = Vec::new();
    struct Sink<'a>(&'a mut Vec<Quad>);
    impl MeshTarget for Sink<'_> {
        fn push_quad(&mut self, quad: Quad) { self.0.push(quad); }
    }
    let off = PausePanel::new().select(ScreenPoint::new(-0.95, 0.95));
    MainMenuTablet::focused(off, false, TabletPresentation::raised()).emit(&mut Sink(&mut main_quads));

    let code_glyph_colors: Vec<(f32, Vec3)> = main_quads
        .iter()
        .filter(|q| q.radiate(|g| g <= engine::SDF_GLOW_BASE + 0.5))
        .filter_map(|q| {
            q.transfer(|v0, v1, v2, v3, _, col| {
                let cx = (v0.x + v1.x + v2.x + v3.x) * 0.25;
                let cy = (v0.y + v1.y + v2.y + v3.y) * 0.25;
                ((-0.116..=-0.090).contains(&cx) && (-0.172..=0.104).contains(&cy)).then_some((cy, col))
            })
        })
        .collect();
    assert_eq!(code_glyph_colors.len(), 12, "Main Menu must emit 6 two-digit button codes (12 SDF glyphs)");
    for (cy, col) in code_glyph_colors {
        if cy < -0.130 {
            assert!(col.x > 0.90 && col.y < 0.35, "Red QUIT button code must stay hazard red, got {col:?}");
        } else {
            assert!(col.z > 0.90 && col.z > col.y && col.x < 0.35, "Non-red button code at y={cy} must be cobalt blue, got {col:?}");
        }
    }
}
