use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, BlockMedium, MeshTarget, PlanetaryWorld, Quad, WorldEarthworks};
use crate::attire::{EvaAttire, HeldRelic, ToolNozzle};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger, KeyMotion};
use crate::holo_slate::{HoloSlateAvatar, SightCapture};
use super::{MultiToolAvatar, ToolMode, ToolStance};

struct HeightBandTarget {
    floor: Vec3,
    up: Vec3,
    min_h: f32,
    max_h: f32,
}

impl HeightBandTarget {
    const fn new(floor: Vec3, up: Vec3) -> Self {
        Self { floor, up, min_h: f32::INFINITY, max_h: f32::NEG_INFINITY }
    }

    const fn min_height(&self) -> f32 {
        self.min_h
    }

    const fn max_height(&self) -> f32 {
        self.max_h
    }
}

impl MeshTarget for HeightBandTarget {
    fn push_quad(&mut self, quad: Quad) {
        quad.transfer(|v0, v1, v2, v3, _, _| {
            for v in [v0, v1, v2, v3] {
                let h = (v - self.floor).dot(self.up);
                self.min_h = self.min_h.min(h);
                self.max_h = self.max_h.max(h);
            }
        });
    }
}

struct VertexCloudTarget {
    vertices: Vec<Vec3>,
}

impl VertexCloudTarget {
    fn new() -> Self {
        Self { vertices: Vec::new() }
    }

    fn max_delta(&self, other: &Self) -> f32 {
        assert_eq!(self.vertices.len(), other.vertices.len(), "Mesh vertex counts must match");
        self.vertices
            .iter()
            .zip(other.vertices.iter())
            .map(|(a, b)| (*a - *b).length())
            .fold(0.0_f32, f32::max)
    }
}

impl MeshTarget for VertexCloudTarget {
    fn push_quad(&mut self, quad: Quad) {
        quad.transfer(|v0, v1, v2, v3, _, _| {
            self.vertices.extend_from_slice(&[v0, v1, v2, v3]);
        });
    }
}

fn build_ready_avatar(world: &dyn PlanetaryWorld, items: &[(HeldRelic, u32)]) -> MultiToolAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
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
fn test_nozzle_spins_in_opposite_directions_for_excavate_and_construct_and_rotates_mesh() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = build_ready_avatar(&world, &[(HeldRelic::QuarriedStone, 2)]);
    avatar.mount_nozzle(ToolNozzle::CarbideBore);

    let mut before_mesh = VertexCloudTarget::new();
    avatar.emit_appearance(&mut before_mesh);
    let spin_start = avatar.nozzle_spin();

    // Excavating spins the nozzle attachment in the positive direction and moves nozzle vertices
    assert!(!avatar.use_right_hand(&mut world));
    for _ in 0..10 {
        let _ = avatar.step_digging(&mut world);
    }
    let spin_after_excavate = avatar.nozzle_spin();
    let excavate_delta = spin_after_excavate - spin_start;
    assert!(excavate_delta > 0.1, "Excavating must rotate nozzle in positive direction, got {excavate_delta}");

    let mut excavate_mesh = VertexCloudTarget::new();
    avatar.emit_appearance(&mut excavate_mesh);
    assert!(
        before_mesh.max_delta(&excavate_mesh) > 0.002,
        "Nozzle spin must visibly rotate the emitted 3D attachment mesh"
    );
    let _ = avatar.release_hand(&mut world);

    // Switch to Construct mode via Q: building spins the nozzle in the opposite (negative) direction
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Construct));
    let spin_before_build = avatar.nozzle_spin();
    assert!(!avatar.use_right_hand(&mut world));
    for _ in 0..10 {
        let _ = avatar.step_digging(&mut world);
    }
    let construct_delta = avatar.nozzle_spin() - spin_before_build;
    assert!(construct_delta < -0.1, "Constructing must rotate nozzle in opposite direction, got {construct_delta}");
    assert!(
        excavate_delta.signum() == -construct_delta.signum(),
        "Excavate ({excavate_delta}) and Construct ({construct_delta}) nozzle rotations must be opposite"
    );
}

#[test]
fn test_construct_hologram_grows_bottom_to_top_then_commits_real_block_at_full_height() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = build_ready_avatar(&world, &[(HeldRelic::QuarriedStone, 2)]);
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));

    let planned = avatar.planned_mount(&world).expect("Construct aim must resolve a PlannedMount");
    let (floor, up) = planned.floor_plane();
    let (u, v, z) = planned.cell_coordinates();

    // Begin construction: progress starts at 0.0 and real block is not yet placed
    assert!(!avatar.use_right_hand(&mut world));
    assert_eq!(avatar.build_progress(), Some(0.0));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::QuarriedStone.code()), 2);

    // Advance partway (~25%): holo stays anchored at floor and reaches ~25% of 0.5 m block height
    for _ in 0..12 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        assert!(!avatar.step_digging(&mut world));
    }
    let mut quarter_band = HeightBandTarget::new(floor, up);
    avatar.emit_placement_preview(&world, &mut quarter_band);

    // Advance further (~75%): holo top must rise significantly higher while bottom stays anchored at floor
    for _ in 0..24 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        assert!(!avatar.step_digging(&mut world));
    }
    let mut three_quarter_band = HeightBandTarget::new(floor, up);
    avatar.emit_placement_preview(&world, &mut three_quarter_band);

    assert!(quarter_band.min_height().abs() < 0.02, "Holo bottom must stay anchored at floor");
    assert!(three_quarter_band.min_height().abs() < 0.02, "Holo bottom must stay anchored at floor");
    assert!(
        quarter_band.max_height() > 0.08 && quarter_band.max_height() < 0.20,
        "At ~25% build progress, holo top should be ~0.125 m, got {}",
        quarter_band.max_height()
    );
    assert!(
        three_quarter_band.max_height() > quarter_band.max_height() + 0.15
            && three_quarter_band.max_height() < 0.45,
        "Holo must grow monotonically from bottom to top, got {} -> {}",
        quarter_band.max_height(),
        three_quarter_band.max_height()
    );

    // Advance to full height: real QuarriedStone block commits into the world and replaces the rising holo
    let mut committed = false;
    for _ in 0..24 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        if avatar.step_digging(&mut world) {
            committed = true;
            break;
        }
    }
    assert!(committed, "Reaching full holo height must commit the real block into the world");
    assert!(avatar.build_progress().is_none(), "Completed build must clear the active rising holo stream");
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::QuarriedStone.code()), 1);

    let (eye, fwd, _, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert_eq!(
        world.aimed_surface_medium(eye, fwd),
        Some(BlockMedium::QuarriedStone),
        "Real QuarriedStone block must now stand in place of the completed hologram"
    );
    let next_marker = avatar.planned_mount(&world).expect("Aiming atop placed block must resolve next cell");
    let (nu, nv, nz) = next_marker.cell_coordinates();
    assert!((nu, nv) == (u, v) && nz > z || (nu, nv) != (u, v));
}

#[test]
fn test_releasing_before_full_height_cancels_build_without_placing_block() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = build_ready_avatar(&world, &[(HeldRelic::QuarriedStone, 2)]);
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));

    assert!(!avatar.use_right_hand(&mut world));
    for _ in 0..15 {
        assert!(!avatar.step_digging(&mut world));
    }
    assert!(avatar.build_progress().is_some());

    let spin_before_release = avatar.nozzle_spin();
    let _ = avatar.release_hand(&mut world);
    assert!(avatar.build_progress().is_none(), "Releasing mouse must cancel in-progress holo build");
    for _ in 0..10 {
        assert!(!avatar.step_digging(&mut world));
    }
    assert_eq!(avatar.nozzle_spin(), spin_before_release, "Released Multi-Tool nozzle must stop spinning");
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::QuarriedStone.code()),
        2,
        "Cancelled build must not deduct any block from satchel"
    );
}

#[test]
fn test_construct_mode_projects_3d_holoblock_and_materializes_on_hold() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = build_ready_avatar(&world, &[(HeldRelic::ExcavatedEarth, 3)]);

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Construct));
    assert!(avatar.planned_mount(&world).is_some(), "Construct mode must resolve a 3D PlannedMount");

    let mut preview_cloud = VertexCloudTarget::new();
    avatar.emit_placement_preview(&world, &mut preview_cloud);
    assert!(preview_cloud.vertices.len() > 80, "Construct mode must emit full 3D holoblock preview");

    assert!(!avatar.use_right_hand(&mut world));
    let mut placed = false;
    for _ in 0..60 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        if avatar.step_digging(&mut world) {
            placed = true;
            break;
        }
    }
    assert!(placed, "Holding Multi-Tool in Construct mode must place the block once holo completes");
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), 2);
}

#[test]
fn test_construct_hologram_reveals_layer_by_layer_without_gaps_or_squashing() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = build_ready_avatar(&world, &[(HeldRelic::ExcavatedEarth, 2)]);
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    let (floor, up) = avatar.planned_mount(&world).expect("PlannedMount").floor_plane();

    // Begin construction at 0% height: no geometry is revealed yet
    assert!(!avatar.use_right_hand(&mut world));
    let mut start_cloud = VertexCloudTarget::new();
    avatar.emit_placement_preview(&world, &mut start_cloud);
    assert!(
        start_cloud.vertices.is_empty(),
        "Build must begin at 0% height with zero revealed geometry, got {} vertices",
        start_cloud.vertices.len()
    );

    // Advance to 50% progress (4 of 8 layers = 0.25 m): continuous vertical reveal from 0.0 to 0.25 m
    for _ in 0..24 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        assert!(!avatar.step_digging(&mut world));
    }
    let mut half_band = HeightBandTarget::new(floor, up);
    avatar.emit_placement_preview(&world, &mut half_band);
    assert!(half_band.min_height().abs() < 0.02, "Revealed holo must remain anchored at floor");
    assert!(
        (half_band.max_height() - 0.25).abs() < 0.02,
        "At 50% progress (4/8 layers), revealed holo cutoff must be 0.25 m, got {:.4} m",
        half_band.max_height()
    );

    // Advance one more layer (5 of 8 layers = 0.3125 m)
    for _ in 0..6 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        assert!(!avatar.step_digging(&mut world));
    }
    let mut next_band = HeightBandTarget::new(floor, up);
    avatar.emit_placement_preview(&world, &mut next_band);
    assert!(
        (next_band.max_height() - 0.3125).abs() < 0.02,
        "Next layer must step cutoff up by one 0.0625 m layer to 0.3125 m, got {:.4} m",
        next_band.max_height()
    );
}
