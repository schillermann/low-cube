mod earthworks;
mod traits;

use glam::Vec3;
use crate::{GravityField, GridFleet, PlanetaryWorld};

/// `PlanetaryWorld` decorator simulating free, rotating, burning, and docked `GridBody`s in space (`2` private fields).
pub struct OrbitalFleetWorld<W> {
    origin: W,
    fleet: GridFleet,
}

impl<W> OrbitalFleetWorld<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: W, fleet: GridFleet) -> Self {
        Self { origin, fleet }
    }

    pub const fn wrapping(origin: W) -> Self {
        Self::new(origin, GridFleet::untouched())
    }

    pub fn with_leo_station(origin: W, station_center: Vec3) -> Self {
        let station = super::UnnOrbitalStationBlueprint::new().anchored_at(station_center);
        Self::new(origin, GridFleet::new(vec![station]))
    }

    pub const fn fleet(&self) -> &GridFleet {
        &self.fleet
    }

    pub fn fleet_mut(&mut self) -> &mut GridFleet {
        &mut self.fleet
    }

    pub(super) const fn inner(&self) -> &W {
        &self.origin
    }

    pub(super) fn inner_mut(&mut self) -> &mut W {
        &mut self.origin
    }

    pub(super) fn step_fleet_six_dof(&mut self, dt: f32) -> bool
    where
        W: PlanetaryWorld,
    {
        let origin = &self.origin;
        let moved = self.fleet.step_six_dof(dt, |pos| origin.apply_pull(pos, dt));
        if moved {
            let touchdown = crate::grid_body::OrbitalTouchdown::new(origin);
            for body in self.fleet.bodies_mut() {
                touchdown.confine_body(body, dt);
            }
        }
        let hatches_moved = self.fleet.step_hatches(dt);
        moved || hatches_moved
    }
}

impl<W: GravityField> GravityField for OrbitalFleetWorld<W> {
    fn pull_direction_at(&self, position: Vec3) -> Vec3 { self.origin.pull_direction_at(position) }
    fn surface_up_at(&self, position: Vec3) -> Vec3 { self.origin.surface_up_at(position) }
    fn apply_pull(&self, position: Vec3, dt: f32) -> Vec3 { self.origin.apply_pull(position, dt) }
}
