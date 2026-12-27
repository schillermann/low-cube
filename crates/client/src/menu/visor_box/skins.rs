use glam::Vec3;
use world::{MeshTarget, Quad};
use super::span::{CornerStyle, VisorSpan};
use super::{VisorAperture, VisorContent};

/// Zero-allocation `MeshTarget` decorator scaling emitted quad color and glow during panel fade-in (`2` fields).
struct FadedInkTarget<'a> {
    target: &'a mut dyn MeshTarget,
    fade: f32,
}

impl<'a> FadedInkTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(target: &'a mut dyn MeshTarget, fade: f32) -> Self {
        Self { target, fade }
    }
}

impl MeshTarget for FadedInkTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        if self.fade >= 0.999 {
            self.target.push_quad(quad);
            return;
        }
        let glow = quad.radiate(|g| g) * self.fade;
        let faded = quad.transfer(|v0, v1, v2, v3, n, col| {
            Quad::glowing(v0, v1, v2, v3, n, col * self.fade, glow)
        });
        self.target.push_quad(faded);
    }
}

/// Open polymorphic contract for 2D helmet-visor HUD frame styling (new skins never modify `VisorBox`).
pub trait VisorSkin {
    fn emit_backdrop(
        &self,
        span: VisorSpan,
        aperture: VisorAperture,
        inv_aspect: f32,
        content: &dyn VisorContent,
        target: &mut dyn MeshTarget,
    );

    fn emit_corners(
        &self,
        span: VisorSpan,
        aperture: VisorAperture,
        inv_aspect: f32,
        target: &mut dyn MeshTarget,
    );
}

/// Nose-Cam cockpit avionics skin: translucent phosphor glass well, perimeter rim, and brightening corners (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct AvionicsPhosphor {
    well: Vec3,
    rim: Vec3,
    corner: Vec3,
}

impl AvionicsPhosphor {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(well: Vec3, rim: Vec3, corner: Vec3) -> Self {
        Self { well, rim, corner }
    }
}

impl VisorSkin for AvionicsPhosphor {
    fn emit_backdrop(
        &self,
        span: VisorSpan,
        aperture: VisorAperture,
        inv_aspect: f32,
        content: &dyn VisorContent,
        target: &mut dyn MeshTarget,
    ) {
        let fade = aperture.content_fade();
        if fade <= 0.01 {
            return;
        }
        let mut faded = FadedInkTarget::new(target, fade);
        span.emit_pane(self.well, -0.46, &mut faded);
        span.emit_perimeter(inv_aspect, 0.0014, self.rim, -0.72, &mut faded);
        content.emit(aperture, &mut faded);
    }

    fn emit_corners(
        &self,
        span: VisorSpan,
        aperture: VisorAperture,
        inv_aspect: f32,
        target: &mut dyn MeshTarget,
    ) {
        let style = CornerStyle::new(
            0.024,
            0.024,
            aperture.brighten(self.corner, 0.42),
            aperture.corner_glow(0.94, 0.24, 0.70),
        );
        aperture.emit_corners(span, inv_aspect, style, target);
    }
}

/// Top header tint band specification for `FrostedGlass` (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct FrostedHeader {
    tint: Vec3,
    split_y: f32,
}

impl FrostedHeader {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(tint: Vec3, split_y: f32) -> Self {
        Self { tint, split_y }
    }
}

/// Quiet non-emissive EVA frosted glass skin with header tint band, hairline rails, and translucent corners (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct FrostedGlass {
    well: Vec3,
    header: FrostedHeader,
    rim: Vec3,
    corner: Vec3,
}

impl FrostedGlass {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(well: Vec3, header: FrostedHeader, rim: Vec3, corner: Vec3) -> Self {
        Self { well, header, rim, corner }
    }
}

impl VisorSkin for FrostedGlass {
    fn emit_backdrop(
        &self,
        span: VisorSpan,
        aperture: VisorAperture,
        inv_aspect: f32,
        content: &dyn VisorContent,
        target: &mut dyn MeshTarget,
    ) {
        let fade = aperture.content_fade();
        if fade <= 0.02 {
            return;
        }
        span.lower_slice(self.header.split_y).emit_pane(self.well, -0.30 * fade, target);
        span.upper_slice(self.header.split_y).emit_pane(self.header.tint, -0.38 * fade, target);
        span.emit_frosted_rails(self.header.split_y, inv_aspect, self.rim, fade, target);
        content.emit(aperture, target);
    }

    fn emit_corners(
        &self,
        span: VisorSpan,
        aperture: VisorAperture,
        inv_aspect: f32,
        target: &mut dyn MeshTarget,
    ) {
        let style = CornerStyle::new(
            0.020,
            0.018,
            aperture.brighten(self.corner, 0.45),
            aperture.translucent_corner_alpha(0.22, 0.24),
        );
        aperture.emit_corners(span, inv_aspect, style, target);
    }
}

/// Open callout skin: synchronously expanding translucent dark wash paired with brightening accent corners (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct CalloutWash {
    wash: Vec3,
    accent: Vec3,
}

impl CalloutWash {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(wash: Vec3, accent: Vec3) -> Self {
        Self { wash, accent }
    }
}

impl VisorSkin for CalloutWash {
    fn emit_backdrop(
        &self,
        span: VisorSpan,
        aperture: VisorAperture,
        _inv_aspect: f32,
        content: &dyn VisorContent,
        target: &mut dyn MeshTarget,
    ) {
        aperture.scale_span(span).emit_pane(self.wash, aperture.wash_glow(0.34), target);
        if aperture.content_fade() > 0.01 {
            content.emit(aperture, target);
        }
    }

    fn emit_corners(
        &self,
        span: VisorSpan,
        aperture: VisorAperture,
        inv_aspect: f32,
        target: &mut dyn MeshTarget,
    ) {
        let style = CornerStyle::new(
            0.024,
            0.022,
            aperture.brighten(self.accent, 0.38),
            aperture.corner_glow(0.96, 0.22, 0.74),
        );
        aperture.emit_corners(span, inv_aspect, style, target);
    }
}
