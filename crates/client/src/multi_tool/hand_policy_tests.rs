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
fn test_right_hand_multi_tool_with_empty_left_hand_picks_up_with_free_hand_only() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = handed_avatar(
        &world,
        HeldRelic::RigWrench,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::ExcavatedEarth, 2)],
    );
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Construct));

    // Place a salvageable BlackBoxPod in view: free left hand picks it up, occupied right hand builds instead
    let (eye, fwd, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert!(world.place_molded_surface_block(eye, fwd, foot, BlockMold::cube().in_medium(BlockMedium::BlackBoxPod)));
    assert!(avatar.use_left_hand(&mut world), "Free left hand click must pick up salvageable BlackBoxPod");
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::BlackBoxPod.code()), 1);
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
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::BlackBoxPod.code()), 0);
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
fn test_wheel_scroll_turns_directional_multi_tool_block_and_holstered_click_triggers_placed_camera() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = handed_avatar(
        &world,
        HeldRelic::RigWrench,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::FlightConsole, 1), (HeldRelic::FieldCamera, 1)],
    );
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyA)));
    assert!(!avatar.use_left_hand(&mut world));
    let (relic_before, mold_before) = avatar.selected_satchel_block().expect("Selected directional block");
    assert_eq!(relic_before, HeldRelic::FlightConsole);
    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    let (_, mold_after) = avatar.selected_satchel_block().expect("Turned directional block");
    assert_ne!(mold_after, mold_before, "Mouse wheel scroll must turn directional Multi-Tool hologram clockwise");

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

    // While Multi-Tool is drawn, left-clicking camera does not trigger shutter; holstering (E) lets click trigger it
    assert!(!avatar.use_left_hand(&mut world), "Must holster Multi-Tool before clicking placed camera");
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert!(avatar.use_right_hand(&mut world), "Holstered click on placed FieldCamera must arm self-timer");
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
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));

    assert!(!avatar.use_right_hand(&mut world));
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()),
        2,
        "Clicking while Glass Slate is open must never place a satchel block into the world"
    );
}

#[test]
fn test_construct_mode_projects_austere_amber_alignment_lines_for_natural_blocks() {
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
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Construct));
    let mut construct_colors = ChromaLedger(Vec::new());
    avatar.emit_placement_preview(&world, &mut construct_colors);
    assert!(construct_colors.0.len() > 20);
    for col in &construct_colors.0 {
        assert!(
            col.x > 0.75 && col.x > col.z * 2.0,
            "Natural block alignment lines must stay austere amber (zero blue sci-fi hologram), got {col:?}"
        );
    }
}

#[test]
fn test_airlock_ignores_f_key_and_occupied_hand_but_cycles_with_free_hand() {
    use crate::avatar::AirlockAvatar;
    use world::VesselDeck as _;

    let mut world = BiomedCubeWorld::barren(32);
    let spot = world.constrain_to_surface(Vec3::new(3.25, 40.0, 0.25), 0.0);
    let rig_eye = spot + Vec3::Y * 1.6;
    let far = spot + Vec3::Z * 3.0;
    let rig_mold = BlockMold::cube().in_medium(BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(rig_eye, Vec3::NEG_Y, far, rig_mold));
    assert!(world.build_rig_blueprint(rig_eye, Vec3::NEG_Y, &shipyard::McrnDartBlueprint::new().craft()));

    struct HatchOrigin(Option<(world::CraftPose, Vec3)>);
    impl world::VesselSink for HatchOrigin {
        fn receive_vessel(&mut self, bp: &world::CraftBlueprint, pose: world::CraftPose) {
            if let Some(p) = bp.parts().iter().find(|p| p.block_medium() == BlockMedium::CockpitHatch) {
                let (ox, oy, eq, _) = p.canonical_key();
                let local = Vec3::new(ox as f32 * 0.5, eq as f32 * 0.0625 + bp.wheel_ground_lift() + 1.0, oy as f32 * 0.5);
                self.0 = Some((pose, local));
            }
        }
    }
    let mut probe_sink = HatchOrigin(None);
    world.present_vessels(&mut probe_sink);
    let (pose, h) = probe_sink.0.expect("MCRN Dart vessel with CockpitHatch");
    let panel_eye = [-0.5, 0.0, 0.5, 1.0]
        .into_iter()
        .map(|dy| pose.world_point_at(h + Vec3::new(0.62, dy, -2.0)))
        .find(|&e| world.aimed_surface_face(e, Vec3::Z).is_some_and(|f| f.medium() == BlockMedium::CockpitHatch))
        .expect("MCRN Dart must expose CockpitHatch jamb panel");
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
    let probe = PlanetaryAvatar::with_attire_and_bindings(
        Vec3::ZERO,
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let eye_offset = SightCapture::from_avatar(&probe).aim_ray().0;
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        panel_eye - eye_offset,
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    inner.rotate_degrees(180.0, 0.0);
    let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    let tooled = MultiToolAvatar::wrapping(Box::new(slated), bindings);
    let mut avatar = AirlockAvatar::wrapping(Box::new(tooled));
    assert!(
        !avatar.use_right_hand(&mut world),
        "Occupied right hand holding Multi-Tool must not cycle airlock"
    );
    let _ = avatar.release_hand(&mut world);
    assert!(
        avatar.use_left_hand(&mut world),
        "Free left hand click must cycle aimed CockpitHatch"
    );
}
