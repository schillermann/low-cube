use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::attire::LimbFrame;

const GLASS_FRONT_Z: f32 = 0.0170;
const GLASS_BACK_Z: f32 = 0.0205;
const CLEAR_GLASS_GLOW: f32 = -8.09;
const FROSTED_GLASS_GLOW: f32 = -8.35;
const EDGE_WALL_GLOW: f32 = -8.26;
const EDGE_RIM_GLOW: f32 = -8.22;
const SMOKY_WELL_GLOW: f32 = -8.52;
const HAIRLINE_GLOW: f32 = -8.36;

/// Focused contract emitting a frameless Expanse-style physical glass slab onto a 3D frame.
pub trait GlassSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget);
}

/// Stepped 8-vertex Expanse hand-terminal contour (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub struct SlabContour {
    half_width: f32,
    half_height: f32,
    notch_inset: f32,
    notch_y_and_slope: (f32, f32),
}

impl SlabContour {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        half_width: f32,
        half_height: f32,
        notch_inset: f32,
        notch_y_and_slope: (f32, f32),
    ) -> Self {
        Self { half_width, half_height, notch_inset, notch_y_and_slope }
    }

    /// Ergonomic Expanse hand-terminal silhouette with stepped right-edge grip notch.
    pub const fn expanse(half_width: f32, half_height: f32) -> Self {
        Self::new(half_width, half_height, 0.028, (-0.042, 0.024))
    }

    /// Unified handheld glass slab silhouette shared by Inventory, Crafting, and Controls tablets.
    pub const fn handheld() -> Self {
        Self::expanse(0.310, 0.195)
    }

    /// Sleek Expanse hand-terminal contour with compact grip notch for menu tablet pages.
    pub const fn terminal(half_width: f32, half_height: f32) -> Self {
        Self::new(half_width, half_height, 0.012, (-0.068, 0.022))
    }

    /// Unified rigid Nostromo MU-TH-UR hand-terminal silhouette shared across every menu & submenu page (`0.340 × 0.228 m`).
    pub const fn menu_terminal() -> Self {
        Self::terminal(0.340, 0.228)
    }

    /// Feeds encapsulated half-extents to a consumer without exposing raw getters.
    pub(crate) fn measure<T>(&self, consumer: impl FnOnce(f32, f32) -> T) -> T {
        consumer(self.half_width, self.half_height)
    }

    fn perimeter(&self) -> [(f32, f32); 8] {
        let (rx, ry) = (self.half_width, self.half_height);
        let (ny, slope) = self.notch_y_and_slope;
        let corner = 0.016;
        let right_low = rx - self.notch_inset;
        [
            (-rx, -ry),
            (right_low, -ry),
            (right_low, ny - slope),
            (rx, ny),
            (rx, ry - corner),
            (rx - corner, ry),
            (-rx + corner, ry),
            (-rx, ry - corner),
        ]
    }

    pub(crate) fn normal_on(&self, frame: &LimbFrame) -> Vec3 {
        let _ = self;
        (frame.point(0.0, 1.0, 0.0) - frame.point(0.0, 0.0, 0.0))
            .cross(frame.point(1.0, 0.0, 0.0) - frame.point(0.0, 0.0, 0.0))
            .normalize_or_zero()
    }
}

/// Core frameless glass plate composed of four non-overlapping translucent bands (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct CrystalPlate {
    contour: SlabContour,
    tint: Vec3,
    glow: f32,
}

impl CrystalPlate {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn tinted(contour: SlabContour, tint: Vec3, glow: f32) -> Self {
        Self { contour, tint, glow }
    }

    /// Secondary constructor for clear-glass tint using the standard translucent glass alpha.
    pub const fn new(contour: SlabContour, tint: Vec3) -> Self {
        Self::tinted(contour, tint, CLEAR_GLASS_GLOW)
    }

    /// Crystal-clear cool-tinted Expanse glass pane.
    pub const fn expanse(contour: SlabContour) -> Self {
        Self::new(contour, Vec3::new(0.46, 0.78, 0.92))
    }

    /// Milky frosted blue-tinted glass housing plate for the Main Menu hand-terminal.
    pub const fn nostromo(contour: SlabContour) -> Self {
        Self::tinted(contour, Vec3::new(0.54, 0.68, 0.84), FROSTED_GLASS_GLOW)
    }
}

impl GlassSlab for CrystalPlate {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let p = self.contour.perimeter();
        let normal = self.contour.normal_on(frame);
        let left = self.contour.measure(|rx, _| -rx);
        let bands = [
            (p[7], p[4], p[5], p[6]),
            ((left, p[3].1), p[3], p[4], p[7]),
            ((left, p[2].1), p[2], p[3], (left, p[3].1)),
            (p[0], p[1], p[2], (left, p[2].1)),
        ];
        for (a, b, c, d) in bands {
            target.push_quad(Quad::glowing(
                frame.point(a.0, a.1, GLASS_BACK_Z),
                frame.point(b.0, b.1, GLASS_BACK_Z),
                frame.point(c.0, c.1, GLASS_BACK_Z),
                frame.point(d.0, d.1, GLASS_BACK_Z),
                normal,
                self.tint,
                self.glow,
            ));
        }
    }
}

/// Decorator adding 3D physical beveled glass thickness walls and translucent Fresnel rim sheen (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct BeveledEdgeSlab<S> {
    origin: S,
    contour: SlabContour,
    rim_tint: Vec3,
}

impl<S> BeveledEdgeSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: S, contour: SlabContour, rim_tint: Vec3) -> Self {
        Self { origin, contour, rim_tint }
    }
}

impl<S: GlassSlab> GlassSlab for BeveledEdgeSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let pts = self.contour.perimeter();
        let face_n = self.contour.normal_on(frame);
        let rim_width = 0.0014;
        for idx in 0..pts.len() {
            let a = pts[idx];
            let b = pts[(idx + 1) % pts.len()];
            let dir_x = b.0 - a.0;
            let dir_y = b.1 - a.1;
            let len = (dir_x * dir_x + dir_y * dir_y).sqrt().max(1e-5);
            let in_x = (-dir_y / len) * rim_width;
            let in_y = (dir_x / len) * rim_width;

            let fa = frame.point(a.0, a.1, GLASS_FRONT_Z);
            let fb = frame.point(b.0, b.1, GLASS_FRONT_Z);
            let bb = frame.point(b.0, b.1, GLASS_BACK_Z);
            let ba = frame.point(a.0, a.1, GLASS_BACK_Z);
            let side_n = (fb - fa).cross(ba - fa).normalize_or_zero();
            target.push_quad(Quad::glowing(
                fa,
                fb,
                bb,
                ba,
                side_n,
                self.rim_tint * 0.88,
                EDGE_WALL_GLOW,
            ));

            target.push_quad(Quad::glowing(
                frame.point(a.0, a.1, GLASS_FRONT_Z - 0.0002),
                frame.point(b.0, b.1, GLASS_FRONT_Z - 0.0002),
                frame.point(b.0 + in_x, b.1 + in_y, GLASS_FRONT_Z - 0.0002),
                frame.point(a.0 + in_x, a.1 + in_y, GLASS_FRONT_Z - 0.0002),
                face_n,
                self.rim_tint,
                EDGE_RIM_GLOW,
            ));
        }
    }
}

/// Decorator mounting luminous Expanse micro-diodes along the physical glass edge (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct EdgeDiodeSlab<S> {
    origin: S,
    contour: SlabContour,
    accent: Vec3,
}

impl<S> EdgeDiodeSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: S, contour: SlabContour, accent: Vec3) -> Self {
        Self { origin, contour, accent }
    }
}

impl<S: GlassSlab> GlassSlab for EdgeDiodeSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(frame);
        let diodes = [
            (rx - 0.003, ry - 0.052, rx + 0.001, ry - 0.026, self.accent),
            (rx - 0.003, ry - 0.066, rx + 0.001, ry - 0.058, Vec3::new(1.0, 0.62, 0.18)),
            (rx - 0.003, ry - 0.078, rx + 0.001, ry - 0.071, Vec3::new(0.28, 0.95, 0.64)),
        ];
        for (x0, y0, x1, y1, color) in diodes {
            target.push_quad(Quad::glowing(
                frame.point(x0, y0, GLASS_FRONT_Z - 0.0006),
                frame.point(x1, y0, GLASS_FRONT_Z - 0.0006),
                frame.point(x1, y1, GLASS_FRONT_Z - 0.0006),
                frame.point(x0, y1, GLASS_FRONT_Z - 0.0006),
                normal,
                color,
                1.0,
            ));
        }
    }
}

/// Decorator layering smoky semi-transparent readability wells and hairline dividers onto clear glass (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct SmokyWellSlab<S> {
    origin: S,
    contour: SlabContour,
    accent: Vec3,
}

impl<S> SmokyWellSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: S, contour: SlabContour, accent: Vec3) -> Self {
        Self { origin, contour, accent }
    }
}

impl<S: GlassSlab> GlassSlab for SmokyWellSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(frame);
        let smoky = Vec3::new(0.02, 0.04, 0.06);
        let wells = [
            (-rx + 0.014, -ry + 0.036, 0.022, ry - 0.046),
            (0.036, -ry + 0.036, rx - 0.036, -0.050),
        ];
        for (x0, y0, x1, y1) in wells {
            target.push_quad(Quad::glowing(
                frame.point(x0, y0, 0.0155),
                frame.point(x1, y0, 0.0155),
                frame.point(x1, y1, 0.0155),
                frame.point(x0, y1, 0.0155),
                normal,
                smoky,
                SMOKY_WELL_GLOW,
            ));
        }
        let hairlines = [
            (-rx + 0.016, ry - 0.042, rx - 0.018, ry - 0.0405),
            (0.029, -ry + 0.036, 0.0305, ry - 0.048),
        ];
        for (x0, y0, x1, y1) in hairlines {
            target.push_quad(Quad::glowing(
                frame.point(x0, y0, 0.0152),
                frame.point(x1, y0, 0.0152),
                frame.point(x1, y1, 0.0152),
                frame.point(x0, y1, 0.0152),
                normal,
                self.accent * 0.72,
                HAIRLINE_GLOW,
            ));
        }
    }
}
