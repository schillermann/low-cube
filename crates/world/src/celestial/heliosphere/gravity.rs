use std::cell::RefCell;
use glam::Vec3;
use crate::{GravityField, PlanetaryWorld};
use super::super::ephemeris::SolarEphemeris;
use super::vicinity::VicinityCache;

/// Offworld `GravityField` resolving active `VicinityCache` bodies and heliocentric Kepler ephemeris (`2` fields).
pub(super) struct OffworldGravity<'a> {
    vicinity: &'a RefCell<VicinityCache>,
    ephemeris: SolarEphemeris,
}

impl<'a> OffworldGravity<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(vicinity: &'a RefCell<VicinityCache>, ephemeris: SolarEphemeris) -> Self {
        Self { vicinity, ephemeris }
    }
}

impl GravityField for OffworldGravity<'_> {
    fn pull_direction_at(&self, position: Vec3) -> Vec3 {
        if let Some(body) = self.vicinity.borrow().body_near(position, 48.0) {
            return body.planet().pull_direction_at(position);
        }
        -self.ephemeris.dominant_up_at(position.as_dvec3())
    }

    fn surface_up_at(&self, position: Vec3) -> Vec3 {
        if let Some(body) = self.vicinity.borrow().body_near(position, 48.0) {
            return body.planet().surface_up_at(position);
        }
        self.ephemeris.dominant_up_at(position.as_dvec3())
    }

    fn apply_pull(&self, position: Vec3, dt: f32) -> Vec3 {
        if let Some(body) = self.vicinity.borrow().body_near(position, 32.0) {
            let g = self
                .ephemeris
                .snapshot_all(0.0)
                .into_iter()
                .find(|s| s.id() == body.body_id())
                .map_or(1.62, |s| s.surface_g());
            return body.planet().pull_direction_at(position) * (g * dt);
        }
        (self.ephemeris.gravity_accel_at(position.as_dvec3(), 0.0) * f64::from(dt)).as_vec3()
    }
}

/// Pure-OOP `GravityField` decorator routing Earth-local queries directly to `earth` in O(1) (`3` fields).
pub(super) struct HomeworldGravity<'a, G> {
    origin: G,
    earth: &'a dyn PlanetaryWorld,
    within_earth: bool,
}

impl<'a, G: GravityField> HomeworldGravity<'a, G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: G, earth: &'a dyn PlanetaryWorld, within_earth: bool) -> Self {
        Self { origin, earth, within_earth }
    }
}

impl<G: GravityField> GravityField for HomeworldGravity<'_, G> {
    fn pull_direction_at(&self, position: Vec3) -> Vec3 {
        if self.within_earth {
            self.earth.pull_direction_at(position)
        } else {
            self.origin.pull_direction_at(position)
        }
    }

    fn surface_up_at(&self, position: Vec3) -> Vec3 {
        if self.within_earth {
            self.earth.surface_up_at(position)
        } else {
            self.origin.surface_up_at(position)
        }
    }

    fn apply_pull(&self, position: Vec3, dt: f32) -> Vec3 {
        self.origin.apply_pull(position, dt)
    }
}
