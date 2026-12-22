use glam::Vec3;
use winit::keyboard::KeyCode;
use engine::SDF_GLOW_BASE;
use world::{BiomedCubeWorld, MeshTarget, Quad};
use crate::attire::{EvaAttire, HeldRelic, LimbFrame, TabletPresentation};
use crate::avatar::{
    Avatar as _, AvatarMotor as _, AvatarOptics as _, AvatarPresence as _, PlanetaryAvatar,
};
use crate::controls::{ActionBindings, InputTrigger, KeyMotion};
use crate::holo_slate::HoloSlateAvatar;
use super::super::{ControlsTablet, SlateContext};

struct TabletLedger {
    quads: Vec<Quad>,
}

impl TabletLedger {
    fn empty() -> Self {
        Self { quads: Vec::new() }
    }

    fn mean_y(&self) -> f32 {
        let sum: f32 = self.quads.iter().map(|q| q.transfer(|v0, _, _, _, _, _| v0.y)).sum();
        sum / (self.quads.len().max(1) as f32)
    }
}

impl MeshTarget for TabletLedger {
    fn push_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }
}

#[test]
fn test_controls_tablet_renders_solid_expanse_glass_diodes_and_steady_sdf_ink_for_all_contexts() {
    let bindings = ActionBindings::seeded();
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    for context in [SlateContext::Pedestrian, SlateContext::Wheeled, SlateContext::Spacecraft] {
        let mut ledger = TabletLedger::empty();
        ControlsTablet::new(&bindings, context, TabletPresentation::raised()).emit(&frame, &mut ledger);

        let glass_panes = ledger
            .quads
            .iter()
            .filter(|q| !q.holographic() && q.radiate(|g| g < -7.5 && g > SDF_GLOW_BASE + 0.5))
            .count();
        let diodes = ledger
            .quads
            .iter()
            .filter(|q| !q.holographic() && q.radiate(|g| g >= 0.90))
            .count();
        let sdf_glyphs = ledger
            .quads
            .iter()
            .filter(|q| q.radiate(|g| g <= SDF_GLOW_BASE + 0.5))
            .count();
        let all_steady_ink = ledger
            .quads
            .iter()
            .filter(|q| q.radiate(|g| g <= SDF_GLOW_BASE + 0.5))
            .all(|q| !q.holographic() && q.transfer(|_, _, _, _, n, _| n.x > 0.5));

        assert!(glass_panes >= 40, "{context:?} must emit Expanse glass slab, viewport, pills, and emblem, got {glass_panes}");
        assert_eq!(diodes, 3, "{context:?} must emit 3 steady edge status diodes");
        assert!(sdf_glyphs >= 100, "{context:?} must emit crisp SDF shortcut typography, got {sdf_glyphs}");
        assert!(all_steady_ink, "{context:?} SDF typography must be steady solid-glass ink with daylight halo");
    }
}

#[test]
fn test_help_key_animates_controls_glass_tablet_up_stows_tool_and_reverses_on_close() {
    let world = BiomedCubeWorld::barren(16);
    let controls = KeyMotion::idle();
    let mut inner = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    inner.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm));
    let mut avatar = HoloSlateAvatar::wrapping(Box::new(inner), ActionBindings::seeded());

    let mut armed_mesh = TabletLedger::empty();
    avatar.emit_appearance(&mut armed_mesh);

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyH)));
    let mut start_tablet = TabletLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut start_tablet).is_some());

    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    let mut raised_tablet = TabletLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut raised_tablet).is_some());
    assert!(
        raised_tablet.mean_y() > start_tablet.mean_y() + 0.15,
        "Help glass tablet must rise upward from below into reading position"
    );

    let mut holding_mesh = TabletLedger::empty();
    avatar.emit_appearance(&mut holding_mesh);
    assert!(
        holding_mesh.quads.len() < armed_mesh.quads.len(),
        "Opening Help glass tablet must stow the right-hand tool via existing tablet animation"
    );

    // Close with Escape: tablet smoothly lowers, then stows and restores the right-hand tool.
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Escape)));
    avatar.step_motion(0.05, &controls, &world);
    let mut lowering = TabletLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut lowering).is_some());
    assert!(lowering.mean_y() < raised_tablet.mean_y(), "Closing Help tablet must smoothly lower downward");

    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    let mut closed = TabletLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut closed).is_none());
    let mut restored_mesh = TabletLedger::empty();
    avatar.emit_appearance(&mut restored_mesh);
    assert_eq!(restored_mesh.quads.len(), armed_mesh.quads.len(), "Closing Help tablet must restore the right-hand tool");
}

#[test]
fn test_switching_between_help_crafting_and_inventory_tablets_stows_cleanly_without_flashing() {
    let world = BiomedCubeWorld::barren(16);
    let controls = KeyMotion::idle();
    let inner = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let mut avatar = HoloSlateAvatar::wrapping(Box::new(inner), ActionBindings::seeded());

    // Help -> Crafting Slate -> Close must not flash Help.
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyH)));
    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Escape)));
    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    let mut after_craft = TabletLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut after_craft).is_none());

    // Crafting Slate -> Help -> Close must work cleanly.
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyH)));
    let mut switched_help = TabletLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut switched_help).is_some());
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyH)));
    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    let mut after_help = TabletLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut after_help).is_none());
}

#[test]
fn test_spacecraft_controls_tablet_displays_color_coded_hud_vector_legend() {
    let bindings = ActionBindings::seeded();
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut ship_ledger = TabletLedger::empty();
    ControlsTablet::new(&bindings, SlateContext::Spacecraft, TabletPresentation::raised())
        .emit(&frame, &mut ship_ledger);

    let yellow_aim = ship_ledger
        .quads
        .iter()
        .filter(|q| q.radiate(|g| g <= SDF_GLOW_BASE + 0.5) && q.transfer(|_, _, _, _, _, c| c.x > 0.90 && c.y > 0.80 && c.z < 0.30))
        .count();
    let green_vel = ship_ledger
        .quads
        .iter()
        .filter(|q| q.radiate(|g| g <= SDF_GLOW_BASE + 0.5) && q.transfer(|_, _, _, _, _, c| c.y > 0.85 && c.x < 0.40))
        .count();
    assert!(yellow_aim >= 10, "Spacecraft Help tablet must render yellow AIM course legend glyphs, got {yellow_aim}");
    assert!(green_vel >= 10, "Spacecraft Help tablet must render green VEL prograde legend glyphs, got {green_vel}");
}
