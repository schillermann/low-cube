use glam::Vec3;
use world::MeshTarget;
use crate::attire::{LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation};
use crate::holo_slate::{CubeLogoSlab, GlassSlab, NostromoGlassSlab, SlabContour, SlabLayers};
use super::nostromo_button::{AMBER, BUTTON_PLANE_Z, COBALT};
use super::pause_panel::{MenuPosture, PauseSelection};
use super::pause_slab::{MainMenuDeckSlab, MainMenuHeaderSlab, MainMenuRibbonSlab};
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

/// Compact vertical Expanse crystal-glass tablet rendering the Main Menu with smooth 3D lift animation (`4` private fields).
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

    /// Compact vertical Expanse hand-terminal silhouette keeping the Main Menu laterally slim.
    pub const fn contour() -> SlabContour {
        SlabContour::vertical_terminal()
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

    /// Emits only the Main Menu page content (ribbon, scanline deck, command rows, footer) onto `frame`.
    pub(super) fn emit_page_content(self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let contour = Self::contour();
        let accent = if self.hosted { AMBER } else { COBALT };
        MainMenuRibbonSlab::new(contour, accent, self.hosted).emit(frame, target);
        MainMenuDeckSlab::new(contour, accent).emit(frame, target);
        MainMenuButtonsSlab::new(self.posture, self.focus, self.hosted).emit(frame, target);
    }

    /// Builds the lifted physical 3D tablet frame positioned at reading distance for `canvas`.
    pub(super) fn lifted_frame(self, canvas: AspectCanvas) -> LimbFrame {
        let view_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let resting = ReadingTabletFrame::centered_for(view_frame, canvas, BUTTON_PLANE_Z);
        LiftedTabletFrame::new(resting, self.presentation).frame()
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
        let lifted = self.lifted_frame(canvas);
        Self::emit_shell(contour, self.hosted, &lifted, target);
        self.emit_page_content(&lifted, target);
    }
}
