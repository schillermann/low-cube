use glam::Vec3;
use world::{
    CockpitScreen, CraftBlueprint, CraftPose, MeshTarget, Quad, SignInscription, VesselSink,
    WallDisplayBoard,
};
use crate::attire::LimbFrame;
use crate::menu::{PixelStamp, TextInk};

const OBSIDIAN: Vec3 = Vec3::new(0.014, 0.026, 0.052);
const MAX_TEXT_DIST_SQ: f32 = 26.0 * 26.0;
const EDIT_HINT_DIST_SQ: f32 = 5.5 * 5.5;
const GLYPH_HEIGHT_FACTOR: f32 = 8.4;

/// Reusable 3D world-space flatscreen surface built over `CockpitScreen` and `LimbFrame` (`3` private fields).
pub(super) struct DigitalCanvas {
    frame: LimbFrame,
    span: (f32, f32),
    normal: Vec3,
}

impl DigitalCanvas {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(frame: LimbFrame, span: (f32, f32), normal: Vec3) -> Self {
        Self { frame, span, normal }
    }

    pub(super) fn from_screen(pane: CockpitScreen) -> Self {
        let normal = pane.inward_normal();
        let frame = LimbFrame::new(pane.center(), pane.right_axis(), pane.up_axis(), normal);
        Self::new(frame, (pane.width() * 0.5, pane.height() * 0.5), normal)
    }

    pub(super) const fn half_span(&self) -> (f32, f32) {
        self.span
    }

    pub(super) fn paint_with(&self, layer: &dyn ScreenLayer, target: &mut dyn MeshTarget) {
        layer.paint(self, target);
    }

    pub(super) fn fill_rect(
        &self,
        bounds: [f32; 4],
        z: f32,
        color: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let [x0, y0, x1, y1] = bounds;
        target.push_quad(Quad::glowing(
            self.frame.point(x0, y0, z),
            self.frame.point(x1, y0, z),
            self.frame.point(x1, y1, z),
            self.frame.point(x0, y1, z),
            self.normal,
            color,
            glow,
        ));
    }

    pub(super) fn outline_rect(
        &self,
        bounds: [f32; 4],
        thickness: f32,
        z: f32,
        color: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let [x0, y0, x1, y1] = bounds;
        self.fill_rect([x0, y0, x1, y0 + thickness], z, color, glow, target);
        self.fill_rect([x0, y1 - thickness, x1, y1], z, color, glow, target);
        self.fill_rect([x0, y0, x0 + thickness, y1], z, color, glow, target);
        self.fill_rect([x1 - thickness, y0, x1, y1], z, color, glow, target);
    }

    pub(super) fn stamp_fitted(
        &self,
        text: &str,
        cx: f32,
        cy: f32,
        max_w: f32,
        max_scale: f32,
        color: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        if text.is_empty() {
            return;
        }
        let raw_w = PixelStamp::new(max_scale, max_scale, color).width_of(text);
        let scale = if raw_w > max_w && raw_w > 1e-5 { max_scale * (max_w / raw_w) } else { max_scale };
        PixelStamp::new(scale, scale, color).emit_on_frame(text, cx, cy, 0.0038, &self.frame, target);
    }

    fn stamp_line(&self, text: &str, cy: f32, scale: f32, color: Vec3, target: &mut dyn MeshTarget) {
        if !text.is_empty() {
            PixelStamp::new(scale, scale, color).emit_on_frame(text, 0.0, cy, 0.0038, &self.frame, target);
        }
    }
}

/// Focused 1-method object-safe contract for composable 3D digital display layers and decorators.
pub(super) trait ScreenLayer {
    fn paint(&self, canvas: &DigitalCanvas, target: &mut dyn MeshTarget);
}

/// Origin `ScreenLayer` painting the opaque dark obsidian backing and glowing screen well (`1` field).
pub(super) struct ObsidianWell {
    well: Vec3,
}

impl ObsidianWell {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(well: Vec3) -> Self {
        Self { well }
    }
}

impl ScreenLayer for ObsidianWell {
    fn paint(&self, canvas: &DigitalCanvas, target: &mut dyn MeshTarget) {
        let (hw, hh) = canvas.half_span();
        canvas.fill_rect([-hw, -hh, hw, hh], 0.0, OBSIDIAN, 0.42, target);
        canvas.fill_rect([-hw + 0.010, -hh + 0.010, hw - 0.010, hh - 0.010], 0.001, self.well, 0.70, target);
    }
}

/// `ScreenLayer` decorator framing an underlying screen surface with a glowing accent bezel (`2` fields).
pub(super) struct GlowingBezel<L> {
    origin: L,
    accent: Vec3,
}

impl<L> GlowingBezel<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: L, accent: Vec3) -> Self {
        Self { origin, accent }
    }
}

impl<L: ScreenLayer> ScreenLayer for GlowingBezel<L> {
    fn paint(&self, canvas: &DigitalCanvas, target: &mut dyn MeshTarget) {
        self.origin.paint(canvas, target);
        let (hw, hh) = canvas.half_span();
        canvas.outline_rect([-hw + 0.004, -hh + 0.004, hw - 0.004, hh - 0.004], 0.006, 0.0018, self.accent, 0.94, target);
    }
}

/// Flat composite `ScreenLayer` painting an explicit slice of layers without deep generic nesting (`1` field).
pub(super) struct ScreenLayers<'a> {
    layers: &'a [&'a dyn ScreenLayer],
}

impl<'a> ScreenLayers<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(layers: &'a [&'a dyn ScreenLayer]) -> Self {
        Self { layers }
    }
}

impl ScreenLayer for ScreenLayers<'_> {
    fn paint(&self, canvas: &DigitalCanvas, target: &mut dyn MeshTarget) {
        for layer in self.layers {
            layer.paint(canvas, target);
        }
    }
}

/// `ScreenLayer` rendering distance-culled, auto-scaled multi-line MTSDF player text (`2` private fields).
struct AutoTextLayer<'a> {
    inscription: &'a SignInscription,
    dist_sq: f32,
}

impl<'a> AutoTextLayer<'a> {
    const fn new(inscription: &'a SignInscription, dist_sq: f32) -> Self {
        Self { inscription, dist_sq }
    }
}

impl ScreenLayer for AutoTextLayer<'_> {
    fn paint(&self, canvas: &DigitalCanvas, target: &mut dyn MeshTarget) {
        if self.dist_sq > MAX_TEXT_DIST_SQ {
            return;
        }
        self.inscription.present(|raw, tone| {
            let (accent, _, ink) = tone.palette();
            let (hw, hh) = canvas.half_span();
            if raw.trim().is_empty() {
                if self.dist_sq <= EDIT_HINT_DIST_SQ {
                    canvas.stamp_fitted("CLICK: WRITE", 0.0, 0.0, hw * 1.70, 0.0034, accent * 0.78, target);
                }
                return;
            }
            let lines: Vec<&str> = raw.split('\n').map(str::trim_end).collect();
            let line_count = lines.len().max(1);
            let avail_w = (hw * 2.0 - 0.044).max(0.08);
            let avail_h = (hh * 2.0 - 0.044).max(0.08);
            let unit = PixelStamp::new(1.0, 1.0, ink);
            let widest = lines.iter().map(|l| unit.width_of(l)).fold(0.0_f32, f32::max).max(1.0);
            let line_pitch_units = GLYPH_HEIGHT_FACTOR * 1.32;
            let scale = (avail_w / widest)
                .min(avail_h / ((line_count as f32) * line_pitch_units))
                .clamp(0.0018, 0.0115);
            let pitch = scale * line_pitch_units;
            let start_y = ((line_count as f32) - 1.0) * 0.5 * pitch;
            for (idx, line) in lines.iter().enumerate() {
                canvas.stamp_line(line, start_y - (idx as f32) * pitch, scale, ink, target);
            }
        });
    }
}

/// Named Domain Envelope assembling a framed auto-scaling player `WallDisplayBoard` (`2` private fields).
pub(super) struct WallDisplayFace<'a> {
    board: &'a WallDisplayBoard,
    viewer: Vec3,
}

impl<'a> WallDisplayFace<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(board: &'a WallDisplayBoard, viewer: Vec3) -> Self {
        Self { board, viewer }
    }

    pub(super) fn emit(&self, target: &mut dyn MeshTarget) {
        self.board.transfer(|screen, inscription| {
            let (accent, well, _) = inscription.present(|_, tone| tone.palette());
            let bezel = GlowingBezel::new(ObsidianWell::new(well), accent);
            let text = AutoTextLayer::new(inscription, (screen.center() - self.viewer).length_squared());
            let layers: [&dyn ScreenLayer; 2] = [&bezel, &text];
            DigitalCanvas::from_screen(screen).paint_with(&ScreenLayers::new(&layers), target);
        });
    }
}

/// `VesselSink` decorator harvesting shipboard `WallDisplay` panels alongside standard vessel submission (`3` fields).
pub(super) struct VesselDisplayTap<'a> {
    inner: &'a mut dyn VesselSink,
    viewer: Vec3,
    boards: &'a mut Vec<WallDisplayBoard>,
}

impl<'a> VesselDisplayTap<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(
        inner: &'a mut dyn VesselSink,
        viewer: Vec3,
        boards: &'a mut Vec<WallDisplayBoard>,
    ) -> Self {
        Self { inner, viewer, boards }
    }
}

impl VesselSink for VesselDisplayTap<'_> {
    fn receive_vessel(&mut self, blueprint: &CraftBlueprint, pose: CraftPose) {
        if (pose.origin() - self.viewer).length_squared() <= 64.0 * 64.0 {
            blueprint.collect_wall_displays(pose, self.boards);
        }
        self.inner.receive_vessel(blueprint, pose);
    }
}
