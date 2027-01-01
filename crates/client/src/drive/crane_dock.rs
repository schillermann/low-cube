use glam::Vec3;
use world::PlanetaryWorld;
use super::{HelmedCraft, VehiclePilot};

/// Maximum craft speed (`m/s`) allowed when clamping onto a vacant crane from Rocket Cam.
const MAX_DOCK_SPEED_SQ: f32 = 4.0;

/// Polymorphic Rocket-Cam crane and station boarding-bridge docking status.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CraneDockStatus {
    Unavailable,
    InRange(f32),
    Clamped,
    GateInRange(u8, f32),
    GateDocked(u8),
}

impl CraneDockStatus {
    pub const fn clamped(self) -> bool {
        matches!(self, Self::Clamped | Self::GateDocked(_))
    }

    pub const fn gate_prompt(self) -> bool {
        matches!(self, Self::GateInRange(_, _) | Self::GateDocked(_))
    }
}

impl HelmedCraft {
    pub const fn origin(&self) -> Vec3 { self.assembly.origin() }
    pub fn spacefaring(&self) -> bool { self.assembly.spacefaring() }
    pub const fn crane_clamped(&self) -> bool { self.assembly.crane_clamped() }
    pub const fn clamped_mast(&self) -> Option<Vec3> { self.assembly.clamped_mast() }
    pub const fn gate_docked(&self) -> Option<(world::CraftIdentity, u8, Vec3)> {
        self.assembly.gate_docked()
    }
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

    /// Evaluates whether the active spacecraft is docked or within range of a boarding bridge or vacant crane.
    pub fn crane_dock_status(&self, world: &dyn PlanetaryWorld) -> CraneDockStatus {
        let Self::Driving(craft) = self else {
            return CraneDockStatus::Unavailable;
        };
        if !craft.spacefaring() {
            return CraneDockStatus::Unavailable;
        }
        if let Some((_, gate, _)) = craft.gate_docked() {
            return CraneDockStatus::GateDocked(gate);
        }
        if craft.crane_clamped() {
            return CraneDockStatus::Clamped;
        }
        if !craft.low_speed_for_dock(MAX_DOCK_SPEED_SQ) {
            return CraneDockStatus::Unavailable;
        }
        if let Some((gate, dist)) = world.nearby_boarding_gate(craft.origin()) {
            return CraneDockStatus::GateInRange(gate, dist);
        }
        if !craft.assembly().blueprint().crane_dockable() {
            return CraneDockStatus::Unavailable;
        }
        world
            .nearby_vacant_crane(craft.origin())
            .map_or(CraneDockStatus::Unavailable, CraneDockStatus::InRange)
    }

    /// Auto-docks or undocks the active rocket at a nearby station boarding bridge or surface crane.
    pub fn toggle_crane_dock(&mut self, world: &mut dyn PlanetaryWorld) -> Option<Vec3> {
        let Self::Driving(craft) = self else {
            return None;
        };
        if !craft.spacefaring() {
            return None;
        }
        if let Some((_, _, outward)) = craft.gate_docked() {
            let next_pose = craft
                .assembly()
                .pose()
                .with_origin(craft.origin() + outward.normalize_or_zero() * 1.25);
            let released = world::VehicleAssembly::from_blueprint(
                craft.assembly().blueprint().clone(),
                next_pose,
            );
            let next = HelmedCraft::boarded_in(released, world);
            let pos = next.seat_position(world);
            *craft = next;
            return Some(pos);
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
        if let Some(docked) = world.dock_craft_to_boarding_gate(craft.assembly()) {
            let next = HelmedCraft::boarded_in(docked, world);
            let pos = next.seat_position(world);
            *craft = next;
            return Some(pos);
        }
        let clamped = world.dock_craft_to_rig(craft.assembly())?;
        let next = HelmedCraft::boarded_in(clamped, world);
        let pos = next.seat_position(world);
        *craft = next;
        Some(pos)
    }
}
