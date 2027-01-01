use glam::Vec3;
use super::super::craft_entity::{CockpitScreen, CraftIdentity, LaunchTriptych};

/// Polymorphic mounted cockpit flatscreen feed preserved when perched on a stationary docked seat (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PerchedOptic {
    Absent,
    Mounted(CockpitScreen, (Vec3, Vec3, Vec3)),
}

/// Polymorphic mounted lower-bulkhead launch triptych preserved when perched (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PerchedTriptych {
    Absent,
    Mounted(LaunchTriptych),
}

/// Polymorphic mooring state distinguishing a free-moving vehicle from a crane-clamped or gate-docked rocket (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CraftMooring {
    Free,
    CraneClamped(Vec3),
    GateDocked(CraftIdentity, u8, Vec3),
}

/// Cohesive cockpit flatscreen and launch-triptych mounts keeping `VehicleAssembly` within 4 fields (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CockpitMounts {
    pub(super) optic: PerchedOptic,
    pub(super) triptych: PerchedTriptych,
}

impl CockpitMounts {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(optic: PerchedOptic, triptych: PerchedTriptych) -> Self {
        Self { optic, triptych }
    }

    pub const fn absent() -> Self {
        Self::new(PerchedOptic::Absent, PerchedTriptych::Absent)
    }
}
