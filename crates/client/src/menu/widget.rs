use glam::{Mat4, Vec3};
use world::{MeshTarget, Quad};
use super::glyph::{FittedInk, PixelStamp, TextInk};

/// Aspect-preserving 16:9 virtual canvas with optional logical zoom for floating menus and 3D tablets (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AspectCanvas {
    aspect: f32,
    zoom: f32,
}

impl AspectCanvas {
    pub const REFERENCE_ASPECT: f32 = 16.0 / 9.0;

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(aspect: f32, zoom: f32) -> Self {
        Self { aspect, zoom }
    }

    pub fn new(aspect: f32) -> Self {
        Self::from_parts(aspect.max(0.25), 1.0)
    }

    /// Secondary constructor fitting the 16:9 canvas with an explicit logical viewport zoom in `[0.25, 1.0]`.
    pub fn scaled(aspect: f32, zoom: f32) -> Self {
        Self::from_parts(aspect.max(0.25), zoom.clamp(0.25, 1.0))
    }

    /// Returns `(scale_x, scale_y)` fitting the 16:9 menu stage cleanly inside any viewport aspect ratio and zoom.
    pub fn scale(self) -> (f32, f32) {
        let aspect = self.aspect.max(0.25);
        let zoom = self.zoom.clamp(0.25, 1.0);
        let sx = (Self::REFERENCE_ASPECT / aspect).min(1.0) * zoom;
        let sy = (aspect / Self::REFERENCE_ASPECT).min(1.0) * zoom;
        (sx, sy)
    }

    /// Orthographic camera matrix centering the 16:9 canvas without stretching fonts or clipping panels.
    pub fn projection(self) -> Mat4 {
        let (sx, sy) = self.scale();
        Mat4::from_scale(Vec3::new(sx, sy, 1.0))
    }

    /// Maps a raw normalized screen cursor point back into the 16:9 menu coordinate space.
    pub fn unproject(self, screen: ScreenPoint) -> ScreenPoint {
        let (sx, sy) = self.scale();
        screen.transfer(|x, y| ScreenPoint::new(x / sx, y / sy))
    }
}

/// Immutable Normalized Device Coordinate cursor point in [-1.0, 1.0].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenPoint {
    x: f32,
    y: f32,
}

impl ScreenPoint {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub const fn center() -> Self {
        Self::new(0.0, 0.0)
    }

    pub fn horizontal_delta(self, previous: Self) -> f32 {
        self.x - previous.x
    }

    /// Transfers `(x, y)` to a collaborating closure without getters.
    pub fn transfer<R>(self, f: impl FnOnce(f32, f32) -> R) -> R {
        f(self.x, self.y)
    }

    /// Emits an aspect-corrected reticle crosshair staying symmetric on ultrawide and narrow viewports.
    pub fn emit_crosshair_for_aspect(self, aspect: f32, target: &mut dyn MeshTarget) {
        let sx = AspectCanvas::REFERENCE_ASPECT / aspect.max(0.5);
        let (core, rim) = (Vec3::new(0.96, 0.94, 0.84), Vec3::new(0.08, 0.10, 0.14));
        ScreenBounds::new(self.x - 0.0028 * sx, self.y - 0.0048, self.x + 0.0028 * sx, self.y + 0.0048)
            .emit_framed(core, rim, 0.0014, target);
        ScreenBounds::new(self.x - 0.022 * sx, self.y - 0.0022, self.x - 0.008 * sx, self.y + 0.0022)
            .emit_framed(core, rim, 0.0014, target);
        ScreenBounds::new(self.x + 0.008 * sx, self.y - 0.0022, self.x + 0.022 * sx, self.y + 0.0022)
            .emit_framed(core, rim, 0.0014, target);
        ScreenBounds::new(self.x - 0.0014 * sx, self.y - 0.036, self.x + 0.0014 * sx, self.y - 0.013)
            .emit_framed(core, rim, 0.0014, target);
        ScreenBounds::new(self.x - 0.0014 * sx, self.y + 0.013, self.x + 0.0014 * sx, self.y + 0.036)
            .emit_framed(core, rim, 0.0014, target);
    }
}

/// Axis-aligned Normalized Device Coordinate rectangle capable of hit-testing and self-drawing.
#[derive(Clone, Copy, Debug)]
pub struct ScreenBounds {
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
}

impl ScreenBounds {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Self {
        Self { min_x, min_y, max_x, max_y }
    }

    pub fn contains(&self, pt: ScreenPoint) -> bool {
        pt.x >= self.min_x && pt.x <= self.max_x && pt.y >= self.min_y && pt.y <= self.max_y
    }

    pub fn center_x(&self) -> f32 {
        (self.min_x + self.max_x) * 0.5
    }

    pub fn center_y(&self) -> f32 {
        (self.min_y + self.max_y) * 0.5
    }

    /// Transfers `(min_x, min_y, max_x, max_y)` to a collaborating closure without exposing raw fields.
    pub fn transfer<R>(&self, f: impl FnOnce(f32, f32, f32, f32) -> R) -> R {
        f(self.min_x, self.min_y, self.max_x, self.max_y)
    }

    pub fn emit_fill(&self, color: Vec3, target: &mut dyn MeshTarget) {
        target.push_quad(Quad::new(
            Vec3::new(self.min_x, self.min_y, 0.0),
            Vec3::new(self.max_x, self.min_y, 0.0),
            Vec3::new(self.max_x, self.max_y, 0.0),
            Vec3::new(self.min_x, self.max_y, 0.0),
            Vec3::Z,
            color,
        ));
    }

    pub fn emit_framed(&self, fill: Vec3, rim: Vec3, border: f32, target: &mut dyn MeshTarget) {
        Self::new(
            self.min_x - border,
            self.min_y - border,
            self.max_x + border,
            self.max_y + border,
        )
        .emit_fill(rim, target);
        self.emit_fill(fill, target);
    }

    pub fn emit_outline(&self, color: Vec3, border_x: f32, border_y: f32, target: &mut dyn MeshTarget) {
        let (ox0, oy0, ox1, oy1) = (
            self.min_x - border_x,
            self.min_y - border_y,
            self.max_x + border_x,
            self.max_y + border_y,
        );
        Self::new(ox0, self.max_y, ox1, oy1).emit_fill(color, target);
        Self::new(ox0, oy0, ox1, self.min_y).emit_fill(color, target);
        Self::new(ox0, self.min_y, self.min_x, self.max_y).emit_fill(color, target);
        Self::new(self.max_x, self.min_y, ox1, self.max_y).emit_fill(color, target);
    }

    pub fn emit_button(
        &self,
        label: &str,
        pointer: ScreenPoint,
        fill: Vec3,
        selected: bool,
        target: &mut dyn MeshTarget,
    ) {
        let hovered = self.contains(pointer);
        let active_fill = if selected {
            (fill * 1.45).clamp(Vec3::ZERO, Vec3::ONE)
        } else if hovered {
            (fill * 1.25).clamp(Vec3::ZERO, Vec3::ONE)
        } else {
            fill
        };
        let rim = if selected {
            Vec3::new(0.95, 0.78, 0.28)
        } else if hovered {
            Vec3::new(0.75, 0.82, 0.90)
        } else {
            Vec3::new(0.26, 0.30, 0.36)
        };
        self.emit_framed(active_fill, rim, 0.006, target);
        let text_col = if selected {
            Vec3::new(1.0, 0.96, 0.78)
        } else {
            Vec3::new(0.94, 0.95, 0.97)
        };
        let avail = (self.max_x - self.min_x - 0.022).max(0.04);
        FittedInk::new(PixelStamp::caption(text_col), avail)
            .emit_centered(label, self.center_x(), self.center_y(), target);
    }

    pub fn emit_swatch(
        &self,
        label: &str,
        pointer: ScreenPoint,
        swatch_col: Vec3,
        selected: bool,
        target: &mut dyn MeshTarget,
    ) {
        let hovered = self.contains(pointer);
        let rim = if selected {
            Vec3::new(0.98, 0.84, 0.25)
        } else if hovered {
            Vec3::new(0.90, 0.92, 0.96)
        } else {
            Vec3::new(0.22, 0.24, 0.28)
        };
        let border = if selected { 0.010 } else { 0.005 };
        self.emit_framed(swatch_col, rim, border, target);
        let luma = swatch_col.dot(Vec3::new(0.299, 0.587, 0.114));
        let text_col = if luma > 0.55 {
            Vec3::new(0.12, 0.10, 0.08)
        } else {
            Vec3::new(0.96, 0.94, 0.90)
        };
        let avail = (self.max_x - self.min_x - 0.018).max(0.04);
        FittedInk::new(PixelStamp::caption(text_col), avail)
            .emit_centered(label, self.center_x(), self.center_y(), target);
    }

    pub fn emit_gauge(&self, label: &str, ratio: f32, fill: Vec3, target: &mut dyn MeshTarget) {
        self.emit_framed(Vec3::new(0.11, 0.13, 0.17), Vec3::new(0.25, 0.29, 0.35), 0.004, target);
        let clamped = ratio.clamp(0.05, 1.0);
        let fill_max_x = self.min_x + (self.max_x - self.min_x) * clamped;
        Self::new(self.min_x, self.min_y, fill_max_x, self.max_y).emit_fill(fill, target);
        let avail = (self.max_x - self.min_x - 0.016).max(0.04);
        FittedInk::new(PixelStamp::caption(Vec3::new(0.95, 0.96, 0.98)), avail)
            .emit_centered(label, self.center_x(), self.center_y(), target);
    }
}
