use glam::Vec3;
use crate::attire::ToolNozzle;
use super::super::nostromo_button::{AMBER, COBALT};

const VISOR_BOOT_SECONDS: f32 = 1.35;
pub(super) const DIM_BLUE: Vec3 = Vec3::new(0.42, 0.56, 0.64);
const SOFT_AMBER: Vec3 = Vec3::new(0.92, 0.64, 0.22);
const SOFT_COBALT: Vec3 = Vec3::new(0.24, 0.78, 0.92);

/// Polymorphic zero-G magnetic-boot engagement state (`0` `Option` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuitBootsState {
    Unequipped,
    Off,
    Armed,
    Locked,
}

impl SuitBootsState {
    pub const fn from_rig(equipped: bool, armed: bool, latched: bool) -> Self {
        if !equipped {
            Self::Unequipped
        } else {
            Self::from_flags(armed, latched)
        }
    }

    pub const fn from_flags(armed: bool, latched: bool) -> Self {
        if !armed {
            Self::Off
        } else if latched {
            Self::Locked
        } else {
            Self::Armed
        }
    }

    pub(super) const fn readout(self) -> (&'static str, Vec3) {
        match self {
            Self::Unequipped => ("NONE", DIM_BLUE),
            Self::Off => ("OFF", DIM_BLUE),
            Self::Armed => ("ARMED", SOFT_AMBER),
            Self::Locked => ("LOCKED", SOFT_COBALT),
        }
    }
}

/// Polymorphic EVA visor status-panel startup animation mirroring rocket nose-cam boot (`0` `Option` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VisorBoot {
    Booting(f32),
    Online,
}

impl VisorBoot {
    pub const fn booting() -> Self {
        Self::Booting(0.0)
    }

    pub const fn online() -> Self {
        Self::Online
    }

    pub fn advanced(self, dt: f32) -> Self {
        match self {
            Self::Online => Self::Online,
            Self::Booting(elapsed) => {
                let next = elapsed + dt.max(0.0);
                if next >= VISOR_BOOT_SECONDS {
                    Self::Online
                } else {
                    Self::Booting(next)
                }
            }
        }
    }

    /// Evaluates `(corner_expand, content_fade)` using the same ease-out cubic bracket sweep as `BootFrameOverlay`.
    pub fn expansion_and_fade(self) -> (f32, f32) {
        match self {
            Self::Online => (1.0, 1.0),
            Self::Booting(elapsed) => {
                let p = (elapsed / VISOR_BOOT_SECONDS).clamp(0.0, 1.0);
                let exp_raw = (p / 0.34).clamp(0.0, 1.0);
                let expand = 0.14 + 0.86 * (1.0 - (1.0 - exp_raw).powi(3));
                let fade_raw = ((p - 0.28) / 0.64).clamp(0.0, 1.0);
                let fade = fade_raw * fade_raw * (3.0 - 2.0 * fade_raw);
                (expand, fade)
            }
        }
    }
}

/// Immutable EVA suit toggle snapshot rendered in the bottom-right status panel (`4` private fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuitTelemetry {
    boots: SuitBootsState,
    lamp_lit: bool,
    nozzle: ToolNozzle,
    rig_tag: &'static str,
}

impl SuitTelemetry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_tag(boots: SuitBootsState, lamp_lit: bool, nozzle: ToolNozzle, rig_tag: &'static str) -> Self {
        Self { boots, lamp_lit, nozzle, rig_tag }
    }

    pub const fn from_rig(boots: SuitBootsState, lamp_lit: bool, nozzle: ToolNozzle, rig: world::SuitRig) -> Self {
        let tag = match (rig.jetpack_equipped(), rig.g_vest_equipped()) {
            (true, true) => "EVA // FULL",
            (true, false) => "EVA // JET",
            (false, true) => "EVA // G-RIG",
            (false, false) => "EVA SUIT",
        };
        Self::with_tag(boots, lamp_lit, nozzle, tag)
    }

    #[cfg(test)]
    pub const fn new(boots: SuitBootsState, lamp_lit: bool, nozzle: ToolNozzle) -> Self {
        Self::with_tag(boots, lamp_lit, nozzle, "EVA SUIT")
    }

    pub const fn suit_tag(self) -> &'static str {
        self.rig_tag
    }

    /// Transfers encapsulated toggle states to a consumer without exposing raw getters.
    pub fn transfer<R>(self, f: impl FnOnce(SuitBootsState, bool, ToolNozzle) -> R) -> R {
        f(self.boots, self.lamp_lit, self.nozzle)
    }

    pub(super) fn nozzle_readout(nozzle: ToolNozzle) -> (&'static str, Vec3) {
        match nozzle {
            ToolNozzle::RegolithNozzle => ("REGOLITH", SOFT_COBALT),
            ToolNozzle::CarbideBore => ("CARBIDE", SOFT_AMBER),
            ToolNozzle::PlasmaCutter => ("PLASMA", nozzle.muzzle_glow() * 0.90),
            ToolNozzle::PigmentNozzle => ("PIGMENT", Vec3::new(0.76, 0.88, 0.94)),
        }
    }

    pub(super) const fn lamp_readout(lamp_lit: bool) -> (&'static str, Vec3) {
        if lamp_lit {
            ("ON", SOFT_COBALT)
        } else {
            ("OFF", DIM_BLUE)
        }
    }

    pub(super) fn header_tones() -> (Vec3, Vec3) {
        (AMBER * 0.82, COBALT * 0.82)
    }
}
