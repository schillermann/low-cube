use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, BlockMedium, BlockMold, PlanetaryWorld, WorldEarthworks};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger};
use crate::holo_slate::{HoloSlateAvatar, SightCapture};
use super::{MultiToolAvatar, ToolMode, ToolStance};

fn handed_avatar(
    world: &dyn PlanetaryWorld,
    right: HeldRelic,
    left: HeldRelic,
    items: &[(HeldRelic, u32)],
) -> MultiToolAvatar {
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
    MultiToolAvatar::wrapping(Box::new(slated), bindings)
}

#[test]
fn test_right_hand_multi_tool_with_empty_left_hand_makes_left_click_no_op() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = handed_avatar(
        &world,
        HeldRelic::RigWrench,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::ExcavatedEarth, 2)],
    );
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Construct));

    // Place a salvageable BlackBoxPod in view: empty left hand click must do nothing
    let (eye, fwd, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert!(world.place_molded_surface_block(eye, fwd, foot, BlockMold::cube().in_medium(BlockMedium::BlackBoxPod)));
    assert!(!avatar.use_left_hand(&mut world), "Empty left hand click must be a strict no-op");
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::BlackBoxPod.code()), 0);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), 2);

    // Right hand holding Multi-Tool materializes and places a block in Construct mode (deducting the chosen satchel block)
    assert!(!avatar.use_right_hand(&mut world));
    let mut placed = false;
    for _ in 0..60 {
        if avatar.step_digging(&mut world) {
            placed = true;
            break;
        }
    }
    assert!(placed);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), 1);
}

#[test]
fn test_inventory_click_selects_hologram_draws_right_multi_tool_and_never_fills_left_hand() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = handed_avatar(
        &world,
        HeldRelic::EmptyPalm,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::RigWrench, 1), (HeldRelic::FieldCamera, 1), (HeldRelic::SuitRadio, 1)],
    );
    assert_eq!(avatar.stance(), ToolStance::HandsFree { last_mode: ToolMode::Excavate });

    // Open inventory and left-click highlighted item: must draw right Multi-Tool, enter Construct, keep left hand empty
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(avatar.satchel_open());
    assert!(!avatar.use_left_hand(&mut world));
    assert!(!avatar.satchel_open());
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Construct));
    assert_eq!(
        avatar.snapshot_manifest().held_codes(),
        (HeldRelic::RigWrench.code(), HeldRelic::EmptyPalm.code()),
        "Left-clicking an inventory item must never trap it in the left hand"
    );

    // Navigate to FieldCamera and right-click: projects hologram atop Multi-Tool and keeps left hand empty
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyD)));
    assert!(!avatar.use_right_hand(&mut world));
    assert!(!avatar.satchel_open());
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Construct));
    assert_eq!(
        avatar.snapshot_manifest().held_codes(),
        (HeldRelic::RigWrench.code(), HeldRelic::EmptyPalm.code()),
    );
    assert_eq!(avatar.selected_satchel_block().map(|(r, _)| r), Some(HeldRelic::FieldCamera));
}

#[test]
fn test_holster_and_draw_keep_multi_tool_in_right_hand_and_left_hand_clear() {
    let world = BiomedCubeWorld::barren(16);
    let tool = HeldRelic::RigWrench.code();

    let mut avatar = handed_avatar(&world, HeldRelic::RigWrench, HeldRelic::SuitRadio, &[]);
    assert_eq!(
        avatar.snapshot_manifest().held_codes(),
        (tool, 0),
        "Non-defensive items like SuitRadio must stow in satchel rather than occupying left hand"
    );
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.snapshot_manifest().held_codes(), (0, 0), "Holstering Multi-Tool must leave both hands free");
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.snapshot_manifest().held_codes(), (tool, 0), "Drawing Multi-Tool must always restore right hand");
}

#[test]
fn test_wheel_click_turns_mechanical_multi_tool_block_and_places_field_camera_tripod() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = handed_avatar(
        &world,
        HeldRelic::RigWrench,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::RocketNozzle, 1), (HeldRelic::FieldCamera, 1)],
    );
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    let (relic_before, mold_before) = avatar.selected_satchel_block().expect("Selected mechanical block");
    assert_eq!(relic_before, HeldRelic::RocketNozzle);
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    let (_, mold_after) = avatar.selected_satchel_block().expect("Turned mechanical block");
    assert_ne!(mold_after, mold_before, "Wheel click must turn mechanical Multi-Tool hologram clockwise");

    // Select FieldCamera from inventory and place it with the Multi-Tool; tripod must sync into avatar
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyD)));
    assert!(!avatar.use_left_hand(&mut world));
    assert_eq!(avatar.selected_satchel_block().map(|(r, _)| r), Some(HeldRelic::FieldCamera));
    assert!(!avatar.use_right_hand(&mut world));
    let mut placed = false;
    for _ in 0..60 {
        if avatar.step_digging(&mut world) {
            placed = true;
            break;
        }
    }
    let _ = avatar.release_hand(&mut world);
    assert!(placed, "Multi-Tool Construct mode must place FieldCamera into the world");
    assert!(world.placed_camera_tripod().is_some(), "Placed FieldCamera must register tripod in world");
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick), "TripodSyncedMount must activate placed tripod shutter");
}

#[test]
fn test_open_glass_slate_in_construct_mode_bypasses_world_block_placement() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = handed_avatar(
        &world,
        HeldRelic::RigWrench,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::ExcavatedEarth, 2)],
    );
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));

    assert!(!avatar.use_right_hand(&mut world));
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()),
        2,
        "Clicking while Glass Slate is open must never place a satchel block into the world"
    );
}

#[test]
fn test_construct_mode_hologram_matches_excavate_marker_color() {
    use world::{MeshTarget, Quad};
    use crate::avatar::AvatarPresence;

    struct ChromaLedger(Vec<Vec3>);
    impl MeshTarget for ChromaLedger {
        fn push_quad(&mut self, quad: Quad) {
            self.0.push(quad.transfer(|_, _, _, _, _, col| col.normalize_or_zero()));
        }
    }

    let world = BiomedCubeWorld::barren(16);
    let mut avatar = handed_avatar(
        &world,
        HeldRelic::RigWrench,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::ExcavatedEarth, 2)],
    );
    let mut excavate_colors = ChromaLedger(Vec::new());
    avatar.emit_placement_preview(&world, &mut excavate_colors);
    assert!(!excavate_colors.0.is_empty());
    let marker_chroma = excavate_colors.0[0];

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Construct));
    let mut construct_colors = ChromaLedger(Vec::new());
    avatar.emit_placement_preview(&world, &mut construct_colors);
    assert!(construct_colors.0.len() > 20);
    for col in &construct_colors.0 {
        assert!(
            (*col - marker_chroma).length() < 1e-3,
            "Construct holo chromaticity {col:?} must match Excavate marker chromaticity {marker_chroma:?}"
        );
    }
}
