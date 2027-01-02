use glam::Vec3;
use voxel_prism::{BlockMedium, MoldArchetype, SurfaceCoat, WedgeHeading};
use world::{CraftBlueprint, VehiclePart};
use crate::unn_fleet::{ChemicalSkirt, UnnHullRing, UnnSection, UnnStages};

/// `UnnSection` building Variant D's compact SMTC commercial body with twin side strap-on tanks (`0` fields).
struct SmtcLowerStage;

impl SmtcLowerStage {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for SmtcLowerStage {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (or, sl, wh, yw, ch) = (
            SurfaceCoat::SafetyOrange,
            SurfaceCoat::AlloySlate,
            SurfaceCoat::CeramicWhite,
            SurfaceCoat::HazardYellow,
            SurfaceCoat::Charcoal,
        );
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::part(ox, oy, 1, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CarbonSilicate));
            }
        }
        for layer in 1..=6 {
            let wall = match layer {
                1 | 2 => or,
                6 => ch,
                _ => sl,
            };
            let corner = if layer <= 2 { or } else { sl };
            let ring = UnnHullRing::new(layer, 2);
            ring.push_walls(parts, MoldArchetype::HullPlate, wall);
            if layer == 5 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, corner);
            }
        }
        // Twin cylindrical strap-on commercial pods mounted port & starboard
        for &(sign, dir) in &[(-1, WedgeHeading::East), (1, WedgeHeading::West)] {
            parts.push(UnnHullRing::coated(sign * 3, 0, 2, MoldArchetype::InvertedWedge, dir, ch));
            parts.push(UnnHullRing::coated(sign * 3, 0, 3, MoldArchetype::FullCube, dir, sl));
            parts.push(UnnHullRing::coated(sign * 3, 0, 4, MoldArchetype::FullCube, dir, yw));
            parts.push(UnnHullRing::coated(sign * 3, 0, 5, MoldArchetype::FullCube, dir, wh));
            parts.push(UnnHullRing::coated(sign * 3, 0, 6, MoldArchetype::RampWedge, dir, sl));
        }
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::coated(ox, oy, 7, MoldArchetype::FullCube, WedgeHeading::North, sl));
            }
        }
        let collar = UnnHullRing::new(7, 2);
        collar.push_walls(parts, MoldArchetype::FullCube, or);
        collar.push_chamfers(parts, or);
    }
}

/// `UnnSection` building Variant D's compact ceramic-white crew capsule and charcoal dome nose (`0` fields).
struct SmtcCrewDome;

impl SmtcCrewDome {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for SmtcCrewDome {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (or, sl, wh, ch) = (
            SurfaceCoat::SafetyOrange,
            SurfaceCoat::AlloySlate,
            SurfaceCoat::CeramicWhite,
            SurfaceCoat::Charcoal,
        );
        UnnHullRing::push_cockpit_interior(parts, 8, BlockMedium::UnnHatch);
        for layer in 8..=11 {
            let ring = UnnHullRing::new(layer, 2);
            let wall = if layer == 8 { or } else { wh };
            for oy in -1..=1 {
                if layer != 9 {
                    parts.push(UnnHullRing::coated(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, wall));
                }
                if !(layer == 11 && oy != 0) {
                    parts.push(UnnHullRing::coated(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, wall));
                }
            }
            for ox in -1..=1 {
                if !(layer == 8 && ox == 0) {
                    parts.push(UnnHullRing::coated(ox, -2, layer, MoldArchetype::HullPlate, WedgeHeading::South, wall));
                }
                if ox != 0 {
                    parts.push(UnnHullRing::coated(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, wall));
                }
            }
            if layer == 10 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, sl);
            }
        }
        // Rounded charcoal capsule nosecone
        let taper = UnnHullRing::new(12, 2);
        taper.push_wedges(parts, MoldArchetype::RampWedge, wh, wh);
        taper.push_steep_corners(parts, sl);
        UnnHullRing::new(12, 1).push_hollow_r1(parts, ch, ch);
        let dome = UnnHullRing::new(13, 1);
        dome.push_wedges(parts, MoldArchetype::RampWedge, ch, ch);
        dome.push_steep_corners(parts, ch);
        parts.push(UnnHullRing::coated_part(
            0, 0, 13, MoldArchetype::PyramidApex, WedgeHeading::North, BlockMedium::RocketCamera, ch,
        ));
    }
}

/// Pure-OOP factory for the `SMTC` Commercial Heavy-Lift Compact Capsule (Variant D, `0` fields).
#[derive(Clone, Copy, Debug)]
pub struct SmtcHeavyCapsuleBlueprint;

impl SmtcHeavyCapsuleBlueprint {
    pub const TITLE: &'static str = "SMTC HEAVY CAPSULE";

    /// Primary constructor doing nothing except returning the zero-field blueprint factory.
    pub const fn new() -> Self {
        Self
    }

    /// Assembles the real in-game `SMTC` Variant D spacecraft `CraftBlueprint`.
    pub fn craft(self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(240);
        let skirt = ChemicalSkirt::new(7, SurfaceCoat::SafetyOrange);
        let lower = SmtcLowerStage::new();
        let dome = SmtcCrewDome::new();
        let sections: [&dyn UnnSection; 3] = [&skirt, &lower, &dome];
        UnnStages::new(&sections).assemble(&mut parts);
        CraftBlueprint::commission(Vec3::ZERO, parts)
    }
}

impl Default for SmtcHeavyCapsuleBlueprint {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};
    use world::{CraftPose, LaunchReadiness};
    use super::SmtcHeavyCapsuleBlueprint;

    #[test]
    fn smtc_heavy_capsule_is_valid_drivable_spacefaring_craft() {
        let bp = SmtcHeavyCapsuleBlueprint::new().craft();
        assert!(bp.drivable() && bp.spacefaring() && bp.attitude_capable() && bp.thermal_shielded());
        assert!(bp.camera_equipped() && !bp.fusion_equipped());
        let mut seen = std::collections::HashSet::with_capacity(bp.part_count());
        for part in bp.parts() {
            let (ox, oy, elev_q, _) = part.canonical_key();
            assert!(seen.insert((ox, oy, elev_q)), "Overlapping SMTC part at ({ox}, {oy}, {elev_q})");
        }
        let ready = LaunchReadiness::sampled(&bp, CraftPose::parked(Vec3::ZERO, Quat::IDENTITY, Vec3::Z), 0.0, 10.0);
        assert!(ready.capable() && ready.twr() > 1.2, "SMTC capsule must lift off cleanly: twr={:.2}", ready.twr());
    }
}
