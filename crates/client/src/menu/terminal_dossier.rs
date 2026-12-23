use glam::Vec3;
use world::MeshTarget;
use crate::attire::{LimbFrame, ReadingTabletFrame};
use crate::holo_slate::{DaylightInk, GlassSlab, SlabInk, TabletInk};
use super::nostromo_button::{NostromoField, AMBER, COBALT, ICE_BLUE, MUTED_BLUE};
#[cfg(test)]
use super::pause_panel::MenuPosture;
use super::pause_slab::MenuSlabPane;
use super::widget::ScreenBounds;

pub(crate) const SPLIT_LEFT_X0: f32 = -0.306;
pub(crate) const SPLIT_LEFT_X1: f32 = -0.016;
const SPLIT_DIVIDER_X0: f32 = -0.002;
const SPLIT_DIVIDER_X1: f32 = 0.000;
const SPLIT_RIGHT_X0: f32 = 0.014;
const SPLIT_RIGHT_X1: f32 = 0.312;
const DECK_Y0: f32 = -0.178;
const DECK_Y1: f32 = 0.108;
const WELL_GLOW: f32 = -8.64;
const BRIEF_WELL_GLOW: f32 = -8.70;
const RAIL_GLOW: f32 = -8.30;
const HAIRLINE_GLOW: f32 = -8.38;

/// Stateless left command-deck column geometry on the rigid Nostromo split-deck terminal (`0` fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SplitDeckColumn;

impl SplitDeckColumn {
    /// Primary constructor initializing the left command-deck column geometry.
    pub(crate) const fn new() -> Self {
        Self
    }

    pub(crate) fn row_meters(self, my0: f32, my1: f32) -> ScreenBounds {
        let (half_w, half_h) = ReadingTabletFrame::reference_half_extents();
        ScreenBounds::new(SPLIT_LEFT_X0 / half_w, my0 / half_h, SPLIT_LEFT_X1 / half_w, my1 / half_h)
    }

    pub(crate) fn row_ndc(self, ny0: f32, ny1: f32) -> ScreenBounds {
        let (half_w, _) = ReadingTabletFrame::reference_half_extents();
        ScreenBounds::new(SPLIT_LEFT_X0 / half_w, ny0, SPLIT_LEFT_X1 / half_w, ny1)
    }
}

/// Immutable live sector and communications snapshot displayed on the Main Menu MU-TH-UR dossier (`4` private fields).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MissionBrief {
    sector: String,
    terrain: String,
    vault_count: usize,
    comms: String,
}

impl MissionBrief {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(
        sector: String,
        terrain: String,
        vault_count: usize,
        comms: String,
    ) -> Self {
        Self { sector, terrain, vault_count, comms }
    }

    #[cfg(test)]
    pub(crate) fn from_posture(posture: &MenuPosture, hosted: bool) -> Self {
        let comms = if hosted { "PORTAL LIVE".to_string() } else { "SOLITARY LINK".to_string() };
        match posture {
            MenuPosture::FreshArrival => Self::new(
                "UNASSIGNED".to_string(),
                "READY TO GENERATE".to_string(),
                0,
                comms,
            ),
            MenuPosture::ReturningTitle(badge) => Self::new(
                badge.clone(),
                "READY TO RESUME".to_string(),
                1,
                comms,
            ),
            MenuPosture::InhabitedPause => Self::new(
                "ACTIVE SECTOR".to_string(),
                "PLANETARY SESSION".to_string(),
                1,
                comms,
            ),
        }
    }

    pub(crate) fn with_comms(self, comms: String) -> Self {
        Self::new(self.sector, self.terrain, self.vault_count, comms)
    }

    /// Transfers encapsulated telemetry fields to a consumer without exposing getters.
    pub(crate) fn transfer<R>(&self, f: impl FnOnce(&str, &str, usize, &str) -> R) -> R {
        f(&self.sector, &self.terrain, self.vault_count, &self.comms)
    }
}

/// Immutable key-value telemetry row rendered inside `DossierRowsSlab` (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct DossierRow<'a> {
    key: &'a str,
    value: &'a str,
    color: Vec3,
}

impl<'a> DossierRow<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(key: &'a str, value: &'a str, color: Vec3) -> Self {
        Self { key, value, color }
    }

    fn emit_at(&self, slot: usize, accent: Vec3, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let y = 0.048 - (slot as f32) * 0.028;
        MenuSlabPane::new(
            (SPLIT_RIGHT_X0 + 0.010, y - 0.014, SPLIT_RIGHT_X1 - 0.010, y - 0.0126),
            0.0150,
            accent * 0.42,
            HAIRLINE_GLOW,
        )
        .emit(frame, Vec3::NEG_Z, target);
        let key_ink = SlabInk::fitted(self.key, 0.00148, 0.092, MUTED_BLUE);
        let val_ink = SlabInk::fitted(self.value, 0.00162, 0.172, self.color);
        DaylightInk::new(key_ink).left(self.key, SPLIT_RIGHT_X0 + 0.012, y, frame, target);
        DaylightInk::new(val_ink).right(self.value, SPLIT_RIGHT_X1 - 0.012, y, frame, target);
    }
}

/// Leaf `GlassSlab` emitting the right-column MU-TH-UR obsidian dossier shell and header pill (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct DossierFrameSlab {
    accent: Vec3,
    tag: &'static str,
    title: &'static str,
}

impl DossierFrameSlab {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(accent: Vec3, tag: &'static str, title: &'static str) -> Self {
        Self { accent, tag, title }
    }
}

impl GlassSlab for DossierFrameSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let normal = Vec3::NEG_Z;
        let well_col = Vec3::new(0.010, 0.044, 0.066);
        let head_col = Vec3::new(0.016, 0.072, 0.104);
        for (rect, z, color, glow) in [
            ((SPLIT_DIVIDER_X0, DECK_Y0, SPLIT_DIVIDER_X1, DECK_Y1), 0.0150, self.accent * 0.72, HAIRLINE_GLOW),
            ((SPLIT_RIGHT_X0, DECK_Y0, SPLIT_RIGHT_X1, DECK_Y1), 0.0154, well_col, WELL_GLOW),
            ((SPLIT_RIGHT_X0, 0.068, SPLIT_RIGHT_X1, DECK_Y1), 0.0152, head_col, BRIEF_WELL_GLOW),
            ((SPLIT_RIGHT_X0, DECK_Y1 - 0.0022, SPLIT_RIGHT_X1, DECK_Y1), 0.0148, self.accent, RAIL_GLOW),
            ((SPLIT_RIGHT_X0, 0.0662, SPLIT_RIGHT_X1, 0.068), 0.0148, self.accent * 0.75, HAIRLINE_GLOW),
            ((SPLIT_RIGHT_X0, DECK_Y0, SPLIT_RIGHT_X1, DECK_Y0 + 0.0022), 0.0148, self.accent * 0.85, RAIL_GLOW),
        ] {
            MenuSlabPane::new(rect, z, color, glow).emit(frame, normal, target);
        }
        let head_y = 0.086;
        let tag_ink = SlabInk::fitted(self.tag, 0.00155, 0.116, AMBER);
        let title_ink = SlabInk::fitted(self.title, 0.00165, 0.148, COBALT);
        DaylightInk::new(tag_ink).left(self.tag, SPLIT_RIGHT_X0 + 0.012, head_y, frame, target);
        DaylightInk::new(title_ink).right(self.title, SPLIT_RIGHT_X1 - 0.012, head_y, frame, target);
    }
}

/// `GlassSlab` decorator layering structured key-value telemetry rows onto a dossier (`3` private fields, zero generic nesting).
#[derive(Clone, Copy)]
pub(crate) struct DossierRowsSlab<'a> {
    origin: &'a dyn GlassSlab,
    accent: Vec3,
    rows: &'a [DossierRow<'a>],
}

impl<'a> DossierRowsSlab<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: &'a dyn GlassSlab, accent: Vec3, rows: &'a [DossierRow<'a>]) -> Self {
        Self { origin, accent, rows }
    }
}

impl GlassSlab for DossierRowsSlab<'_> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        for (slot, row) in self.rows.iter().enumerate() {
            row.emit_at(slot, self.accent, frame, target);
        }
    }
}

/// `GlassSlab` decorator embedding a recessed `NostromoField` code well inside a dossier (`4` private fields).
#[derive(Clone, Copy)]
pub(crate) struct DossierCodeSlab<'a> {
    origin: &'a dyn GlassSlab,
    y_band: (f32, f32),
    caption: &'a str,
    tint: (Vec3, Vec3),
}

impl<'a> DossierCodeSlab<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(
        origin: &'a dyn GlassSlab,
        y_band: (f32, f32),
        caption: &'a str,
        tint: (Vec3, Vec3),
    ) -> Self {
        Self { origin, y_band, caption, tint }
    }
}

impl GlassSlab for DossierCodeSlab<'_> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (half_w, half_h) = ReadingTabletFrame::reference_half_extents();
        let bounds = ScreenBounds::new(
            (SPLIT_RIGHT_X0 + 0.010) / half_w,
            self.y_band.0 / half_h,
            (SPLIT_RIGHT_X1 - 0.010) / half_w,
            self.y_band.1 / half_h,
        );
        NostromoField::new(bounds, self.caption, true).emit(self.tint.0, self.tint.1, frame, target);
    }
}

/// `GlassSlab` decorator adding the bottom focus-brief panel onto a dossier (`4` private fields, zero generic nesting).
#[derive(Clone, Copy)]
pub(crate) struct DossierBriefSlab<'a> {
    origin: &'a dyn GlassSlab,
    heading: &'a str,
    lines: (&'a str, &'a str),
    accent: Vec3,
}

impl<'a> DossierBriefSlab<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(
        origin: &'a dyn GlassSlab,
        heading: &'a str,
        lines: (&'a str, &'a str),
        accent: Vec3,
    ) -> Self {
        Self { origin, heading, lines, accent }
    }
}

impl GlassSlab for DossierBriefSlab<'_> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (x0, x1) = (SPLIT_RIGHT_X0 + 0.010, SPLIT_RIGHT_X1 - 0.010);
        let (y0, y1) = (-0.168, -0.092);
        MenuSlabPane::new((x0, y0, x1, y1), 0.0152, Vec3::new(0.012, 0.056, 0.082), BRIEF_WELL_GLOW)
            .emit(frame, Vec3::NEG_Z, target);
        MenuSlabPane::solid((x0, y0, x0 + 0.004, y1), 0.0144, self.accent).emit_solid(frame, target);

        let text_x = x0 + 0.012;
        let max_w = (x1 - text_x - 0.008).max(0.12);
        let head_ink = SlabInk::fitted(self.heading, 0.00160, max_w, self.accent);
        let a_ink = SlabInk::fitted(self.lines.0, 0.00148, max_w, ICE_BLUE);
        DaylightInk::new(head_ink).left(self.heading, text_x, -0.108, frame, target);
        DaylightInk::new(a_ink).left(self.lines.0, text_x, -0.132, frame, target);
        if !self.lines.1.is_empty() {
            let b_ink = SlabInk::fitted(self.lines.1, 0.00142, max_w, MUTED_BLUE);
            DaylightInk::new(b_ink).left(self.lines.1, text_x, -0.153, frame, target);
        }
    }
}
