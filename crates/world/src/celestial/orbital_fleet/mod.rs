mod earthworks;
mod free_fall;
mod traits;

use glam::Vec3;
use crate::{GravityField, GridFleet, PlanetaryWorld};
use super::faction_outposts::{FactionOutpost, StationSpawn};
use self::free_fall::{AnchorSpan, FreeFallZone};

/// `PlanetaryWorld` decorator simulating free, rotating, burning, and docked `GridBody`s in space (`4` private fields).
pub struct OrbitalFleetWorld<W> {
    origin: W,
    fleet: GridFleet,
    free_fall: FreeFallZone,
    home_spawn: StationSpawn,
}

impl<W> OrbitalFleetWorld<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_spawn(
        origin: W,
        fleet: GridFleet,
        free_fall: FreeFallZone,
        home_spawn: StationSpawn,
    ) -> Self {
        Self { origin, fleet, free_fall, home_spawn }
    }

    pub const fn with_free_fall(origin: W, fleet: GridFleet, free_fall: FreeFallZone) -> Self {
        Self::with_spawn(origin, fleet, free_fall, StationSpawn::PlanetaryPlinth)
    }

    pub const fn new(origin: W, fleet: GridFleet) -> Self {
        Self::with_free_fall(origin, fleet, FreeFallZone::orbital_hub())
    }

    pub const fn wrapping(origin: W) -> Self {
        Self::new(origin, GridFleet::untouched())
    }

    pub fn with_leo_station(origin: W, station_center: Vec3) -> Self {
        let station = super::UnnOrbitalStationBlueprint::new().anchored_at(station_center);
        Self::with_free_fall(
            origin,
            GridFleet::new(vec![station]),
            FreeFallZone::for_station_origin(station_center),
        )
    }

    pub fn with_faction_outpost(origin: W, outpost: FactionOutpost, leo_center: Vec3) -> Self {
        let (body, anchor_center, spawn) = outpost.build(leo_center);
        let free_fall = match spawn {
            StationSpawn::PlanetaryPlinth => FreeFallZone::for_station_origin(anchor_center),
            StationSpawn::DeckAnchor(_) if anchor_center == Vec3::ZERO => {
                FreeFallZone::for_station_origin(anchor_center)
            }
            StationSpawn::DeckAnchor(_) => FreeFallZone::new(10_000.0, 20_000.0),
        };
        Self::with_spawn(origin, GridFleet::new(vec![body]), free_fall, spawn)
    }

    pub(super) const fn home_spawn(&self) -> StationSpawn {
        self.home_spawn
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
        let free_fall = self.free_fall;
        let anchors = AnchorSpan::from_fleet(&self.fleet);
        let moved = self.fleet.step_six_dof(dt, |pos| {
            free_fall.attenuate_anchors(&anchors, pos, origin.apply_pull(pos, dt))
        });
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
    fn apply_pull(&self, position: Vec3, dt: f32) -> Vec3 {
        self.free_fall.attenuate_fleet(&self.fleet, position, self.origin.apply_pull(position, dt))
    }
}
