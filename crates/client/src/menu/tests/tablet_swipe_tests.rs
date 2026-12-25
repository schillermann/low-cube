use glam::{Mat4, Vec3, Vec4};
use engine::{BlendPassMode, BufferSlot, FirmamentUniform, FramePass, ModuleInstance, QuadBatch, ScissorMask};
use world::{MeshTarget, Quad};
use crate::avatar::PlanetaryAvatar;
use crate::menu::{
    EscapeMenu, ModalFrame, ModalKeyboard, ModalPointer, ModalStage, PausePanel, ScreenPoint,
    WorldStudio,
};
use crate::surface::DisplayFrame;
use crate::world_vault::{ScaleTier, SeedPhrase, WorldSpec, WorldTitle};
use super::FakeSurface;

struct TabletBounds {
    quads: Vec<Quad>,
}

impl TabletBounds {
    fn empty() -> Self {
        Self { quads: Vec::new() }
    }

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

    fn mean_button_right_edge_x(&self) -> f32 {
        let mut max_x = f32::NEG_INFINITY;
        for q in &self.quads {
            if q.transfer(|v0, _, _, _, _, _| v0.z < -0.1) && q.radiate(|g| (g + 1.0).abs() < 1e-4) {
                q.transfer(|v0, v1, v2, v3, _, _| {
                    let lo = v0.x.min(v1.x).min(v2.x).min(v3.x);
                    let hi = v0.x.max(v1.x).max(v2.x).max(v3.x);
                    if (hi - lo) > 0.04 {
                        max_x = max_x.max(hi);
                    }
                });
            }
        }
        max_x
    }

    fn overlapping_opaque_button_bodies(&self) -> bool {
        let rects: Vec<(f32, f32, f32, f32)> = self
            .quads
            .iter()
            .filter(|q| q.radiate(|g| (g + 1.0).abs() < 1e-4))
            .filter_map(|q| {
                q.transfer(|v0, v1, v2, v3, _, _| {
                    let min_x = v0.x.min(v1.x).min(v2.x).min(v3.x);
                    let max_x = v0.x.max(v1.x).max(v2.x).max(v3.x);
                    let min_y = v0.y.min(v1.y).min(v2.y).min(v3.y);
                    let max_y = v0.y.max(v1.y).max(v2.y).max(v3.y);
                    ((max_x - min_x) > 0.025 && (max_y - min_y) > 0.020 && v0.z < -0.1)
                        .then_some((min_x, max_x, min_y, max_y))
                })
            })
            .collect();
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                let overlap_x = a.0.max(b.0) + 1e-4 < a.1.min(b.1);
                let overlap_y = a.2.max(b.2) + 1e-4 < a.3.min(b.3);
                if overlap_x && overlap_y {
                    return true;
                }
            }
        }
        false
    }
}

impl MeshTarget for TabletBounds {
    fn push_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }
}

#[test]
fn test_submenu_swipes_cleanly_on_rigid_nostromo_tablet_without_morphing_or_button_overlap() {
    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let alpha = WorldSpec::new(
        WorldTitle::sanitized("ALPHA").derive_slug(),
        WorldTitle::sanitized("ALPHA"),
        ScaleTier::clamped(1),
        SeedPhrase::from_input("111"),
    );
    let mut menu = EscapeMenu::title_screen(Box::new(WorldStudio::seeded(vec![alpha])));
    for _ in 0..25 {
        menu.step(1.0 / 60.0);
    }
    let mut settled_main = TabletBounds::empty();
    menu.emit_ui(&avatar, &mut settled_main);
    let main_span = settled_main.x_span_on_tablet();

    // Open SETTINGS from Main Menu -> left-swipe stays rigid inside the exact same bezel
    let settings_btn = PausePanel::new().settings_button();
    menu.move_cursor(ScreenPoint::new(settings_btn.center_x(), settings_btn.center_y()));
    let _ = menu.press_mouse(&surface, &mut avatar);
    menu.step(0.005);
    let mut early_swipe = TabletBounds::empty();
    menu.emit_ui(&avatar, &mut early_swipe);
    assert!(
        early_swipe.mean_button_right_edge_x() < settled_main.mean_button_right_edge_x() - 0.04,
        "Early left-swipe must shift departing Main Menu buttons leftward: early={} settled={}",
        early_swipe.mean_button_right_edge_x(),
        settled_main.mean_button_right_edge_x()
    );

    for _ in 0..25 {
        menu.step(1.0 / 60.0);
    }
    let mut settled_settings = TabletBounds::empty();
    menu.emit_ui(&avatar, &mut settled_settings);
    let set_span = settled_settings.x_span_on_tablet();
    assert!(
        (set_span.0 - main_span.0).abs() < 1e-4 && (set_span.1 - main_span.1).abs() < 1e-4,
        "Rigid terminal must keep identical width between Main Menu and Settings: {set_span:?} vs {main_span:?}"
    );

    // Return to Main Menu -> open WORLDS -> return from WORLDS to Main Menu (verify ZERO overlap & rigid bezel)
    let _ = menu.toggle_escape(&surface);
    for _ in 0..25 {
        menu.step(1.0 / 60.0);
    }
    let worlds_btn = PausePanel::new().worlds_button();
    menu.move_cursor(ScreenPoint::new(worlds_btn.center_x(), worlds_btn.center_y()));
    let _ = menu.press_mouse(&surface, &mut avatar);
    for _ in 0..25 {
        menu.step(1.0 / 60.0);
    }
    let mut settled_worlds = TabletBounds::empty();
    menu.emit_ui(&avatar, &mut settled_worlds);
    let worlds_span = settled_worlds.x_span_on_tablet();
    assert!(
        (worlds_span.0 - main_span.0).abs() < 1e-4 && (worlds_span.1 - main_span.1).abs() < 1e-4,
        "MY WORLDS must share the exact same rigid terminal contour as Main Menu: {worlds_span:?} vs {main_span:?}"
    );

    let _ = menu.toggle_escape(&surface);
    for step in 0..14 {
        menu.step(1.0 / 60.0);
        let mut frame = TabletBounds::empty();
        menu.emit_ui(&avatar, &mut frame);
        let span = frame.x_span_on_tablet();
        assert!(
            span.0 >= main_span.0 - 0.002 && span.1 <= main_span.1 + 0.002,
            "Step {step}: Worlds -> Main Menu swipe must stay inside rigid bezel {main_span:?}, got {span:?}"
        );
        assert!(
            !frame.overlapping_opaque_button_bodies(),
            "Step {step}: Departing World Roster buttons must never overlap arriving Main Menu buttons"
        );
    }
}

#[test]
fn test_escape_menu_draw_layer_applies_and_restores_gpu_scissor_for_tablet_pages() {
    struct ScissorProbe {
        events: Vec<ScissorMask>,
    }
    impl FramePass for ScissorProbe {
        fn clear_sky(&mut self, _: Vec4) {}
        fn clear_depth_layer(&mut self) {}
        fn bind_camera(&mut self, _: Mat4, _: Vec3) {}
        fn apply_model(&mut self, _: Mat4) {}
        fn select_blend(&mut self, _: BlendPassMode) {}
        fn restrict_scissor(&mut self, mask: ScissorMask) {
            self.events.push(mask);
        }
        fn upload_sky_lut(&mut self, _: &[u8]) {}
        fn draw_sky_lut(&mut self, _: FirmamentUniform) {}
        fn draw_packed_quads(&mut self, _: BufferSlot, _: u32, _: [f32; 4]) {}
        fn draw_free_quads(&mut self, _: BufferSlot, _: u32) {}
        fn stream_quads(&mut self, _: &QuadBatch) {}
        fn draw_module_instances(&mut self, _: &[ModuleInstance]) {}
    }

    let avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let menu = EscapeMenu::title_screen(Box::new(WorldStudio::empty()));
    for frame in [
        DisplayFrame::new(1280, 720, 1.0, 1.0),
        DisplayFrame::new(3440, 1440, 1.0, 1.0),
    ] {
        let mut probe = ScissorProbe { events: Vec::new() };
        menu.draw_layer(&mut probe, &avatar, frame);
        let restrictions: Vec<[u32; 4]> = probe
            .events
            .iter()
            .filter_map(|&m| match m {
                ScissorMask::Bounded(rect) => Some(rect),
                ScissorMask::Unrestricted => None,
            })
            .collect();
        assert_eq!(restrictions.len(), 2, "Must scissor both opaque and translucent tablet page passes");
        assert_eq!(
            probe.events.last().copied(),
            Some(ScissorMask::Unrestricted),
            "Must restore unrestricted scissor after tablet pages"
        );
        let [x, y, w, h] = restrictions[0];
        assert!(x > 0 && y > 0 && w > 200 && h > 200, "Inner bezel scissor must be centered non-zero rect: {restrictions:?}");
    }
}
