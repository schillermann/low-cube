use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, BlockMedium, BlockMold, PlanetaryWorld, WorldEarthworks};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger};
use crate::holo_slate::{HoloSlateAvatar, SightCapture};
use super::{BeltTool, ToolBeltAvatar};

fn handed_avatar(
    world: &dyn PlanetaryWorld,
    right: HeldRelic,
    left: HeldRelic,
    items: &[(HeldRelic, u32)],
) -> ToolBeltAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(right, left);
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
    let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    ToolBeltAvatar::wrapping(Box::new(slated), bindings)
}

#[test]
fn test_right_hand_core_drill_with_empty_left_hand_picks_up_with_free_hand_only() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = handed_avatar(
        &world,
        HeldRelic::CoreDrill,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::ExcavatedEarth, 2)],
    );
    assert_eq!(avatar.belt_tool(), BeltTool::CoreDrill);

    // Place a salvageable BlackBoxPod in view: free left hand picks it up
    let (eye, fwd, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert!(world.place_molded_surface_block(eye, fwd, foot, BlockMold::cube().in_medium(BlockMedium::BlackBoxPod)));
    assert!(avatar.use_left_hand(&mut world), "Free left hand click must pick up salvageable BlackBoxPod");
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::BlackBoxPod.code()), 1);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), 2);
}

#[test]
fn test_inventory_confirm_equips_standalone_tools_and_placeable_blocks() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = handed_avatar(
        &world,
        HeldRelic::EmptyPalm,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::CoreDrill, 1), (HeldRelic::WeldTorch, 1), (HeldRelic::ExcavatedEarth, 2)],
    );
    assert_eq!(avatar.belt_tool(), BeltTool::HandsFree);

    // Open inventory and confirm highlighted WeldTorch -> equips in right hand
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(avatar.satchel_open());
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert!(!avatar.satchel_open());
    assert_eq!(avatar.belt_tool(), BeltTool::WeldTorch);
    assert_eq!(avatar.snapshot_manifest().held_codes(), (HeldRelic::WeldTorch.code(), 0));

    // Open inventory, step left to CoreDrill, confirm -> equips CoreDrill in right hand
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyA)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert_eq!(avatar.belt_tool(), BeltTool::CoreDrill);
    assert_eq!(avatar.snapshot_manifest().held_codes(), (HeldRelic::CoreDrill.code(), 0));
}

#[test]
fn test_holster_and_draw_keep_core_drill_in_right_hand_and_left_hand_clear() {
    let world = BiomedCubeWorld::barren(16);
    let tool = HeldRelic::CoreDrill.code();

    let mut avatar = handed_avatar(&world, HeldRelic::CoreDrill, HeldRelic::SuitRadio, &[]);
    assert_eq!(
        avatar.snapshot_manifest().held_codes(),
        (tool, 0),
        "Non-defensive items like SuitRadio must stow in satchel rather than occupying left hand"
    );
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.snapshot_manifest().held_codes(), (0, 0), "Holstering CoreDrill must leave both hands free");
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.snapshot_manifest().held_codes(), (tool, 0), "Drawing CoreDrill must always restore right hand");
}
