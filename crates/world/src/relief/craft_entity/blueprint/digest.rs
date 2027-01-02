use super::super::super::vehicle_assembly::VehiclePart;
use super::grid::HullGrid;

/// Immutable precomputed structural metrics and spatial column index of a `CraftBlueprint` (`4` fields).
#[derive(Clone, Debug, PartialEq)]
pub struct HullDigest {
    fingerprint: u64,
    wheel_lift: f32,
    spacefaring: bool,
    spatial: HullGrid,
}

impl HullDigest {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        fingerprint: u64,
        wheel_lift: f32,
        spacefaring: bool,
        spatial: HullGrid,
    ) -> Self {
        Self { fingerprint, wheel_lift, spacefaring, spatial }
    }

    /// Secondary constructor computing fingerprint, wheel lift, spacefaring flag, and spatial column grid in one pass.
    pub fn of(parts: &[VehiclePart]) -> Self {
        let mut fingerprint = 0xcbf2_9ce4_8422_2325_u64;
        let mut wheel_lift = 0.0f32;
        let mut spacefaring = false;
        for part in parts {
            fingerprint = part.digest_mix(fingerprint);
            if let Some(drop) = part.wheel_floor_drop() {
                wheel_lift = wheel_lift.max(drop);
            }
            if part.flight_console() {
                spacefaring = true;
            }
        }
        let spatial = HullGrid::of(parts, wheel_lift);
        Self::new(fingerprint, wheel_lift, spacefaring, spatial)
    }

    pub const fn fingerprint(&self) -> u64 { self.fingerprint }
    pub const fn wheel_lift(&self) -> f32 { self.wheel_lift }
    pub const fn spacefaring(&self) -> bool { self.spacefaring }
    pub(in crate::relief::craft_entity) const fn spatial(&self) -> &HullGrid { &self.spatial }

    pub(super) fn visit_soles(&self, parts: &[VehiclePart], visitor: impl FnMut(&VehiclePart)) {
        self.spatial.visit_soles(parts, visitor);
    }
}

impl super::CraftBlueprint {
    /// Returns a copy of this blueprint with every `weld_assembled()` part converted to an open `HullIntegrity::Frame` skeleton.
    pub fn as_skeleton(&self) -> Self {
        let parts = self.parts.iter().copied().map(VehiclePart::as_frame).collect();
        Self::new(self.identity, parts).with_signs(self.signs.clone())
    }

    pub fn hull_breach(&self) -> crate::HullBreachState {
        crate::HullBreachState::survey(&self.parts)
    }

    pub fn apply_touchdown_impact(&mut self, impact_speed_mps: f32) -> usize {
        let hits = crate::HullStress::new(&mut self.parts).apply_touchdown_impact(impact_speed_mps);
        if hits > 0 {
            self.digest = HullDigest::of(&self.parts);
        }
        hits
    }

    pub fn apply_reentry_heat(&mut self, speed_mps: f32, density: f32) -> usize {
        let shielded = self.thermal_shielded();
        let hits = crate::HullStress::new(&mut self.parts).apply_reentry_heat(speed_mps, density, shielded);
        if hits > 0 {
            self.digest = HullDigest::of(&self.parts);
        }
        hits
    }
}
