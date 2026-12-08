use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, BlockMold, CountedMeshTarget, MeshTarget, PlanetaryWorld, Quad};
use crate::attire::{EvaAttire, HeldRelic, LimbFrame};
use crate::avatar::{Avatar, AvatarOptics, PlanetaryAvatar};
use crate::controls::{ActionBindings, InputTrigger};
use crate::menu::{PixelStamp, SplitStageTarget};
use super::{
    BeveledEdgeSlab, CrystalPlate, EdgeDiodeSlab, GlassSlab, HoloSlateAvatar, HoloTintTarget,
    LuminousInkTarget, SlabContour, SmokyWellSlab,
};

struct VoidTarget;
impl MeshTarget for VoidTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

struct BandAudit {
    translucent: usize,
    radiant: usize,
    holo: usize,
    matte: usize,
}

impl BandAudit {
    const fn empty() -> Self {
        Self { translucent: 0, radiant: 0, holo: 0, matte: 0 }
    }
}

impl MeshTarget for BandAudit {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        if glow < -7.5 {
            self.translucent += 1;
        } else if glow >= 0.95 {
            self.radiant += 1;
        } else if glow >= 0.50 {
            self.holo += 1;
        } else {
            self.matte += 1;
        }
    }
}

#[test]
fn test_crystal_plate_emits_only_four_translucent_clear_glass_bands() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut audit = BandAudit::empty();
    CrystalPlate::expanse(SlabContour::expanse(0.31, 0.195)).emit(&frame, &mut audit);
    assert_eq!(audit.translucent, 4, "Stepped Expanse crystal plate must emit 4 non-overlapping translucent bands");
    assert_eq!(audit.matte, 0, "Frameless crystal plate must never emit opaque matte quads");
}

#[test]
fn test_expanse_glass_slab_decorator_chain_composes_bevel_diodes_and_smoky_wells() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let contour = SlabContour::expanse(0.31, 0.195);
    let accent = Vec3::new(0.28, 0.88, 1.0);

    let mut beveled = BandAudit::empty();
    BeveledEdgeSlab::new(CrystalPlate::expanse(contour), contour, Vec3::new(0.82, 0.95, 1.0))
        .emit(&frame, &mut beveled);
    assert_eq!(beveled.translucent, 20, "4 clear glass bands + 8 thickness walls + 8 Fresnel rim strips = 20");
    assert_eq!(beveled.matte, 0);

    let mut with_diodes = BandAudit::empty();
    EdgeDiodeSlab::new(
        BeveledEdgeSlab::new(CrystalPlate::expanse(contour), contour, Vec3::new(0.82, 0.95, 1.0)),
        contour,
        accent,
    )
    .emit(&frame, &mut with_diodes);
    assert_eq!(with_diodes.radiant, 3, "EdgeDiodeSlab must mount 3 self-luminous edge status diodes");

    let mut full = BandAudit::empty();
    SmokyWellSlab::new(
        EdgeDiodeSlab::new(
            BeveledEdgeSlab::new(CrystalPlate::expanse(contour), contour, Vec3::new(0.82, 0.95, 1.0)),
            contour,
            accent,
        ),
        contour,
        accent,
    )
    .emit(&frame, &mut full);
    assert_eq!(full.translucent, 24, "SmokyWellSlab must add 2 smoky wells + 2 translucent hairlines");
    assert_eq!(full.matte, 0, "Complete Expanse glass slab must contain zero opaque bezel quads");
}

#[test]
fn test_luminous_ink_and_holo_tint_decorators_lift_quads_into_emissive_bands() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);

    let mut ink_audit = BandAudit::empty();
    let mut ink = LuminousInkTarget::radiant(&mut ink_audit);
    PixelStamp::new(0.002, 0.002, Vec3::new(0.4, 0.95, 1.0))
        .emit_on_frame("EXPANSE", 0.0, 0.0, 0.014, &frame, &mut ink);
    assert!(ink_audit.radiant > 20 && ink_audit.matte == 0, "LuminousInkTarget must lift all glyphs to radiant glow");

    let mut holo_audit = BandAudit::empty();
    let mut holo = HoloTintTarget::new(Vec3::new(0.32, 0.88, 1.0), &mut holo_audit);
    HeldRelic::TitaniumHull.figure(BlockMold::cube()).emit_showcase(&frame, &mut holo);
    assert!(holo_audit.holo > 0 && holo_audit.matte == 0, "HoloTintTarget must emit glowing 3D holo quads");
}

#[test]
fn test_split_stage_target_separates_translucent_glass_from_opaque_ui_and_hologram() {
    let world = BiomedCubeWorld::barren(16);
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::SuitRadio);
    let inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let mut avatar = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));

    let (mut op_sink, mut gl_sink) = (VoidTarget, VoidTarget);
    let (mut opaque, mut glass) = (CountedMeshTarget::new(&mut op_sink), CountedMeshTarget::new(&mut gl_sink));
    let mut split = SplitStageTarget::new(&mut opaque, &mut glass);
    assert!(avatar.emit_inspection_stage(16.0 / 9.0, &mut split).is_some());
    assert!(glass.count() >= 25, "SplitStageTarget must route >=25 translucent Expanse glass quads to alpha pass, got {}", glass.count());
    assert!(opaque.count() > 100, "SplitStageTarget must route luminous glyphs and 3D hologram to depth pass, got {}", opaque.count());
}
