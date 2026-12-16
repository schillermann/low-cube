use glam::Vec3;
use world::{BiomedCubeWorld, BlockMedium, BlockMold, PlanetaryWorld, WorldEarthworks};
use super::residue::FlightResidue;
use super::vitrification::{BlastFootprint, InPlaceVitrification, RefractoryPadGuard, SurfaceScorch};

#[test]
fn test_in_place_vitrification_melts_earth_flush_with_ground_without_stacking() {
    let mut world = BiomedCubeWorld::barren(32);
    let pad = world.constrain_to_surface(Vec3::new(0.25, 24.0, 0.25), 0.0);
    let scorch = RefractoryPadGuard::new(InPlaceVitrification::new());

    assert!(scorch.scorch(pad, Vec3::Y, Vec3::X, &mut world), "Natural earth must vitrify in place");
    let after = world.constrain_to_surface(Vec3::new(0.25, 24.0, 0.25), 0.0);
    assert!(
        (after.y - pad.y).abs() < 0.05,
        "In-place vitrification must stay flush with surrounding terrain (before={}, after={})",
        pad.y,
        after.y
    );
    assert_eq!(
        world.aimed_surface_medium(after + Vec3::Y * 0.85, Vec3::NEG_Y),
        Some(BlockMedium::VitrifiedBasalt),
        "Vitrified ground cell must become VitrifiedBasalt"
    );
    for _ in 0..8 {
        assert!(
            !scorch.scorch(after, Vec3::Y, Vec3::X, &mut world),
            "Repeated fusion exhaust over VitrifiedBasalt must never stack another block"
        );
    }
    let final_y = world.constrain_to_surface(Vec3::new(0.25, 24.0, 0.25), 0.0).y;
    assert!((final_y - pad.y).abs() < 0.05, "Elevation must remain flush after repeated burns");
}

#[test]
fn test_carbon_silicate_launchpad_shields_ground_from_fusion_vitrification() {
    let mut world = BiomedCubeWorld::barren(32);
    let center = world.constrain_to_surface(Vec3::new(3.25, 24.0, 3.25), 0.0);
    let shield_mold = BlockMold::cube().in_medium(BlockMedium::CarbonSilicate);
    for dx in [-0.5_f32, 0.0, 0.5] {
        for dz in [-0.5_f32, 0.0, 0.5] {
            let p = world.constrain_to_surface(center + Vec3::new(dx, 2.0, dz), 0.0);
            assert!(world.place_molded_surface_block(p + Vec3::Y * 0.85, Vec3::NEG_Y, p + Vec3::X * 2.5, shield_mold));
        }
    }
    let pad_top = world.constrain_to_surface(Vec3::new(3.25, 24.0, 3.25), 0.0);
    let scorch = BlastFootprint::new(RefractoryPadGuard::new(InPlaceVitrification::new()));
    assert!(
        !scorch.scorch(pad_top, Vec3::Y, Vec3::X, &mut world),
        "CarbonSilicate heat-shield launchpad must completely withstand FusionTorch exhaust"
    );
    assert_eq!(
        world.aimed_surface_medium(pad_top + Vec3::Y * 0.85, Vec3::NEG_Y),
        Some(BlockMedium::CarbonSilicate)
    );
}

#[test]
fn test_flight_residue_never_builds_vertical_basalt_tower_during_sustained_liftoff() {
    let mut world = BiomedCubeWorld::barren(32);
    let pad = world.constrain_to_surface(Vec3::new(0.25, 24.0, 0.25), 0.0);
    let mut residue = FlightResidue::clean();

    let mut vitrified_ticks = 0;
    for step in 0..30 {
        let alt = 0.5 + (step as f32) * 0.10;
        residue.note_fusion_exhaust(true, pad + Vec3::Y * alt, &world);
        if residue.drain_into(&mut world) {
            vitrified_ticks += 1;
        }
    }
    assert!(vitrified_ticks >= 1 && vitrified_ticks <= 5, "Expected flush 1..=5 cell pad scorch, got {vitrified_ticks}");
    for off in [Vec3::ZERO, Vec3::X * 0.5, Vec3::NEG_X * 0.5, Vec3::Z * 0.5, Vec3::NEG_Z * 0.5] {
        let y = world.constrain_to_surface(pad + off + Vec3::Y * 5.0, 0.0).y;
        assert!(
            y <= pad.y + 0.05,
            "Liftoff exhaust must never extrude VitrifiedBasalt blocks into the air (pad_y={}, got={y})",
            pad.y
        );
    }
}
