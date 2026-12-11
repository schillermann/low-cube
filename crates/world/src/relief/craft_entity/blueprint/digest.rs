use super::super::super::vehicle_assembly::VehiclePart;

/// Immutable precomputed structural metrics of a `CraftBlueprint` for `O(1)` per-frame queries (`3` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HullDigest {
    fingerprint: u64,
    wheel_lift: f32,
    spacefaring: bool,
}

impl HullDigest {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(fingerprint: u64, wheel_lift: f32, spacefaring: bool) -> Self {
        Self { fingerprint, wheel_lift, spacefaring }
    }

    /// Secondary constructor computing fingerprint, wheel lift, and spacefaring flag in a single pass.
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
        Self::new(fingerprint, wheel_lift, spacefaring)
    }

    pub const fn fingerprint(self) -> u64 { self.fingerprint }
    pub const fn wheel_lift(self) -> f32 { self.wheel_lift }
    pub const fn spacefaring(self) -> bool { self.spacefaring }
}
