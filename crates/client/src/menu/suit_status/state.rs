use glam::Vec3;
use crate::attire::DrillBit;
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

    /// Converts boot progress into a unified `VisorAperture` for shared corner expansion and fade curves.
    pub fn aperture(self) -> super::super::visor_box::VisorAperture {
        match self {
            Self::Online => super::super::visor_box::VisorAperture::settled(),
            Self::Booting(elapsed) => {
                let phase = (elapsed / VISOR_BOOT_SECONDS).clamp(0.0, 1.0);
                super::super::visor_box::VisorAperture::boot(phase)
            }
        }
    }
}

/// Immutable EVA suit toggle snapshot rendered in the bottom-right status panel (`4` private fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuitTelemetry {
    boots: SuitBootsState,
    lamp_lit: bool,
    bit: DrillBit,
    rig_tag: &'static str,
}

impl SuitTelemetry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_tag(boots: SuitBootsState, lamp_lit: bool, bit: DrillBit, rig_tag: &'static str) -> Self {
        Self { boots, lamp_lit, bit, rig_tag }
    }

    pub const fn from_rig(boots: SuitBootsState, lamp_lit: bool, bit: DrillBit, rig: world::SuitRig) -> Self {
        let tag = match (rig.jetpack_equipped(), rig.g_vest_equipped()) {
            (true, true) => "EVA // FULL",
            (true, false) => "EVA // JET",
            (false, true) => "EVA // G-RIG",
            (false, false) => "EVA SUIT",
        };
        Self::with_tag(boots, lamp_lit, bit, tag)
    }

    #[cfg(test)]
    pub const fn new(boots: SuitBootsState, lamp_lit: bool, bit: DrillBit) -> Self {
        Self::with_tag(boots, lamp_lit, bit, "EVA SUIT")
    }

    pub const fn suit_tag(self) -> &'static str {
        self.rig_tag
    }

    /// Transfers encapsulated toggle states to a consumer without exposing raw getters.
    pub fn transfer<R>(self, f: impl FnOnce(SuitBootsState, bool, DrillBit) -> R) -> R {
        f(self.boots, self.lamp_lit, self.bit)
    }

    pub(super) fn bit_readout(bit: DrillBit) -> (&'static str, Vec3) {
        match bit {
            DrillBit::RegolithBit => ("REGOLITH", SOFT_COBALT),
            DrillBit::CarbideBore => ("CARBIDE", SOFT_AMBER),
            DrillBit::PlasmaCutter => ("PLASMA", bit.muzzle_glow() * 0.90),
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
