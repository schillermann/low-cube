mod decorators;

use glam::Vec3;
use engine::{GlyphAtlas, KerningAtlas, SDF_BOX_EM_SPAN, SDF_GLOW_BASE};
use world::{MeshTarget, Quad};
use crate::attire::LimbFrame;

pub use self::decorators::{FittedInk, HaloInkTarget, TextInk};

const ADVANCE_SCALE: f32 = 6.2;
const GLYPH_WIDTH_SCALE: f32 = SDF_BOX_EM_SPAN * ADVANCE_SCALE;
const GLYPH_HEIGHT_SCALE: f32 = 7.4;

/// Encapsulated SDF typography stamp emitting one proportional, kerned quad per character (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct PixelStamp {
    cell_w: f32,
    cell_h: f32,
    color: Vec3,
}

impl PixelStamp {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(cell_w: f32, cell_h: f32, color: Vec3) -> Self {
        Self { cell_w, cell_h, color }
    }

    pub const fn caption(color: Vec3) -> Self {
        Self::new(0.0052, 0.0086, color)
    }

    pub const fn title(color: Vec3) -> Self {
        Self::new(0.0074, 0.0124, color)
    }

    /// Creates an undistorted 1:1 metric SDF stamp from vertical `cell_h` and `inv_aspect` (zero horizontal squish).
    pub fn metric(cell_h: f32, inv_aspect: f32, color: Vec3) -> Self {
        let ratio = GLYPH_HEIGHT_SCALE / GLYPH_WIDTH_SCALE;
        Self::new(cell_h * ratio * inv_aspect.max(0.25), cell_h, color)
    }

    /// Scales horizontal and vertical glyph extents for edge-anchored chrome matching a logical `AspectCanvas`.
    pub fn scaled(self, sx: f32, sy: f32) -> Self {
        Self::new(self.cell_w * sx, self.cell_h * sy, self.color)
    }

    fn measure_width(&self, text: &str, atlas: &dyn GlyphAtlas) -> f32 {
        let mut total = 0.0f32;
        let mut prev: Option<char> = None;
        for ch in text.chars() {
            if let Some(p) = prev {
                total += atlas.kerning_between(p, ch) * self.cell_w * ADVANCE_SCALE;
            }
            total += atlas.advance_of(ch) * self.cell_w * ADVANCE_SCALE;
            prev = Some(ch);
        }
        total
    }

    /// Emits centered text string at `(center_x, center_y)` in Normalized Device Coordinates.
    pub fn emit_centered(&self, text: &str, center_x: f32, center_y: f32, target: &mut dyn MeshTarget) {
        let ortho = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        self.emit_on_frame(text, center_x, center_y, 0.0, &ortho, target);
    }

    /// Emits left-aligned text string at `(left_x, center_y)` in Normalized Device Coordinates.
    pub fn emit_left(&self, text: &str, left_x: f32, center_y: f32, target: &mut dyn MeshTarget) {
        let ortho = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        self.emit_left_on_frame(text, left_x, center_y, 0.0, &ortho, target);
    }

    /// Emits right-aligned text string at `(right_x, center_y)` in Normalized Device Coordinates.
    pub fn emit_right(&self, text: &str, right_x: f32, center_y: f32, target: &mut dyn MeshTarget) {
        let ortho = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        self.emit_right_on_frame(text, right_x, center_y, 0.0, &ortho, target);
    }

    /// Emits right-aligned text string anchored by its bottom-right corner in Normalized Device Coordinates.
    pub fn emit_bottom_right(&self, text: &str, right_x: f32, bottom_y: f32, target: &mut dyn MeshTarget) {
        let Some(last_ch) = text.chars().last() else {
            return;
        };
        let atlas = KerningAtlas::expanse();
        let total_w = self.measure_width(text, &atlas);
        let pad_x = (self.cell_w * GLYPH_WIDTH_SCALE * 0.5
            - atlas.advance_of(last_ch) * self.cell_w * ADVANCE_SCALE * 0.5)
            .max(0.0);
        let half_h = self.cell_h * GLYPH_HEIGHT_SCALE * 0.5;
        self.emit_centered(text, right_x - pad_x - total_w * 0.5, bottom_y + half_h, target);
    }

    /// Emits a right-aligned two-tone prefix+suffix pair anchored in the bottom-right corner.
    pub fn emit_bottom_right_pair(
        &self,
        prefix: &str,
        prefix_color: Vec3,
        suffix: &str,
        right_x: f32,
        bottom_y: f32,
        target: &mut dyn MeshTarget,
    ) {
        let Some(last_ch) = suffix.chars().last() else {
            return;
        };
        let atlas = KerningAtlas::expanse();
        let suffix_w = self.measure_width(suffix, &atlas);
        let prefix_w = self.measure_width(prefix, &atlas);
        let pad_x = (self.cell_w * GLYPH_WIDTH_SCALE * 0.5
            - atlas.advance_of(last_ch) * self.cell_w * ADVANCE_SCALE * 0.5)
            .max(0.0);
        let cy = bottom_y + self.cell_h * GLYPH_HEIGHT_SCALE * 0.5;
        let suffix_cx = right_x - pad_x - suffix_w * 0.5;
        let prefix_cx = right_x - pad_x - suffix_w - prefix_w * 0.5;
        Self::new(self.cell_w, self.cell_h, prefix_color).emit_centered(prefix, prefix_cx, cy, target);
        self.emit_centered(suffix, suffix_cx, cy, target);
    }

    /// Emits a left-aligned two-tone prefix+suffix pair anchored in the bottom-left corner.
    pub fn emit_bottom_left_pair(
        &self,
        prefix: &str,
        prefix_color: Vec3,
        suffix: &str,
        left_x: f32,
        bottom_y: f32,
        target: &mut dyn MeshTarget,
    ) {
        let atlas = KerningAtlas::expanse();
        let prefix_w = self.measure_width(prefix, &atlas);
        let suffix_w = self.measure_width(suffix, &atlas);
        let cy = bottom_y + self.cell_h * GLYPH_HEIGHT_SCALE * 0.5;
        let prefix_cx = left_x + prefix_w * 0.5;
        let suffix_cx = left_x + prefix_w + suffix_w * 0.5;
        Self::new(self.cell_w, self.cell_h, prefix_color).emit_centered(prefix, prefix_cx, cy, target);
        self.emit_centered(suffix, suffix_cx, cy, target);
    }

    /// Emits left-aligned proportional SDF text onto a local 3D `LimbFrame` plane at depth `z`.
    pub fn emit_left_on_frame(&self, text: &str, left_x: f32, center_y: f32, z: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        if text.is_empty() {
            return;
        }
        let total_w = self.measure_width(text, &KerningAtlas::expanse());
        self.emit_on_frame(text, left_x + total_w * 0.5, center_y, z, frame, target);
    }

    /// Emits right-aligned proportional SDF text onto a local 3D `LimbFrame` plane at depth `z`.
    pub fn emit_right_on_frame(&self, text: &str, right_x: f32, center_y: f32, z: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        if text.is_empty() {
            return;
        }
        let total_w = self.measure_width(text, &KerningAtlas::expanse());
        self.emit_on_frame(text, right_x - total_w * 0.5, center_y, z, frame, target);
    }

    /// Emits centered proportional SDF text onto a local 3D `LimbFrame` plane at depth `z`.
    pub fn emit_on_frame(&self, text: &str, center_x: f32, center_y: f32, z: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        if text.is_empty() {
            return;
        }
        let atlas = KerningAtlas::expanse();
        let total_w = self.measure_width(text, &atlas);
        let half_w = self.cell_w * GLYPH_WIDTH_SCALE * 0.5;
        let half_h = self.cell_h * GLYPH_HEIGHT_SCALE * 0.5;
        let mut cursor_x = center_x - total_w * 0.5;
        let mut prev: Option<char> = None;

        for ch in text.chars() {
            if let Some(p) = prev {
                cursor_x += atlas.kerning_between(p, ch) * self.cell_w * ADVANCE_SCALE;
            }
            let adv = atlas.advance_of(ch) * self.cell_w * ADVANCE_SCALE;
            if let Some(slot) = atlas.slot_of(ch) {
                let gx = cursor_x + adv * 0.5;
                target.push_quad(Quad::glowing(
                    frame.point(gx - half_w, center_y - half_h, z),
                    frame.point(gx + half_w, center_y - half_h, z),
                    frame.point(gx + half_w, center_y + half_h, z),
                    frame.point(gx - half_w, center_y + half_h, z),
                    Vec3::new(0.0, 0.0, 1.0),
                    self.color,
                    SDF_GLOW_BASE - (slot as f32),
                ));
            }
            cursor_x += adv;
            prev = Some(ch);
        }
    }
}

impl TextInk for PixelStamp {
    fn width_of(&self, text: &str) -> f32 {
        self.measure_width(text, &KerningAtlas::expanse())
    }

    fn emit_centered(&self, text: &str, center_x: f32, center_y: f32, target: &mut dyn MeshTarget) {
        PixelStamp::emit_centered(self, text, center_x, center_y, target);
    }

    fn emit_left(&self, text: &str, left_x: f32, center_y: f32, target: &mut dyn MeshTarget) {
        PixelStamp::emit_left(self, text, left_x, center_y, target);
    }

    fn emit_right(&self, text: &str, right_x: f32, center_y: f32, target: &mut dyn MeshTarget) {
        PixelStamp::emit_right(self, text, right_x, center_y, target);
    }
}
