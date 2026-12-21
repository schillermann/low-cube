use glam::{Mat4, Vec3};
use world::MeshTarget;
use crate::attire::{LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation};
use crate::holo_slate::{CubeLogoSlab, DaylightInk, GlassSlab, HandheldGlassSlab, SlabContour, SlabInk, TabletInk};
use super::pause_panel::PausePanel;
use super::pause_slab::{
    MainMenuHeaderSlab, MainMenuRibbonSlab, MainMenuTelemetrySlab, MenuSlabPane,
};
use super::widget::{AspectCanvas, ScreenBounds, ScreenPoint};

pub(super) const TABLET_DISTANCE: f32 = 0.44;
pub(super) const TABLET_FOV_DEG: f32 = 62.0;
const BUTTON_PLANE_Z: f32 = 0.0144;
const BUTTON_RIM_GLOW: f32 = -8.22;

const CYAN: Vec3 = Vec3::new(0.28, 0.90, 1.00);
const ICE: Vec3 = Vec3::new(0.94, 0.99, 1.00);
const EMERALD: Vec3 = Vec3::new(0.24, 0.96, 0.64);
const AMBER: Vec3 = Vec3::new(1.00, 0.64, 0.20);
const CORAL: Vec3 = Vec3::new(0.96, 0.36, 0.30);

/// Visual role of a rectangular Expanse Split-Deck command button.
#[derive(Clone, Copy)]
enum CommandStyle {
    HeroResume,
    TouchTile,
    QuitBar,
}

impl CommandStyle {
    fn resting_fill(self, active_badge: bool) -> (Vec3, f32) {
        match self {
            Self::HeroResume => (Vec3::new(0.08, 0.42, 0.52), -8.36),
            Self::TouchTile if active_badge => (Vec3::new(0.06, 0.32, 0.30), -8.40),
            Self::TouchTile => (Vec3::new(0.08, 0.22, 0.38), -8.46),
            Self::QuitBar => (Vec3::new(0.26, 0.06, 0.07), -8.42),
        }
    }

    fn hovered_fill(self, accent: Vec3) -> (Vec3, f32) {
        match self {
            Self::HeroResume => (Vec3::new(0.12, 0.58, 0.66), -8.28),
            Self::TouchTile => (accent * 0.34 + Vec3::new(0.08, 0.20, 0.34), -8.32),
            Self::QuitBar => (Vec3::new(0.46, 0.12, 0.12), -8.32),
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
            Self::TouchTile => (x0, y1 - 0.0024, x1, y1),
        };
        let glow = if lit || matches!(self, Self::HeroResume | Self::QuitBar) {
            1.0
        } else {
            -8.26
        };
        MenuSlabPane::new(strip, 0.0140, accent, glow).emit(frame, normal, target);
    }
}

/// One interactive rectangular command button on the Expanse Split-Deck tablet (`4` private fields).
#[derive(Clone, Copy)]
struct CommandButton {
    label: &'static str,
    bounds: ScreenBounds,
    accent: Vec3,
    style: CommandStyle,
}

impl CommandButton {
    const fn new(label: &'static str, bounds: ScreenBounds, accent: Vec3, style: CommandStyle) -> Self {
        Self { label, bounds, accent, style }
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
        pointer: ScreenPoint,
        active_badge: bool,
        target: &mut dyn MeshTarget,
    ) {
        let hovered = self.bounds.contains(pointer);
        let rect = self.local_rect();
        let (x0, y0, x1, y1) = rect;
        let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let (fill, glow) = if hovered {
            self.style.hovered_fill(self.accent)
        } else {
            self.style.resting_fill(active_badge)
        };
        MenuSlabPane::new(rect, BUTTON_PLANE_Z, fill, glow).emit(frame, normal, target);
        self.style.emit_accent_strip(rect, self.accent, hovered || active_badge, frame, normal, target);

        if hovered {
            let t = 0.0015;
            for edge in [
                (x0, y1 - t, x1, y1),
                (x0, y0, x1, y0 + t),
                (x0, y0, x0 + t, y1),
                (x1 - t, y0, x1, y1),
            ] {
                MenuSlabPane::new(edge, 0.0140, self.accent, BUTTON_RIM_GLOW).emit(frame, normal, target);
            }
        }

        let ink_col = match self.style {
            CommandStyle::QuitBar if !hovered => Vec3::new(1.0, 0.78, 0.74),
            _ if hovered => ICE,
            _ if active_badge => EMERALD,
            CommandStyle::HeroResume => ICE,
            _ => Vec3::new(0.88, 0.96, 1.0),
        };
        let ink = match self.style {
            CommandStyle::HeroResume => SlabInk::heading(ink_col),
            _ => SlabInk::row(ink_col),
        };
        DaylightInk::new(ink).center(self.label, cx, cy, frame, target);
        if active_badge {
            DaylightInk::new(SlabInk::meta(EMERALD)).right("LIVE", x1 - 0.010, y1 - 0.012, frame, target);
        }
    }
}

/// `GlassSlab` decorator layering all 6 rectangular Expanse Split-Deck command buttons (`4` private fields).
#[derive(Clone, Copy)]
struct MainMenuButtonsSlab<S> {
    origin: S,
    contour: SlabContour,
    pointer: ScreenPoint,
    hosted: bool,
}

impl<S> MainMenuButtonsSlab<S> {
    const fn new(origin: S, contour: SlabContour, pointer: ScreenPoint, hosted: bool) -> Self {
        Self { origin, contour, pointer, hosted }
    }
}

impl<S: GlassSlab> GlassSlab for MainMenuButtonsSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let normal = self.contour.normal_on(frame);
        let layout = PausePanel::new();
        let mp_accent = if self.hosted { EMERALD } else { CYAN };
        let buttons = [
            (CommandButton::new("RESUME  >", layout.resume_button(), EMERALD, CommandStyle::HeroResume), false),
            (CommandButton::new("CHARACTER", layout.character_button(), CYAN, CommandStyle::TouchTile), false),
            (CommandButton::new("SETTINGS", layout.settings_button(), Vec3::new(0.46, 0.80, 1.0), CommandStyle::TouchTile), false),
            (CommandButton::new("MULTIPLAYER", layout.multiplayer_button(), mp_accent, CommandStyle::TouchTile), self.hosted),
            (CommandButton::new("WORLDS", layout.worlds_button(), AMBER, CommandStyle::TouchTile), false),
            (CommandButton::new("QUIT", layout.quit_button(), CORAL, CommandStyle::QuitBar), false),
        ];
        for (button, live) in buttons {
            button.emit(frame, normal, self.pointer, live, target);
        }
    }
}

/// Expanse handheld crystal-glass Split-Deck tablet rendering the Main Menu with smooth 3D lift animation (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct MainMenuTablet {
    pointer: ScreenPoint,
    hosted: bool,
    presentation: TabletPresentation,
}

impl MainMenuTablet {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(pointer: ScreenPoint, hosted: bool, presentation: TabletPresentation) -> Self {
        Self { pointer, hosted, presentation }
    }

    /// Unified handheld landscape glass silhouette shared with Inventory, Crafting, and Controls tablets.
    pub const fn contour() -> SlabContour {
        SlabContour::handheld()
    }

    /// Perspective camera matching `AspectCanvas` 1:1 on the resting button plane across all monitor aspect ratios.
    pub fn projection(aspect: f32) -> Mat4 {
        let safe_aspect = aspect.max(0.25);
        let (_, sy) = AspectCanvas::new(safe_aspect).scale();
        let half_h = (TABLET_FOV_DEG.to_radians() * 0.5).tan() / sy;
        let fov_y = 2.0 * half_h.atan();
        Mat4::perspective_rh(fov_y, safe_aspect, 0.05, 10.0)
    }

    /// Emits the lifted physical Expanse Split-Deck Main Menu tablet into `target`.
    pub fn emit(self, target: &mut dyn MeshTarget) {
        let contour = Self::contour();
        let accent = if self.hosted { EMERALD } else { CYAN };
        let slab = MainMenuButtonsSlab::new(
            MainMenuTelemetrySlab::new(
                MainMenuRibbonSlab::new(
                    CubeLogoSlab::top_right(
                        MainMenuHeaderSlab::new(
                            HandheldGlassSlab::new(contour, accent),
                            contour,
                            accent,
                            self.hosted,
                        ),
                        contour,
                    ),
                    contour,
                    accent,
                    self.hosted,
                ),
                contour,
                accent,
            ),
            contour,
            self.pointer,
            self.hosted,
        );
        let view_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let resting = ReadingTabletFrame::new(
            view_frame,
            Vec3::new(0.0, 0.0, TABLET_DISTANCE - BUTTON_PLANE_Z),
        );
        let lifted = LiftedTabletFrame::new(resting, self.presentation).frame();
        slab.emit(&lifted, target);
    }
}
