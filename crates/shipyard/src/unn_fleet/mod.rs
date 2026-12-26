mod ascent_pod;
mod ring;
mod vanguard;

pub use self::ascent_pod::UnnAscentPodBlueprint;
pub use self::vanguard::UnnVanguardBlueprint;

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};
    use voxel_prism::{BlockMedium, MoldArchetype};
    use world::{BlueprintScreen, CraftBlueprint, CraftPose, LaunchReadiness, LaunchTriptych};
    use super::{UnnAscentPodBlueprint, UnnVanguardBlueprint};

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
        assert!(alloy > 100, "{name} outer skin must use smooth Earth-native AlloyHull, got {alloy}");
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
}
