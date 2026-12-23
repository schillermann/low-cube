use crate::holo_slate::SlabContour;
use super::phase::ModalPhase;

const SLIDE_RATE: f32 = 4.6;
const SLIDE_CLEARANCE: f32 = 0.040;

/// Smooth horizontal touchscreen swipe state transitioning pages left/right on the rigid 3D Nostromo tablet (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct TabletSlide {
    previous: ModalPhase,
    progress: f32,
    direction: f32,
    from_rx: f32,
}

impl TabletSlide {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(previous: ModalPhase, progress: f32, direction: f32, from_rx: f32) -> Self {
        Self { previous, progress, direction, from_rx }
    }

    pub(super) const fn settled(phase: ModalPhase) -> Self {
        Self::new(phase, 1.0, -1.0, 0.340)
    }

    /// Starts a left-swipe (`-1.0`) when entering a deeper submenu or right-swipe (`+1.0`) when returning back.
    pub(super) fn transition(self, from: ModalPhase, to: ModalPhase, from_contour: SlabContour) -> Self {
        if from == to || !from.tablet_hosted() || !to.tablet_hosted() {
            return Self::settled(to);
        }
        let direction = if to.menu_depth() >= from.menu_depth() { -1.0 } else { 1.0 };
        let from_rx = from_contour.measure(|rx, _| rx);
        Self::new(from, 0.0, direction, from_rx)
    }

    pub(super) fn step(self, dt: f32) -> Self {
        if self.progress >= 1.0 {
            return self;
        }
        let next = (self.progress + dt.max(0.0) * SLIDE_RATE).min(1.0);
        Self::new(self.previous, next, self.direction, self.from_rx)
    }

    pub(super) const fn active(self) -> bool {
        self.progress < 0.999
    }

    pub(super) const fn previous(self) -> ModalPhase {
        self.previous
    }

    fn eased(self) -> f32 {
        let inv = 1.0 - self.progress.clamp(0.0, 1.0);
        1.0 - inv * inv * inv
    }

    /// Constant non-overlapping travel distance guaranteeing departing and arriving pages never collide or drift back.
    fn travel_span(self, target: SlabContour) -> f32 {
        let target_rx = target.measure(|rx, _| rx);
        self.from_rx + target_rx + SLIDE_CLEARANCE
    }

    /// Horizontal offset in local tablet meters for the departing page (`0 -> direction * span`).
    pub(super) fn outgoing_offset_x(self, target: SlabContour) -> f32 {
        self.direction * self.travel_span(target) * self.eased()
    }

    /// Horizontal offset in local tablet meters for the arriving submenu page (`-direction * span -> 0`).
    pub(super) fn incoming_offset_x(self, target: SlabContour) -> f32 {
        -self.direction * self.travel_span(target) * (1.0 - self.eased())
    }
}
