use glam::Vec3;
use world::MeshTarget;
use crate::attire::{LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation};
use crate::holo_slate::{CubeLogoSlab, GlassSlab, NostromoGlassSlab, SlabContour, SlabLayers};
use super::nostromo_button::{AMBER, BUTTON_PLANE_Z, COBALT, HAZARD_RED, ICE_BLUE, MUTED_BLUE};
use super::pause_panel::{MenuPosture, PauseSelection};
use super::pause_slab::{MainMenuDeckSlab, MainMenuHeaderSlab, MainMenuRibbonSlab};
use super::terminal_dossier::{DossierBriefSlab, DossierFrameSlab, DossierRow, DossierRowsSlab, MissionBrief};
use super::widget::AspectCanvas;

#[cfg(test)]
static INHABITED_POSTURE: MenuPosture = MenuPosture::InhabitedPause;

/// Compact `GlassSlab` stage delegating vertical Nostromo command rows to `MenuPosture` (`3` private fields).
#[derive(Clone, Copy)]
struct MainMenuButtonsSlab<'a> {
    posture: &'a MenuPosture,
    focus: PauseSelection,
    hosted: bool,
}

impl<'a> MainMenuButtonsSlab<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(posture: &'a MenuPosture, focus: PauseSelection, hosted: bool) -> Self {
        Self { posture, focus, hosted }
    }
}

impl GlassSlab for MainMenuButtonsSlab<'_> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.posture.emit_buttons(self.focus, self.hosted, frame, target);
    }
}

/// Right-column MU-TH-UR status dossier paired with the Main Menu command deck (`4` private fields).
#[derive(Clone, Copy)]
struct MainMenuDossierSlab<'a> {
    posture: &'a MenuPosture,
    focus: PauseSelection,
    hosted: bool,
    brief: &'a MissionBrief,
}

impl<'a> MainMenuDossierSlab<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        posture: &'a MenuPosture,
        focus: PauseSelection,
        hosted: bool,
        brief: &'a MissionBrief,
    ) -> Self {
        Self { posture, focus, hosted, brief }
    }

    fn focus_readout(&self) -> (&'static str, &'static str, &'static str, Vec3) {
        match self.focus {
            PauseSelection::Resume => ("01 // RESUME", "RETURN TO ACTIVE PLANET", "[ESC] CLOSES TERMINAL", COBALT),
            PauseSelection::ContinueRecent => ("01 // CONTINUE", "RESUME MOST RECENT SECTOR", "RESTORES POSITION & SATCHEL", COBALT),
            PauseSelection::StartNewWorld => ("01 // NEW WORLD", "CONFIGURE PLANET SIZE & SEED", "MOUNTS FRESH SURVIVAL REALM", COBALT),
            PauseSelection::OpenWorlds => ("02 // WORLDS", "BROWSE, LAUNCH OR ERASE SAVES", "CREATE NEW SEEDED PLANETS", COBALT),
            PauseSelection::OpenMultiplayer => ("03 // MULTIPLAYER", "HOST LIVE 12-CHAR CO-OP PORTAL", "OR DIAL A FRIEND'S REALM", if self.hosted { AMBER } else { COBALT }),
            PauseSelection::JoinCoop => ("JOIN CO-OP", "ENTER 12-CHAR CODE OR TICKET", "AUTOMATIC UDP NAT PUNCH", COBALT),
            PauseSelection::OpenWardrobe => ("CHARACTER", "CUSTOMIZE EVA SUIT & VISOR", "3D TURNTABLE INSPECTION", COBALT),
            PauseSelection::OpenSettings => ("SETTINGS", "KEYBINDS, DISPLAY & UI SCALE", "FLIGHT BLACKBOX RECORDER", AMBER),
            PauseSelection::Quit => ("QUIT", "SEAL LOGS & EXIT LOW CUBE", "SAVES PROGRESS TO VAULT", HAZARD_RED),
            PauseSelection::Unmatched => ("MU-TH-UR // READY", "SELECT COMMAND ON LEFT DECK", "[W/S] OR [1-6] TO ACTIVATE", MUTED_BLUE),
        }
    }
}

impl GlassSlab for MainMenuDossierSlab<'_> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let accent = if self.hosted { AMBER } else { COBALT };
        let shell = DossierFrameSlab::new(accent, "SYS.STATUS", "MISSION BRIEF");
        let (mode_label, mode_col) = match self.posture {
            MenuPosture::InhabitedPause => ("IN-WORLD PAUSED", COBALT),
            MenuPosture::ReturningTitle(_) => ("TITLE STANDBY", ICE_BLUE),
            MenuPosture::FreshArrival => ("FRESH ARRIVAL", AMBER),
        };
        let (head, a, b, col) = self.focus_readout();
        self.brief.transfer(|sector, terrain, count, comms| {
            let archive = match count {
                0 => "EMPTY VAULT".to_string(),
                1 => "1 SAVED WORLD".to_string(),
                n => format!("{n} SAVED WORLDS"),
            };
            let comms_col = if self.hosted { AMBER } else { MUTED_BLUE };
            let rows = [
                DossierRow::new("MODE", mode_label, mode_col),
                DossierRow::new("SECTOR", sector, ICE_BLUE),
                DossierRow::new("TERRAIN", terrain, MUTED_BLUE),
                DossierRow::new("ARCHIVE", &archive, ICE_BLUE),
                DossierRow::new("COMMS", comms, comms_col),
            ];
            let tabled = DossierRowsSlab::new(&shell, accent, &rows);
            DossierBriefSlab::new(&tabled, head, (a, b), col).emit(frame, target);
        });
    }
}

/// Rigid Expanse crystal-glass terminal rendering the Main Menu with smooth 3D lift animation (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub struct MainMenuTablet<'a> {
    posture: &'a MenuPosture,
    focus: PauseSelection,
    hosted: bool,
    presentation: TabletPresentation,
}

impl<'a> MainMenuTablet<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_posture(
        posture: &'a MenuPosture,
        focus: PauseSelection,
        hosted: bool,
        presentation: TabletPresentation,
    ) -> Self {
        Self { posture, focus, hosted, presentation }
    }

    /// Secondary constructor for the inhabited in-game pause menu posture.
    #[cfg(test)]
    pub const fn focused(
        focus: PauseSelection,
        hosted: bool,
        presentation: TabletPresentation,
    ) -> MainMenuTablet<'static> {
        MainMenuTablet::with_posture(&INHABITED_POSTURE, focus, hosted, presentation)
    }

    /// Unified rigid Nostromo MU-TH-UR terminal contour shared by the Main Menu and every submenu page.
    pub const fn contour() -> SlabContour {
        SlabContour::menu_terminal()
    }

    /// Emits the physical Nostromo CRT glass shell, top header pill, and LOW CUBE emblem onto `frame`.
    pub(super) fn emit_shell(contour: SlabContour, hosted: bool, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let accent = if hosted { AMBER } else { COBALT };
        let header = MainMenuHeaderSlab::new(
            NostromoGlassSlab::new(contour, accent),
            contour,
            accent,
            hosted,
        );
        let logo = CubeLogoSlab::in_header_band(contour);
        let layers: [&dyn GlassSlab; 2] = [&header, &logo];
        SlabLayers::new(&layers).emit(frame, target);
    }

    /// Emits only the Main Menu page content (ribbon, scanline deck, command rows, mission dossier, footer) onto `frame`.
    pub(super) fn emit_page_content(self, brief: &MissionBrief, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let contour = Self::contour();
        let accent = if self.hosted { AMBER } else { COBALT };
        MainMenuRibbonSlab::new(contour, accent, self.hosted).emit(frame, target);
        MainMenuDeckSlab::new(contour, accent).emit(frame, target);
        MainMenuButtonsSlab::new(self.posture, self.focus, self.hosted).emit(frame, target);
        MainMenuDossierSlab::new(self.posture, self.focus, self.hosted, brief).emit(frame, target);
    }

    /// Builds the lifted physical 3D tablet frame positioned at reading distance for `canvas`.
    pub(super) fn lifted_frame(self, canvas: AspectCanvas) -> LimbFrame {
        let view_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let resting = ReadingTabletFrame::centered_for(view_frame, canvas, BUTTON_PLANE_Z);
        LiftedTabletFrame::new(resting, self.presentation).frame()
    }

    /// Emits the lifted physical Nostromo MU-TH-UR Main Menu tablet at 720p reference distance.
    #[cfg(test)]
    pub fn emit(self, target: &mut dyn MeshTarget) {
        self.emit_for_canvas(AspectCanvas::new(AspectCanvas::REFERENCE_ASPECT), target);
    }

    /// Emits the lifted physical Nostromo MU-TH-UR Main Menu tablet brought in front of the 65° human-eye camera for `canvas`.
    #[cfg(test)]
    pub fn emit_for_canvas(self, canvas: AspectCanvas, target: &mut dyn MeshTarget) {
        let contour = Self::contour();
        let lifted = self.lifted_frame(canvas);
        let brief = MissionBrief::from_posture(self.posture, self.hosted);
        Self::emit_shell(contour, self.hosted, &lifted, target);
        self.emit_page_content(&brief, &lifted, target);
    }
}
