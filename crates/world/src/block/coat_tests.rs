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
