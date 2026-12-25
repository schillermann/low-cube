mod arm;
mod blueprint_mount;
mod heading;
mod mesh;
mod registry;

use crate::block::GridCell;
pub use self::arm::RigArm;
pub(crate) use self::blueprint_mount::BlueprintHoist;
pub use self::mesh::RigJoystick;
pub use self::registry::{RigPlacement, RigRegistry};

pub(super) const BLOCK_STEP: f32 = GridCell::SPAN;
pub(super) const MIN_ROCKET_STEP: i32 = 3;
pub(super) const MAX_REACH_STEPS: i32 = 12;
pub(super) const MAX_HOIST_STEPS: i32 = 16;
