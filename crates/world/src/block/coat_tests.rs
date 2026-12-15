use glam::Vec3;
use crate::{
    BiomedCubeWorld, BlockMedium, BlockMold, CoatedMeshTarget, McrnDartBlueprint, MeshTarget,
    MoldArchetype, PlanetaryWorld, Quad, RawAtom, SurfaceCoat, WedgeHeading, WorldEarthworks,
    WorldFact,
};

struct ColorProbe {
    colors: Vec<Vec3>,
}

impl ColorProbe {
    const fn empty() -> Self {
        Self { colors: Vec::new() }
    }
}

impl MeshTarget for ColorProbe {
    fn push_quad(&mut self, quad: Quad) {
        quad.transfer(|_, _, _, _, _, col| self.colors.push(col));
    }
}

#[test]
fn surface_coat_roundtrips_through_atom_stamp_without_corrupting_heading() {
    for heading in [WedgeHeading::North, WedgeHeading::South, WedgeHeading::East, WedgeHeading::West] {
        let bare = RawAtom::molded(BlockMedium::TitaniumHull, MoldArchetype::RampWedge, heading);
        assert_eq!(bare.coat(), SurfaceCoat::Bare);
        let black = bare.with_coat(SurfaceCoat::Charcoal);
        let decoded = RawAtom::from_stamp(black.stamp(), false);
        assert_eq!(decoded.medium(), BlockMedium::TitaniumHull);
        assert_eq!(decoded.heading(), heading);
        assert_eq!(decoded.coat(), SurfaceCoat::Charcoal);
    }
}

#[test]
fn coated_mesh_target_darkens_flat_quads_and_preserves_glowing_accents() {
    let mut probe = ColorProbe::empty();
    let mut coated = CoatedMeshTarget::new(&mut probe, SurfaceCoat::Charcoal);
    coated.push_quad(Quad::new(Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Y, Vec3::Y, Vec3::Z, Vec3::new(0.82, 0.85, 0.90)));
    coated.push_quad(Quad::glowing(Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Y, Vec3::Y, Vec3::Z, Vec3::new(0.20, 0.95, 1.00), 0.85));
    assert_eq!(probe.colors.len(), 2);
    assert!(probe.colors[0].x < 0.22 && probe.colors[0].y < 0.22 && probe.colors[0].z < 0.24);
    assert!((probe.colors[1] - Vec3::new(0.20, 0.95, 1.00)).length() < 1e-4);

    // Shaped TitaniumHull plates emit subtle metallic sheen (glow = 0.03) and must still accept SurfaceCoat
    use crate::block::{AerospacePlating, HullPlate};
    use crate::{GridCell, SurfaceFrame};
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let mut black_plate = ColorProbe::empty();
    let mut orange_plate = ColorProbe::empty();
    let plating = AerospacePlating::new(BlockMedium::TitaniumHull, false);
    plating.emit_shaped(&HullPlate::new(WedgeHeading::North), GridCell::new(0, 0), 0.0, &frame, &mut CoatedMeshTarget::new(&mut black_plate, SurfaceCoat::Charcoal));
    plating.emit_shaped(&HullPlate::new(WedgeHeading::North), GridCell::new(0, 0), 0.0, &frame, &mut CoatedMeshTarget::new(&mut orange_plate, SurfaceCoat::SafetyOrange));
    assert!(!black_plate.colors.is_empty());
    assert!(black_plate.colors.iter().all(|c| c.x < 0.20 && c.y < 0.20 && c.z < 0.22), "Charcoal TitaniumHull plate must render matte black, got {:?}", black_plate.colors[0]);
    assert!(orange_plate.colors.iter().all(|c| c.x > 0.55 && c.z < 0.12), "SafetyOrange TitaniumHull plate must render MCRN orange, got {:?}", orange_plate.colors[0]);
}

#[test]
fn world_fact_surface_coated_roundtrips_through_wire_codec() {
    let fact = WorldFact::SurfaceCoated {
        eye: Vec3::new(1.5, 21.0, 2.5),
        direction: Vec3::new(0.0, -1.0, 0.0),
        coat: SurfaceCoat::Charcoal,
    };
    let mut wire = Vec::new();
    fact.inscribe(&mut wire);
    let (decoded, used) = WorldFact::decode(&wire).expect("SurfaceCoated must decode");
    assert_eq!(used, wire.len());
    assert_eq!(decoded, fact);
}

#[test]
fn mcrn_dart_blueprint_uses_titanium_hull_as_primary_skin() {
    let dart = McrnDartBlueprint::new().craft();
    let titanium = dart.parts().iter().filter(|p| p.block_medium() == BlockMedium::TitaniumHull).count();
    assert!(titanium > 40, "MCRN Dart outer hull must use TitaniumHull");
}

#[test]
fn planet_coats_and_strips_placed_solid_blocks_while_rejecting_granular_sand() {
    let mut world = BiomedCubeWorld::barren(16);
    let spot = world.constrain_to_surface(Vec3::new(1.25, 22.0, 1.25), 1.0);
    let eye = spot + Vec3::Y * 1.6;
    let avatar_pos = spot + Vec3::Z * 2.5;
    let titanium = BlockMold::cube().in_medium(BlockMedium::TitaniumHull);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, avatar_pos, titanium));

    assert!(world.coat_surface(eye, Vec3::NEG_Y, SurfaceCoat::Charcoal));
    assert_eq!(world.aimed_surface_coat(eye, Vec3::NEG_Y), Some(SurfaceCoat::Charcoal));
    assert!(!world.coat_surface(eye, Vec3::NEG_Y, SurfaceCoat::Charcoal), "re-applying same coat is a no-op");
    assert!(world.coat_surface(eye, Vec3::NEG_Y, SurfaceCoat::Bare), "stripping coat restores bare titanium");
    assert_eq!(world.aimed_surface_coat(eye, Vec3::NEG_Y), Some(SurfaceCoat::Bare));

    let sand_spot = world.constrain_to_surface(Vec3::new(-1.25, 22.0, 1.25), 1.0);
    let sand_eye = sand_spot + Vec3::Y * 1.6;
    let sand = BlockMold::cube().in_medium(BlockMedium::Sand);
    assert!(world.place_molded_surface_block(sand_eye, Vec3::NEG_Y, avatar_pos, sand));
    assert!(!world.coat_surface(sand_eye, Vec3::NEG_Y, SurfaceCoat::Charcoal), "granular sand must not be paintable");
}

#[test]
fn carbon_silicate_heatshield_emits_hexagonal_tps_tiles_on_cubes_and_shaped_facets() {
    use crate::block::AerospacePlating;
    use crate::{GridCell, SurfaceFrame};
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 8.0);
    let cell = GridCell::new(0, 0);
    let mut cube_probe = ColorProbe::empty();
    AerospacePlating::new(BlockMedium::CarbonSilicate, false).emit_cube(cell, 0.0, &frame, &mut cube_probe);
    let seam_quads = cube_probe.colors.iter().filter(|c| c.x > 0.40 && c.y > 0.40 && c.z > 0.45).count();
    let tile_quads = cube_probe.colors.iter().filter(|c| c.x < 0.22 && c.y < 0.22 && c.z < 0.24).count();
    assert_eq!(seam_quads, 6, "Hex heatshield cube must emit 6 recessed pale-silica seam faces");
    assert!(tile_quads >= 60, "Hex heatshield cube must emit interlocking hexagonal charcoal tiles on all 6 faces");
}

#[test]
fn steep_wedges_and_centered_fin_forms_emit_geometry_and_monotone_elevations() {
    use crate::block::{CornerHeading, FinPlate, FinWedge, SteepCornerWedge, SteepWedge, VoxelShape};
    use crate::{GridCell, SurfaceFrame};

    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 8.0);
    let cell = GridCell::new(0, 0);
    let shapes: [&dyn VoxelShape; 6] = [
        &SteepWedge::lower(WedgeHeading::East),
        &SteepWedge::upper(WedgeHeading::East),
        &SteepCornerWedge::new(CornerHeading::NorthEast),
        &FinPlate::new(WedgeHeading::East),
        &FinWedge::leading(WedgeHeading::East),
        &FinWedge::trailing(WedgeHeading::East),
    ];
    for shape in shapes {
        let mut probe = ColorProbe::empty();
        shape.emit_shape(cell, 0.0, &frame, Vec3::ONE, &mut probe);
        assert!(probe.colors.len() >= 5, "Aerospace block form must emit a closed faceted prism");
    }
    assert!(SteepWedge::lower(WedgeHeading::East).elevation_at(0.75, 0.5) >= 0.49);
    assert!(SteepWedge::upper(WedgeHeading::East).elevation_at(0.25, 0.5) <= 1e-4);
    assert!(FinPlate::new(WedgeHeading::East).elevation_at(0.5, 0.5) >= 0.49);
    assert!(FinPlate::new(WedgeHeading::East).elevation_at(0.5, 0.9) <= 1e-4);

    // Verify all 6 ClimateZones share the universal T × N == B handedness invariant
    for zone in crate::ClimateZone::all() {
        let zframe = zone.surface_frame(8.0);
        let hand = zframe.tangent().cross(zframe.normal()).dot(zframe.bitangent());
        assert!((hand - 1.0).abs() < 1e-5, "{:?} must satisfy tangent × normal == bitangent", zone);
    }

    // Global Fail-Fast matrix: all 26 MoldArchetypes emit identical local (T, B, N) normals across all 6 ClimateZones
    struct LocalNormalLog {
        frame: SurfaceFrame,
        locals: Vec<Vec3>,
    }
    impl MeshTarget for LocalNormalLog {
        fn push_quad(&mut self, quad: Quad) {
            let f = self.frame;
            let local_n = quad.transfer(|_, _, _, _, n, _| {
                Vec3::new(n.dot(f.tangent()), n.dot(f.bitangent()), n.dot(f.normal()))
            });
            self.locals.push(local_n);
        }
    }
    for code in 0..26u8 {
        let atom = BlockMold::atom_from_stamp([code, WedgeHeading::East.code(), BlockMedium::QuarriedStone.code()]);
        let ref_frame = crate::ClimateZone::Temperate.surface_frame(8.0);
        let mut baseline = LocalNormalLog { frame: ref_frame, locals: Vec::new() };
        atom.at_floor(0.0).with_shape(|s| s.emit_shape(cell, 0.0, &ref_frame, Vec3::ONE, &mut baseline));
        assert!(!baseline.locals.is_empty());
        for zone in crate::ClimateZone::all() {
            let zframe = zone.surface_frame(8.0);
            let mut probe = LocalNormalLog { frame: zframe, locals: Vec::new() };
            atom.at_floor(0.0).with_shape(|s| s.emit_shape(cell, 0.0, &zframe, Vec3::ONE, &mut probe));
            assert_eq!(probe.locals.len(), baseline.locals.len());
            for (idx, (a, b)) in baseline.locals.iter().zip(probe.locals.iter()).enumerate() {
                assert!(
                    (*a - *b).length() < 1e-4,
                    "MoldArchetype {:?} quad #{idx} flipped normal on {:?}: expected {:?}, got {:?}",
                    MoldArchetype::from_code(code),
                    zone,
                    a,
                    b
                );
            }
        }
    }
}

#[test]
fn wide_fusion_torch_emits_hull_width_epstein_bell_and_mcrn_dart_fits_blueprint_budget() {
    use crate::block::FusionTorchMesh;
    use crate::{GridCell, SurfaceFrame};

    struct SpanProbe(f32);
    impl MeshTarget for SpanProbe {
        fn push_quad(&mut self, quad: Quad) {
            let max_r = quad.transfer(|v0, v1, v2, v3, _, _| {
                [v0, v1, v2, v3].into_iter().map(|v| (v.x - 0.25).hypot(v.z - 0.25)).fold(0.0f32, f32::max)
            });
            self.0 = self.0.max(max_r);
        }
    }

    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let (mut compact, mut wide) = (SpanProbe(0.0), SpanProbe(0.0));
    FusionTorchMesh::for_archetype(MoldArchetype::FullCube, 0.0).emit(GridCell::new(0, 0), 0.0, &frame, &mut compact);
    FusionTorchMesh::for_archetype(MoldArchetype::HalfSlab, 0.0).emit(GridCell::new(0, 0), 0.0, &frame, &mut wide);
    assert!(wide.0 > 1.0, "Wide Epstein bell must span > 2.0 m diameter, got radius {:.2}", wide.0);
    assert!(wide.0 > compact.0 * 3.5, "Wide bell must dwarf compact 1-cell FusionTorch");

    let dart = McrnDartBlueprint::new().craft();
    assert!(dart.part_count() <= 512, "MCRN Dart must stay within MAX_BLUEPRINT_PARTS (512), got {}", dart.part_count());
    let main_bells = dart.parts().iter().filter(|p| p.block_medium() == BlockMedium::FusionTorch).count();
    assert_eq!(main_bells, 1, "MCRN Dart must mount a single hull-width Epstein main drive bell");
    let visors = dart.parts().iter().filter(|p| p.block_medium() == BlockMedium::ArmoredViewport).count();
    assert_eq!(visors, 0, "MCRN Dart front stealth hull must omit glowing exterior visor");
}

#[test]
fn fusion_torch_and_rocket_nozzle_accept_surface_coat_while_preserving_plumes() {
    use crate::block::{FusionTorchMesh, NozzleAxis, RocketNozzleMesh};
    use crate::{GridCell, SurfaceFrame};

    struct ThrusterProbe {
        painted_red: usize,
        preserved_plumes: usize,
    }
    impl MeshTarget for ThrusterProbe {
        fn push_quad(&mut self, quad: Quad) {
            let glow = quad.radiate(|g| g);
            quad.transfer(|_, _, _, _, _, col| {
                if glow < -1.5 {
                    self.preserved_plumes += usize::from(col.z > 0.25 || col.y > 0.45);
                } else if glow.abs() <= 0.08 && col.x > 0.30 && col.z < 0.15 {
                    self.painted_red += 1;
                }
            });
        }
    }

    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::new(0, 0);

    let mut torch = ThrusterProbe { painted_red: 0, preserved_plumes: 0 };
    FusionTorchMesh::new(1.0).emit(cell, 0.0, &frame, &mut CoatedMeshTarget::new(&mut torch, SurfaceCoat::SignalRed));
    assert!(torch.painted_red > 10, "FusionTorch outer bell/drum must accept SignalRed coat");
    assert!(torch.preserved_plumes > 10, "FusionTorch plasma plume must remain untinted");

    let mut nozzle = ThrusterProbe { painted_red: 0, preserved_plumes: 0 };
    RocketNozzleMesh::new(NozzleAxis::Downward, 1.0)
        .emit(cell, 0.0, &frame, &mut CoatedMeshTarget::new(&mut nozzle, SurfaceCoat::SignalRed));
    assert!(nozzle.painted_red > 10, "RocketNozzle outer collars/bell must accept SignalRed coat");
    assert!(nozzle.preserved_plumes > 10, "RocketNozzle exhaust flame must remain untinted");
}

#[test]
fn placed_fusion_torch_landing_leg_and_rocket_nozzle_are_paintable_in_world() {
    let mut world = BiomedCubeWorld::barren(16);
    for (idx, medium) in [
        BlockMedium::FusionTorch,
        BlockMedium::LandingLeg,
        BlockMedium::RocketNozzle,
    ]
    .into_iter()
    .enumerate()
    {
        let x = -2.25 + (idx as f32) * 2.0;
        let spot = world.constrain_to_surface(Vec3::new(x, 22.0, 1.25), 1.0);
        let eye = spot + Vec3::Y * 1.6;
        let avatar_pos = spot + Vec3::Z * 2.5;
        let mold = BlockMold::cube().in_medium(medium);
        assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, avatar_pos, mold));
        assert!(world.coat_surface(eye, Vec3::NEG_Y, SurfaceCoat::SignalRed), "{medium:?} must be paintable");
        assert_eq!(world.aimed_surface_coat(eye, Vec3::NEG_Y), Some(SurfaceCoat::SignalRed));
    }
}
