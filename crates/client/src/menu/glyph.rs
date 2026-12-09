use glam::Vec3;
use engine::{GlyphAtlas, KerningAtlas, SDF_BOX_EM_SPAN, SDF_GLOW_BASE};
use world::{MeshTarget, Quad};
use crate::attire::LimbFrame;

const ADVANCE_SCALE: f32 = 6.2;
const GLYPH_WIDTH_SCALE: f32 = SDF_BOX_EM_SPAN * ADVANCE_SCALE;
const GLYPH_HEIGHT_SCALE: f32 = 7.4;

/// Pure-OOP `MeshTarget` decorator adding a dark daylight-contrast SDF halo to glyph quads (`2` private fields).
pub struct HaloInkTarget<'a> {
    halo: f32,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> HaloInkTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(halo: f32, origin: &'a mut dyn MeshTarget) -> Self {
        Self { halo, origin }
    }

    /// High-contrast daylight halo profile for clear-glass Expanse tablets.
    pub fn daylight(origin: &'a mut dyn MeshTarget) -> Self {
        Self::new(0.90, origin)
    }
}

impl<'a> MeshTarget for HaloInkTarget<'a> {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        let styled = quad.transfer(|v0, v1, v2, v3, n, col| {
            if glow <= SDF_GLOW_BASE + 0.5 {
                Quad::glowing(v0, v1, v2, v3, Vec3::new(self.halo, n.y, n.z), col, glow)
            } else {
                Quad::glowing(v0, v1, v2, v3, n, col, 1.0)
            }
        });
        self.origin.push_quad(styled);
    }
}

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

    /// Emits centered text string at (center_x, center_y) in Normalized Device Coordinates.
    pub fn emit_centered(&self, text: &str, center_x: f32, center_y: f32, target: &mut dyn MeshTarget) {
        let ortho = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        self.emit_on_frame(text, center_x, center_y, 0.0, &ortho, target);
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

    /// Emits a right-aligned key-and-label pair anchored in the bottom-right corner with distinct key ink.
    pub fn emit_bottom_right_pair(
        &self,
        key: &str,
        key_color: Vec3,
        label: &str,
        right_x: f32,
        bottom_y: f32,
        target: &mut dyn MeshTarget,
    ) {
        let Some(last_ch) = label.chars().last() else {
            return;
        };
        let atlas = KerningAtlas::expanse();
        let label_w = self.measure_width(label, &atlas);
        let gap_w = self.measure_width(" ", &atlas);
        let key_w = self.measure_width(key, &atlas);
        let pad_x = (self.cell_w * GLYPH_WIDTH_SCALE * 0.5
            - atlas.advance_of(last_ch) * self.cell_w * ADVANCE_SCALE * 0.5)
            .max(0.0);
        let cy = bottom_y + self.cell_h * GLYPH_HEIGHT_SCALE * 0.5;
        let label_cx = right_x - pad_x - label_w * 0.5;
        let key_cx = right_x - pad_x - label_w - gap_w - key_w * 0.5;
        Self::new(self.cell_w, self.cell_h, key_color).emit_centered(key, key_cx, cy, target);
        self.emit_centered(label, label_cx, cy, target);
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
