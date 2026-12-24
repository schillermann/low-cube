use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{
    AttitudeGuidance, BlockMedium, BlockMold, McrnDartBlueprint, MeshTarget, MoldArchetype,
    PilotOrder, Quad, WedgeHeading,
};
use super::super::cell::GridCell;
use super::kinematics::StrutKinematics;
use super::{
    ClevisYoke, GearFold, LandingLegMesh, StrutAssembly, StrutHousing, StrutMount, TrussBraces,
    LANDING_LEG_DROP,
};

struct QuadBounds {
    min_y: f32,
    max_radial: f32,
    count: usize,
}

impl QuadBounds {
    const fn empty() -> Self {
        Self { min_y: f32::INFINITY, max_radial: 0.0, count: 0 }
    }
}

impl MeshTarget for QuadBounds {
    fn push_quad(&mut self, quad: Quad) {
        self.count += 1;
        quad.transfer(|v0, v1, v2, v3, _, _| {
            for v in [v0, v1, v2, v3] {
                self.min_y = self.min_y.min(v.y);
                let r = (v.x * v.x + v.z * v.z).sqrt();
                self.max_radial = self.max_radial.max(r);
            }
        });
    }
}

#[test]
fn diagonal_strut_mount_points_outward_at_45_degrees() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    for heading in [WedgeHeading::North, WedgeHeading::West, WedgeHeading::South, WedgeHeading::East] {
        let mount = StrutMount::from_mold(MoldArchetype::VerticalChamfer, heading);
        assert!(mount.diagonal());
        let (du, dv) = mount.planar_axis();
        let actual = Vec3::new(du, 0.0, dv);
        let expected = BlockMold::corner_for(heading).outward_diagonal(&frame);
        assert!((actual - expected).length() < 1e-5, "Heading {heading:?} mismatch: {actual:?} vs {expected:?}");
    }
}

#[test]
fn landing_leg_mold_cycles_between_cardinal_and_45_deg_diagonal() {
    let cardinal = BlockMold::cube().in_medium(BlockMedium::LandingLeg);
    let diagonal = cardinal.next_form();
    let back = diagonal.next_form();
    assert_eq!(cardinal.chronicle_bytes()[0], MoldArchetype::FullCube.code());
    assert_eq!(diagonal.chronicle_bytes()[0], MoldArchetype::VerticalChamfer.code());
    assert_eq!(back.chronicle_bytes()[0], MoldArchetype::FullCube.code());
    assert_eq!(cardinal.prev_form().chronicle_bytes()[0], MoldArchetype::VerticalChamfer.code());
}

#[test]
fn gear_fold_round_trips_smoothly_without_corrupting_pilot_order() {
    let order = PilotOrder::from_channels(
        Vec3::new(1.0, 0.5, -1.0),
        Vec3::new(1.0, -1.0, 1.0),
        Vec3::ZERO,
        AttitudeGuidance::Engaged,
    );
    let (spin, base_turn) = order.pose_motion();
    let base_code = (base_turn - 4.0).round().max(0.0) as u32;
    for step in 0..=GearFold::STEPS {
        let progress = (step as f32) / (GearFold::STEPS as f32);
        let packed_step = GearFold::new(progress).pack_step();
        assert_eq!(packed_step, step);
        let turn = 4.0 + ((base_code | (packed_step << 21)) as f32);
        let decoded_fold = GearFold::from_steer_channel(turn);
        assert!((decoded_fold.eased() - GearFold::new(progress).eased()).abs() < 1e-5);
        let decoded_order = PilotOrder::from_pose_motion(spin, turn);
        assert_eq!(decoded_order.pose_motion(), (spin, base_turn));
    }
}

#[test]
fn landing_leg_decorators_retract_footpad_upward_and_inward_as_fold_increases() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::at_planar(0.0, 0.0);
    let mount = StrutMount::from_mold(MoldArchetype::VerticalChamfer, WedgeHeading::South);

    let mut deployed = QuadBounds::empty();
    LandingLegMesh::with_fold(mount, GearFold::deployed()).emit(cell, 0.0, &frame, &mut deployed);

    let mut mid_fold = QuadBounds::empty();
    LandingLegMesh::with_fold(mount, GearFold::new(0.5)).emit(cell, 0.0, &frame, &mut mid_fold);

    let mut stowed = QuadBounds::empty();
    LandingLegMesh::with_fold(mount, GearFold::stowed()).emit(cell, 0.0, &frame, &mut stowed);

    assert!((deployed.min_y + LANDING_LEG_DROP).abs() < 1e-3);
    assert!(mid_fold.min_y > deployed.min_y + 0.25 && mid_fold.min_y < stowed.min_y - 0.25);
    assert!(stowed.min_y >= -1e-3);
    assert!(deployed.max_radial > mid_fold.max_radial && mid_fold.max_radial > stowed.max_radial);
    assert!(deployed.count > stowed.count, "Stowed gear must tuck truss braces flush");
}

#[test]
fn mcrn_dart_mounts_four_symmetric_45_deg_diagonal_landing_legs_on_corners() {
    let dart = McrnDartBlueprint::new().craft();
    let legs: Vec<_> = dart
        .parts()
        .iter()
        .filter(|p| BlockMedium::from_code(p.canonical_key().3[2]) == BlockMedium::LandingLeg)
        .collect();
    assert_eq!(legs.len(), 4);
    for leg in legs {
        let (ox, oy, _, stamp) = leg.canonical_key();
        assert_eq!(ox.abs(), 2, "MCRN Dart landing leg must mount on outer corner X (r = 2)");
        assert_eq!(oy.abs(), 2, "MCRN Dart landing leg must mount on outer corner Y (r = 2)");
        assert_eq!(
            MoldArchetype::from_code(stamp[0]),
            MoldArchetype::VerticalChamfer,
            "MCRN Dart landing legs must use 45° VerticalChamfer mounts"
        );
    }
}

struct HousingBounds {
    min: Vec3,
    max: Vec3,
}

impl HousingBounds {
    const fn empty() -> Self {
        Self { min: Vec3::splat(f32::INFINITY), max: Vec3::splat(f32::NEG_INFINITY) }
    }

    fn encloses(&self, point: Vec3, margin: f32) -> bool {
        point.x >= self.min.x + margin
            && point.x <= self.max.x - margin
            && point.y >= self.min.y + margin
            && point.y <= self.max.y - margin
            && point.z >= self.min.z + margin
            && point.z <= self.max.z - margin
    }
}

impl MeshTarget for HousingBounds {
    fn push_quad(&mut self, quad: Quad) {
        quad.transfer(|v0, v1, v2, v3, _, _| {
            for v in [v0, v1, v2, v3] {
                self.min = self.min.min(v);
                self.max = self.max.max(v);
            }
        });
    }
}

struct BraceCrown {
    upper_vertices: Vec<Vec3>,
}

impl BraceCrown {
    const fn empty() -> Self {
        Self { upper_vertices: Vec::new() }
    }

    fn all_enclosed_by(&self, bounds: &HousingBounds, margin: f32) -> bool {
        !self.upper_vertices.is_empty()
            && self.upper_vertices.iter().all(|&pt| bounds.encloses(pt, margin))
    }
}

impl MeshTarget for BraceCrown {
    fn push_quad(&mut self, quad: Quad) {
        quad.transfer(|v0, v1, _, _, _, _| {
            self.upper_vertices.push(v0);
            self.upper_vertices.push(v1);
        });
    }
}

#[test]
fn truss_braces_upper_crown_embeds_inside_clevis_yoke_and_strut_housing() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::at_planar(0.0, 0.0);
    for mount in [
        StrutMount::from_mold(MoldArchetype::VerticalChamfer, WedgeHeading::South),
        StrutMount::from_mold(MoldArchetype::FullCube, WedgeHeading::East),
    ] {
        let mut housing = HousingBounds::empty();
        StrutHousing::new(mount).emit_gear(cell, 0.0, &frame, &mut housing);
        ClevisYoke::new(mount).emit_gear(cell, 0.0, &frame, &mut housing);

        let mut crown = BraceCrown::empty();
        let kinematics = StrutKinematics::new(mount, GearFold::deployed());
        TrussBraces::new(kinematics).emit_gear(cell, 0.0, &frame, &mut crown);

        assert!(
            crown.all_enclosed_by(&housing, 0.005),
            "Every upper TrussBraces vertex must embed inside StrutHousing and ClevisYoke for {mount:?}"
        );
    }
}

struct FinishProbe {
    painted_red: usize,
    bare_steel: usize,
}

impl FinishProbe {
    const fn empty() -> Self {
        Self { painted_red: 0, bare_steel: 0 }
    }
}

impl MeshTarget for FinishProbe {
    fn push_quad(&mut self, quad: Quad) {
        quad.transfer(|_, _, _, _, _, col| {
            if col.x > 0.30 && col.z < 0.15 {
                self.painted_red += 1;
            }
            if (col - super::STEEL_ROD).length() < 1e-4 {
                self.bare_steel += 1;
            }
        });
    }
}

#[test]
fn hydraulic_struts_keep_lower_steel_piston_unpainted_and_retract_into_upper_barrel() {
    use crate::{CoatedMeshTarget, SurfaceCoat};
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::at_planar(0.0, 0.0);
    let mount = StrutMount::from_mold(MoldArchetype::VerticalChamfer, WedgeHeading::South);

    let mut deployed = FinishProbe::empty();
    LandingLegMesh::with_fold(mount, GearFold::deployed())
        .emit(cell, 0.0, &frame, &mut CoatedMeshTarget::new(&mut deployed, SurfaceCoat::SignalRed));
    assert!(deployed.painted_red > 10, "Upper hydraulic barrels & housing must accept SignalRed coat");
    assert_eq!(deployed.bare_steel, 12, "Main + 2 twin lower pistons (3 × 4 quads) must remain bare steel under SignalRed coat");

    let mut stowed = FinishProbe::empty();
    LandingLegMesh::with_fold(mount, GearFold::stowed())
        .emit(cell, 0.0, &frame, &mut CoatedMeshTarget::new(&mut stowed, SurfaceCoat::SignalRed));
    assert_eq!(stowed.bare_steel, 0, "Stowed gear must retract all lower steel pistons inside upper barrels");
}

#[test]
fn parked_gear_channel_round_trips_without_activating_rcs_or_sealing_hatches() {
    assert_eq!(GearFold::deployed().parked_steer_channel(), 0.0);
    for step in 0..=GearFold::STEPS {
        let fold = GearFold::new((step as f32) / (GearFold::STEPS as f32));
        let parked = fold.parked_steer_channel();
        assert!(parked < 3.5, "Parked gear steer channel must stay below in-flight hatch-seal threshold");
        let restored = GearFold::from_steer_channel(parked);
        assert!((restored.eased() - fold.eased()).abs() < 1e-5);
        let order = PilotOrder::from_pose_motion(0.0, parked);
        assert!(!order.active_burn(), "Parked gear channel must produce zero RCS thrust demand");
    }
    assert!(GearFold::from_steer_channel(GearFold::stowed().parked_steer_channel()).stowed_flush());
}
