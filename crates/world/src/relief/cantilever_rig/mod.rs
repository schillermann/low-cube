mod arm;
mod blueprint_mount;
mod heading;
mod mesh;
mod registry;
mod walkway;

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
