mod motion;
#[cfg(test)]
mod tests;
mod visor_ink;

use glam::{Mat4, Vec2, Vec3};
use world::{DeskControlCue, MeshTarget, PlanetaryWorld};
use crate::surface::DisplayFrame;
use self::motion::CalloutMotion;

const MAX_STICKY_DISTANCE: f32 = 6.5;
const STICKY_CONE_COS: f32 = 0.962;
const MAX_VISOR_RADIUS: f32 = 0.52;
const INITIAL_LOCK_PHASE: f32 = 0.02;
const OPEN_DURATION_SEC: f32 = 0.65;
const RETRACT_DURATION_SEC: f32 = 0.28;

/// Polymorphic helmet-visor readout animating lock-on, sticky tracking, and smooth retraction on crane controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DeskAimReadout {
    Absent,
    Latched { cue: DeskControlCue, anchor: Vec3, phase: f32 },
    Retracting { cue: DeskControlCue, anchor: Vec3, phase: f32 },
}

impl DeskAimReadout {
    fn same_control_slot(a: DeskControlCue, b: DeskControlCue) -> bool {
        matches!(
            (a, b),
            (DeskControlCue::HoistStick, DeskControlCue::HoistStick)
                | (DeskControlCue::ReachStick, DeskControlCue::ReachStick)
                | (DeskControlCue::SlewStick, DeskControlCue::SlewStick)
                | (
                    DeskControlCue::MagLockDock | DeskControlCue::MagLockUndock | DeskControlCue::MagLockNoTarget,
                    DeskControlCue::MagLockDock | DeskControlCue::MagLockUndock | DeskControlCue::MagLockNoTarget,
                )
        )
    }

    /// Advances the lock-on sweep or retraction animation by `dt` seconds.
    pub fn advanced(self, dt: f32) -> Self {
        let step = dt.clamp(0.0, 0.1);
        match self {
            Self::Absent => Self::Absent,
            Self::Latched { cue, anchor, phase } => Self::Latched {
                cue,
                anchor,
                phase: (phase + step / OPEN_DURATION_SEC).min(1.0),
            },
            Self::Retracting { cue, anchor, phase } => {
                let next = phase - step / RETRACT_DURATION_SEC;
                if next <= 0.0 {
                    Self::Absent
                } else {
                    Self::Retracting { cue, anchor, phase: next }
                }
            }
        }
    }

    /// Updates the latched control: snaps immediately onto any newly aimed control, stays glued to the
    /// previously aimed control within the release cone while refreshing live state, and smoothly retracts beyond it.
    pub fn reconcile(self, eye: Vec3, view_dir: Vec3, world: &dyn PlanetaryWorld) -> Self {
        if let Some((cue, anchor)) = world.aimed_rig_anchor(eye, view_dir) {
            let phase = match self {
                Self::Latched { cue: prev, phase, .. } | Self::Retracting { cue: prev, phase, .. }
                    if Self::same_control_slot(prev, cue) =>
                {
                    phase.max(INITIAL_LOCK_PHASE)
                }
                _ => INITIAL_LOCK_PHASE,
            };
            return Self::Latched { cue, anchor, phase };
        }
        let (cue, anchor, phase) = match self {
            Self::Absent => return Self::Absent,
            Self::Retracting { cue, anchor, phase } => return Self::Retracting { cue, anchor, phase },
            Self::Latched { cue, anchor, phase } => (cue, anchor, phase),
        };
        let to_anchor = anchor - eye;
        let dist = to_anchor.length();
        if dist <= 0.05 || dist > MAX_STICKY_DISTANCE {
            return Self::Retracting { cue, anchor, phase };
        }
        let anchor_dir = to_anchor / dist;
        if view_dir.normalize_or_zero().dot(anchor_dir) < STICKY_CONE_COS {
            return Self::Retracting { cue, anchor, phase };
        }
        match world.aimed_rig_anchor(eye, anchor_dir) {
            Some((live_cue, live_anchor)) => Self::Latched { cue: live_cue, anchor: live_anchor, phase },
            None => Self::Retracting { cue, anchor, phase },
        }
    }
}

/// Collimated world-anchored helmet-visor callout HUD projecting animated lock-on brackets and a diagonal leader line (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct DeskControlHud {
    readout: DeskAimReadout,
    vp: Mat4,
    frame: DisplayFrame,
}

impl DeskControlHud {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(readout: DeskAimReadout, vp: Mat4, frame: DisplayFrame) -> Self {
        Self { readout, vp, frame }
    }

    fn projected_anchor(self, anchor: Vec3, ux: f32) -> Option<Vec2> {
        let clip = self.vp * anchor.extend(1.0);
        if clip.w <= 0.05 {
            return None;
        }
        let ndc = Vec2::new(clip.x / clip.w, clip.y / clip.w);
        let metric_dist = Vec2::new(ndc.x / ux, ndc.y).length();
        (metric_dist <= MAX_VISOR_RADIUS && ndc.x.abs() <= 0.90 && ndc.y.abs() <= 0.88).then_some(ndc)
    }

    pub fn emit(self, target: &mut dyn MeshTarget) {
        let (cue, anchor, phase) = match self.readout {
            DeskAimReadout::Absent => return,
            DeskAimReadout::Latched { cue, anchor, phase }
            | DeskAimReadout::Retracting { cue, anchor, phase } => (cue, anchor, phase),
        };
        let Some(origin) = self.projected_anchor(anchor, self.frame.inv_aspect()) else {
            return;
        };
        CalloutMotion::new(cue, phase, self.frame).emit(origin, target);
    }
}
