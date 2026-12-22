use std::f32::consts::PI;
use crate::holo_slate::SlabContour;
use super::phase::ModalPhase;

const SLIDE_RATE: f32 = 4.6;
const SWIPE_YAW_RAD: f32 = 0.065;

/// Smooth horizontal touchscreen swipe state transitioning pages left/right on the 3D Nostromo tablet (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct TabletSlide {
    previous: ModalPhase,
    progress: f32,
    direction: f32,
    from_extent: (f32, f32),
}

impl TabletSlide {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(previous: ModalPhase, progress: f32, direction: f32, from_extent: (f32, f32)) -> Self {
        Self { previous, progress, direction, from_extent }
    }

    pub(super) const fn settled(phase: ModalPhase) -> Self {
        Self::new(phase, 1.0, -1.0, (0.158, 0.222))
    }

    /// Starts a left-swipe (`-1.0`) when entering a deeper submenu or right-swipe (`+1.0`) when returning back.
    pub(super) fn transition(self, from: ModalPhase, to: ModalPhase, from_contour: SlabContour) -> Self {
        if from == to || !from.tablet_hosted() || !to.tablet_hosted() {
            return Self::settled(to);
        }
        let direction = if to.menu_depth() >= from.menu_depth() { -1.0 } else { 1.0 };
        let extent = from_contour.measure(|rx, ry| (rx, ry));
        Self::new(from, 0.0, direction, extent)
    }

    pub(super) fn step(self, dt: f32) -> Self {
        if self.progress >= 1.0 {
            return self;
        }
        let next = (self.progress + dt.max(0.0) * SLIDE_RATE).min(1.0);
        Self::new(self.previous, next, self.direction, self.from_extent)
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

    /// Horizontal offset in local tablet meters for the departing page (`0 -> -span` on left-swipe).
    pub(super) fn outgoing_offset_x(self, span: f32) -> f32 {
        self.direction * span * self.eased()
    }

    /// Horizontal offset in local tablet meters for the arriving submenu page (`+span -> 0` on left-swipe).
    pub(super) fn incoming_offset_x(self, span: f32) -> f32 {
        -self.direction * span * (1.0 - self.eased())
    }

    /// Subtle physical 3D wrist recoil yaw during the swipe impulse, settling smoothly back to zero.
    pub(super) fn yaw_recoil(self) -> f32 {
        if !self.active() {
            return 0.0;
        }
        self.direction * SWIPE_YAW_RAD * (self.progress.clamp(0.0, 1.0) * PI).sin()
    }

    /// Smoothly morphs the physical Nostromo glass tablet silhouette toward `target` during the swipe.
    pub(super) fn contour_toward(self, target: SlabContour) -> SlabContour {
        if !self.active() {
            return target;
        }
        let t = self.eased();
        let (tx, ty) = target.measure(|rx, ry| (rx, ry));
        let rx = self.from_extent.0 + (tx - self.from_extent.0) * t;
        let ry = self.from_extent.1 + (ty - self.from_extent.1) * t;
        SlabContour::terminal(rx, ry)
    }
}
