use crate::block::BlockMedium;
use crate::HullIntegrity;
use super::VehiclePart;

/// Vertical impact speed (`m/s`) above which a hard landing dents outer lower hull blocks (`Intact -> Damaged`).
pub const HARD_LANDING_DAMAGE_SPEED: f32 = 11.5;
/// Severe impact speed (`m/s`) above which lower hull plating tears down to bare girder skeletons (`-> Frame`).
pub const SEVERE_IMPACT_BREACH_SPEED: f32 = 22.0;
/// Unshielded atmospheric entry speed (`m/s`) above which aerodynamic heating ablates exposed hull plating.
pub const REENTRY_HEAT_SPEED: f32 = 36.0;

/// Compact structural breach summary across a spacecraft blueprint (`2` fields, `Copy`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HullBreachState {
    frames: u16,
    damaged: u16,
}

impl HullBreachState {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(frames: u16, damaged: u16) -> Self {
        Self { frames, damaged }
    }

    pub const fn intact() -> Self {
        Self::new(0, 0)
    }

    pub fn survey(parts: &[VehiclePart]) -> Self {
        let (mut frames, mut damaged) = (0u16, 0u16);
        for part in parts {
            match part.hull_integrity() {
                HullIntegrity::Frame => frames = frames.saturating_add(1),
                HullIntegrity::Damaged => damaged = damaged.saturating_add(1),
                HullIntegrity::Intact => {}
            }
        }
        Self::new(frames, damaged)
    }

    pub const fn breached(self) -> bool { self.frames > 0 }
    pub const fn impaired(self) -> bool { self.frames > 0 || self.damaged > 0 }
    pub const fn counts(self) -> (u16, u16) { (self.frames, self.damaged) }
}

/// Collaborator applying hard-landing impact and unshielded reentry heat to `VehiclePart` plating (`1` field).
pub struct HullStress<'a> {
    parts: &'a mut [VehiclePart],
}

impl<'a> HullStress<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(parts: &'a mut [VehiclePart]) -> Self {
        Self { parts }
    }

    fn vulnerable_hull(part: &VehiclePart) -> bool {
        let med = part.block_medium();
        !part.hull_integrity().frame()
            && !med.indestructible()
            && !matches!(med, BlockMedium::FlightConsole | BlockMedium::CrashCouch | BlockMedium::PedalCluster)
    }

    fn sort_by_lowest_outer(&self, indices: &mut [usize]) {
        indices.sort_by(|&a, &b| {
            let pa = self.parts[a];
            let pb = self.parts[b];
            let floor_cmp = pa.floor_offset().total_cmp(&pb.floor_offset());
            if floor_cmp != std::cmp::Ordering::Equal {
                return floor_cmp;
            }
            let ra = pa.cell_offset().0.abs() + pa.cell_offset().1.abs();
            let rb = pb.cell_offset().0.abs() + pb.cell_offset().1.abs();
            rb.cmp(&ra)
        });
    }

    /// Degrades lower/outer hull blocks when a touchdown exceeds safe landing-leg absorption speed.
    pub fn apply_touchdown_impact(&mut self, impact_speed_mps: f32) -> usize {
        if impact_speed_mps < HARD_LANDING_DAMAGE_SPEED {
            return 0;
        }
        let steps = if impact_speed_mps >= SEVERE_IMPACT_BREACH_SPEED { 2 } else { 1 };
        let limit = if impact_speed_mps >= SEVERE_IMPACT_BREACH_SPEED { 4 } else { 2 };
        let mut candidates: Vec<usize> = self
            .parts
            .iter()
            .enumerate()
            .filter_map(|(i, p)| Self::vulnerable_hull(p).then_some(i))
            .collect();
        self.sort_by_lowest_outer(&mut candidates);
        let mut hits = 0usize;
        for idx in candidates.into_iter().take(limit) {
            for _ in 0..steps {
                if self.parts[idx].degrade_integrity().is_some() {
                    hits += 1;
                }
            }
        }
        hits
    }

    /// Degrades exposed non-`CarbonSilicate` outer plating during high-speed atmospheric reentry without TPS shielding.
    pub fn apply_reentry_heat(&mut self, speed_mps: f32, density: f32, shielded: bool) -> usize {
        if shielded || speed_mps < REENTRY_HEAT_SPEED || density <= 0.12 {
            return 0;
        }
        let mut candidates: Vec<usize> = self
            .parts
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                (Self::vulnerable_hull(p) && p.block_medium() != BlockMedium::CarbonSilicate).then_some(i)
            })
            .collect();
        self.sort_by_lowest_outer(&mut candidates);
        let severity = if speed_mps >= REENTRY_HEAT_SPEED * 1.8 && density >= 0.55 { 2 } else { 1 };
        let mut hits = 0usize;
        for idx in candidates.into_iter().take(2) {
            for _ in 0..severity {
                if self.parts[idx].degrade_integrity().is_some() {
                    hits += 1;
                }
            }
        }
        hits
    }
}

#[cfg(test)]
mod tests {
    use crate::block::{BlockMedium, MoldArchetype, SurfaceCoat, WedgeHeading};
    use crate::brick_arena::RawAtom;
    use crate::{AtomKind, HullIntegrity};
    use super::{HullBreachState, HullStress, VehiclePart};

    #[test]
    fn hard_landing_and_unshielded_reentry_degrade_hull_while_preserving_mold_and_heading() {
        let nose = RawAtom::molded(BlockMedium::TitaniumHull, MoldArchetype::RampWedge, WedgeHeading::East)
            .with_coat(SurfaceCoat::Charcoal);
        let belly = RawAtom::full_cube(BlockMedium::AlloyHull).with_coat(SurfaceCoat::HazardYellow);
        let mut parts = vec![
            VehiclePart::new((0, 0), 0.0, belly),
            VehiclePart::new((1, 0), 0.5, nose),
        ];

        assert_eq!(HullStress::new(&mut parts).apply_touchdown_impact(6.0), 0);
        assert!(!HullBreachState::survey(&parts).impaired());

        assert!(HullStress::new(&mut parts).apply_touchdown_impact(14.0) >= 1);
        assert_eq!(parts[0].hull_integrity(), HullIntegrity::Damaged);
        assert!(HullBreachState::survey(&parts).impaired());
        assert!(!HullBreachState::survey(&parts).breached());

        // Shielded reentry causes zero heat damage; unshielded high-speed reentry strips plating to bare Frame.
        assert_eq!(HullStress::new(&mut parts).apply_reentry_heat(80.0, 0.8, true), 0);
        assert!(HullStress::new(&mut parts).apply_reentry_heat(80.0, 0.8, false) >= 1);
        assert_eq!(parts[0].hull_integrity(), HullIntegrity::Frame);
        assert!(HullBreachState::survey(&parts).breached());
        assert_eq!(parts[1].hull_integrity(), HullIntegrity::Frame);
        assert_eq!(
            parts[1].canonical_key().3[0],
            MoldArchetype::RampWedge.code(),
            "Degrading to Frame must preserve exact MoldArchetype"
        );
        assert!(matches!(
            crate::BlockMold::atom_from_stamp(parts[1].canonical_key().3).kind(),
            AtomKind::Molded { archetype: MoldArchetype::RampWedge, heading: WedgeHeading::East, .. }
        ));
    }
}
