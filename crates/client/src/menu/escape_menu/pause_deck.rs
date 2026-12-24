use glam::Vec3;
use winit::keyboard::KeyCode;
use engine::ScissorMask;
use world::MeshTarget;
use crate::attire::{LimbFrame, TabletPresentation};
use crate::holo_slate::GlassSlab;
use crate::lens::{PerspectiveLens, ProjectionLens};
use crate::menu::command_deck::{CommandDeck, DeckStep};
use crate::menu::nostromo_button::{AMBER, BUTTON_PLANE_Z, COBALT};
use crate::menu::pause_panel::{MenuPosture, PausePanel, PauseSelection};
use crate::menu::pause_tablet::MainMenuTablet;
use crate::menu::terminal_dossier::MissionBrief;
use crate::menu::widget::{AspectCanvas, ScreenPoint};
use crate::surface::DisplayFrame;
use super::phase::ModalPhase;
use super::tablet_slide::TabletSlide;
use super::tablet_surface::{ClippedTabletTarget, SubmenuRibbonSlab};

const TABLET_LIFT_ORIGIN: f32 = 0.45;

/// Polymorphic session habitation owning Title vs. Inhabited navigation and posture decisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Habitation {
    Title,
    Inhabited,
}

impl Habitation {
    pub(super) const fn escape_from_pause(self) -> ModalPhase {
        match self {
            Self::Inhabited => ModalPhase::Gameplay,
            Self::Title => ModalPhase::EscapePause,
        }
    }

    pub(super) const fn portal_parent(self) -> ModalPhase {
        match self {
            Self::Inhabited => ModalPhase::MultiplayerHub,
            Self::Title => ModalPhase::EscapePause,
        }
    }

    pub(super) const fn waiting_destination(self) -> ModalPhase {
        match self {
            Self::Inhabited => ModalPhase::Gameplay,
            Self::Title => ModalPhase::EscapePause,
        }
    }

    pub(super) const fn escape_from_portal_join(self, dialing: bool) -> ModalPhase {
        match self {
            Self::Inhabited if dialing => ModalPhase::Gameplay,
            Self::Inhabited => ModalPhase::MultiplayerHub,
            Self::Title => ModalPhase::EscapePause,
        }
    }

    pub(super) fn menu_posture(self, title_posture: impl FnOnce() -> MenuPosture) -> MenuPosture {
        match self {
            Self::Inhabited => MenuPosture::InhabitedPause,
            Self::Title => title_posture(),
        }
    }
}

/// Encapsulated Main Menu glass-tablet lift, focus deck, swipe, and habitation posture (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct PauseDeck {
    lift: TabletPresentation,
    deck: CommandDeck,
    slide: TabletSlide,
    habitation: Habitation,
}

impl PauseDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        lift: TabletPresentation,
        deck: CommandDeck,
        slide: TabletSlide,
        habitation: Habitation,
    ) -> Self {
        Self { lift, deck, slide, habitation }
    }

    pub(super) const fn stowed() -> Self {
        Self::new(
            TabletPresentation::stowed(),
            CommandDeck::first(),
            TabletSlide::settled(ModalPhase::EscapePause),
            Habitation::Inhabited,
        )
    }

    pub(super) const fn raised_title() -> Self {
        Self::new(
            TabletPresentation::raised(),
            CommandDeck::first(),
            TabletSlide::settled(ModalPhase::EscapePause),
            Habitation::Title,
        )
    }

    #[cfg(test)]
    pub(super) const fn raised_on(phase: ModalPhase) -> Self {
        Self::new(
            TabletPresentation::raised(),
            CommandDeck::first(),
            TabletSlide::settled(phase),
            Habitation::Title,
        )
    }

    pub(super) const fn habitation(&self) -> Habitation {
        self.habitation
    }

    pub(super) fn enter_world(&mut self) {
        self.habitation = Habitation::Inhabited;
    }

    pub(super) fn return_to_title(&mut self) {
        self.habitation = Habitation::Title;
        self.deck = CommandDeck::first();
        if !self.lift.right_hand_stowed() {
            self.lift = TabletPresentation::raised();
        }
    }

    pub(super) fn open(&mut self) {
        self.lift = TabletPresentation::new(TABLET_LIFT_ORIGIN);
        self.deck = CommandDeck::first();
        self.slide = TabletSlide::settled(ModalPhase::EscapePause);
    }

    pub(super) fn return_from_subpanel(&mut self) {
        if !self.lift.right_hand_stowed() {
            self.lift = TabletPresentation::new(TABLET_LIFT_ORIGIN);
        }
    }

    pub(super) fn transition_page(&mut self, from: ModalPhase, to: ModalPhase) {
        if from == to {
            return;
        }
        if to.tablet_hosted() && !from.tablet_hosted() {
            self.lift = TabletPresentation::new(TABLET_LIFT_ORIGIN);
            self.slide = TabletSlide::settled(to);
            return;
        }
        if from.tablet_hosted() && to.tablet_hosted() {
            self.slide = self.slide.transition(from, to, from.tablet_contour());
            if !self.lift.right_hand_stowed() {
                self.lift = TabletPresentation::raised();
            }
        }
    }

    pub(super) fn stow(&mut self) {
        self.lift = TabletPresentation::stowed();
        self.slide = TabletSlide::settled(ModalPhase::EscapePause);
    }

    pub(super) fn step(&mut self, dt: f32) {
        self.lift = self.lift.step_toward(true, dt);
        self.slide = self.slide.step(dt);
    }

    pub(super) fn track_pointer(&mut self, posture: &MenuPosture, pointer: ScreenPoint) {
        self.deck = self.deck.hovered_on(PausePanel::new().select_in(posture, pointer), posture.rows());
    }

    pub(super) fn step_key(&mut self, posture: &MenuPosture, code: KeyCode) -> Option<PauseSelection> {
        match self.deck.step_key(code, posture.rows()) {
            DeckStep::Ignored => None,
            DeckStep::Moved(next) => {
                self.deck = next;
                None
            }
            DeckStep::Activated(next, selection) => {
                self.deck = next;
                Some(selection)
            }
        }
    }

    fn focused(&self, posture: &MenuPosture) -> PauseSelection {
        self.deck.focused_in(posture.rows())
    }

    /// Projects the rigid inner glass bezel onto physical pixel coordinates for pixel-exact GPU scissor clipping.
    pub(super) fn inner_scissor(&self, posture: &MenuPosture, hosted: bool, frame: DisplayFrame) -> ScissorMask {
        let contour = MainMenuTablet::contour();
        let (rx, ry) = contour.measure(|x, y| (x, y));
        let clip_x = (rx - 0.012).max(0.05);
        let clip_y = (ry - 0.008).max(0.05);
        let tablet = PausePanel::new().focused_tablet(posture, self.focused(posture), hosted, self.lift);
        let lifted = tablet.lifted_frame(frame.dialog_canvas());
        let vp = PerspectiveLens::human_eye().projection_matrix(frame.aspect());
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for (lx, ly) in [(-clip_x, -clip_y), (clip_x, -clip_y), (clip_x, clip_y), (-clip_x, clip_y)] {
            let clip = vp * lifted.point(lx, ly, BUTTON_PLANE_Z).extend(1.0);
            if clip.w <= 1e-4 {
                return ScissorMask::Unrestricted;
            }
            let (nx, ny) = (clip.x / clip.w, clip.y / clip.w);
            min_x = min_x.min(nx);
            min_y = min_y.min(ny);
            max_x = max_x.max(nx);
            max_y = max_y.max(ny);
        }
        frame.scissor_from_ndc(min_x, min_y, max_x, max_y)
    }

    pub(super) fn emit_shell(
        &self,
        posture: &MenuPosture,
        hosted: bool,
        canvas: AspectCanvas,
        target: &mut dyn MeshTarget,
    ) {
        let contour = MainMenuTablet::contour();
        let tablet = PausePanel::new().focused_tablet(posture, self.focused(posture), hosted, self.lift);
        let lifted = tablet.lifted_frame(canvas);
        MainMenuTablet::emit_shell(contour, hosted, &lifted, target);
    }

    pub(super) fn emit_pages(
        &self,
        phase: ModalPhase,
        posture: &MenuPosture,
        brief: &MissionBrief,
        (hosted, dialing): (bool, bool),
        canvas: AspectCanvas,
        emit_submenu: impl Fn(ModalPhase, &LimbFrame, &mut dyn MeshTarget),
        target: &mut dyn MeshTarget,
    ) {
        let contour = phase.tablet_contour();
        let (rx, _) = contour.measure(|x, y| (x, y));
        let clip_x = (rx - 0.012).max(0.05);
        let tablet = PausePanel::new().focused_tablet(posture, self.focused(posture), hosted, self.lift);
        let lifted = tablet.lifted_frame(canvas);

        let local = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
        let accent = if hosted { AMBER } else { COBALT };
        let emit_page = |page: ModalPhase, offset_x: f32, out: &mut dyn MeshTarget| {
            let mut clipped = ClippedTabletTarget::new(out, lifted, (offset_x, clip_x));
            if matches!(page, ModalPhase::EscapePause) {
                tablet.emit_page_content(brief, &local, &mut clipped);
            } else if page.tablet_hosted() {
                SubmenuRibbonSlab::new(page.tablet_contour(), accent, page.tablet_banner(hosted, dialing))
                    .emit(&local, &mut clipped);
                emit_submenu(page, &local, &mut clipped);
            }
        };

        if self.slide.active() {
            emit_page(self.slide.previous(), self.slide.outgoing_offset_x(contour), target);
            emit_page(phase, self.slide.incoming_offset_x(contour), target);
        } else {
            emit_page(phase, 0.0, target);
        }
    }

    #[cfg(test)]
    pub(super) fn emit_tablet(
        &self,
        phase: ModalPhase,
        posture: &MenuPosture,
        brief: &MissionBrief,
        flags: (bool, bool),
        canvas: AspectCanvas,
        emit_submenu: impl Fn(ModalPhase, &LimbFrame, &mut dyn MeshTarget),
        target: &mut dyn MeshTarget,
    ) {
        self.emit_shell(posture, flags.0, canvas, target);
        self.emit_pages(phase, posture, brief, flags, canvas, emit_submenu, target);
    }
}
