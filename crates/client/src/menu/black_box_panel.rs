use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::avatar::BlackBoxDeck;
use crate::black_box::{DiskDossier, FileBlackBox};
use crate::holo_slate::{DaylightInk, SlabInk, TabletInk};
use super::clipboard::TextClipboard;
use super::nostromo_button::{
    point_to_tablet, NostromoButton, NostromoStyle, AMBER, COBALT, HAZARD_RED, MUTED_BLUE,
};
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
        ScreenBounds::new(-0.34, 0.04, 0.34, 0.16)
    }

    pub fn report_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.34, -0.16, 0.34, -0.04)
    }

    pub fn back_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.28, -0.44, 0.28, -0.32)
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
        let status_line = if active {
            format!("RING: {ticks} TICKS // ANOMALIES: {anomalies}")
        } else {
            "MODE: SILENT STANDBY".to_string()
        };
        let status_col = if anomalies > 0 { HAZARD_RED } else if active { COBALT } else { MUTED_BLUE };
        let (_, status_y) = point_to_tablet(0.0, 0.24);
        DaylightInk::new(SlabInk::meta(status_col)).center(&status_line, 0.0, status_y, frame, target);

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

        let (note_text, note_col) = match self.notice {
            BlackBoxNotice::Idle => ("CAPTURES LAST 15S FOR REPLAY REPORTS", MUTED_BLUE),
            BlackBoxNotice::Activated => ("RECORDING LIVE 120HZ RING BUFFER", COBALT),
            BlackBoxNotice::Silenced => ("RECORDING STOPPED // BUFFER CLEARED", AMBER),
            BlackBoxNotice::EmptyBuffer => ("PLAY A FEW TICKS WITH LOG ON FIRST", HAZARD_RED),
            BlackBoxNotice::ReportSaved => ("SAVED TO REPORTS/ // PATH COPIED", COBALT),
        };
        let (_, note_y) = point_to_tablet(0.0, -0.24);
        DaylightInk::new(SlabInk::meta(note_col)).center(note_text, 0.0, note_y, frame, target);

        let back_bounds = layout.back_button();
        NostromoButton::new("03", "BACK", back_bounds, COBALT, NostromoStyle::Command)
            .emit(frame, focus == BlackBoxSelection::ReturnToSettings, false, target);
    }
}
