mod ascent_pod;
mod earth_capsule;
mod orbital_pod;
mod ring;
mod vanguard;

pub(crate) use self::ring::{ChemicalSkirt, UnnHullRing, UnnSection, UnnStages};
pub use self::ascent_pod::UnnAscentPodBlueprint;
pub use self::earth_capsule::EarthCapsuleBlueprint;
pub use self::orbital_pod::UnnOrbitalPodBlueprint;
pub use self::vanguard::UnnVanguardBlueprint;

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};
    use voxel_prism::{BlockMedium, MoldArchetype, SurfaceCoat, WedgeHeading};
    use world::{BlueprintScreen, CraftBlueprint, CraftPose, LaunchReadiness, LaunchTriptych};
    use super::{
        EarthCapsuleBlueprint, UnnAscentPodBlueprint, UnnOrbitalPodBlueprint, UnnVanguardBlueprint,
    };

    fn assert_earth_launchable(name: &str, bp: &CraftBlueprint) {
        assert!(bp.drivable(), "{name} must be drivable");
        assert!(bp.spacefaring(), "{name} must be spacefaring");
        assert!(bp.attitude_capable(), "{name} must have RCS attitude control");
        assert!(bp.thermal_shielded(), "{name} must be thermal-shielded");
        assert!(bp.camera_equipped(), "{name} must carry hull cameras");
        assert!(!bp.fusion_equipped(), "{name} must use chemical RocketNozzle, not FusionTorch");
        let main_bells: Vec<_> = bp
            .parts()
            .iter()
            .filter(|p| p.block_medium() == BlockMedium::RocketNozzle && !p.attitude_pod())
            .collect();
        assert_eq!(main_bells.len(), 1, "{name} must mount a single hull-width chemical main bell");
        let (ox, oy, elev_q, stamp) = main_bells[0].canonical_key();
        assert_eq!(
            (ox, oy, elev_q, MoldArchetype::from_code(stamp[0])),
            (0, 0, 0, MoldArchetype::HullPlate),
            "{name} main bell must sit centered at (0, 0, 0) as HullPlate wide bell"
        );
        assert!(bp.part_count() <= 512, "{name} part count {} exceeds 512 limit", bp.part_count());
        let titanium = bp.parts().iter().filter(|p| p.block_medium() == BlockMedium::TitaniumHull).count();
        assert_eq!(titanium, 0, "{name} must not require vacuum TitaniumHull");
        let alloy = bp.parts().iter().filter(|p| p.block_medium() == BlockMedium::AlloyHull).count();
        assert!(alloy >= 80, "{name} outer skin must use smooth Earth-native AlloyHull, got {alloy}");
        let shield = bp.parts().iter().filter(|p| p.block_medium() == BlockMedium::CarbonSilicate).count();
        assert_eq!(shield, 9, "{name} must confine hex CarbonSilicate strictly to its 3x3 belly heatshield");
        let pose = CraftPose::parked(Vec3::ZERO, Quat::IDENTITY, Vec3::Z);
        assert!(BlueprintScreen::new(bp).resolve(pose).is_some(), "{name} must expose cockpit flatscreen");
        assert!(LaunchTriptych::resolve(bp, pose).is_some(), "{name} must expose launch readiness triptych");
        let mut seen = std::collections::HashSet::with_capacity(bp.part_count());
        for part in bp.parts() {
            let (ox, oy, elev_q, _) = part.canonical_key();
            assert!(seen.insert((ox, oy, elev_q)), "{name} has overlapping parts at ({ox}, {oy}, {elev_q})");
        }
        let ready = LaunchReadiness::sampled(bp, pose, 0.0, 10.0);
        assert!(
            ready.capable() && ready.twr() > 1.25 && ready.margin_tonnage() > 5.0,
            "{name} must lift off Earth (g=10) with cargo margin: mass={:.2}t, twr={:.2}, margin={:.2}t",
            ready.total_mass(),
            ready.twr(),
            ready.margin_tonnage()
        );
    }

    #[test]
    fn unn_vanguard_variant_d_lifts_off_earth_without_titanium() {
        assert_earth_launchable(UnnVanguardBlueprint::TITLE, &UnnVanguardBlueprint::new().craft());
    }

    #[test]
    fn unn_ascent_pod_variant_a_lifts_off_earth_without_titanium() {
        assert_earth_launchable(UnnAscentPodBlueprint::TITLE, &UnnAscentPodBlueprint::new().craft());
    }

    #[test]
    fn earth_capsule_starter_lifts_off_earth_with_unn_livery_and_compact() {
        let bp = EarthCapsuleBlueprint::new().craft();
        assert_earth_launchable(EarthCapsuleBlueprint::TITLE, &bp);
        assert!(
            bp.part_count() < UnnVanguardBlueprint::new().craft().part_count(),
            "Starter rocket must be more compact than UNN Vanguard ({} vs {})",
            bp.part_count(),
            UnnVanguardBlueprint::new().craft().part_count()
        );
        let coats: std::collections::HashSet<SurfaceCoat> = bp
            .parts()
            .iter()
            .map(|p| SurfaceCoat::from_packed(p.canonical_key().3[1]))
            .collect();
        for expected in [
            SurfaceCoat::Charcoal,
            SurfaceCoat::CeramicWhite,
            SurfaceCoat::HullBlue,
            SurfaceCoat::AlloySlate,
        ] {
            assert!(
                coats.contains(&expected),
                "UNN Earth Starter must carry {expected:?} Expanse UNN livery coat"
            );
        }
    }

    #[test]
    fn unn_orbital_pod_lifts_off_earth_smaller_than_starter() {
        let bp = UnnOrbitalPodBlueprint::new().craft();
        assert_earth_launchable(UnnOrbitalPodBlueprint::TITLE, &bp);
        let starter = EarthCapsuleBlueprint::new().craft();
        assert!(
            bp.part_count() < starter.part_count(),
            "UNN Orbital Pod must be more compact than Earth Starter ({} vs {})",
            bp.part_count(),
            starter.part_count()
        );
    }

    #[test]
    fn unn_blueprints_mount_south_facing_belly_fairing_and_matched_camera_coats() {
        for (name, bp, nose_layer, nose_coat) in [
            (UnnAscentPodBlueprint::TITLE, UnnAscentPodBlueprint::new().craft(), 19, SurfaceCoat::CeramicWhite),
            (UnnVanguardBlueprint::TITLE, UnnVanguardBlueprint::new().craft(), 17, SurfaceCoat::Charcoal),
            (EarthCapsuleBlueprint::TITLE, EarthCapsuleBlueprint::new().craft(), 11, SurfaceCoat::Charcoal),
            (UnnOrbitalPodBlueprint::TITLE, UnnOrbitalPodBlueprint::new().craft(), 8, SurfaceCoat::Charcoal),
        ] {
            let fairing = bp
                .parts()
                .iter()
                .find(|p| matches!(p.canonical_key(), (0, 3, 8, _)))
                .expect("UNN belly camera must have a RampWedge fairing at (0, 3, 1)");
            let (_, _, _, fstamp) = fairing.canonical_key();
            assert_eq!(MoldArchetype::from_code(fstamp[0]), MoldArchetype::RampWedge, "{name} fairing shape");
            assert_eq!(WedgeHeading::from_code(fstamp[1] & 3), WedgeHeading::South, "{name} fairing heading");
            assert_eq!(SurfaceCoat::from_packed(fstamp[1]), SurfaceCoat::Charcoal, "{name} fairing coat");
            assert_eq!(BlockMedium::from_code(fstamp[2]), BlockMedium::AlloyHull, "{name} fairing medium");

            let belly = bp
                .parts()
                .iter()
                .find(|p| p.block_medium() == BlockMedium::RocketCamera && matches!(p.canonical_key(), (0, 3, 0, _)))
                .expect("UNN rocket must carry belly RocketCamera at (0, 3, 0)");
            assert_eq!(SurfaceCoat::from_packed(belly.canonical_key().3[1]), SurfaceCoat::Charcoal);

            let nose_q = nose_layer * 8;
            let nose = bp
                .parts()
                .iter()
                .find(|p| p.block_medium() == BlockMedium::RocketCamera && matches!(p.canonical_key(), (0, 0, q, _) if q == nose_q))
                .expect("UNN rocket must carry nose RocketCamera at expected apex layer");
            assert_eq!(SurfaceCoat::from_packed(nose.canonical_key().3[1]), nose_coat);
        }
    }
}
