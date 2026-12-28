mod avatar;
mod beam_stream;
mod build_projection;
mod coat_action;
mod deck_hologram;
mod impulse;
mod impulse_stack;
mod marker_mount;
mod nozzle_notice;
mod ports;
mod projection;
mod satchel_confirm;
mod stance;
mod trigger;
mod weld_action;
mod weld_projection;
#[cfg(test)]
mod hand_policy_tests;
#[cfg(test)]
mod build_spin_tests;
#[cfg(test)]
mod coat_nozzle_tests;
#[cfg(test)]
mod eva_repair_tests;
#[cfg(test)]
mod holo_deck_tests;
#[cfg(test)]
mod landing_tests;
#[cfg(test)]
mod marker_mount_tests;
#[cfg(test)]
mod ore_notice_tests;
#[cfg(test)]
mod placard_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod weld_tests;

use crate::avatar::Avatar;
use crate::controls::ActionBindings;
use self::nozzle_notice::ToolDeck;
use self::weld_action::WeldDeck;

/// Pure-OOP `Avatar` decorator orchestrating Multi-Tool, two-class hand placement, and standalone `WeldTorch` (`4` fields).
pub struct MultiToolAvatar {
    origin: Box<dyn Avatar>,
    deck: ToolDeck,
    weld: WeldDeck,
    bindings: ActionBindings,
}

pub use self::stance::GripManifest;
#[cfg(test)]
pub use self::projection::{
    BrightenedProjection, ExtractionParticles, FaceGlowProjection, HoloProjection,
    PyramidBeamProjection, SilentProjection,
};
#[cfg(test)]
pub use self::stance::{ToolMode, ToolStance};
