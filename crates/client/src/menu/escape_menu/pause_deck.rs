use glam::Vec3;
use world::MeshTarget;
use crate::attire::{LimbFrame, TabletPresentation};
use crate::holo_slate::GlassSlab;
use crate::menu::pause_panel::{PausePanel, PauseSelection};
use crate::menu::pause_tablet::MainMenuTablet;
use crate::menu::widget::{AspectCanvas, ScreenPoint};
use super::phase::ModalPhase;
use super::tablet_slide::TabletSlide;
use super::tablet_surface::{ClippedTabletTarget, SubmenuRibbonSlab};

const TABLET_LIFT_ORIGIN: f32 = 0.45;
const PHOSPHOR: Vec3 = Vec3::new(0.24, 0.98, 0.48);
const AMBER: Vec3 = Vec3::new(1.00, 0.68, 0.16);

/// Encapsulated Main Menu glass-tablet lift state, W/S keyboard focus, and horizontal page swipe (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct PauseDeck {
    lift: TabletPresentation,
    focus: PauseSelection,
    slide: TabletSlide,
}

impl PauseDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(lift: TabletPresentation, focus: PauseSelection, slide: TabletSlide) -> Self {
        Self { lift, focus, slide }
    }

    pub(super) const fn stowed() -> Self {
        Self::new(TabletPresentation::stowed(), PauseSelection::Resume, TabletSlide::settled(ModalPhase::EscapePause))
    }

    pub(super) const fn raised_on(phase: ModalPhase) -> Self {
        Self::new(TabletPresentation::raised(), PauseSelection::Resume, TabletSlide::settled(phase))
    }

    pub(super) fn open(&mut self) {
        self.lift = TabletPresentation::new(TABLET_LIFT_ORIGIN);
        self.focus = PauseSelection::Resume;
        self.slide = TabletSlide::settled(ModalPhase::EscapePause);
    }

    pub(super) fn return_from_subpanel(&mut self) {
        if !self.lift.right_hand_stowed() {
            self.lift = TabletPresentation::new(TABLET_LIFT_ORIGIN);
        }
        if matches!(self.focus, PauseSelection::Unmatched) {
            self.focus = PauseSelection::Resume;
        }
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

    pub(super) fn track_pointer(&mut self, pointer: ScreenPoint) {
        self.focus = PausePanel::new().select(pointer);
    }

    pub(super) fn step_up(&mut self) {
        self.focus = self.focus.step_up();
    }

    pub(super) fn step_down(&mut self) {
        self.focus = self.focus.step_down();
    }

    pub(super) const fn focused(&self) -> PauseSelection {
        self.focus
    }

    pub(super) fn emit_tablet(
        &self,
        phase: ModalPhase,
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
        let tablet = PausePanel::new().focused_tablet(self.focus, hosted, self.lift);
        let lifted = tablet.lifted_frame(canvas, self.slide.yaw_recoil());
        MainMenuTablet::emit_shell(contour, hosted, &lifted, target);

        let local = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
        let accent = if hosted { AMBER } else { PHOSPHOR };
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
