use glam::{Mat4, Vec3};
use world::MeshTarget;
use crate::attire::{LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation};
use crate::holo_slate::{CubeLogoSlab, DaylightInk, GlassSlab, NostromoGlassSlab, SlabContour, SlabInk, TabletInk};
use super::pause_panel::{PausePanel, PauseSelection};
use super::pause_slab::{
    ChevronCutout, MainMenuDeckSlab, MainMenuHeaderSlab, MainMenuRibbonSlab, MenuSlabPane,
};
use super::widget::{AspectCanvas, ScreenBounds};

pub(super) const TABLET_DISTANCE: f32 = 0.44;
pub(super) const TABLET_FOV_DEG: f32 = 62.0;
const BUTTON_PLANE_Z: f32 = 0.0144;

const PHOSPHOR: Vec3 = Vec3::new(0.24, 0.98, 0.48);
const PHOSPHOR_MINT: Vec3 = Vec3::new(0.86, 1.00, 0.90);
const AMBER: Vec3 = Vec3::new(1.00, 0.68, 0.16);
const HAZARD_RED: Vec3 = Vec3::new(0.96, 0.28, 0.20);

/// Visual role of an opaque Nostromo MU-TH-UR command button.
#[derive(Clone, Copy)]
enum CommandStyle {
    HeroResume,
    TouchTile,
    QuitBar,
}

impl CommandStyle {
    fn resting_fill(self, active_badge: bool) -> Vec3 {
        match self {
            Self::HeroResume => Vec3::new(0.06, 0.26, 0.13),
            Self::TouchTile if active_badge => Vec3::new(0.22, 0.15, 0.04),
            Self::TouchTile => Vec3::new(0.04, 0.11, 0.06),
            Self::QuitBar => Vec3::new(0.24, 0.05, 0.04),
        }
    }

    fn hovered_fill(self, accent: Vec3) -> Vec3 {
        match self {
            Self::HeroResume => Vec3::new(0.14, 0.46, 0.23),
            Self::TouchTile => accent * 0.24 + Vec3::new(0.07, 0.24, 0.12),
            Self::QuitBar => Vec3::new(0.46, 0.10, 0.08),
        }
    }

    const fn chevron_half_height(self) -> f32 {
        match self {
            Self::HeroResume => 0.0053,
            Self::TouchTile | Self::QuitBar => 0.0046,
        }
    }

    fn emit_accent_strip(
        self,
        rect: (f32, f32, f32, f32),
        accent: Vec3,
        lit: bool,
        frame: &LimbFrame,
        normal: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let (x0, y0, x1, y1) = rect;
        let strip = match self {
            Self::HeroResume | Self::QuitBar => (x0, y0, x1, y0 + 0.0024),
            Self::TouchTile => (x0, y1 - 0.0022, x1, y1),
        };
        if lit || matches!(self, Self::HeroResume | Self::QuitBar) {
            MenuSlabPane::new(strip, 0.0140, accent, 1.0).emit(frame, normal, target);
        } else {
            MenuSlabPane::solid(strip, 0.0140, accent * 0.52).emit_solid(frame, target);
        }
    }
}

/// One interactive opaque Nostromo MU-TH-UR command row on the Main Menu tablet (`4` private fields).
#[derive(Clone, Copy)]
struct CommandButton {
    caption: (&'static str, &'static str),
    bounds: ScreenBounds,
    accent: Vec3,
    style: CommandStyle,
}

impl CommandButton {
    const fn new(
        code: &'static str,
        label: &'static str,
        bounds: ScreenBounds,
        accent: Vec3,
        style: CommandStyle,
    ) -> Self {
        Self { caption: (code, label), bounds, accent, style }
    }

    fn local_rect(self) -> (f32, f32, f32, f32) {
        let half_h = TABLET_DISTANCE * (TABLET_FOV_DEG.to_radians() * 0.5).tan();
        let half_w = half_h * AspectCanvas::REFERENCE_ASPECT;
        self.bounds
            .transfer(|nx0, ny0, nx1, ny1| (nx0 * half_w, ny0 * half_h, nx1 * half_w, ny1 * half_h))
    }

    fn emit(
        self,
        frame: &LimbFrame,
        normal: Vec3,
        focused: bool,
        active_badge: bool,
        target: &mut dyn MeshTarget,
    ) {
        let rect = self.local_rect();
        let (x0, y0, x1, y1) = rect;
        let cy = (y0 + y1) * 0.5;
        let fill = if focused {
            self.style.hovered_fill(self.accent)
        } else {
            self.style.resting_fill(active_badge)
        };
        MenuSlabPane::solid(rect, BUTTON_PLANE_Z, fill).emit_solid(frame, target);
        let rail_col = if focused { PHOSPHOR_MINT } else { self.accent * 0.85 };
        MenuSlabPane::solid((x0, y0, x0 + 0.006, y1), 0.0142, rail_col).emit_solid(frame, target);
        MenuSlabPane::solid((x0 + 0.036, y0 + 0.005, x0 + 0.0376, y1 - 0.005), 0.0142, self.accent * 0.45)
            .emit_solid(frame, target);
        self.style.emit_accent_strip(rect, self.accent, focused || active_badge, frame, normal, target);

        if focused {
            let t = 0.0016;
            for edge in [
                (x0, y1 - t, x1, y1),
                (x0, y0, x1, y0 + t),
                (x0, y0, x0 + t, y1),
                (x1 - t, y0, x1, y1),
            ] {
                MenuSlabPane::solid(edge, 0.0140, self.accent).emit_solid(frame, target);
            }
        }

        let (code, label) = self.caption;
        let code_col = if focused {
            PHOSPHOR_MINT
        } else if matches!(self.style, CommandStyle::QuitBar) {
            HAZARD_RED
        } else {
            AMBER
        };
        let ink_col = match self.style {
            CommandStyle::QuitBar if !focused => Vec3::new(1.0, 0.72, 0.64),
            _ if focused => Vec3::ONE,
            _ if active_badge => AMBER,
            CommandStyle::HeroResume => PHOSPHOR_MINT,
            _ => Vec3::new(0.68, 0.96, 0.76),
        };
        let ink = match self.style {
            CommandStyle::HeroResume => SlabInk::heading(ink_col),
            _ => SlabInk::row(ink_col),
        };
        DaylightInk::new(SlabInk::meta(code_col)).left(code, x0 + 0.012, cy, frame, target);
        DaylightInk::new(ink).left(label, x0 + 0.046, cy, frame, target);
        if active_badge {
            let live_x = if focused { x1 - 0.028 } else { x1 - 0.010 };
            DaylightInk::new(SlabInk::meta(AMBER)).right("LIVE", live_x, cy, frame, target);
        }
        if focused {
            ChevronCutout::new(x1 - 0.012, cy, self.style.chevron_half_height(), 0.0141).emit(frame, target);
        }
    }
}

/// Compact `GlassSlab` stage layering all 6 vertically stacked Nostromo command buttons (`3` private fields).
#[derive(Clone, Copy)]
struct MainMenuButtonsSlab {
    contour: SlabContour,
    focus: PauseSelection,
    hosted: bool,
}

impl MainMenuButtonsSlab {
    const fn new(contour: SlabContour, focus: PauseSelection, hosted: bool) -> Self {
        Self { contour, focus, hosted }
    }
}

impl GlassSlab for MainMenuButtonsSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let normal = self.contour.normal_on(frame);
        let layout = PausePanel::new();
        let mp_accent = if self.hosted { AMBER } else { PHOSPHOR };
        let buttons = [
            (PauseSelection::Resume, CommandButton::new("01", "RESUME", layout.resume_button(), PHOSPHOR, CommandStyle::HeroResume), false),
            (PauseSelection::OpenWorlds, CommandButton::new("02", "WORLDS", layout.worlds_button(), PHOSPHOR, CommandStyle::TouchTile), false),
            (PauseSelection::OpenMultiplayer, CommandButton::new("03", "MULTIPLAYER", layout.multiplayer_button(), mp_accent, CommandStyle::TouchTile), self.hosted),
            (PauseSelection::OpenWardrobe, CommandButton::new("04", "CHARACTER", layout.character_button(), PHOSPHOR, CommandStyle::TouchTile), false),
            (PauseSelection::OpenSettings, CommandButton::new("05", "SETTINGS", layout.settings_button(), AMBER, CommandStyle::TouchTile), false),
            (PauseSelection::Quit, CommandButton::new("06", "QUIT", layout.quit_button(), HAZARD_RED, CommandStyle::QuitBar), false),
        ];
        for (selection, button, live) in buttons {
            button.emit(frame, normal, self.focus == selection, live, target);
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

    /// Perspective camera matching `AspectCanvas` 1:1 on the resting button plane across all monitor aspect ratios.
    pub fn projection(aspect: f32) -> Mat4 {
        let safe_aspect = aspect.max(0.25);
        let (_, sy) = AspectCanvas::new(safe_aspect).scale();
        let half_h = (TABLET_FOV_DEG.to_radians() * 0.5).tan() / sy;
        let fov_y = 2.0 * half_h.atan();
        Mat4::perspective_rh(fov_y, safe_aspect, 0.05, 10.0)
    }

    /// Emits the lifted physical Nostromo MU-TH-UR vertical Main Menu tablet into `target`.
    pub fn emit(self, target: &mut dyn MeshTarget) {
        let contour = Self::contour();
        let accent = if self.hosted { AMBER } else { PHOSPHOR };
        let shell = CubeLogoSlab::in_header_band(
            MainMenuHeaderSlab::new(
                NostromoGlassSlab::new(contour, accent),
                contour,
                accent,
                self.hosted,
            ),
            contour,
        );
        let ribbon = MainMenuRibbonSlab::new(contour, accent, self.hosted);
        let deck = MainMenuDeckSlab::new(contour, accent);
        let buttons = MainMenuButtonsSlab::new(contour, self.focus, self.hosted);
        let view_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let resting = ReadingTabletFrame::new(
            view_frame,
            Vec3::new(0.0, 0.0, TABLET_DISTANCE - BUTTON_PLANE_Z),
        );
        let lifted = LiftedTabletFrame::new(resting, self.presentation).frame();
        shell.emit(&lifted, target);
        ribbon.emit(&lifted, target);
        deck.emit(&lifted, target);
        buttons.emit(&lifted, target);
    }
}
