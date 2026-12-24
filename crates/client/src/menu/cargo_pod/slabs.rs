use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::attire::{HeldRelic, LimbFrame};
use crate::holo_slate::{DaylightInk, GlassSlab, SlabContour, SlabInk, TabletInk};
use super::bay::StorageKind;
use super::transfer::TabletFocus;

const FOCUS_PILL_GLOW: f32 = -8.38;
const PILL_GLOW: f32 = -8.46;
const SLOT_WELL_GLOW: f32 = -8.56;
const CYAN: Vec3 = Vec3::new(0.24, 0.88, 1.00);
const ICE: Vec3 = Vec3::new(0.92, 0.98, 1.00);
const AMBER: Vec3 = Vec3::new(1.00, 0.68, 0.22);
const EMERALD: Vec3 = Vec3::new(0.26, 0.96, 0.62);

/// Local tablet-plane rectangle encapsulating hit-testing and glowing glass quad emission (`1` field).
#[derive(Clone, Copy)]
pub(super) struct SlabRect {
    bounds: (f32, f32, f32, f32),
}

impl SlabRect {
    const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { bounds: (x0, y0, x1, y1) }
    }

    pub(super) fn row(contour: SlabContour, pod_col: bool, idx: usize) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let (x0, x1) = if pod_col { (0.014, rx - 0.022) } else { (-rx + 0.022, -0.014) };
        let cy = ry - 0.074 - (idx as f32) * 0.030;
        Self::new(x0, cy - 0.0125, x1, cy + 0.0125)
    }

    pub(super) fn button(contour: SlabContour, slot: usize) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let usable = rx * 2.0 - 0.044;
        let gap = 0.012;
        let w = (usable - gap * 3.0) * 0.25;
        let x0 = -rx + 0.022 + (slot as f32) * (w + gap);
        let y0 = -ry + 0.038;
        Self::new(x0, y0, x0 + w, y0 + 0.028)
    }

    pub(super) fn contains(self, pt: (f32, f32)) -> bool {
        let (x0, y0, x1, y1) = self.bounds;
        pt.0 >= x0 && pt.0 <= x1 && pt.1 >= y0 && pt.1 <= y1
    }

    fn center(self) -> (f32, f32) {
        let (x0, y0, x1, y1) = self.bounds;
        ((x0 + x1) * 0.5, (y0 + y1) * 0.5)
    }

    fn edges(self) -> (f32, f32) {
        (self.bounds.0, self.bounds.2)
    }

    fn emit_glow(self, slate: &LimbFrame, normal: Vec3, z: f32, col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = self.bounds;
        target.push_quad(Quad::glowing(
            slate.point(x0, y0, z),
            slate.point(x1, y0, z),
            slate.point(x1, y1, z),
            slate.point(x0, y1, z),
            normal,
            col,
            glow,
        ));
    }
}

/// `GlassSlab` layer stamping the container title, satchel tonnage, and live slot capacity readout (`3` fields).
pub(super) struct CargoHeaderSlab {
    contour: SlabContour,
    kind: StorageKind,
    stats: (f32, usize),
}

impl CargoHeaderSlab {
    pub(super) const fn new(contour: SlabContour, kind: StorageKind, stats: (f32, usize)) -> Self {
        Self { contour, kind, stats }
    }
}

impl GlassSlab for CargoHeaderSlab {
    fn emit(&self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let (_, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let (tonnage, used) = self.stats;
        let limit = self.kind.slot_limit();
        let title = format!(
            "{}  //  SATCHEL {:.1}T   {} {}/{} SLOTS",
            self.kind.header_title(),
            tonnage,
            self.kind.short_tag(),
            used,
            limit,
        );
        DaylightInk::new(SlabInk::heading(ICE)).center(&title, -0.024, ry - 0.022, slate, target);
    }
}

/// `GlassSlab` layer painting one inventory column (`EVA SATCHEL` or container slots) (`4` fields).
pub(super) struct CargoColumnSlab<'a> {
    contour: SlabContour,
    items: &'a [(HeldRelic, u32)],
    slot_cap: Option<usize>,
    meta: (&'static str, bool, TabletFocus, (f32, f32)),
}

impl<'a> CargoColumnSlab<'a> {
    pub(super) const fn new(
        contour: SlabContour,
        items: &'a [(HeldRelic, u32)],
        slot_cap: Option<usize>,
        meta: (&'static str, bool, TabletFocus, (f32, f32)),
    ) -> Self {
        Self { contour, items, slot_cap, meta }
    }
}

impl GlassSlab for CargoColumnSlab<'_> {
    fn emit(&self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let (title, pod_col, focus, pt) = self.meta;
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(slate);
        let (x0, x1) = if pod_col { (0.014, rx - 0.022) } else { (-rx + 0.022, -0.014) };
        let head_col = if focus.on_column(pod_col) { CYAN } else { Vec3::new(0.56, 0.78, 0.92) };
        DaylightInk::new(SlabInk::body(head_col)).center(title, (x0 + x1) * 0.5, ry - 0.050, slate, target);

        for (idx, &(relic, qty)) in self.items.iter().enumerate() {
            let rect = SlabRect::row(self.contour, pod_col, idx);
            let focused = focus.highlights(pod_col, idx) || rect.contains(pt);
            let (bg, glow, ink) = if focused {
                (Vec3::new(0.16, 0.44, 0.72), FOCUS_PILL_GLOW, AMBER)
            } else {
                (Vec3::new(0.05, 0.14, 0.24), PILL_GLOW, ICE)
            };
            rect.emit_glow(slate, normal, 0.0138, bg, glow, target);
            let (_, cy) = rect.center();
            let (left, right) = rect.edges();
            DaylightInk::new(SlabInk::row(ink)).left(relic.title(), left + 0.010, cy, slate, target);
            DaylightInk::new(SlabInk::row(if focused { ICE } else { CYAN }))
                .right(&format!("X{qty}"), right - 0.010, cy, slate, target);
        }
        if let Some(limit) = self.slot_cap {
            for idx in self.items.len()..limit {
                let rect = SlabRect::row(self.contour, pod_col, idx);
                rect.emit_glow(slate, normal, 0.0136, Vec3::new(0.02, 0.06, 0.11), SLOT_WELL_GLOW, target);
                let (cx, cy) = rect.center();
                DaylightInk::new(SlabInk::meta(Vec3::new(0.36, 0.56, 0.70))).center("OPEN SLOT", cx, cy, slate, target);
            }
        } else if self.items.is_empty() {
            DaylightInk::new(SlabInk::meta(Vec3::new(0.46, 0.66, 0.80)))
                .center("EMPTY", (x0 + x1) * 0.5, 0.01, slate, target);
        }
    }
}

/// `GlassSlab` layer painting the 4 bottom quick-transfer pills and keybinding hint (`2` fields).
pub(super) struct CargoActionBarSlab {
    contour: SlabContour,
    pointer: (f32, f32),
}

impl CargoActionBarSlab {
    pub(super) const fn new(contour: SlabContour, pointer: (f32, f32)) -> Self {
        Self { contour, pointer }
    }
}

impl GlassSlab for CargoActionBarSlab {
    fn emit(&self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let (_, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(slate);
        for (slot, label, col) in [
            (0, "STOW CARGO", AMBER),
            (1, "STOW ALL", CYAN),
            (2, "TAKE ALL", EMERALD),
            (3, "CLOSE", ICE),
        ] {
            let rect = SlabRect::button(self.contour, slot);
            let hovered = rect.contains(self.pointer);
            let bg = if hovered { Vec3::new(0.20, 0.50, 0.80) } else { Vec3::new(0.08, 0.22, 0.36) };
            rect.emit_glow(slate, normal, 0.0142, bg, if hovered { FOCUS_PILL_GLOW } else { PILL_GLOW }, target);
            let (cx, cy) = rect.center();
            DaylightInk::new(SlabInk::meta(if hovered { ICE } else { col })).center(label, cx, cy, slate, target);
        }
        DaylightInk::new(SlabInk::meta(Vec3::new(0.56, 0.90, 1.0))).center(
            "WASD: SELECT  ENTER/CLICK: MOVE  [1] STOW CARGO  [2] ALL  [3] TAKE  ESC: CLOSE",
            0.0,
            -ry + 0.017,
            slate,
            target,
        );
    }
}
