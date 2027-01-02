use glam::Vec3;
use crate::controls::{ActionBindings, ControlAction};
use super::super::nostromo_button::{AMBER, COBALT};

const FLY_IN_SECS: f32 = 0.36;
const HOLD_SECS: f32 = 4.20;
const FLY_OUT_SECS: f32 = 0.34;
const SLIDE_TRAVEL: f32 = 0.56;

const CAUTION_WELL: Vec3 = Vec3::new(0.048, 0.030, 0.010);
const CAUTION_HEAD: Vec3 = Vec3::new(0.072, 0.044, 0.014);
const CAUTION_RIM: Vec3 = Vec3::new(0.84, 0.54, 0.16);
const CAUTION_CORNER: Vec3 = Vec3::new(0.98, 0.72, 0.24);

/// Catalog of diegetic helmet visor notifications flying in at the top-right corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisorNoticeKind {
    NoJetpackInPack,
    NoJetpackMissing,
}

impl VisorNoticeKind {
    pub const fn tag(self) -> &'static str {
        match self {
            Self::NoJetpackInPack | Self::NoJetpackMissing => "EVA // THRUST",
        }
    }

    pub const fn headline(self) -> &'static str {
        match self {
            Self::NoJetpackInPack | Self::NoJetpackMissing => "NO JETPACK EQUIPPED",
        }
    }

    pub fn detail(self, bindings: &ActionBindings) -> String {
        match self {
            Self::NoJetpackInPack => {
                format!("PRESS [{}] TO EQUIP FROM PACK", bindings.badge_for(ControlAction::Satchel))
            }
            Self::NoJetpackMissing => String::from("CRAFT JETPACK AT SUIT FOUNDRY"),
        }
    }

    pub(super) const fn glass_palette(self) -> (Vec3, Vec3, Vec3, Vec3) {
        match self {
            Self::NoJetpackInPack | Self::NoJetpackMissing => {
                (CAUTION_WELL, CAUTION_HEAD, CAUTION_RIM, CAUTION_CORNER)
            }
        }
    }

    pub(super) fn ink_palette(self) -> (Vec3, Vec3, Vec3) {
        match self {
            Self::NoJetpackInPack | Self::NoJetpackMissing => {
                (AMBER * 0.92, Vec3::new(1.00, 0.90, 0.68), COBALT * 0.88)
            }
        }
    }

    pub const fn jetpack_warning(self) -> bool {
        matches!(self, Self::NoJetpackInPack | Self::NoJetpackMissing)
    }
}

/// Polymorphic top-right helmet visor notification feed with smooth fly-in and fly-out (`0` `Option` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VisorNoticeFeed {
    Quiet,
    Active {
        kind: VisorNoticeKind,
        elapsed: f32,
        duration: f32,
    },
}

impl VisorNoticeFeed {
    pub const fn quiet() -> Self {
        Self::Quiet
    }

    pub fn post(self, kind: VisorNoticeKind) -> Self {
        let total = FLY_IN_SECS + HOLD_SECS + FLY_OUT_SECS;
        match self {
            Self::Active { kind: cur, elapsed, duration }
                if cur == kind && elapsed < duration - FLY_OUT_SECS =>
            {
                Self::Active {
                    kind,
                    elapsed,
                    duration: (elapsed + HOLD_SECS + FLY_OUT_SECS).max(duration),
                }
            }
            _ => Self::Active { kind, elapsed: 0.0, duration: total },
        }
    }

    pub fn advance(self, dt: f32) -> Self {
        match self {
            Self::Quiet => Self::Quiet,
            Self::Active { kind, elapsed, duration } => {
                let next = elapsed + dt.max(0.0);
                if next >= duration {
                    Self::Quiet
                } else {
                    Self::Active { kind, elapsed: next, duration }
                }
            }
        }
    }

    pub const fn reconcile_jetpack(self, equipped: bool) -> Self {
        match self {
            Self::Active { kind, .. } if equipped && kind.jetpack_warning() => Self::Quiet,
            other => other,
        }
    }

    #[cfg(test)]
    pub const fn active(self) -> bool {
        matches!(self, Self::Active { .. })
    }

    /// Computes horizontal fly-in/out offset (`+0.56` offscreen right -> `0.0` settled) and opacity (`0..1`).
    pub fn motion(self) -> Option<(VisorNoticeKind, f32, f32)> {
        let Self::Active { kind, elapsed, duration } = self else {
            return None;
        };
        if elapsed < FLY_IN_SECS {
            let t = (elapsed / FLY_IN_SECS).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - t).powi(3);
            return Some((kind, (1.0 - ease) * SLIDE_TRAVEL, ease));
        }
        let remaining = (duration - elapsed).max(0.0);
        if remaining < FLY_OUT_SECS {
            let t = (1.0 - remaining / FLY_OUT_SECS).clamp(0.0, 1.0);
            let ease = t * t;
            return Some((kind, ease * SLIDE_TRAVEL, 1.0 - ease));
        }
        Some((kind, 0.0, 1.0))
    }
}
