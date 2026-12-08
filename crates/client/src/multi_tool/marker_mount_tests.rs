use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, BlockMedium, PlanetaryWorld, WorldEarthworks};
use crate::attire::{EvaAttire, HeldRelic, ToolNozzle};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger};
use crate::holo_slate::{HoloSlateAvatar, SightCapture};
use super::marker_mount::{
    BlueprintFirstMount, MarkerMount, PlannedBlockMount, SatchelDeductedMount,
};
use super::{MultiToolAvatar, ToolMode, ToolStance};

fn construct_avatar(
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
    let mut tooled = MultiToolAvatar::wrapping(Box::new(slated), bindings);
    assert!(tooled.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert_eq!(tooled.stance(), ToolStance::Equipped(ToolMode::Construct));
    tooled
}

#[test]
fn test_construct_mode_places_exact_marker_medium_and_cell_instead_of_satchel_fallback() {
    let mut world = BiomedCubeWorld::barren(16);
    // QuarriedStone precedes ExcavatedEarth in tray order, while left hand holds ExcavatedEarth
    let mut avatar = construct_avatar(
        &world,
        HeldRelic::RigWrench,
        HeldRelic::ExcavatedEarth,
        &[(HeldRelic::QuarriedStone, 3), (HeldRelic::ExcavatedEarth, 2)],
    );
    let marker = avatar
        .planned_mount(&world)
        .expect("Construct mode with off-hand block must display a 3D marker");
    let marker_medium = marker.transfer_mold(|m| m.medium());
    assert_eq!(
        marker_medium,
        BlockMedium::TurfEarth,
        "Visible 3D marker must preview the off-hand block medium"
    );
    let (u, v, z) = marker.cell_coordinates();
    let earth_before = avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code());
    let stone_before = avatar.snapshot_manifest().count_of(HeldRelic::QuarriedStone.code());

    assert!(!avatar.use_right_hand(&mut world), "Pressing Multi-Tool must begin bottom-to-top holo materialization");
    let mut placed = false;
    for _ in 0..60 {
        if avatar.step_digging(&mut world) {
            placed = true;
            break;
        }
    }
    assert!(placed, "Completing holo materialization must commit the visible marker");
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()),
        earth_before - 1,
        "Must deduct the marker's ExcavatedEarth medium"
    );
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::QuarriedStone.code()),
        stone_before,
        "Must not deduct an unrelated satchel block instead of the marker"
    );
    let next_marker = avatar
        .planned_mount(&world)
        .expect("Stacking atop the newly mounted block must produce a higher marker");
    let (nu, nv, nz) = next_marker.cell_coordinates();
    assert!(
        (nu, nv) == (u, v) && nz > z || (nu, nv) != (u, v),
        "Marker cell ({u}, {v}, {z}) must now be occupied after mounting"
    );
}

#[test]
fn test_construct_mode_refuses_placement_when_no_marker_is_visible() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = construct_avatar(
        &world,
        HeldRelic::RigWrench,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::ExcavatedEarth, 3)],
    );
    // Aim straight up into open sky so no 3D marker can resolve
    avatar.rotate_view(0.0, -1600.0);
    assert!(avatar.planned_mount(&world).is_none(), "Aiming at sky must yield no marker");

    assert!(!avatar.use_right_hand(&mut world), "No block may be placed without an active marker");
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()),
        3,
        "Refused placement must leave satchel counts untouched"
    );
}

#[test]
fn test_marker_mount_decorator_chain_preserves_nozzle() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = construct_avatar(
        &world,
        HeldRelic::RigWrench,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::QuarriedStone, 2)],
    );
    avatar.mount_nozzle(ToolNozzle::PlasmaCutter);

    let marker = avatar.planned_mount(&world).expect("Ground aim must resolve a PlannedMount");
    let medium = marker.transfer_mold(|m| m.medium());
    assert_eq!(medium, BlockMedium::QuarriedStone);
    let (u, v, z) = marker.cell_coordinates();
    let chain = BlueprintFirstMount::new(SatchelDeductedMount::new(
        PlannedBlockMount::new(marker),
        medium,
    ));
    assert!(chain.commit(&mut avatar, &mut world));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::QuarriedStone.code()), 1);
    assert_eq!(
        avatar.mounted_nozzle(),
        ToolNozzle::PlasmaCutter,
        "SatchelDeductedMount must preserve the mounted Multi-Tool nozzle"
    );
    let (eye, fwd, _, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert_eq!(
        world.aimed_surface_medium(eye, fwd),
        Some(BlockMedium::QuarriedStone),
        "Mounted block must occupy the exact PlannedMount marker site"
    );
    let next = avatar.planned_mount(&world).expect("Stacking above mounted block must yield a higher marker");
    let (nu, nv, nz) = next.cell_coordinates();
    assert!(
        (nu, nv) == (u, v) && nz > z || (nu, nv) != (u, v),
        "Marker elevation must advance past ({u}, {v}, {z}) after mounting"
    );
}

#[test]
fn test_building_multiple_dirt_blocks_keeps_dirt_selected_instead_of_jumping_to_car_wheel() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = construct_avatar(
        &world,
        HeldRelic::RigWrench,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::CarWheel, 4)],
    );
    // Switch to Excavate and dig two dirt blocks so ExcavatedEarth becomes the active satchel selection
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    for _ in 0..2 {
        assert!(!avatar.use_right_hand(&mut world));
        for _ in 0..144 {
            let _ = avatar.step_digging(&mut world);
        }
        let _ = avatar.release_hand(&mut world);
    }
    let earth_start = avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code());
    assert!(earth_start >= 2, "Expected at least 2 excavated dirt blocks, got {earth_start}");

    // Switch back to Construct and place 2 dirt blocks consecutively
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    for placed_idx in 0..2 {
        let marker = avatar
            .planned_mount(&world)
            .expect("Construct mode must resolve a PlannedMount for consecutive dirt placement");
        assert_eq!(
            marker.transfer_mold(|m| m.medium()),
            BlockMedium::TurfEarth,
            "Dirt block #{} must stay selected instead of switching to CarWheel",
            placed_idx + 1
        );
        assert_eq!(
            avatar.selected_satchel_block().map(|(r, _)| r),
            Some(HeldRelic::ExcavatedEarth),
            "Multi-Tool top hologram selection must remain ExcavatedEarth"
        );
        assert!(!avatar.use_right_hand(&mut world));
        let mut committed = false;
        for _ in 0..60 {
            if avatar.step_digging(&mut world) {
                committed = true;
                break;
            }
        }
        let _ = avatar.release_hand(&mut world);
        assert!(committed, "Consecutive dirt block #{} must materialize", placed_idx + 1);
    }
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()),
        earth_start - 2,
        "Both consecutive builds must deduct ExcavatedEarth"
    );
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::CarWheel.code()),
        4,
        "CarWheel stack must remain untouched while building consecutive dirt blocks"
    );
}
