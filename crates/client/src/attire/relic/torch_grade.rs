use glam::Vec3;
use world::SatchelManifest;
use super::HeldRelic;

/// Polymorphic Expanse industrial upgrade grade of the handheld `WeldTorch` derived from owned modules (`0` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TorchGrade {
    /// Mk.I Belter / OPA baseline twin-jaw driver & arc torch.
    BelterMk1,
    /// Mk.II UNN high-current arc capacitor upgrade (`1.6x` assembly rate, `1.35x` cooling).
    UnnMk2,
    /// Mk.III MCRN twin plasma manifold upgrade (`2.5x` assembly rate, `1.8x` cooling).
    McrnMk3,
}

impl TorchGrade {
    /// Resolves the highest owned Expanse `WeldTorch` upgrade grade in `manifest`.
    pub const fn from_manifest(manifest: &SatchelManifest) -> Self {
        if manifest.count_of(HeldRelic::PlasmaManifold.code()) > 0 {
            Self::McrnMk3
        } else if manifest.count_of(HeldRelic::ArcCapacitor.code()) > 0 {
            Self::UnnMk2
        } else {
            Self::BelterMk1
        }
    }

    /// Assembly / welding speed multiplier applied to baseline block assembly durations.
    pub const fn speed_factor(self) -> f32 {
        match self {
            Self::BelterMk1 => 1.0,
            Self::UnnMk2 => 1.6,
            Self::McrnMk3 => 2.5,
        }
    }

    /// Thermal dissipation multiplier governing cooldown rate between continuous welds.
    pub const fn cooling_factor(self) -> f32 {
        match self {
            Self::BelterMk1 => 1.0,
            Self::UnnMk2 => 1.35,
            Self::McrnMk3 => 1.8,
        }
    }

    /// Luminous accent tone painted onto the sculpted 3D `WeldTorchChassis` shroud & status LED.
    pub const fn accent_tint(self) -> Vec3 {
        match self {
            Self::BelterMk1 => Vec3::new(0.94, 0.56, 0.12),
            Self::UnnMk2 => Vec3::new(0.24, 0.86, 1.00),
            Self::McrnMk3 => Vec3::new(0.96, 0.26, 0.22),
        }
    }

    /// Concise industrial grade callout for diegetic HUD notices.
    pub const fn label(self) -> &'static str {
        match self {
            Self::BelterMk1 => "MK.I BELTER",
            Self::UnnMk2 => "MK.II UNN",
            Self::McrnMk3 => "MK.III MCRN",
        }
    }
}
