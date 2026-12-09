use glam::Vec3;
use engine::{SDF_GLOW_BASE, SOLID_INK_MARK, SOLID_RADIANCE};
use world::{MeshTarget, Quad};
use crate::attire::LimbFrame;
use crate::menu::{HaloInkTarget, PixelStamp};
use super::{
    CrystalPlate, EdgeDiodeSlab, GlassSlab, SlabContour, SteadyInkTarget, SteadyPaneTarget,
    SteadyRadianceTarget,
};

struct GlowLedger {
    quads: Vec<(f32, Vec3)>,
}

impl MeshTarget for GlowLedger {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        let normal = quad.transfer(|_, _, _, _, n, _| n);
        self.quads.push((glow, normal));
    }
}

fn solid(origin: &mut dyn MeshTarget) -> impl MeshTarget + '_ {
    SteadyInkTarget::new(SteadyPaneTarget::new(SteadyRadianceTarget::new(origin)))
}

fn frame() -> LimbFrame {
    LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z)
}

#[test]
fn test_solid_glass_moves_clear_panes_into_steady_band() {
    let mut ledger = GlowLedger { quads: Vec::new() };
    CrystalPlate::expanse(SlabContour::expanse(0.27, 0.215))
        .emit(&frame(), &mut solid(&mut ledger));
    assert!(ledger.quads.iter().all(|&(g, _)| g < -11.5 && g > SDF_GLOW_BASE + 0.5));
}

#[test]
fn test_solid_glass_keeps_pane_opacity_identical() {
    let mut ledger = GlowLedger { quads: Vec::new() };
    solid(&mut ledger).push_quad(Quad::glowing(Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y, Vec3::Z, Vec3::ONE, -8.30));
    assert!(((-ledger.quads[0].0 - 12.0) - 0.30).abs() < 1e-5);
}

#[test]
fn test_solid_glass_marks_sdf_typography_steady_and_keeps_halo() {
    let mut ledger = GlowLedger { quads: Vec::new() };
    PixelStamp::new(0.0024, 0.0024, Vec3::ONE).emit_on_frame(
        "INVENTORY",
        0.0,
        0.0,
        0.014,
        &frame(),
        &mut HaloInkTarget::daylight(&mut solid(&mut ledger)),
    );
    assert!(!ledger.quads.is_empty());
    assert!(ledger.quads.iter().all(|&(_, n)| (n.y - SOLID_INK_MARK).abs() < 1e-6 && n.x > 0.5));
}

#[test]
fn test_solid_glass_turns_edge_diodes_into_steady_radiance() {
    let mut ledger = GlowLedger { quads: Vec::new() };
    let contour = SlabContour::expanse(0.27, 0.215);
    EdgeDiodeSlab::new(CrystalPlate::expanse(contour), contour, Vec3::ONE)
        .emit(&frame(), &mut solid(&mut ledger));
    let diodes = ledger.quads.iter().filter(|&&(g, _)| g > 0.0).count();
    assert_eq!(diodes, 3);
    assert!(ledger.quads.iter().filter(|&&(g, _)| g > 0.0).all(|&(g, _)| g == SOLID_RADIANCE));
}

#[test]
fn test_solid_glass_leaves_lit_quads_untouched() {
    let mut ledger = GlowLedger { quads: Vec::new() };
    solid(&mut ledger).push_quad(Quad::new(Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y, Vec3::Z, Vec3::ONE));
    assert_eq!(ledger.quads[0], (0.0, Vec3::Z));
}

#[test]
fn test_steady_ink_ignores_translucent_panes() {
    let mut ledger = GlowLedger { quads: Vec::new() };
    let mut ink = SteadyInkTarget::new(&mut ledger);
    ink.push_quad(Quad::glowing(Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y, Vec3::Z, Vec3::ONE, -8.30));
    assert_eq!(ledger.quads[0], (-8.30, Vec3::Z));
}

#[test]
fn test_steady_radiance_ignores_partial_glow_mix() {
    let mut ledger = GlowLedger { quads: Vec::new() };
    let mut radiance = SteadyRadianceTarget::new(&mut ledger);
    radiance.push_quad(Quad::glowing(Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y, Vec3::Z, Vec3::ONE, 0.30));
    assert_eq!(ledger.quads[0].0, 0.30);
}
