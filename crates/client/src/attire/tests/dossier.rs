use glam::Vec3;
use engine::SDF_GLOW_BASE;
use world::{MeshTarget, Quad};
use crate::holo_slate::{CrystalPlate, CubeLogoSlab, GlassSlab, SlabContour, SlabLayers};
use super::super::burden::SlotBurden;
use super::super::compartment::{DossierPlaque, ObsidianWellPlaque, SlotPlaque, TelemetryPlaque};
use super::super::inventory_slab::{InventoryFooterSlab, InventoryHeaderSlab};
use super::super::limb::LimbFrame;
use super::super::relic::{HeldRelic, ToolCondition};

struct DossierAudit {
    sdf_glyphs: usize,
    translucent_panes: usize,
}

impl DossierAudit {
    const fn empty() -> Self {
        Self { sdf_glyphs: 0, translucent_panes: 0 }
    }
}

impl MeshTarget for DossierAudit {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        if glow <= SDF_GLOW_BASE + 0.5 {
            self.sdf_glyphs += 1;
        } else if glow < -7.5 {
            self.translucent_panes += 1;
        }
    }
}

#[test]
fn test_every_held_relic_provides_ascii_nature_and_purpose_within_viewport_budget() {
    for code in 0..(HeldRelic::COUNT as u8) {
        let relic = HeldRelic::from_code(code);
        relic.dossier().audit(|class_tag, nature, purpose| {
            assert!(!class_tag.is_empty(), "{relic:?} must specify a classification tag");
            assert!(!nature.is_empty(), "{relic:?} must describe what it is");
            assert!(!purpose.is_empty(), "{relic:?} must describe what it is for");
            assert!(
                class_tag.is_ascii() && nature.is_ascii() && purpose.is_ascii(),
                "{relic:?} dossier must use pure ASCII for Rajdhani SDF atlas compatibility"
            );
            assert!(
                nature.len() <= 54,
                "{relic:?} nature exceeds 54-char Expanse viewport budget ({} chars): {nature}",
                nature.len()
            );
            assert!(
                purpose.len() <= 54,
                "{relic:?} purpose exceeds 54-char Expanse viewport budget ({} chars): {purpose}",
                purpose.len()
            );
        });
    }
}

#[test]
fn test_dossier_plaque_decorator_chain_composes_obsidian_well_telemetry_and_dossier() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let accent = Vec3::new(0.28, 0.88, 1.0);

    let mut well_only = DossierAudit::empty();
    ObsidianWellPlaque::new(accent).emit_slot(&frame, &mut well_only);
    assert_eq!(well_only.translucent_panes, 6, "ObsidianWellPlaque emits 1 well + 4 border edges + 1 divider");
    assert_eq!(well_only.sdf_glyphs, 0);

    let mut full = DossierAudit::empty();
    DossierPlaque::new(
        TelemetryPlaque::new(
            ObsidianWellPlaque::new(accent),
            SlotBurden::new(HeldRelic::FusionTorch, 2),
            ToolCondition::Pristine,
        ),
        HeldRelic::FusionTorch.dossier(),
    )
    .emit_slot(&frame, &mut full);
    assert_eq!(full.translucent_panes, 6);
    assert!(
        full.sdf_glyphs >= 90,
        "DossierPlaque(TelemetryPlaque(ObsidianWellPlaque)) must emit telemetry + class + WHAT + ROLE, got {}",
        full.sdf_glyphs
    );
}

#[test]
fn test_inventory_slab_decorator_chain_composes_header_emblem_and_footer() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let contour = SlabContour::handheld();
    let accent = Vec3::new(0.28, 0.88, 1.0);

    let mut audit = DossierAudit::empty();
    let plate = CrystalPlate::expanse(contour);
    let header = InventoryHeaderSlab::new(contour, accent);
    let logo = CubeLogoSlab::top_right(contour);
    let footer = InventoryFooterSlab::new(contour);
    let layers: [&dyn GlassSlab; 4] = [&plate, &header, &logo, &footer];
    SlabLayers::new(&layers).emit(&frame, &mut audit);
    assert_eq!(audit.translucent_panes, 26, "4 plate + 5 header (3 pips + 2 tabs) + 15 cube logo + 2 footer = 26 panes");
    assert!(audit.sdf_glyphs >= 60, "Header + footer decorators must emit SDF chrome labels");
}

#[test]
fn test_slate_brief_emits_two_line_description_for_crafting_tablet() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut audit = DossierAudit::empty();
    HeldRelic::TitaniumHull.dossier().emit_slate_brief(0.156, -0.078, &frame, &mut audit);
    assert!(
        audit.sdf_glyphs >= 50,
        "Crafting slate brief must emit SDF glyphs for both nature and purpose lines, got {}",
        audit.sdf_glyphs
    );
}

struct GlyphBoundsAudit {
    min_x: f32,
    max_x: f32,
    min_y: f32,
    max_y: f32,
}

impl GlyphBoundsAudit {
    const fn empty() -> Self {
        Self { min_x: f32::INFINITY, max_x: f32::NEG_INFINITY, min_y: f32::INFINITY, max_y: f32::NEG_INFINITY }
    }

    fn verify_enclosed_in(&self, relic: HeldRelic, well: &ObsidianWellPlaque) {
        well.enclose(|x0, y0, x1, y1| {
            assert!(
                self.min_x >= x0 && self.max_x <= x1,
                "{relic:?} dossier glyphs overflow horizontal well bounds [{x0:.4}, {x1:.4}]: [{:.4}, {:.4}]",
                self.min_x,
                self.max_x
            );
            assert!(
                self.min_y >= y0 && self.max_y <= y1,
                "{relic:?} dossier glyphs overflow vertical well bounds [{y0:.4}, {y1:.4}]: [{:.4}, {:.4}]",
                self.min_y,
                self.max_y
            );
        });
    }
}

impl MeshTarget for GlyphBoundsAudit {
    fn push_quad(&mut self, quad: Quad) {
        if quad.radiate(|g| g > SDF_GLOW_BASE + 0.5) {
            return;
        }
        quad.transfer(|v0, v1, v2, v3, _, _| {
            for v in [v0, v1, v2, v3] {
                self.min_x = self.min_x.min(v.x);
                self.max_x = self.max_x.max(v.x);
                self.min_y = self.min_y.min(v.y);
                self.max_y = self.max_y.max(v.y);
            }
        });
    }
}

#[test]
fn test_inventory_dossier_glyphs_fit_inside_obsidian_well_for_every_relic() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let well = ObsidianWellPlaque::new(Vec3::new(0.28, 0.88, 1.0));
    for code in 0..(HeldRelic::COUNT as u8) {
        let relic = HeldRelic::from_code(code);
        let mut bounds = GlyphBoundsAudit::empty();
        relic.dossier().emit_inventory_dossier(&frame, &mut bounds);
        bounds.verify_enclosed_in(relic, &well);
    }
}
