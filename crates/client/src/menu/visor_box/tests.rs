use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::surface::DisplayFrame;
use super::{
    AvionicsPhosphor, CalloutWash, FrostedGlass, FrostedHeader, RowInk, RowRule, SilentContent,
    VisorAperture, VisorBox, VisorRow, VisorSpan,
};

struct BoxAudit {
    quads: usize,
    emissive: usize,
    max_col_r: f32,
    min_x: f32,
    max_x: f32,
}

impl BoxAudit {
    const fn empty() -> Self {
        Self { quads: 0, emissive: 0, max_col_r: 0.0, min_x: f32::INFINITY, max_x: f32::NEG_INFINITY }
    }

    fn span_x(&self) -> f32 {
        (self.max_x - self.min_x).max(0.0)
    }
}

impl MeshTarget for BoxAudit {
    fn push_quad(&mut self, quad: Quad) {
        self.quads += 1;
        if quad.radiate(|g| g) > 0.0 {
            self.emissive += 1;
        }
        quad.transfer(|v0, _, v2, _, _, col| {
            self.min_x = self.min_x.min(v0.x.min(v2.x));
            self.max_x = self.max_x.max(v0.x.max(v2.x));
            self.max_col_r = self.max_col_r.max(col.x);
        });
    }
}

#[test]
fn avionics_skin_starts_with_eight_expanding_brightening_corners() {
    let span = VisorSpan::from_edges(0.45, -0.88, 0.94, -0.61);
    let skin = AvionicsPhosphor::new(
        Vec3::new(0.02, 0.05, 0.08),
        Vec3::new(0.20, 0.70, 0.85),
        Vec3::new(0.95, 0.98, 0.90),
    );
    let mut early = BoxAudit::empty();
    VisorBox::new(span, VisorAperture::boot(0.05), &skin, 0.5625).emit(&SilentContent, &mut early);
    assert_eq!(early.quads, 8);

    let mut settled = BoxAudit::empty();
    VisorBox::new(span, VisorAperture::settled(), &skin, 0.5625).emit(&SilentContent, &mut settled);
    assert!(settled.span_x() > early.span_x() + 0.15);
    assert!(settled.max_col_r > early.max_col_r + 0.20);
}

#[test]
fn frosted_skin_stays_non_emissive_from_boot_through_settled() {
    let span = VisorSpan::from_edges(0.45, -0.88, 0.94, -0.66);
    let skin = FrostedGlass::new(
        Vec3::new(0.01, 0.03, 0.05),
        FrostedHeader::new(Vec3::new(0.02, 0.05, 0.07), -0.71),
        Vec3::new(0.16, 0.50, 0.64),
        Vec3::new(0.22, 0.68, 0.84),
    );
    let mut settled = BoxAudit::empty();
    VisorBox::new(span, VisorAperture::settled(), &skin, 0.5625).emit(&SilentContent, &mut settled);
    assert_eq!(settled.emissive, 0);
    assert!(settled.quads >= 15);
}

#[test]
fn callout_skin_expands_translucent_wash_and_brightens_corners_together() {
    let span = VisorSpan::from_edges(0.10, 0.06, 0.44, 0.22);
    let skin = CalloutWash::new(Vec3::new(0.015, 0.036, 0.058), Vec3::new(1.0, 0.78, 0.24));
    let mut early = BoxAudit::empty();
    VisorBox::new(span, VisorAperture::callout(0.04), &skin, 0.5625).emit(&SilentContent, &mut early);
    let mut full = BoxAudit::empty();
    VisorBox::new(span, VisorAperture::callout(1.0), &skin, 0.5625).emit(&SilentContent, &mut full);
    assert_eq!(early.quads, 9, "Callout boot must emit 1 growing translucent wash + 8 corner beams");
    assert!(full.span_x() > early.span_x() + 0.12);
    assert!(full.max_col_r > early.max_col_r + 0.30);
}

#[test]
fn visor_row_renders_key_value_and_hairline_without_long_parameter_lists() {
    let span = VisorSpan::from_edges(0.45, -0.88, 0.94, -0.66);
    let band = VisorAperture::settled().row_band(-0.74, 0.30, 0.30, RowRule::Hairline(Vec3::new(0.2, 0.5, 0.7)));
    let ink = RowInk::new(Vec3::new(0.6, 0.7, 0.8), Vec3::new(0.9, 0.7, 0.2));
    let mut audit = BoxAudit::empty();
    VisorRow::new(span, DisplayFrame::hd(), band, ink).emit("B", "MAG BOOTS", "ARMED", &mut audit);
    assert_eq!(audit.quads, 17, "Row must emit 11 label glyphs + 5 value glyphs + 1 hairline");
}
