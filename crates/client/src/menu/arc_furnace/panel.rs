use glam::Vec3;
use world::{MeshTarget, SatchelManifest};
use crate::attire::{
    LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation,
};
use crate::holo_slate::{
    BandedGlassSlab, CubeLogoSlab, DaylightInk, GlassSlab, SlabContour, SlabInk, SlabLayers,
    TabletInk,
};
use crate::menu::widget::{AspectCanvas, ScreenPoint};
use super::catalog::{ChamberAtmosphere, CrucibleSelection, SmeltRecipe};
use super::rect::FurnaceRect;

const ACTION_PLANE_Z: f32 = 0.0142;
const FOCUS_GLOW: f32 = -8.36;
const IDLE_GLOW: f32 = -8.48;
const WELL_GLOW: f32 = -8.54;
const BANNER_GLOW: f32 = -8.44;
const CYAN: Vec3 = Vec3::new(0.26, 0.90, 1.00);
const ICE: Vec3 = Vec3::new(0.92, 0.98, 1.00);
const EMERALD: Vec3 = Vec3::new(0.26, 0.96, 0.62);
const LOCK_RED: Vec3 = Vec3::new(0.96, 0.42, 0.24);
const ARC_WHITE_BLUE: Vec3 = Vec3::new(0.68, 0.92, 1.00);

#[derive(Clone, Copy)]
pub(super) enum FurnaceClick {
    Idle,
    Select(usize),
    Smelt,
    Close,
}

/// Snapshot of active crucible selection, ambient chamber pressure, and arc discharge pulse (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct FurnaceSession {
    selection: CrucibleSelection,
    chamber: ChamberAtmosphere,
    arc_intensity: f32,
}

impl FurnaceSession {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        selection: CrucibleSelection,
        chamber: ChamberAtmosphere,
        arc_intensity: f32,
    ) -> Self {
        Self { selection, chamber, arc_intensity }
    }
}

struct FurnaceContentSlab<'a> {
    contour: SlabContour,
    manifest: &'a SatchelManifest,
    session: FurnaceSession,
    pointer: (f32, f32),
}

impl<'a> FurnaceContentSlab<'a> {
    const fn new(
        contour: SlabContour,
        manifest: &'a SatchelManifest,
        session: FurnaceSession,
        pointer: (f32, f32),
    ) -> Self {
        Self { contour, manifest, session, pointer }
    }
}

impl GlassSlab for FurnaceContentSlab<'_> {
    fn emit(&self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(slate);
        let chamber = self.session.chamber;

        DaylightInk::new(SlabInk::heading(ICE))
            .center("ARC FURNACE  //  ELECTRIC & VACUUM SMELTER", -0.024, ry - 0.022, slate, target);

        let banner_rect = FurnaceRect::chamber_banner(self.contour);
        let banner_bg = if chamber.vacuum() {
            Vec3::new(0.05, 0.22, 0.30)
        } else {
            Vec3::new(0.24, 0.13, 0.05)
        };
        banner_rect.emit_glow(slate, normal, 0.0140, banner_bg, BANNER_GLOW, target);
        let (bcx, bcy) = banner_rect.center();
        DaylightInk::new(SlabInk::meta(chamber.accent_rgb()))
            .center(chamber.banner(), bcx, bcy, slate, target);

        for (idx, &recipe) in SmeltRecipe::CATALOG.iter().enumerate() {
            let rect = FurnaceRect::row(self.contour, idx);
            let focused = self.session.selection.matches(idx) || rect.contains(self.pointer);
            let bg = if recipe.vacuum_locked(chamber) {
                Vec3::new(0.16, 0.08, 0.08)
            } else if focused {
                Vec3::new(0.24, 0.32, 0.44)
            } else {
                Vec3::new(0.06, 0.12, 0.18)
            };
            rect.emit_glow(slate, normal, 0.0138, bg, if focused { FOCUS_GLOW } else { IDLE_GLOW }, target);
            rect.emit_row_labels(recipe, self.manifest, chamber, focused, slate, target);
        }

        let selected = self.session.selection.recipe();
        let preview_well = FurnaceRect::new(0.048, -ry + 0.082, rx - 0.022, ry - 0.080);
        let arc = self.session.arc_intensity;
        let well_bg = Vec3::new(0.03, 0.06, 0.10).lerp(ARC_WHITE_BLUE * 0.48, arc);
        preview_well.emit_glow(slate, normal, 0.0144, well_bg, WELL_GLOW + 0.14 * arc, target);
        let (pcx, pcy) = preview_well.center();
        let stage = slate.shifted(pcx, pcy + 0.034, -0.028).yawed(self.session.selection.spin()).scaled(1.65);
        selected.emit_showcase(&stage, target);

        let batch = if arc > 0.08 {
            "ARC DISCHARGE  //  SMELTING CRUCIBLE".to_string()
        } else if selected.vacuum_locked(chamber) {
            "VACUUM CHAMBER REQUIRED (0.00 ATM)".to_string()
        } else {
            format!("SMELT BATCH  //  +{}X {}", selected.batch_yield(), selected.title())
        };
        let batch_col = if arc > 0.08 {
            ARC_WHITE_BLUE
        } else if selected.vacuum_locked(chamber) {
            LOCK_RED
        } else {
            CYAN
        };
        DaylightInk::new(SlabInk::meta(batch_col)).center(&batch, pcx, -ry + 0.118, slate, target);
        selected.emit_brief(pcx, -ry + 0.100, slate, target);

        let smelt_btn = FurnaceRect::button(self.contour, false);
        let close_btn = FurnaceRect::button(self.contour, true);
        let (smelt_label, smelt_col) = if selected.vacuum_locked(chamber) {
            ("VACUUM LOCKED", LOCK_RED)
        } else if selected.ready_in(self.manifest, chamber) {
            ("IGNITE ARC SMELT", EMERALD)
        } else {
            ("NEED FEEDSTOCK", Vec3::new(0.46, 0.62, 0.74))
        };
        smelt_btn.emit_glow(
            slate,
            normal,
            0.0142,
            Vec3::new(0.18, 0.16, 0.14),
            if smelt_btn.contains(self.pointer) { FOCUS_GLOW } else { IDLE_GLOW },
            target,
        );
        close_btn.emit_glow(
            slate,
            normal,
            0.0142,
            Vec3::new(0.08, 0.20, 0.34),
            if close_btn.contains(self.pointer) { FOCUS_GLOW } else { IDLE_GLOW },
            target,
        );
        smelt_btn.emit_centered_label(smelt_label, smelt_col, slate, target);
        close_btn.emit_centered_label("CLOSE", ICE, slate, target);
        DaylightInk::new(SlabInk::meta(Vec3::new(0.56, 0.90, 1.0))).center(
            "W/S: SELECT ALLOY   ENTER: IGNITE ARC SMELT   ESC: CLOSE",
            0.0,
            -ry + 0.017,
            slate,
            target,
        );
    }
}

/// Expanse handheld crystal glass tablet for the placed `ArcFurnace` smelter (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ArcFurnacePanel {
    manifest: SatchelManifest,
    session: FurnaceSession,
    cursor: ScreenPoint,
    canvas: AspectCanvas,
}

impl ArcFurnacePanel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        manifest: SatchelManifest,
        session: FurnaceSession,
        cursor: ScreenPoint,
        canvas: AspectCanvas,
    ) -> Self {
        Self { manifest, session, cursor, canvas }
    }

    fn tablet_pointer(&self) -> (f32, f32) {
        let (half_w, half_h) = ReadingTabletFrame::reference_half_extents();
        self.canvas.unproject(self.cursor).transfer(|x, y| (x * half_w, y * half_h))
    }

    pub(super) fn resolve_click(&self) -> FurnaceClick {
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        for idx in 0..SmeltRecipe::CATALOG.len() {
            if FurnaceRect::row(contour, idx).contains(pt) {
                return FurnaceClick::Select(idx);
            }
        }
        if FurnaceRect::button(contour, false).contains(pt) {
            return FurnaceClick::Smelt;
        }
        if FurnaceRect::button(contour, true).contains(pt) {
            return FurnaceClick::Close;
        }
        FurnaceClick::Idle
    }

    pub(super) fn emit(&self, presentation: TabletPresentation, target: &mut dyn MeshTarget) {
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        let glass = BandedGlassSlab::expanse(self.session.chamber.accent_rgb());
        let logo = CubeLogoSlab::in_header_band(contour);
        let content = FurnaceContentSlab::new(contour, &self.manifest, self.session, pt);
        let layers: [&dyn GlassSlab; 3] = [&glass, &logo, &content];
        let view_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let resting = ReadingTabletFrame::centered_for(view_frame, self.canvas, ACTION_PLANE_Z);
        let slate = LiftedTabletFrame::new(resting, presentation).frame();
        SlabLayers::new(&layers).emit(&slate, target);
    }
}
