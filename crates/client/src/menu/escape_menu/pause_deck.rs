use glam::Vec3;
use winit::keyboard::KeyCode;
use world::MeshTarget;
use crate::attire::{LimbFrame, TabletPresentation};
use crate::holo_slate::GlassSlab;
use crate::menu::command_deck::CommandDeck;
use crate::menu::nostromo_button::{AMBER, COBALT};
use crate::menu::pause_panel::{MenuPosture, PausePanel, PauseSelection};
use crate::menu::pause_tablet::MainMenuTablet;
use crate::menu::widget::{AspectCanvas, ScreenPoint};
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
        self.deck.reset_first();
        if !self.lift.right_hand_stowed() {
            self.lift = TabletPresentation::raised();
        }
    }

    pub(super) fn open(&mut self) {
        self.lift = TabletPresentation::new(TABLET_LIFT_ORIGIN);
        self.deck.reset_first();
        self.slide = TabletSlide::settled(ModalPhase::EscapePause);
    }

    pub(super) fn return_from_subpanel(&mut self) {
        if !self.lift.right_hand_stowed() {
            self.lift = TabletPresentation::new(TABLET_LIFT_ORIGIN);
        }
        self.deck.ensure_focused();
    }

    pub(super) fn transition_page(&mut self, from: ModalPhase, to: ModalPhase, mp_expanded: bool) {
        if from == to {
            return;
        }
        if to.tablet_hosted() && !from.tablet_hosted() {
            self.lift = TabletPresentation::new(TABLET_LIFT_ORIGIN);
            self.slide = TabletSlide::settled(to);
            return;
        }
        if from.tablet_hosted() && to.tablet_hosted() {
            let current_contour = self.slide.contour_toward(from.tablet_contour(mp_expanded));
            self.slide = self.slide.transition(from, to, current_contour);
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
        self.deck.track_choice(PausePanel::new().select_in(posture, pointer), posture.rows());
    }

    pub(super) fn step_key(&mut self, posture: &MenuPosture, code: KeyCode) -> Option<PauseSelection> {
        self.deck.step_key(code, posture.rows())
    }

    fn focused(&self, posture: &MenuPosture) -> PauseSelection {
        self.deck
            .focused_in(posture.rows())
            .unwrap_or(PauseSelection::Unmatched)
    }

    pub(super) fn emit_tablet(
        &self,
        phase: ModalPhase,
        posture: &MenuPosture,
        meta: (bool, bool, bool),
        canvas: AspectCanvas,
        emit_submenu: impl Fn(ModalPhase, &LimbFrame, &mut dyn MeshTarget),
        target: &mut dyn MeshTarget,
    ) {
        let (hosted, dialing, mp_expanded) = meta;
        let target_contour = phase.tablet_contour(mp_expanded);
        let contour = self.slide.contour_toward(target_contour);
        let (rx, _) = contour.measure(|x, y| (x, y));
        let clip_x = (rx - 0.012).max(0.05);
        let span = rx * 2.15;
        let tablet = PausePanel::new().focused_tablet(posture, self.focused(posture), hosted, self.lift);
        let lifted = tablet.lifted_frame(canvas);
        MainMenuTablet::emit_shell(contour, hosted, &lifted, target);

        let local = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
        let accent = if hosted { AMBER } else { COBALT };
        let emit_page = |page: ModalPhase, offset_x: f32, out: &mut dyn MeshTarget| {
            let mut clipped = ClippedTabletTarget::new(out, lifted, (offset_x, clip_x));
            if matches!(page, ModalPhase::EscapePause) {
                tablet.emit_page_content(&local, &mut clipped);
            } else if page.tablet_hosted() {
                let page_contour = page.tablet_contour(mp_expanded);
                SubmenuRibbonSlab::new(page_contour, accent, page.tablet_banner(hosted, dialing))
                    .emit(&local, &mut clipped);
                emit_submenu(page, &local, &mut clipped);
            }
        };

        if self.slide.active() {
            emit_page(self.slide.previous(), self.slide.outgoing_offset_x(span), target);
            emit_page(phase, self.slide.incoming_offset_x(span), target);
        } else {
            emit_page(phase, 0.0, target);
        }
    }
}
