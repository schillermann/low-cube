use glam::Vec3;
use sanctuary::LoopbackPlanet;
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, Callsign, CountedMeshTarget, MeshTarget, PlanetaryWorld, Quad,
    SatchelManifest,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger};
use crate::holo_slate::HoloSlateAvatar;
use super::{BeltTool, ToolBeltAvatar};

struct NullMeshTarget;
impl MeshTarget for NullMeshTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

fn started_avatar(world: &dyn PlanetaryWorld, right: HeldRelic, left: HeldRelic) -> ToolBeltAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(right, left);
    let inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    ToolBeltAvatar::wrapping(Box::new(slated), bindings)
}

#[test]
fn test_landing_on_saved_world_with_holstered_hands_suppresses_phantom_preview() {
    let initial_world = BiomedCubeWorld::barren(16);
    let mut avatar = started_avatar(&initial_world, HeldRelic::CoreDrill, HeldRelic::SuitRadio);
    assert_eq!(avatar.belt_tool(), BeltTool::CoreDrill);

    let mut holstered = SatchelManifest::starter_kit();
    holstered.reconcile_hands(0, 0);
    let mut saved_world = LoopbackPlanet::ephemeral(Box::new(BiomedCubeWorld::barren(16)), Callsign::host(), holstered);

    avatar.land_on_world(&mut saved_world);
    avatar.rotate_view(0.0, 48.0_f32.to_radians() / 0.0025);

    assert_eq!(avatar.belt_tool(), BeltTool::HandsFree);
    assert_eq!(avatar.snapshot_manifest().held_codes(), (0, 0));
    assert!(avatar.tool_muzzle().is_none());

    let mut sink = NullMeshTarget;
    let mut quads = CountedMeshTarget::new(&mut sink);
    avatar.emit_placement_preview(&saved_world, &mut quads);
    assert_eq!(quads.count(), 0, "Holstered hands on loaded world must emit zero tool preview quads");

    // Pressing E draws the CoreDrill into the right hand and restores the amber target bracket
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.belt_tool(), BeltTool::CoreDrill);
    assert_eq!(avatar.snapshot_manifest().held_codes(), (HeldRelic::CoreDrill.code(), 0));
    assert!(avatar.tool_muzzle().is_some());

    let mut drawn_sink = NullMeshTarget;
    let mut drawn_quads = CountedMeshTarget::new(&mut drawn_sink);
    avatar.emit_placement_preview(&saved_world, &mut drawn_quads);
    assert_eq!(drawn_quads.count(), 4, "Drawing CoreDrill must project crisp 4-strip industrial target bracket");
}

#[test]
fn test_landing_on_saved_world_migrates_legacy_left_hand_items_cleanly() {
    let initial_world = BiomedCubeWorld::barren(16);
    let mut avatar = started_avatar(&initial_world, HeldRelic::EmptyPalm, HeldRelic::EmptyPalm);
    assert_eq!(avatar.belt_tool(), BeltTool::HandsFree);

    let mut legacy_saved = SatchelManifest::starter_kit();
    legacy_saved.reconcile_hands(HeldRelic::CoreDrill.code(), HeldRelic::SuitRadio.code());
    let mut saved_world = LoopbackPlanet::ephemeral(Box::new(BiomedCubeWorld::barren(16)), Callsign::host(), legacy_saved);

    avatar.land_on_world(&mut saved_world);

    assert_eq!(avatar.belt_tool(), BeltTool::CoreDrill);
    assert_eq!(
        avatar.snapshot_manifest().held_codes(),
        (HeldRelic::CoreDrill.code(), 0),
        "Legacy left-hand SuitRadio must stow cleanly into satchel on load"
    );
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::SuitRadio.code()),
        1,
        "Stowed legacy left-hand item must remain intact in satchel"
    );
    assert!(avatar.tool_muzzle().is_some());
}

#[test]
fn test_origin_manifest_holster_immediately_reflects_in_derived_belt_tool() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = started_avatar(&world, HeldRelic::CoreDrill, HeldRelic::EmptyPalm);
    avatar.rotate_view(0.0, 48.0_f32.to_radians() / 0.0025);
    assert_eq!(avatar.belt_tool(), BeltTool::CoreDrill);

    let mut manifest = avatar.snapshot_manifest();
    manifest.reconcile_hands(0, 0);
    avatar.commit_manifest(manifest);
    assert_eq!(avatar.belt_tool(), BeltTool::HandsFree);

    let mut sink = NullMeshTarget;
    let mut quads = CountedMeshTarget::new(&mut sink);
    avatar.emit_placement_preview(&world, &mut quads);
    assert_eq!(quads.count(), 0);
}
