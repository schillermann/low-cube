use glam::Vec3;
use engine::SDF_GLOW_BASE;
use world::{MeshTarget, Quad};
use crate::attire::LimbFrame;
use crate::holo_slate::{DaylightInk, GlassSlab, SlabContour, SlabInk, TabletInk};
use crate::menu::nostromo_button::{AMBER, COBALT, ICE_BLUE};

const RIBBON_WELL_GLOW: f32 = -8.68;
const RIBBON_LINE_GLOW: f32 = -8.30;
const FOOTER_PILL_GLOW: f32 = -8.62;
const SCANLINE_GLOW: f32 = -8.12;
const HAIRLINE_GLOW: f32 = -8.34;

fn clip_local_x(verts: [Vec3; 4], glow: f32, clip_x: f32) -> Option<[Vec3; 4]> {
    let min_x = verts.iter().map(|v| v.x).fold(f32::INFINITY, f32::min);
    let max_x = verts.iter().map(|v| v.x).fold(f32::NEG_INFINITY, f32::max);
    if max_x <= -clip_x || min_x >= clip_x {
        return None;
    }
    let axis_aligned = (verts[0].x - verts[3].x).abs() < 1e-5 && (verts[1].x - verts[2].x).abs() < 1e-5;
    if glow <= SDF_GLOW_BASE + 0.5 || !axis_aligned {
        return Some(verts);
    }
    let clamped = verts.map(|v| Vec3::new(v.x.clamp(-clip_x, clip_x), v.y, v.z));
    let new_min = clamped.iter().map(|v| v.x).fold(f32::INFINITY, f32::min);
    let new_max = clamped.iter().map(|v| v.x).fold(f32::NEG_INFINITY, f32::max);
    (new_max - new_min > 1e-4).then_some(clamped)
}

/// `MeshTarget` decorator shifting and bezel-clipping native local-space 3D tablet quads during a swipe (`3` fields).
pub(super) struct ClippedTabletTarget<'a> {
    origin: &'a mut dyn MeshTarget,
    frame: LimbFrame,
    slide_and_clip: (f32, f32),
}

impl<'a> ClippedTabletTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(origin: &'a mut dyn MeshTarget, frame: LimbFrame, slide_and_clip: (f32, f32)) -> Self {
        Self { origin, frame, slide_and_clip }
    }
}

impl MeshTarget for ClippedTabletTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let (offset_x, clip_x) = self.slide_and_clip;
        let glow = quad.radiate(|g| g);
        let holo = quad.holographic();
        quad.transfer(|v0, v1, v2, v3, normal, color| {
            let shifted = [v0, v1, v2, v3].map(|v| Vec3::new(v.x + offset_x, v.y, v.z));
            let Some(clipped) = clip_local_x(shifted, glow, clip_x) else {
                return;
            };
            let world = clipped.map(|v| self.frame.point(v.x, v.y, v.z));
            let base = Quad::glowing(world[0], world[1], world[2], world[3], normal, color, glow);
            let emitted = if holo { base.as_hologram() } else { base };
            self.origin.push_quad(emitted);
        });
    }
}

/// Nostromo CRT section title ribbon, subtle phosphor scanlines, and footer stamped on submenu pages (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SubmenuRibbonSlab {
    contour: SlabContour,
    accent: Vec3,
    banner: (&'static str, &'static str),
}

impl SubmenuRibbonSlab {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(contour: SlabContour, accent: Vec3, banner: (&'static str, &'static str)) -> Self {
        Self { contour, accent, banner }
    }
}

impl GlassSlab for SubmenuRibbonSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let (rx, ry) = self.contour.measure(|x, y| (x, y));
        let normal = self.contour.normal_on(frame);
        let (x0, x1) = (-rx + 0.014, rx - 0.014);
        let (y0, y1) = (ry - 0.102, ry - 0.048);
        let footer_y = -ry + 0.020;
        let (foot_x0, foot_x1) = (x0, rx - 0.024);
        for (rect, z, color, glow) in [
            ((x0, y0, x1, y1), 0.0154, Vec3::new(0.010, 0.045, 0.068), RIBBON_WELL_GLOW),
            ((x0, y1 - 0.0022, x1, y1), 0.0148, self.accent, RIBBON_LINE_GLOW),
            ((x0, y1 - 0.0052, x1, y1 - 0.0040), 0.0148, self.accent * 0.65, HAIRLINE_GLOW),
            ((x0, y0, x1, y0 + 0.0022), 0.0148, self.accent * 0.85, RIBBON_LINE_GLOW),
            ((x0, 0.064, x1, 0.067), 0.0150, ICE_BLUE, SCANLINE_GLOW),
            ((x0, -0.008, x1, -0.005), 0.0150, ICE_BLUE, SCANLINE_GLOW),
            ((x0, -0.080, x1, -0.077), 0.0150, ICE_BLUE, SCANLINE_GLOW),
            ((x0, -0.152, x1, -0.149), 0.0150, ICE_BLUE, SCANLINE_GLOW),
            ((foot_x0, footer_y - 0.011, foot_x1, footer_y + 0.011), 0.0152, Vec3::new(0.012, 0.052, 0.078), FOOTER_PILL_GLOW),
        ] {
            target.push_quad(Quad::glowing(
                frame.point(rect.0, rect.1, z),
                frame.point(rect.2, rect.1, z),
                frame.point(rect.2, rect.3, z),
                frame.point(rect.0, rect.3, z),
                normal,
                color,
                glow,
            ));
        }
        let (tag, title) = self.banner;
        DaylightInk::new(SlabInk::row(AMBER)).center(tag, 0.0, y1 - 0.016, frame, target);
        DaylightInk::new(SlabInk::dossier(COBALT)).center(title, 0.0, y0 + 0.016, frame, target);
        DaylightInk::new(SlabInk::row(ICE_BLUE)).center("[ESC] BACK", (foot_x0 + foot_x1) * 0.5, footer_y, frame, target);
    }
}
