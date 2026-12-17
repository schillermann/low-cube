use super::super::super::vehicle_assembly::VehiclePart;

/// Immutable precomputed structural metrics and bottom-footprint sole indices of a `CraftBlueprint` (`4` fields).
#[derive(Clone, Debug, PartialEq)]
pub struct HullDigest {
    fingerprint: u64,
    wheel_lift: f32,
    spacefaring: bool,
    sole_indices: Vec<u16>,
}

impl HullDigest {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        fingerprint: u64,
        wheel_lift: f32,
        spacefaring: bool,
        sole_indices: Vec<u16>,
    ) -> Self {
        Self { fingerprint, wheel_lift, spacefaring, sole_indices }
    }

    /// Secondary constructor computing fingerprint, wheel lift, spacefaring flag, and bottom-footprint soles in one pass.
    pub fn of(parts: &[VehiclePart]) -> Self {
        let mut fingerprint = 0xcbf2_9ce4_8422_2325_u64;
        let mut wheel_lift = 0.0f32;
        let mut spacefaring = false;
        let mut columns: Vec<((i32, i32), f32, u16)> = Vec::new();
        for (idx, part) in parts.iter().enumerate() {
            fingerprint = part.digest_mix(fingerprint);
            if let Some(drop) = part.wheel_floor_drop() {
                wheel_lift = wheel_lift.max(drop);
            }
            if part.flight_console() {
                spacefaring = true;
            }
            if let Ok(slot) = u16::try_from(idx) {
                let (col, floor, _) = part.seat_slot();
                if let Some(entry) = columns.iter_mut().find(|(c, _, _)| *c == col) {
                    if floor < entry.1 {
                        entry.1 = floor;
                        entry.2 = slot;
                    }
                } else {
                    columns.push((col, floor, slot));
                }
            }
        }
        let sole_indices = columns.into_iter().map(|(_, _, idx)| idx).collect();
        Self::new(fingerprint, wheel_lift, spacefaring, sole_indices)
    }

    pub const fn fingerprint(&self) -> u64 { self.fingerprint }
    pub const fn wheel_lift(&self) -> f32 { self.wheel_lift }
    pub const fn spacefaring(&self) -> bool { self.spacefaring }

    pub(super) fn visit_soles(&self, parts: &[VehiclePart], mut visitor: impl FnMut(&VehiclePart)) {
        for &idx in &self.sole_indices {
            if let Some(part) = parts.get(usize::from(idx)) {
                visitor(part);
            }
        }
    }
}

impl super::CraftBlueprint {
    /// Visits only the lowest ground-contact sole part in each `(ox, oy)` column of the hull.
    pub(in crate::relief) fn visit_sole_parts(&self, visitor: impl FnMut(&VehiclePart)) {
        self.digest.visit_soles(&self.parts, visitor);
    }
}

#[cfg(test)]
mod tests {
    use super::super::McrnDartBlueprint;

    #[test]
    fn mcrn_dart_sole_footprint_visits_only_lowest_part_per_column() {
        let bp = McrnDartBlueprint::new().craft();
        let mut sole_count = 0usize;
        bp.visit_sole_parts(|_| sole_count += 1);
        assert!(
            sole_count > 0 && sole_count * 4 < bp.part_count(),
            "Vertical rocket must probe only bottom-column soles ({sole_count}) instead of all {} parts",
            bp.part_count()
        );
    }
}
