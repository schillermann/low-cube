mod avatar;
mod beam_stream;
mod coat_action;
mod impulse;
mod impulse_stack;
mod nozzle_notice;
mod ports;
mod projection;
mod satchel_confirm;
mod stance;
mod thermal;
mod trigger;
mod weld_action;
mod weld_projection;
#[cfg(test)]
mod coat_nozzle_tests;
#[cfg(test)]
mod eva_repair_tests;
#[cfg(test)]
mod hand_policy_tests;
#[cfg(test)]
mod landing_tests;
#[cfg(test)]
mod ore_notice_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod weld_tests;

use crate::avatar::Avatar;
use crate::controls::ActionBindings;
use self::nozzle_notice::ToolDeck;
use self::weld_action::WeldDeck;

/// Pure-OOP `Avatar` decorator orchestrating standalone Expanse belt tools (`CoreDrill`, `WeldTorch`, `CoatGun`) (`4` fields).
pub struct ToolBeltAvatar {
    origin: Box<dyn Avatar>,
    deck: ToolDeck,
    weld: WeldDeck,
    bindings: ActionBindings,
}

pub use self::stance::GripManifest;
#[cfg(test)]
pub use self::projection::{
    CoatSprayProjection, ExtractionParticles, FaceGlowProjection, HoloProjection, SilentProjection,
};
#[cfg(test)]
pub use self::stance::BeltTool;
