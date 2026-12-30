mod arm;
mod blueprint_mount;
mod heading;
mod mesh;
mod registry;
mod walkway;

use glam::Vec3;
use crate::block::GridCell;
pub use self::arm::RigArm;
pub(crate) use self::blueprint_mount::BlueprintHoist;
pub use self::mesh::{ClampLamp, DeskControlCue, RigJoystick};
pub use self::registry::{RigClampOutcome, RigPlacement, RigRegistry, SightLine};

pub(super) const BLOCK_STEP: f32 = GridCell::SPAN;
pub(super) const MIN_ROCKET_STEP: i32 = 3;
pub(super) const MAX_REACH_STEPS: i32 = 12;
pub(super) const MAX_HOIST_STEPS: i32 = 20;
/// Realistic horizontal docking radius (`m`) within which a vacant crane can clamp a nearby craft.
pub const MAX_CRANE_DOCK_RADIUS: f32 = 8.5;
/// Realistic vertical docking clearance (`m`) above the crane plinth for clamping a craft.
pub const MAX_CRANE_DOCK_ALTITUDE: f32 = 6.5;

/// Grid-cell half-radius (`±2` cells = `5 × 5` = `2.5m × 2.5m`) of the stationary crane base plate.
pub(crate) const PLINTH_CELL_RADIUS: i32 = 2;

/// Instantaneous turntable rotation around a slewing crane mast (`3` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurntableSpin {
    pivot: Vec3,
    axis: Vec3,
    angular_vel: f32,
}

impl TurntableSpin {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(pivot: Vec3, axis: Vec3, angular_vel: f32) -> Self {
        Self { pivot, axis, angular_vel }
    }

    pub fn shifted(self, delta: Vec3) -> Self {
        Self::new(self.pivot + delta, self.axis, self.angular_vel)
    }

    /// Rotates `point` around the crane mast over `dt` and delivers `(next_point, axis, delta_rad)`.
    pub fn carry(self, point: Vec3, dt: f32, apply: impl FnOnce(Vec3, Vec3, f32)) {
        let delta_rad = self.angular_vel * dt;
        let rot = glam::Quat::from_axis_angle(self.axis, delta_rad);
        apply(self.pivot + rot * (point - self.pivot), self.axis, delta_rad);
    }
}

/// Ground-pad validator checking that a `5 × 5` crane base plate sits on flat, unobstructed terrain (`1` field).
pub(crate) struct CraneFootprint<'a> {
    relief: &'a dyn super::ReliefElevation,
}

impl<'a> CraneFootprint<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(relief: &'a dyn super::ReliefElevation) -> Self {
        Self { relief }
    }

    pub(crate) fn clear_at(&self, u: i32, v: i32, base: f32) -> bool {
        for dv in -PLINTH_CELL_RADIUS..=PLINTH_CELL_RADIUS {
            for du in -PLINTH_CELL_RADIUS..=PLINTH_CELL_RADIUS {
                let (nu, nv) = (u + du, v + dv);
                let elev = (self.relief.elevation_at(nu, nv) as f32) * 0.5;
                if (elev - base).abs() > 0.05 || self.relief.layer_occupied_at(nu, nv, base + 0.25) {
                    return false;
                }
            }
        }
        true
    }
}
