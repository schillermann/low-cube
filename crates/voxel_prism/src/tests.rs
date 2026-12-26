use glam::Vec3;
use crate::{
    BlockMedium, BrickArena, BrickCell, BrickVolume, CardinalTurn, CellCoord, CoatedMeshTarget,
    HatchForm, HatchPose, HologramProjection, MachineKind, MeshTarget, MoldArchetype, ModuleSpan,
    ModuleSpec, Quad, RawAtom, ScalableKind, SurfaceCoat, WedgeHeading,
};

struct QuadSink {
    quads: Vec<Quad>,
}

impl QuadSink {
    const fn empty() -> Self {
        Self { quads: Vec::new() }
    }
}

impl MeshTarget for QuadSink {
    fn push_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }
}

#[test]
fn hologram_and_coat_decorators_preserve_optics_and_tint_matte_quads() {
    let matte = Quad::new(Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Z, Vec3::Z, Vec3::Y, Vec3::splat(0.8));
    let mut holo_sink = QuadSink::empty();
    HologramProjection::new(&mut holo_sink).push_quad(matte);
    assert_eq!(holo_sink.quads.len(), 1);
    assert!(holo_sink.quads[0].holographic());

    let mut coat_sink = QuadSink::empty();
    CoatedMeshTarget::new(&mut coat_sink, SurfaceCoat::HullBlue).push_quad(matte);
    let col = coat_sink.quads[0].transfer(|_, _, _, _, _, c| c);
    assert!(col.z > col.x * 2.0, "HullBlue coat must tint matte quad strongly blue, got {col:?}");
}

#[test]
fn raw_atom_packs_surface_coat_and_heading_losslessly_through_stamp() {
    let raw = RawAtom::molded(BlockMedium::CarbonSilicate, MoldArchetype::HullPlate, WedgeHeading::East)
        .with_coat(SurfaceCoat::CeramicWhite);
    let decoded = RawAtom::from_stamp(raw.stamp(), false);
    assert_eq!(decoded.medium(), BlockMedium::CarbonSilicate);
    assert_eq!(decoded.heading(), WedgeHeading::East);
    assert_eq!(decoded.coat(), SurfaceCoat::CeramicWhite);
}

#[test]
fn hatch_pose_cycles_stages_and_passability_consistently() {
    let sealed = HatchPose::sealed(HatchForm::FloorPocket);
    assert!(!sealed.passable() && !sealed.unsealed());
    let open = sealed.toggled();
    assert!(open.passable() && open.unsealed());
    let decoded = HatchPose::from_code(open.archetype().code());
    assert_eq!(decoded.form(), HatchForm::FloorPocket);
    assert!(decoded.passable());
}

#[test]
fn brick_arena_tracks_atoms_and_scalable_module_spans_accurately() {
    let mut arena = BrickArena::untouched();
    let atom = RawAtom::full_cube(BlockMedium::TitaniumHull);
    arena.place_atom(CellCoord::new(0, 0, 0), atom);
    assert_eq!(arena.cell_at(CellCoord::new(0, 0, 0)), BrickCell::RawAtom(atom));

    let bell = ModuleSpec::scalable(ScalableKind::PropulsionBell, ModuleSpan::clamped(2, 2, 2), CardinalTurn::Forward);
    let roundtrip = ModuleSpec::from_wire_bytes(bell.wire_bytes()).expect("ModuleSpec wire bytes must decode");
    assert_eq!(roundtrip, bell);

    let bench = ModuleSpec::machine(MachineKind::AssemblyBench, CardinalTurn::Right);
    assert_eq!(ModuleSpec::from_wire_bytes(bench.wire_bytes()), Some(bench));
}
