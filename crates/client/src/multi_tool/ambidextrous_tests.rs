use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, BlockMedium, BlockMold, PlanetaryWorld, WorldEarthworks};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger, KeyMotion};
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
fn test_left_hand_multi_tool_excavates_and_constructs_on_left_click_only() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = handed_avatar(
        &world,
        HeldRelic::SuitRadio,
        HeldRelic::RigWrench,
        &[(HeldRelic::ExcavatedEarth, 2)],
    );

    // Right click (SuitRadio) must not mine
    let earth_before = avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code());
    assert!(!avatar.use_right_hand(&mut world));
    for _ in 0..40 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        assert!(!avatar.step_digging(&mut world));
    }
    let _ = avatar.release_hand(&mut world);

    // Left click (Multi-Tool) excavates terrain cleanly
    assert!(!avatar.use_left_hand(&mut world));
    let mut cleaved = false;
    for _ in 0..144 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        if avatar.step_digging(&mut world) {
            cleaved = true;
        }
    }
    let _ = avatar.release_hand(&mut world);
    assert!(cleaved, "Left-hand Multi-Tool must excavate on left click");
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), earth_before + 1);

    // Switch to Construct via Q: right click must not build, left click must build
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert!(!avatar.use_right_hand(&mut world));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), earth_before + 1);
    assert!(!avatar.use_left_hand(&mut world));
    let mut placed = false;
    for _ in 0..60 {
        if avatar.step_digging(&mut world) {
            placed = true;
            break;
        }
    }
    assert!(placed);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), earth_before);
}

#[test]
fn test_holster_and_draw_preserve_other_hand_item_and_remember_grip_hand() {
    let world = BiomedCubeWorld::barren(16);
    let radio = HeldRelic::SuitRadio.code();
    let tool = HeldRelic::RigWrench.code();

    // Left-hand Multi-Tool with SuitRadio in right hand
    let mut left_avatar = handed_avatar(&world, HeldRelic::SuitRadio, HeldRelic::RigWrench, &[]);
    assert!(left_avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(left_avatar.snapshot_manifest().held_codes(), (radio, 0), "Holstering left tool must keep right hand");
    assert!(left_avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(left_avatar.snapshot_manifest().held_codes(), (radio, tool), "Redrawing must restore left hand");

    // Right-hand Multi-Tool with SuitRadio in left hand
    let mut right_avatar = handed_avatar(&world, HeldRelic::RigWrench, HeldRelic::SuitRadio, &[]);
    assert!(right_avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(right_avatar.snapshot_manifest().held_codes(), (0, radio), "Holstering right tool must keep left hand");
    assert!(right_avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(right_avatar.snapshot_manifest().held_codes(), (tool, radio), "Redrawing must restore right hand");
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
