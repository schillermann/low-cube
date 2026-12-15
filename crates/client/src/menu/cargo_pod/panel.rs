use glam::{Mat4, Vec3};
use world::{MeshTarget, Quad, SatchelManifest};
use crate::attire::{BeltSatchel, EvaAttire, HeldRelic, LimbFrame};
use crate::holo_slate::{
    DaylightInk, FooterBandSlab, GlassSlab, HandheldGlassSlab, HeaderBandSlab, SlabContour,
    SlabInk, SmokyWellSlab, SteadyInkTarget, SteadyPaneTarget, SteadyRadianceTarget, TabletInk,
};
use crate::menu::widget::ScreenPoint;
use super::transfer::{CargoTransferAction, TabletFocus};

const TABLET_DISTANCE: f32 = 0.44;
const TABLET_FOV_DEG: f32 = 62.0;
const FOCUS_PILL_GLOW: f32 = -8.38;
const PILL_GLOW: f32 = -8.46;
const CYAN: Vec3 = Vec3::new(0.24, 0.88, 1.00);
const ICE: Vec3 = Vec3::new(0.92, 0.98, 1.00);
const AMBER: Vec3 = Vec3::new(1.00, 0.68, 0.22);
const EMERALD: Vec3 = Vec3::new(0.26, 0.96, 0.62);
const MAX_VISIBLE_ROWS: usize = 8;

/// Local tablet-plane rectangle encapsulating hit-testing and glowing glass quad emission (`1` field).
#[derive(Clone, Copy)]
struct SlabRect {
    bounds: (f32, f32, f32, f32),
}

impl SlabRect {
    const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { bounds: (x0, y0, x1, y1) }
    }

    fn row(contour: SlabContour, pod_col: bool, idx: usize) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let (x0, x1) = if pod_col { (0.014, rx - 0.022) } else { (-rx + 0.022, -0.014) };
        let cy = ry - 0.074 - (idx as f32) * 0.030;
        Self::new(x0, cy - 0.0125, x1, cy + 0.0125)
    }

    fn button(contour: SlabContour, slot: usize) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let usable = rx * 2.0 - 0.044;
        let gap = 0.012;
        let w = (usable - gap * 3.0) * 0.25;
        let x0 = -rx + 0.022 + (slot as f32) * (w + gap);
        let y0 = -ry + 0.038;
        Self::new(x0, y0, x0 + w, y0 + 0.028)
    }

    fn contains(self, pt: (f32, f32)) -> bool {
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

/// `GlassSlab` decorator stamping the Cargo Pod header title and live tonnage readout (`3` fields).
struct CargoHeaderSlab<S> {
    origin: S,
    contour: SlabContour,
    tonnage: (f32, f32),
}

impl<S> CargoHeaderSlab<S> {
    const fn new(origin: S, contour: SlabContour, tonnage: (f32, f32)) -> Self {
        Self { origin, contour, tonnage }
    }
}

impl<S: GlassSlab> GlassSlab for CargoHeaderSlab<S> {
    fn emit(&self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(slate, target);
        let (_, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let title = format!("CARGO POD  //  SATCHEL {:.1}T   POD {:.1}T", self.tonnage.0, self.tonnage.1);
        DaylightInk::new(SlabInk::heading(ICE)).center(&title, 0.0, ry - 0.022, slate, target);
    }
}

/// `GlassSlab` decorator painting one inventory column (`EVA SATCHEL` or `CARGO POD`) (`4` fields).
struct CargoColumnSlab<'a, S> {
    origin: S,
    contour: SlabContour,
    items: &'a [(HeldRelic, u32)],
    meta: (&'static str, bool, TabletFocus, (f32, f32)),
}

impl<'a, S> CargoColumnSlab<'a, S> {
    const fn new(
        origin: S,
        contour: SlabContour,
        items: &'a [(HeldRelic, u32)],
        meta: (&'static str, bool, TabletFocus, (f32, f32)),
    ) -> Self {
        Self { origin, contour, items, meta }
    }
}

impl<S: GlassSlab> GlassSlab for CargoColumnSlab<'_, S> {
    fn emit(&self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(slate, target);
        let (title, pod_col, focus, pt) = self.meta;
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(slate);
        let (x0, x1) = if pod_col { (0.014, rx - 0.022) } else { (-rx + 0.022, -0.014) };
        let head_col = if focus.on_column(pod_col) { CYAN } else { Vec3::new(0.56, 0.78, 0.92) };
        DaylightInk::new(SlabInk::body(head_col)).center(title, (x0 + x1) * 0.5, ry - 0.050, slate, target);

        if self.items.is_empty() {
            DaylightInk::new(SlabInk::meta(Vec3::new(0.46, 0.66, 0.80)))
                .center("EMPTY", (x0 + x1) * 0.5, 0.01, slate, target);
            return;
        }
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
    }
}

/// `GlassSlab` decorator painting the 4 bottom quick-transfer pills and keybinding hint (`3` fields).
struct CargoActionBarSlab<S> {
    origin: S,
    contour: SlabContour,
    pointer: (f32, f32),
}

impl<S> CargoActionBarSlab<S> {
    const fn new(origin: S, contour: SlabContour, pointer: (f32, f32)) -> Self {
        Self { origin, contour, pointer }
    }
}

impl<S: GlassSlab> GlassSlab for CargoActionBarSlab<S> {
    fn emit(&self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(slate, target);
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

/// Expanse handheld crystal glass tablet for `CargoPod` inventory transfers (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct CargoPodPanel {
    satchel: SatchelManifest,
    pod: SatchelManifest,
    focus: TabletFocus,
    pointer_aspect: (ScreenPoint, f32),
}

impl CargoPodPanel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        satchel: SatchelManifest,
        pod: SatchelManifest,
        focus: TabletFocus,
        pointer_aspect: (ScreenPoint, f32),
    ) -> Self {
        Self { satchel, pod, focus, pointer_aspect }
    }

    pub(super) fn projection(aspect: f32) -> Mat4 {
        Mat4::perspective_rh(TABLET_FOV_DEG.to_radians(), aspect.max(0.5), 0.05, 10.0)
    }

    fn tablet_pointer(&self) -> (f32, f32) {
        let (cursor, aspect) = self.pointer_aspect;
        let half_h = TABLET_DISTANCE * (TABLET_FOV_DEG.to_radians() * 0.5).tan();
        let half_w = half_h * aspect.max(0.5);
        cursor.transfer(|x, y| (x * half_w, y * half_h))
    }

    fn listed_items(&self, pod_col: bool) -> Vec<(HeldRelic, u32)> {
        let manifest = if pod_col { &self.pod } else { &self.satchel };
        HeldRelic::TRAY_ORDER
            .iter()
            .filter_map(|&relic| {
                let qty = manifest.count_of(relic.code());
                (qty > 0).then_some((relic, qty))
            })
            .take(MAX_VISIBLE_ROWS)
            .collect()
    }

    fn tonnage(&self, pod_col: bool) -> f32 {
        let manifest = if pod_col { self.pod } else { self.satchel };
        let (satchel, attire) = BeltSatchel::empty().apply_manifest(manifest, EvaAttire::astronaut());
        satchel.carried_burden(attire).ballast_tonnage()
    }

    pub(super) fn active_column_len(&self) -> usize {
        self.listed_items(self.focus.on_column(true)).len()
    }

    pub(super) fn confirm_selected(&self) -> CargoTransferAction {
        let left = self.listed_items(false);
        let right = self.listed_items(true);
        self.focus.select_action(&left, &right)
    }

    pub(super) fn resolve_click(&self) -> CargoTransferAction {
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        for (idx, (relic, _)) in self.listed_items(false).into_iter().enumerate() {
            if SlabRect::row(contour, false, idx).contains(pt) {
                return CargoTransferAction::DepositStack(relic.code());
            }
        }
        for (idx, (relic, _)) in self.listed_items(true).into_iter().enumerate() {
            if SlabRect::row(contour, true, idx).contains(pt) {
                return CargoTransferAction::WithdrawStack(relic.code());
            }
        }
        for (slot, action) in [
            (0, CargoTransferAction::StowCargo),
            (1, CargoTransferAction::StowAll),
            (2, CargoTransferAction::TakeAll),
            (3, CargoTransferAction::Close),
        ] {
            if SlabRect::button(contour, slot).contains(pt) {
                return action;
            }
        }
        CargoTransferAction::Idle
    }

    pub(super) fn emit(&self, target: &mut dyn MeshTarget) {
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        let sat_items = self.listed_items(false);
        let pod_items = self.listed_items(true);
        let base = CargoHeaderSlab::new(
            FooterBandSlab::new(
                HeaderBandSlab::new(
                    SmokyWellSlab::new(HandheldGlassSlab::expanse(CYAN), contour, CYAN),
                    contour,
                ),
                contour,
            ),
            contour,
            (self.tonnage(false), self.tonnage(true)),
        );
        let with_left = CargoColumnSlab::new(base, contour, &sat_items, ("EVA SATCHEL", false, self.focus, pt));
        let with_both = CargoColumnSlab::new(with_left, contour, &pod_items, ("CARGO POD", true, self.focus, pt));
        let slab = CargoActionBarSlab::new(with_both, contour, pt);
        let slate = LimbFrame::new(Vec3::new(0.0, 0.0, -TABLET_DISTANCE), Vec3::X, Vec3::Y, Vec3::Z);
        let mut glass = SteadyInkTarget::new(SteadyPaneTarget::new(SteadyRadianceTarget::new(target)));
        slab.emit(&slate, &mut glass);
    }
}
