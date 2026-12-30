use glam::Vec3;
use world::PlanetaryWorld;
use super::{HelmedCraft, VehiclePilot};

/// Maximum craft speed (`m/s`) allowed when clamping onto a vacant crane from Rocket Cam.
const MAX_DOCK_SPEED_SQ: f32 = 4.0;

/// Polymorphic Rocket-Cam crane docking status displayed in the bottom-left HUD corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CraneDockStatus {
    Unavailable,
    InRange(f32),
    Clamped,
}

impl CraneDockStatus {
    pub const fn clamped(self) -> bool {
        matches!(self, Self::Clamped)
    }
}

impl HelmedCraft {
    pub const fn origin(&self) -> Vec3 { self.assembly.origin() }
    pub fn spacefaring(&self) -> bool { self.assembly.spacefaring() }
    pub const fn crane_clamped(&self) -> bool { self.assembly.crane_clamped() }
    pub const fn clamped_mast(&self) -> Option<Vec3> { self.assembly.clamped_mast() }
    pub(super) const fn assembly(&self) -> &world::VehicleAssembly { &self.assembly }
    pub(super) fn low_speed_for_dock(&self, max_sq: f32) -> bool {
        self.drive.space_velocity().length_squared() <= max_sq
    }
}

impl VehiclePilot {
    pub fn helmed_identity(&self) -> Option<world::CraftIdentity> {
        match self {
            Self::Driving(craft) => Some(craft.assembly().identity()),
            _ => None,
        }
    }

    /// Evaluates whether the active spacecraft is crane-clamped or within realistic docking range of a vacant crane.
    pub fn crane_dock_status(&self, world: &dyn PlanetaryWorld) -> CraneDockStatus {
        let Self::Driving(craft) = self else {
            return CraneDockStatus::Unavailable;
        };
        if !craft.spacefaring() || !craft.assembly().blueprint().crane_dockable() {
            return CraneDockStatus::Unavailable;
        }
        if craft.crane_clamped() {
            return CraneDockStatus::Clamped;
        }
        if !craft.low_speed_for_dock(MAX_DOCK_SPEED_SQ) {
            return CraneDockStatus::Unavailable;
        }
        world
            .nearby_vacant_crane(craft.origin())
            .map_or(CraneDockStatus::Unavailable, CraneDockStatus::InRange)
    }

    /// Manually undocks a crane-clamped rocket or docks an undocked rocket onto a vacant crane within realistic radius.
    pub fn toggle_crane_dock(&mut self, world: &mut dyn PlanetaryWorld) -> Option<Vec3> {
        let Self::Driving(craft) = self else {
            return None;
        };
        if !craft.spacefaring() {
            return None;
        }
        if let Some(mast_world) = craft.clamped_mast() {
            let free = world.undock_crane_craft(mast_world)?;
            let next = HelmedCraft::boarded_in(free, world);
            let pos = next.seat_position(world);
            *craft = next;
            return Some(pos);
        }
        if !craft.low_speed_for_dock(MAX_DOCK_SPEED_SQ) {
            return None;
        }
        let clamped = world.dock_craft_to_rig(craft.assembly())?;
        let next = HelmedCraft::boarded_in(clamped, world);
        let pos = next.seat_position(world);
        *craft = next;
        Some(pos)
    }
}
