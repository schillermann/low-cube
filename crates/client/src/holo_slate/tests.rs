use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, BlockMold, CountedMeshTarget, MeshTarget, PlanetaryWorld, Quad, SatchelManifest};
use crate::attire::{EvaAttire, HeldRelic, LimbFrame};
use crate::avatar::{Avatar, AvatarOptics, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, ControlAction, InputTrigger};
use super::{HoloSlateAvatar, HoloTintTarget, ReadyFirstCatalog, SlateCatalog, SlateCategory, SpaceAgeCatalog};

struct VoidTarget;
impl MeshTarget for VoidTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

fn equipped_slate_avatar(world: &dyn PlanetaryWorld, items: &[(HeldRelic, u32)]) -> HoloSlateAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::SuitRadio);
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let mut manifest = inner.snapshot_manifest();
    for &(item, qty) in items {
        manifest.credit_code(item.code(), qty);
    }
    inner.commit_manifest(manifest);
    inner.rotate_degrees(0.0, 48.0);
    HoloSlateAvatar::wrapping(Box::new(inner), bindings)
}

#[test]
fn test_glass_slate_opens_on_hotkey_emits_frameless_glass_and_closes_on_escape() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_slate_avatar(&world, &[]);
    let mut closed_sink = VoidTarget;
    assert!(avatar.emit_inspection_stage(16.0 / 9.0, &mut closed_sink).is_none());

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    let mut sink = VoidTarget;
    let mut open_quads = CountedMeshTarget::new(&mut sink);
    assert!(avatar.emit_inspection_stage(16.0 / 9.0, &mut open_quads).is_some());
    assert!(open_quads.count() > 120, "Open frameless glass slate must emit glass pane, tabs, rows, and 3D holo miniature");

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyD)), "D must advance category tab");
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyS)), "S must move selection down");
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Escape)), "Esc must stow glass slate");
    let mut closed_after = VoidTarget;
    assert!(avatar.emit_inspection_stage(16.0 / 9.0, &mut closed_after).is_none());
}

#[test]
fn test_ready_first_catalog_decorator_prioritizes_affordable_blueprints() {
    let mut manifest = SatchelManifest::empty();
    manifest.credit_code(HeldRelic::TitaniumBillet.code(), 2);
    manifest.credit_code(HeldRelic::IronOre.code(), 1);
    let catalog = ReadyFirstCatalog::new(SpaceAgeCatalog::new());
    let mut entries = Vec::new();
    catalog.collect_category(SlateCategory::HullParts, &manifest, &mut entries);
    assert_eq!(
        entries[0].product(),
        HeldRelic::TitaniumHull,
        "ReadyFirstCatalog decorator must float affordable TitaniumHull above unaffordable entries"
    );
}

#[test]
fn test_multi_tool_holo_prints_selected_blueprint_into_world_and_consumes_ingredients() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_slate_avatar(&world, &[(HeldRelic::TimberBlock, 2)]);

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)), "Confirming affordable PlankBlock must arm holo print");
    assert!(avatar.planned_mount(&world).is_some(), "Armed Multi-Tool blueprint must project a PlannedMount hologram");

    let mut preview_sink = VoidTarget;
    let mut preview_quads = CountedMeshTarget::new(&mut preview_sink);
    avatar.emit_placement_preview(&world, &mut preview_quads);
    assert!(preview_quads.count() > 0, "Armed Multi-Tool must emit luminous 3D placement hologram");

    assert!(avatar.use_right_hand(&mut world), "Right-click with Multi-Tool must print armed blueprint into world");
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::TimberBlock.code()),
        1,
        "Holo-printing must consume exactly 1 TimberBlock from satchel"
    );
}

#[test]
fn test_direct_fabrication_crafts_titanium_billet_into_satchel() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_slate_avatar(&world, &[(HeldRelic::CrustBlock, 1), (HeldRelic::IronOre, 1)]);

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::TitaniumBillet.code()),
        2,
        "Direct fabrication of TitaniumBillet must add 2 billets to satchel"
    );
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::IronOre.code()), 0);
}

#[test]
fn test_holo_tint_target_and_no_palm_block_rendering() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
    let mut palm_sink = VoidTarget;
    let mut palm_quads = CountedMeshTarget::new(&mut palm_sink);
    HeldRelic::TitaniumHull.figure(BlockMold::cube()).emit_in_palm(1.0, &frame, &mut palm_quads);
    assert_eq!(palm_quads.count(), 0, "Placeable hull blocks must never render balanced on the open glove palm");

    let mut tool_sink = VoidTarget;
    let mut tool_quads = CountedMeshTarget::new(&mut tool_sink);
    HeldRelic::RigWrench.figure(BlockMold::cube()).emit_in_palm(1.0, &frame, &mut tool_quads);
    assert!(tool_quads.count() > 0, "EVA Multi-Tool must still render gripped in the right hand");

    let mut holo_sink = VoidTarget;
    let mut holo_quads = CountedMeshTarget::new(&mut holo_sink);
    let mut tinted = HoloTintTarget::new(Vec3::new(0.35, 1.2, 1.4), &mut holo_quads);
    HeldRelic::TitaniumHull.figure(BlockMold::cube()).emit_showcase(&frame, &mut tinted);
    assert!(holo_quads.count() > 0, "HoloTintTarget decorator must project 3D showcase miniatures onto glass slate");
    assert_eq!(ActionBindings::seeded().label_for(ControlAction::GlassSlate), "C");
}
