use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::avatar::BlackBoxDeck;
use crate::black_box::{DiskDossier, FileBlackBox};
use crate::holo_slate::GlassSlab;
use super::clipboard::TextClipboard;
use super::nostromo_button::{
    NostromoButton, NostromoStyle, AMBER, COBALT, HAZARD_RED, ICE_BLUE, MUTED_BLUE,
};
use super::terminal_dossier::{DossierBriefSlab, DossierFrameSlab, DossierRow, DossierRowsSlab, SplitDeckColumn};
use super::widget::{ScreenBounds, ScreenPoint};

/// Selection resolved from pointer hover/click or keyboard navigation on the Flight Blackbox panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlackBoxSelection {
    Unmatched,
    ToggleLog,
    CreateReport,
    ReturnToSettings,
}

impl BlackBoxSelection {
    pub(crate) const ROWS: [Self; 3] = [
        Self::ToggleLog,
        Self::CreateReport,
        Self::ReturnToSettings,
    ];
}

/// Directive returned when interacting with the Flight Blackbox diagnostics panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlackBoxDirective {
    StayInBlackBox,
    ReturnToSettings,
    ResumeWithPolaroid,
}

/// User-facing status notice displayed inside the Flight Blackbox panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlackBoxNotice {
    Idle,
    Activated,
    Silenced,
    EmptyBuffer,
    ReportSaved,
}

/// Stateless screen bounds layout for the Flight Blackbox panel.
pub struct BlackBoxLayout;

impl BlackBoxLayout {
    /// Primary constructor initializing the Flight Blackbox button layout.
    pub const fn new() -> Self {
        Self
    }

    pub fn toggle_button(&self) -> ScreenBounds {
        SplitDeckColumn::new().row_ndc(0.08, 0.20)
    }

    pub fn report_button(&self) -> ScreenBounds {
        SplitDeckColumn::new().row_ndc(-0.12, 0.00)
    }

    pub fn back_button(&self) -> ScreenBounds {
        SplitDeckColumn::new().row_ndc(-0.36, -0.24)
    }

    pub fn select(&self, pointer: ScreenPoint) -> BlackBoxSelection {
        if self.toggle_button().contains(pointer) {
            BlackBoxSelection::ToggleLog
        } else if self.report_button().contains(pointer) {
            BlackBoxSelection::CreateReport
        } else if self.back_button().contains(pointer) {
            BlackBoxSelection::ReturnToSettings
        } else {
            BlackBoxSelection::Unmatched
        }
    }
}

/// Encapsulated Flight Blackbox menu panel toggling `LiveTape`/`SilentTape` and exporting Polaroid bug reports.
pub struct BlackBoxPanel {
    notice: BlackBoxNotice,
    clipboard: Box<dyn TextClipboard>,
    profile: FileBlackBox,
    report_folder: String,
}

impl BlackBoxPanel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        notice: BlackBoxNotice,
        clipboard: Box<dyn TextClipboard>,
        profile: FileBlackBox,
        report_folder: String,
    ) -> Self {
        Self { notice, clipboard, profile, report_folder }
    }

    pub fn with_clipboard(clipboard: Box<dyn TextClipboard>) -> Self {
        Self::new(
            BlackBoxNotice::Idle,
            clipboard,
            FileBlackBox::profile(),
            "reports".to_string(),
        )
    }

    #[cfg(test)]
    pub fn sandboxed(clipboard: Box<dyn TextClipboard>, profile_path: String, report_folder: String) -> Self {
        Self::new(
            BlackBoxNotice::Idle,
            clipboard,
            FileBlackBox::new(profile_path),
            report_folder,
        )
    }

    pub fn activate(&mut self, selection: BlackBoxSelection, deck: &mut dyn BlackBoxDeck) -> BlackBoxDirective {
        match selection {
            BlackBoxSelection::ToggleLog => {
                let now_active = deck.toggle_black_box();
                self.profile.save_active(now_active);
                self.notice = if now_active {
                    BlackBoxNotice::Activated
                } else {
                    BlackBoxNotice::Silenced
                };
                BlackBoxDirective::StayInBlackBox
            }
            BlackBoxSelection::CreateReport => {
                let mut dossier = DiskDossier::in_folder(&self.report_folder);
                if deck.export_incident_dossier(&mut dossier).is_some() {
                    let saved_path = dossier.commit_to_disk();
                    let _ = self.clipboard.store_text(&saved_path);
                    self.notice = BlackBoxNotice::ReportSaved;
                    BlackBoxDirective::ResumeWithPolaroid
                } else {
                    self.notice = BlackBoxNotice::EmptyBuffer;
                    BlackBoxDirective::StayInBlackBox
                }
            }
            BlackBoxSelection::ReturnToSettings => BlackBoxDirective::ReturnToSettings,
            BlackBoxSelection::Unmatched => BlackBoxDirective::StayInBlackBox,
        }
    }

    pub fn press_pointer(&mut self, pointer: ScreenPoint, deck: &mut dyn BlackBoxDeck) -> BlackBoxDirective {
        self.activate(BlackBoxLayout::new().select(pointer), deck)
    }

    /// Emits Flight Log telemetry and Nostromo command rows onto `frame`.
    pub fn emit_nostromo(
        &self,
        focus: BlackBoxSelection,
        deck: &dyn BlackBoxDeck,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        let layout = BlackBoxLayout::new();
        let active = deck.black_box_active();
        let populated = deck.black_box_populated();
        let (ticks, anomalies) = deck.black_box_summary();

        let toggle_bounds = layout.toggle_button();
        let toggle_style = if active { NostromoStyle::Hero } else { NostromoStyle::Command };
        let toggle_label = if active { "LOG: ON" } else { "LOG: OFF" };
        let toggle_btn = NostromoButton::new("01", toggle_label, toggle_bounds, COBALT, toggle_style);
        let toggle_btn = if active { toggle_btn.with_badge("LIVE") } else { toggle_btn };
        toggle_btn.emit(frame, focus == BlackBoxSelection::ToggleLog, active, target);

        let report_bounds = layout.report_button();
        let report_accent = if populated { AMBER } else { COBALT };
        NostromoButton::new("02", "CREATE LOG REPORT", report_bounds, report_accent, NostromoStyle::Command)
            .emit(frame, focus == BlackBoxSelection::CreateReport, populated, target);

        let back_bounds = layout.back_button();
        NostromoButton::new("03", "BACK", back_bounds, COBALT, NostromoStyle::Command)
            .emit(frame, focus == BlackBoxSelection::ReturnToSettings, false, target);

        let accent = if anomalies > 0 { HAZARD_RED } else if active { AMBER } else { COBALT };
        let shell = DossierFrameSlab::new(accent, "FLIGHT.LOG", "RING BUFFER");
        let mode_text = if active { "LIVE 120HZ RING" } else { "SILENT STANDBY" };
        let tick_text = format!("{ticks} TICKS");
        let anom_text = format!("{anomalies}");
        let rows = [
            DossierRow::new("MODE", mode_text, if active { COBALT } else { MUTED_BLUE }),
            DossierRow::new("BUFFER", &tick_text, ICE_BLUE),
            DossierRow::new("ANOMALIES", &anom_text, if anomalies > 0 { HAZARD_RED } else { COBALT }),
            DossierRow::new("EXPORT", "REPORTS/ + CLIP", MUTED_BLUE),
        ];

        let (note_head, note_text, note_col) = match self.notice {
            BlackBoxNotice::Idle => ("STATUS // READY", "CAPTURES LAST 15S FOR REPORTS", MUTED_BLUE),
            BlackBoxNotice::Activated => ("STATUS // RECORDING", "LIVE 120HZ RING BUFFER ACTIVE", COBALT),
            BlackBoxNotice::Silenced => ("STATUS // STOPPED", "RECORDING STOPPED // CLEARED", AMBER),
            BlackBoxNotice::EmptyBuffer => ("STATUS // BUFFER EMPTY", "PLAY A FEW TICKS WITH LOG ON", HAZARD_RED),
            BlackBoxNotice::ReportSaved => ("STATUS // SAVED", "SAVED TO REPORTS/ // COPIED", COBALT),
        };
        let tabled = DossierRowsSlab::new(&shell, accent, &rows);
        DossierBriefSlab::new(&tabled, note_head, (note_text, "POLAROID + TELEMETRY DOSSIER"), note_col)
            .emit(frame, target);
    }
}
