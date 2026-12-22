use glam::Vec3;
use world::MeshTarget;
use crate::attire::{LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation};
use crate::holo_slate::{CubeLogoSlab, GlassSlab, NostromoGlassSlab, SlabContour};
use super::nostromo_button::{
    NostromoButton, NostromoStyle, AMBER, BUTTON_PLANE_Z, HAZARD_RED, PHOSPHOR,
};
use super::pause_panel::{PausePanel, PauseSelection};
use super::pause_slab::{MainMenuDeckSlab, MainMenuHeaderSlab, MainMenuRibbonSlab};
use super::widget::AspectCanvas;

/// Compact `GlassSlab` stage layering all 6 vertically stacked Nostromo command buttons (`2` private fields).
#[derive(Clone, Copy)]
struct MainMenuButtonsSlab {
    focus: PauseSelection,
    hosted: bool,
}

impl MainMenuButtonsSlab {
    const fn new(focus: PauseSelection, hosted: bool) -> Self {
        Self { focus, hosted }
    }
}

impl GlassSlab for MainMenuButtonsSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let layout = PausePanel::new();
        let mp_accent = if self.hosted { AMBER } else { PHOSPHOR };
        let mp_btn = NostromoButton::new("03", "MULTIPLAYER", layout.multiplayer_button(), mp_accent, NostromoStyle::Command);
        let mp_btn = if self.hosted { mp_btn.with_badge("LIVE") } else { mp_btn };
        let buttons = [
            (PauseSelection::Resume, NostromoButton::new("01", "RESUME", layout.resume_button(), PHOSPHOR, NostromoStyle::Hero), false),
            (PauseSelection::OpenWorlds, NostromoButton::new("02", "WORLDS", layout.worlds_button(), PHOSPHOR, NostromoStyle::Command), false),
            (PauseSelection::OpenMultiplayer, mp_btn, self.hosted),
            (PauseSelection::OpenWardrobe, NostromoButton::new("04", "CHARACTER", layout.character_button(), PHOSPHOR, NostromoStyle::Command), false),
            (PauseSelection::OpenSettings, NostromoButton::new("05", "SETTINGS", layout.settings_button(), AMBER, NostromoStyle::Command), false),
            (PauseSelection::Quit, NostromoButton::new("06", "QUIT", layout.quit_button(), HAZARD_RED, NostromoStyle::Hazard), false),
        ];
        for (selection, button, live) in buttons {
            button.emit(frame, self.focus == selection, live, target);
        }
    }
}

/// Compact vertical Expanse crystal-glass tablet rendering the Main Menu with smooth 3D lift animation (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct MainMenuTablet {
    focus: PauseSelection,
    hosted: bool,
    presentation: TabletPresentation,
}

impl MainMenuTablet {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn focused(
        focus: PauseSelection,
        hosted: bool,
        presentation: TabletPresentation,
    ) -> Self {
        Self { focus, hosted, presentation }
    }

    /// Compact vertical Expanse hand-terminal silhouette keeping the Main Menu laterally slim.
    pub const fn contour() -> SlabContour {
        SlabContour::vertical_terminal()
    }

    /// Emits the physical Nostromo CRT glass shell, top header pill, and LOW CUBE emblem onto `frame`.
    pub(super) fn emit_shell(contour: SlabContour, hosted: bool, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let accent = if hosted { AMBER } else { PHOSPHOR };
        let shell = CubeLogoSlab::in_header_band(
            MainMenuHeaderSlab::new(
                NostromoGlassSlab::new(contour, accent),
                contour,
                accent,
                hosted,
            ),
            contour,
        );
        shell.emit(frame, target);
    }

    /// Emits only the Main Menu page content (ribbon, scanline deck, 6 command rows, footer) onto `frame`.
    pub(super) fn emit_page_content(self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let contour = Self::contour();
        let accent = if self.hosted { AMBER } else { PHOSPHOR };
        MainMenuRibbonSlab::new(contour, accent, self.hosted).emit(frame, target);
        MainMenuDeckSlab::new(contour, accent).emit(frame, target);
        MainMenuButtonsSlab::new(self.focus, self.hosted).emit(frame, target);
    }

    /// Builds the lifted physical 3D tablet frame positioned at reading distance for `canvas` with swipe yaw recoil.
    pub(super) fn lifted_frame(self, canvas: AspectCanvas, yaw_recoil: f32) -> LimbFrame {
        let view_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let resting = ReadingTabletFrame::centered_for(view_frame, canvas, BUTTON_PLANE_Z);
        LiftedTabletFrame::new(resting, self.presentation).frame().yawed(yaw_recoil)
    }

    /// Emits the lifted physical Nostromo MU-TH-UR vertical Main Menu tablet at 720p reference distance.
    #[cfg(test)]
    pub fn emit(self, target: &mut dyn MeshTarget) {
        self.emit_for_canvas(AspectCanvas::new(AspectCanvas::REFERENCE_ASPECT), target);
    }

    /// Emits the lifted physical Nostromo MU-TH-UR Main Menu tablet brought in front of the 65° human-eye camera for `canvas`.
    #[cfg(test)]
    pub fn emit_for_canvas(self, canvas: AspectCanvas, target: &mut dyn MeshTarget) {
        let contour = Self::contour();
        let lifted = self.lifted_frame(canvas, 0.0);
        Self::emit_shell(contour, self.hosted, &lifted, target);
        self.emit_page_content(&lifted, target);
    }
}
