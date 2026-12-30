use glam::Vec3;
use crate::{MeshTarget, Quad};
use crate::block::GridCell;
use crate::frame::SurfaceFrame;
use super::RigGeometry;

struct RigSink(Vec<Quad>);
impl MeshTarget for RigSink {
    fn push_quad(&mut self, quad: Quad) {
        self.0.push(quad);
    }
}

#[test]
fn lattice_crane_docks_flush_without_claw_overhang_and_emits_beacons() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let mut sink = RigSink(Vec::new());
    RigGeometry::new(0.0, 1.5, 3, 0).emit(GridCell::new(0, 0), &frame, &mut sink);
    assert!(sink.0.len() >= 200, "Lattice truss mast & boom must emit detailed open-frame quads");
    let (mut min_u, mut max_u, mut max_tip_v_offset, mut glowing) = (f32::MAX, f32::MIN, 0.0_f32, 0usize);
    for q in &sink.0 {
        if q.radiate(|g| g > 0.5) {
            glowing += 1;
        }
        q.transfer(|v0, v1, v2, v3, _, _| {
            for pt in [v0, v1, v2, v3] {
                let (u, v) = frame.decompose(pt);
                min_u = min_u.min(u);
                max_u = max_u.max(u);
                if u > 1.35 && pt.y > 0.5 {
                    max_tip_v_offset = max_tip_v_offset.max((v - 0.25).abs());
                }
            }
        });
    }
    assert!((min_u - (0.25 - 1.25)).abs() < 1e-3, "5x5 plinth must span 2.5m centered on mast");
    assert!((max_u - 1.502).abs() < 0.01, "Docking shroud must mate flush at u = 1.5m without claw overhang, got {max_u}");
    assert!(
        (0.90..=0.98).contains(&max_tip_v_offset),
        "Full-door docking shroud must encompass the entire 1.50m door laterally, got half-width {max_tip_v_offset}"
    );
    assert!(glowing >= 20, "Mast beacon, amber status light, and cyan docking seal must glow");
}

#[test]
fn zero_reach_crane_omits_horizontal_boom() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let mut sink = RigSink(Vec::new());
    RigGeometry::new(0.0, 0.5, 0, 0).emit(GridCell::new(0, 0), &frame, &mut sink);
    let max_u = sink.0.iter().fold(f32::MIN, |acc, q| {
        q.transfer(|v0, v1, v2, v3, _, _| [v0, v1, v2, v3].into_iter().fold(acc, |m, p| m.max(frame.decompose(p).0)))
    });
    assert!(max_u <= 0.5 + 1e-4, "Zero-reach posture must remain inside mast plinth footprint");
}

#[test]
fn desk_joysticks_control_hoist_and_reach_and_respect_two_block_clearance() {
    use crate::{BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, MoldArchetype, PlanetaryWorld, VesselDeck, WorldEarthworks};

    let mut world = BiomedCubeWorld::barren(16);
    let spot = world.constrain_to_surface(Vec3::new(0.25, 16.0, 0.25), 0.0);
    let eye = spot + Vec3::Y * 1.62;
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot - Vec3::X * 2.0, rig_mold));
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot - Vec3::X * 2.0, BlockMold::cube().in_medium(BlockMedium::TitaniumHull)));

    let rig_arm = |w: &dyn PlanetaryWorld| {
        let mut snaps = Vec::new();
        w.collect_sector_snapshots(&mut snaps);
        snaps.iter().flat_map(|s| s.columns().rigs().iter()).next().unwrap().arm()
    };
    assert_eq!(rig_arm(&world).2, 3, "Initial mounted block must keep 2 empty blocks clearance from mast");

    // Operator stands inside the hollow crane tower looking +X (along the crane arm) toward the interior control desk.
    let op_eye = Vec3::new(0.25 - 0.35, spot.y + 1.26, 0.25);
    let hoist_dir = (Vec3::new(0.25 + 0.44, spot.y + 1.26, 0.25 + 0.22) - op_eye).normalize();
    let reach_dir = (Vec3::new(0.25 + 0.44, spot.y + 1.26, 0.25) - op_eye).normalize();
    let slew_dir = (Vec3::new(0.25 + 0.44, spot.y + 1.26, 0.25 - 0.22) - op_eye).normalize();

    assert!(world.adjust_rig(op_eye, hoist_dir, 1, false));
    assert_eq!(rig_arm(&world).1, 6, "Hoist joystick (+1) must raise crane by 1 block");
    assert!(world.step_surface(0.1), "Clicked joystick must animate its spring-return deflection");
    assert!(world.step_surface(0.5));
    assert!(world.adjust_rig(op_eye, hoist_dir, -1, false));
    assert_eq!(rig_arm(&world).1, 5, "Hoist joystick (-1) must lower crane by 1 block");

    assert!(world.adjust_rig(op_eye, reach_dir, 1, false));
    assert_eq!(rig_arm(&world).2, 4, "Reach joystick (+1) must extend crane arm + rocket outward");
    assert!(world.adjust_rig(op_eye, reach_dir, -1, false));
    assert_eq!(rig_arm(&world).2, 3, "Reach joystick (-1) must retract back to 2-block clearance");
    assert!(!world.adjust_rig(op_eye, reach_dir, -1, false), "Reach joystick must refuse retracting below 2-block mast clearance");

    // Right Emerald Slew joystick smoothly animates 90° rotation, locks console mid-slew, and snaps cleanly into 90°.
    struct PoseProbe(Option<crate::CraftPose>);
    impl crate::VesselSink for PoseProbe {
        fn receive_vessel(&mut self, _: &crate::CraftBlueprint, pose: crate::CraftPose) {
            self.0 = Some(pose);
        }
    }
    let craft_rel = |w: &dyn PlanetaryWorld| {
        let mut snaps = Vec::new();
        w.collect_sector_snapshots(&mut snaps);
        let r = snaps.iter().flat_map(|s| s.columns().rigs().iter()).next().unwrap();
        let c = r.craft_cells()[0];
        (r.arm().3, (c.0, c.1))
    };
    assert_eq!(craft_rel(&world), (0, (3, 0)));
    assert!(world.adjust_rig(op_eye, slew_dir, 1, false), "Slew (+1) must start smooth +90° animation");
    // Snapshot taken immediately at t = 0.0 (mid-slew) must already be 100% consistent (arm.turn == rocket cell)!
    assert_eq!(craft_rel(&world), (1, (0, 3)), "Committed snapshot must stay synchronized immediately on slew");
    // Mid-slew (0.6s of 1.2s = +45°): console is locked and rocket world position sits at +45° on the boom tip!
    assert!(world.step_surface(0.6), "Slewing crane must report active surface animation");
    assert!(!world.adjust_rig(op_eye, hoist_dir, 1, false), "Hoist joystick must stay locked during slew");
    assert!(!world.adjust_rig(op_eye, reach_dir, 1, false), "Reach joystick must stay locked during slew");
    assert!(!world.adjust_rig(op_eye, slew_dir, 1, false), "Slew joystick must stay locked until 90° snap finishes");
    let mut mid_pose = PoseProbe(None);
    world.present_vessels(&mut mid_pose);
    let pose = mid_pose.0.expect("Slewing rocket must present live CraftPose");
    let block_world = pose.model_matrix().transform_point3(Vec3::new(0.25, 2.75, 1.75));
    let rel = Vec3::new(block_world.x - 0.25, 0.0, block_world.z - 0.25);
    assert!(
        rel.x > 0.9 && rel.z > 0.9 && (rel.x - rel.z).abs() < 0.05,
        "Mid-slew rocket block must sit at +45° (+X/+Z) locked to the boom tip, got rel={rel:?}"
    );

    // Complete the 90° snap (another 0.7s -> t = 1.0): console unlocks and slewing back from the rotated interior console works cleanly!
    assert!(world.step_surface(0.7));
    assert_eq!(craft_rel(&world), (1, (0, 3)), "Completed Slew (+1) must remain locked at (0, 3)");
    let op_eye_90 = Vec3::new(0.25, spot.y + 1.26, 0.25 - 0.35);
    let slew_dir_90 = (Vec3::new(0.25 + 0.22, spot.y + 1.26, 0.25 + 0.44) - op_eye_90).normalize();
    assert!(world.adjust_rig(op_eye_90, slew_dir_90, -1, false), "Console must unlock after reaching 90°");
    assert!(world.step_surface(1.3));
    assert_eq!(craft_rel(&world), (0, (3, 0)), "Completed Slew (-1) must snap cleanly back to 0° (3, 0)");
}

#[test]
fn distant_and_occluded_rays_neither_highlight_terminal_nor_move_joysticks() {
    use crate::{BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, MoldArchetype, PlanetaryWorld, VesselDeck, WorldEarthworks};

    let mut world = BiomedCubeWorld::barren(16);
    let spot = world.constrain_to_surface(Vec3::new(0.25, 16.0, 0.25), 0.0);
    let eye = spot + Vec3::Y * 1.62;
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot - Vec3::X * 2.0, rig_mold));

    let stick_pos = Vec3::new(0.25 - 0.20, spot.y + 1.12, 0.25 - 0.855);

    // Beyond 2.6m arm reach (3.5m away): display highlight, aimed cue, and joystick control must all refuse!
    let far_eye = Vec3::new(0.25, spot.y + 1.12, 0.25 - 0.855 - 3.5);
    let far_dir = (stick_pos - far_eye).normalize();
    let mut terms = Vec::new();
    world.collect_crane_terminals(far_eye, far_dir, &mut terms);
    assert_eq!(terms.len(), 1);
    assert_eq!(terms[0].transfer(|_, _, r| r.transfer(|f, _| f)), crate::DeskFocus::Idle, "Display must stay idle beyond arm reach");
    assert_eq!(world.aimed_rig_control(far_eye, far_dir), None);
    assert!(!world.adjust_rig(far_eye, far_dir, 1, false));

    // Place a solid stone wall between a close operator (1.8m away) and the desk: occlusion must block both!
    let wall_eye = Vec3::new(0.25, spot.y + 1.62, 0.25 - 1.50);
    let wall_block = BlockMold::cube().in_medium(BlockMedium::TitaniumHull);
    assert!(world.place_molded_surface_block(wall_eye, Vec3::NEG_Y, spot + Vec3::X * 2.0, wall_block));
    assert!(world.place_molded_surface_block(wall_eye, Vec3::NEG_Y, spot + Vec3::X * 2.0, wall_block));
    assert!(world.place_molded_surface_block(wall_eye, Vec3::NEG_Y, spot + Vec3::X * 2.0, wall_block));

    let behind_eye = Vec3::new(0.25, spot.y + 1.12, 0.25 - 2.30);
    let behind_dir = (stick_pos - behind_eye).normalize();
    terms.clear();
    world.collect_crane_terminals(behind_eye, behind_dir, &mut terms);
    assert_eq!(terms[0].transfer(|_, _, r| r.transfer(|f, _| f)), crate::DeskFocus::Idle, "Occluding wall must suppress display highlight");
    assert_eq!(world.aimed_rig_control(behind_eye, behind_dir), None);
    assert!(!world.adjust_rig(behind_eye, behind_dir, 1, false));
}

#[test]
fn boom_floodlights_aim_at_rocket_and_sweep_with_slew() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::new(0, 0);
    let beams_0 = RigGeometry::new(0.0, 1.5, 4, 0).floodlight_beams(cell, &frame);
    let beams_90 = RigGeometry::new(0.0, 1.5, 4, 1).floodlight_beams(cell, &frame);

    let (u0_o, u0_d, u0_opt) = beams_0[0].transfer(|o, d, _, opt| (o, d, opt));
    let (l0_o, l0_d, l0_opt) = beams_0[1].transfer(|o, d, _, opt| (o, d, opt));
    assert!(u0_d.x > 0.85 && u0_d.y < 0.0, "Upper gantry floodlight must aim forward and slightly downward");
    assert!(l0_d.x > 0.70 && l0_d.y > 0.0, "Lower engine-bay uplight must aim forward and upward");
    assert!(u0_o.y > l0_o.y + 0.8, "Upper and lower crane floodlights must separate vertically");
    u0_opt.transfer(|cos_outer, radius, intensity| {
        assert!(cos_outer > 0.4 && radius >= 12.0 && intensity > 1.0);
    });
    l0_opt.transfer(|cos_outer, radius, intensity| {
        assert!(cos_outer > 0.4 && radius >= 10.0 && intensity > 0.8);
    });

    let (_, u90_d) = beams_90[0].transfer(|o, d, _, _| (o, d));
    assert!(u90_d.z > 0.85 && u90_d.x.abs() < 0.1, "Floodlight beams must rotate 90 degrees with crane slew");
}

#[test]
fn crane_tower_and_boom_are_open_on_all_sides_with_diagonal_struts() {
    struct OpenSideAudit([usize; 5]);
    impl MeshTarget for OpenSideAudit {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|v0, v1, v2, v3, n, _| {
                let (mut min_f, mut max_f) = (f32::MAX, f32::MIN);
                let (mut min_l, mut max_l) = (f32::MAX, f32::MIN);
                let (mut min_z, mut max_z) = (f32::MAX, f32::MIN);
                for pt in [v0, v1, v2, v3] {
                    min_f = min_f.min(pt.x - 0.25);
                    max_f = max_f.max(pt.x - 0.25);
                    min_l = min_l.min(pt.z - 0.25);
                    max_l = max_l.max(pt.z - 0.25);
                    min_z = min_z.min(pt.y);
                    max_z = max_z.max(pt.y);
                }
                let (df, dl, dz) = (max_f - min_f, max_l - min_l, max_z - min_z);
                let (cf, cl) = ((min_f + max_f) * 0.5, (min_l + max_l) * 0.5);
                let area = 0.5 * ((v1 - v0).cross(v2 - v0).length() + (v2 - v0).cross(v3 - v0).length());
                if n.y.abs() < 0.05 && dz > 0.30 && area > 0.25 {
                    let side_slab = cf.abs() < 0.96 && cl.abs() > 0.80 && df > 0.30;
                    let end_slab = cl.abs() < 0.96 && cf.abs() > 0.80 && cf.abs() < 0.96 && dl > 0.30;
                    let boom_slab = cf > 0.96 && cf < 2.15 && cl.abs() > 0.76 && df > 0.30;
                    assert!(!side_slab && !end_slab && !boom_slab, "Solid wall panel at ({cf:.2}, {cl:.2})");
                }
                if n.y.abs() > 0.10 && n.y.abs() < 0.95 && dz > 0.20 {
                    let slot = if cf < -0.80 && cl.abs() < 0.90 {
                        Some(0)
                    } else if cf > 0.80 && cf < 0.96 && cl.abs() < 0.90 {
                        Some(1)
                    } else if cf.abs() < 0.90 && cl > 0.80 {
                        Some(2)
                    } else if cf.abs() < 0.90 && cl < -0.80 {
                        Some(3)
                    } else if cf > 0.96 && cl.abs() > 0.76 {
                        Some(4)
                    } else {
                        None
                    };
                    if let Some(idx) = slot {
                        self.0[idx] += 1;
                    }
                }
            });
        }
    }

    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let mut audit = OpenSideAudit([0; 5]);
    RigGeometry::new(0.0, 2.5, 5, 0).emit(GridCell::new(0, 0), &frame, &mut audit);
    for (idx, min_quads) in [8, 8, 12, 12, 16].into_iter().enumerate() {
        assert!(audit.0[idx] >= min_quads, "Crane face #{idx} must emit diagonal struts, got {}", audit.0[idx]);
    }
}

#[test]
fn crane_pedestal_separates_stationary_base_plate_slew_axis_and_rotating_floor() {
    use super::RigMotion;

    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::new(0, 0);
    let measure = |angle: f32| {
        let mut sink = RigSink(Vec::new());
        let motion = RigMotion::new(angle, false, [0.0; 3]);
        RigGeometry::with_motion(0.0, 2.0, 4, motion).emit(cell, &frame, &mut sink);
        let (mut base_u, mut axis_r, mut deck_u) = (0.0_f32, 0.0_f32, 0.0_f32);
        for q in &sink.0 {
            q.transfer(|v0, v1, v2, v3, _, _| {
                let (mut y_lo, mut y_hi) = (f32::MAX, f32::MIN);
                let (mut max_du, mut max_r) = (0.0_f32, 0.0_f32);
                for pt in [v0, v1, v2, v3] {
                    y_lo = y_lo.min(pt.y);
                    y_hi = y_hi.max(pt.y);
                    let (du, dv) = (pt.x - 0.25, pt.z - 0.25);
                    max_du = max_du.max(du.abs());
                    max_r = max_r.max(du.hypot(dv));
                }
                if y_hi - y_lo < 0.005 {
                    return;
                }
                let y_mid = (y_lo + y_hi) * 0.5;
                if y_mid < 0.070 {
                    base_u = base_u.max(max_du);
                } else if y_mid > 0.075 && y_mid < 0.168 {
                    axis_r = axis_r.max(max_r);
                } else if y_mid > 0.175 && y_mid < 0.244 {
                    deck_u = deck_u.max(max_du);
                }
            });
        }
        (base_u, axis_r, deck_u)
    };
    let (base_0, axis_0, deck_0) = measure(0.0);
    let (base_45, axis_45, deck_45) = measure(std::f32::consts::FRAC_PI_4);
    assert!((base_0 - 1.25).abs() < 0.02 && (base_45 - 1.25).abs() < 0.02, "5x5 base plate must stay stationary");
    assert!(axis_0 > 0.50 && axis_0 < 0.78 && axis_45 < 0.78, "Slew axis must sit recessed between base and deck");
    assert!(deck_0 > 0.95 && deck_0 < 1.02, "Resting turntable floor must match tower footprint, got {deck_0}");
    assert!(deck_45 > 1.32, "Turntable floor must rotate with crane at 45 deg, got {deck_45}");
}
