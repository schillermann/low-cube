use glam::Vec3;
use winit::keyboard::KeyCode;
use engine::SDF_GLOW_BASE;
use world::{BiomedCubeWorld, BlockMold, CountedMeshTarget, MeshTarget, PlanetaryWorld, Quad};
use crate::attire::{EvaAttire, HeldRelic, LimbFrame};
use crate::avatar::{Avatar, AvatarOptics, PlanetaryAvatar};
use crate::controls::{ActionBindings, InputTrigger};
use crate::menu::{HaloInkTarget, MainMenuTablet, PausePanel, PixelStamp, ScreenPoint, SplitStageTarget};
use super::{
    BeveledEdgeSlab, CrystalPlate, EdgeDiodeSlab, FooterBandSlab, GlassSlab, HeaderBandSlab,
    HoloSlateAvatar, SlabContour, SlabInk, SmokyWellSlab,
};

struct VoidTarget;
impl MeshTarget for VoidTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

struct BandAudit {
    sdf_glyphs: usize,
    translucent: usize,
    radiant: usize,
    holo: usize,
}

impl BandAudit {
    const fn empty() -> Self {
        Self { sdf_glyphs: 0, translucent: 0, radiant: 0, holo: 0 }
    }
}

impl MeshTarget for BandAudit {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        if glow <= SDF_GLOW_BASE + 0.5 {
            self.sdf_glyphs += 1;
        } else if glow < -7.5 {
            self.translucent += 1;
        } else if glow >= 0.95 {
            self.radiant += 1;
        } else if glow >= 0.50 {
            self.holo += 1;
        }
    }
}

#[test]
fn test_crystal_plate_emits_only_four_translucent_clear_glass_bands() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut audit = BandAudit::empty();
    CrystalPlate::expanse(SlabContour::expanse(0.31, 0.195)).emit(&frame, &mut audit);
    assert_eq!(audit.translucent, 4, "Stepped Expanse crystal plate must emit 4 non-overlapping translucent bands");
    assert_eq!(audit.radiant, 0);
}

#[test]
fn test_expanse_glass_slab_decorator_chain_composes_bevel_diodes_smoky_wells_and_bands() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let contour = SlabContour::expanse(0.31, 0.195);
    let accent = Vec3::new(0.28, 0.88, 1.0);

    let mut with_bands = BandAudit::empty();
    FooterBandSlab::new(
        HeaderBandSlab::new(
            SmokyWellSlab::new(
                EdgeDiodeSlab::new(
                    BeveledEdgeSlab::new(CrystalPlate::expanse(contour), contour, Vec3::new(0.82, 0.95, 1.0)),
                    contour,
                    accent,
                ),
                contour,
                accent,
            ),
            contour,
        ),
        contour,
    )
    .emit(&frame, &mut with_bands);
    assert_eq!(with_bands.translucent, 26, "4 plate + 16 bevel + 4 wells/hairlines + 2 caption bands = 26");
    assert_eq!(with_bands.radiant, 3, "EdgeDiodeSlab must mount 3 self-luminous edge status diodes");
}

#[test]
fn test_sdf_pixel_stamp_and_halo_ink_emit_one_quad_per_glyph_with_halo() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);

    let mut ink_audit = BandAudit::empty();
    let mut ink = HaloInkTarget::daylight(&mut ink_audit);
    PixelStamp::new(0.002, 0.002, Vec3::new(0.4, 0.95, 1.0))
        .emit_on_frame("CATEGORY", 0.0, 0.0, 0.014, &frame, &mut ink);
    assert_eq!(ink_audit.sdf_glyphs, 8, "CATEGORY must emit exactly 8 SDF glyph quads (1 per letter)");

    let mut showcase_sink = VoidTarget;
    let mut showcase = CountedMeshTarget::new(&mut showcase_sink);
    HeldRelic::TitaniumHull.figure(BlockMold::cube()).emit_showcase(&frame, &mut showcase);
    assert!(showcase.count() > 0, "Crafting tablet preview must emit real-color 3D showcase geometry");
}

#[test]
fn test_split_stage_target_separates_expanse_glass_and_sdf_text_from_3d_hologram() {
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
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut split).is_some());
    assert!(glass.count() > 100, "Translucent pass must include Expanse glass + SDF glyph quads, got {}", glass.count());
    assert!(opaque.count() > 10, "Opaque pass must include 3D hologram miniature + edge diodes, got {}", opaque.count());
}

#[test]
fn test_inventory_satchel_renders_as_frameless_expanse_glass_tablet_with_sdf_text() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = PlanetaryAvatar::at(world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0));
    assert!(avatar.dispatch_wardrobe_key(KeyCode::Tab));

    let mut audit = BandAudit::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut audit).is_some());
    assert!(audit.translucent >= 90, "Inventory tablet must emit clear glass slab + beveled edges + smoky slot tiles, got {}", audit.translucent);
    assert!(audit.sdf_glyphs >= 30, "Inventory tablet must emit SDF header, legend, and control glyphs, got {}", audit.sdf_glyphs);
}

#[test]
fn test_main_menu_small_chrome_labels_reach_crisp_row_scale_and_fit_bounds() {
    struct GlyphHeights {
        header: Vec<f32>,
        ribbon: Vec<f32>,
        codes: Vec<f32>,
        footer: Vec<f32>,
    }
    impl MeshTarget for GlyphHeights {
        fn push_quad(&mut self, quad: Quad) {
            if quad.radiate(|g| g > SDF_GLOW_BASE + 0.5) {
                return;
            }
            quad.transfer(|v0, v1, v2, v3, _, _| {
                let cx = (v0.x + v1.x + v2.x + v3.x) * 0.25;
                let cy = (v0.y + v1.y + v2.y + v3.y) * 0.25;
                let h = v0.y.max(v1.y).max(v2.y).max(v3.y) - v0.y.min(v1.y).min(v2.y).min(v3.y);
                if cy > 0.184 {
                    self.header.push(h);
                } else if cy > 0.148 {
                    self.ribbon.push(h);
                } else if (-0.116..=-0.090).contains(&cx) && (-0.172..=0.104).contains(&cy) {
                    self.codes.push(h);
                } else if cy < -0.190 {
                    self.footer.push(h);
                }
            });
        }
    }

    let off = PausePanel::new().select(ScreenPoint::new(-0.95, 0.95));
    let mut probe = GlyphHeights { header: Vec::new(), ribbon: Vec::new(), codes: Vec::new(), footer: Vec::new() };
    MainMenuTablet::focused(off, false, crate::attire::TabletPresentation::raised()).emit(&mut probe);

    let min_crisp_quad_h = 0.00175 * 7.4;
    for (zone, heights) in [
        ("header", &probe.header),
        ("syslink ribbon", &probe.ribbon),
        ("button codes", &probe.codes),
        ("footer", &probe.footer),
    ] {
        assert!(!heights.is_empty(), "{zone} must emit SDF glyphs");
        for &h in heights {
            assert!(h >= min_crisp_quad_h, "{zone} glyph quad height {h:.5} must be >= {min_crisp_quad_h:.5} for crisp legibility");
        }
    }

    let tight = SlabInk::fitted("MU-TH-UR // PORTAL LIVE", 0.00180, 0.10, Vec3::ONE);
    assert!(tight.width_of("MU-TH-UR // PORTAL LIVE") <= 0.101, "SlabInk::fitted must shrink overflowing text");
}
