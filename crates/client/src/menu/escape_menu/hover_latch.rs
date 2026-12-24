use crate::menu::widget::{AspectCanvas, ScreenPoint};

const HOVER_DEADZONE_SQ: f32 = 0.008 * 0.008;

/// Polymorphic pointer-hover gate keeping stationary desktop cursors from hijacking keyboard focus.
#[derive(Clone, Copy, Debug, PartialEq)]
enum LatchPhase {
    AwaitingInitial(ScreenPoint),
    Anchored { current: ScreenPoint, anchor: ScreenPoint },
    Tracking(ScreenPoint),
}

/// Immutable pointer position and deliberate-hover latch owned by `EscapeMenu` (`1` private field).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct HoverLatch {
    phase: LatchPhase,
}

impl HoverLatch {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(phase: LatchPhase) -> Self {
        Self { phase }
    }

    pub(super) const fn awaiting_initial() -> Self {
        Self::new(LatchPhase::AwaitingInitial(ScreenPoint::center()))
    }

    pub(super) const fn anchored(point: ScreenPoint) -> Self {
        Self::new(LatchPhase::Anchored { current: point, anchor: point })
    }

    pub(super) fn unprojected(self, canvas: AspectCanvas) -> ScreenPoint {
        let raw = match self.phase {
            LatchPhase::AwaitingInitial(pt)
            | LatchPhase::Anchored { current: pt, .. }
            | LatchPhase::Tracking(pt) => pt,
        };
        canvas.unproject(raw)
    }

    pub(super) const fn reanchored(self) -> Self {
        match self.phase {
            LatchPhase::AwaitingInitial(pt) => Self::new(LatchPhase::AwaitingInitial(pt)),
            LatchPhase::Anchored { current, .. } | LatchPhase::Tracking(current) => {
                Self::new(LatchPhase::Anchored { current, anchor: current })
            }
        }
    }

    /// Updates cursor coordinates and reports whether deliberate pointer travel should steer menu hover focus.
    pub(super) fn advance(self, next: ScreenPoint) -> (Self, bool) {
        match self.phase {
            LatchPhase::AwaitingInitial(_) => {
                (Self::new(LatchPhase::Anchored { current: next, anchor: next }), false)
            }
            LatchPhase::Anchored { anchor, .. } => {
                let dist_sq = next.transfer(|nx, ny| {
                    anchor.transfer(|ax, ay| {
                        let (dx, dy) = (nx - ax, ny - ay);
                        dx * dx + dy * dy
                    })
                });
                if dist_sq >= HOVER_DEADZONE_SQ {
                    (Self::new(LatchPhase::Tracking(next)), true)
                } else {
                    (Self::new(LatchPhase::Anchored { current: next, anchor }), false)
                }
            }
            LatchPhase::Tracking(_) => (Self::new(LatchPhase::Tracking(next)), true),
        }
    }
}
