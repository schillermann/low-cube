use glam::Vec3;
use voxel_prism::{BlockMedium, MoldArchetype, SurfaceCoat, WedgeHeading};
use world::{CraftBlueprint, VehiclePart};
use crate::unn_fleet::{ChemicalSkirt, UnnHullRing, UnnSection, UnnStages};

/// `UnnSection` building Variant C's open Belter skeletal truss with four external strap-on tanks (`0` fields).
struct ShardSkeletalFrame;

impl ShardSkeletalFrame {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for ShardSkeletalFrame {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, sl, yw, sc) = (
            SurfaceCoat::Charcoal,
            SurfaceCoat::AlloySlate,
            SurfaceCoat::HazardYellow,
            SurfaceCoat::SandCream,
        );
        // Minimal central heatshield core & open skeletal corner girders
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::part(ox, oy, 1, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CarbonSilicate));
            }
        }
        for layer in 1..=7 {
            let ring = UnnHullRing::new(layer, 2);
            if layer == 5 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, ch);
            }
            // Central exposed girder spine connecting bell to upper cockpit
            if layer >= 2 && layer <= 6 {
                parts.push(UnnHullRing::coated(0, 0, layer, MoldArchetype::FullCube, WedgeHeading::North, ch));
            }
        }
        // Four external cylindrical strap-on fuel tanks with hazard stripes on cardinal flanks
        let flanks = [
            (-2, 0, WedgeHeading::West),
            (2, 0, WedgeHeading::East),
            (0, 2, WedgeHeading::North),
            (0, -2, WedgeHeading::South),
        ];
        for &(ox, oy, dir) in &flanks {
            parts.push(UnnHullRing::coated(ox, oy, 2, MoldArchetype::InvertedWedge, dir, sl));
            parts.push(UnnHullRing::coated(ox, oy, 3, MoldArchetype::FullCube, dir, sc));
            parts.push(UnnHullRing::coated(ox, oy, 4, MoldArchetype::FullCube, dir, yw));
            parts.push(UnnHullRing::coated(ox, oy, 5, MoldArchetype::FullCube, dir, sc));
            parts.push(UnnHullRing::coated(ox, oy, 6, MoldArchetype::RampWedge, dir, sl));
        }
        // Upper cockpit floor deck
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::coated(ox, oy, 8, MoldArchetype::FullCube, WedgeHeading::North, ch));
            }
        }
        UnnHullRing::new(8, 2).push_chamfers(parts, ch);
    }
}

/// `UnnSection` building Variant C's caged octagonal Belter cockpit pod with side RCS pods (`0` fields).
struct ShardCockpitCage;

impl ShardCockpitCage {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for ShardCockpitCage {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, sl, sc, gr) = (
            SurfaceCoat::Charcoal,
            SurfaceCoat::AlloySlate,
            SurfaceCoat::SandCream,
            SurfaceCoat::VerdigrisGreen,
        );
        UnnHullRing::push_cockpit_interior(parts, 9, BlockMedium::UnnHatch);
        for layer in 9..=12 {
            let ring = UnnHullRing::new(layer, 2);
            let wall = if layer == 10 { sc } else { sl };
            for oy in -1..=1 {
                if layer != 10 {
                    parts.push(UnnHullRing::coated(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, wall));
                }
                if !(layer == 12 && oy != 0) {
                    parts.push(UnnHullRing::coated(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, wall));
                }
            }
            for ox in -1..=1 {
                if !(layer == 9 && ox == 0) {
                    parts.push(UnnHullRing::coated(ox, -2, layer, MoldArchetype::HullPlate, WedgeHeading::South, wall));
                }
                if ox != 0 {
                    parts.push(UnnHullRing::coated(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, wall));
                }
            }
            if layer == 11 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, ch);
            }
        }
        // Tapered Belter pressure dome & top roll-cage frame
        let taper = UnnHullRing::new(13, 2);
        taper.push_wedges(parts, MoldArchetype::RampWedge, sc, gr);
        taper.push_steep_corners(parts, ch);
        UnnHullRing::new(13, 1).push_hollow_r1(parts, sl, gr);
        let crown = UnnHullRing::new(14, 1);
        crown.push_wedges(parts, MoldArchetype::RampWedge, ch, ch);
        crown.push_steep_corners(parts, ch);
        parts.push(UnnHullRing::coated_part(
            0, 0, 14, MoldArchetype::PyramidApex, WedgeHeading::North, BlockMedium::RocketCamera, ch,
        ));
    }
}

/// Pure-OOP factory for the `SHARD` Belter Skeletal Strap-On Rocket (Variant C, `0` fields).
#[derive(Clone, Copy, Debug)]
pub struct ShardSkeletalBlueprint;

impl ShardSkeletalBlueprint {
    pub const TITLE: &'static str = "SHARD BELTER SKIFF";

    /// Primary constructor doing nothing except returning the zero-field blueprint factory.
    pub const fn new() -> Self {
        Self
    }

    /// Assembles the real in-game `SHARD` Variant C spacecraft `CraftBlueprint`.
    pub fn craft(self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(210);
        let skirt = ChemicalSkirt::new(8, SurfaceCoat::Charcoal);
        let frame = ShardSkeletalFrame::new();
        let cage = ShardCockpitCage::new();
        let sections: [&dyn UnnSection; 3] = [&skirt, &frame, &cage];
        UnnStages::new(&sections).assemble(&mut parts);
        CraftBlueprint::commission(Vec3::ZERO, parts)
    }
}

impl Default for ShardSkeletalBlueprint {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};
    use world::{CraftPose, LaunchReadiness};
    use super::ShardSkeletalBlueprint;

    #[test]
    fn shard_skeletal_skiff_is_valid_drivable_spacefaring_craft() {
        let bp = ShardSkeletalBlueprint::new().craft();
        assert!(bp.drivable() && bp.spacefaring() && bp.attitude_capable() && bp.thermal_shielded());
        assert!(bp.camera_equipped() && !bp.fusion_equipped());
        let mut seen = std::collections::HashSet::with_capacity(bp.part_count());
        for part in bp.parts() {
            let (ox, oy, elev_q, _) = part.canonical_key();
            assert!(seen.insert((ox, oy, elev_q)), "Overlapping SHARD part at ({ox}, {oy}, {elev_q})");
        }
        let ready = LaunchReadiness::sampled(&bp, CraftPose::parked(Vec3::ZERO, Quat::IDENTITY, Vec3::Z), 0.0, 10.0);
        assert!(ready.capable() && ready.twr() > 1.2, "SHARD skiff must lift off cleanly: twr={:.2}", ready.twr());
    }
}
