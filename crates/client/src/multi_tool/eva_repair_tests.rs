use glam::{Quat, Vec3};
use shipyard::McrnDartBlueprint;
use world::{
    BiomedCubeWorld, BlockMedium, CraftPose, HullIntegrity, LaunchTriptych, MoldArchetype,
    OrbitalFleetWorld, RawAtom, SurfaceCoat, VehicleAssembly, VehiclePart, WedgeHeading,
    WorldEarthworks,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, PlanetaryAvatar, SatchelPort};
use crate::controls::ActionBindings;
use crate::flight::SurfaceFlight;
use crate::holo_slate::{HoloSlateAvatar, SightCapture};
use crate::zero_g_flight::ZeroGFlight;
use super::MultiToolAvatar;

#[test]
fn hard_landing_breaches_dart_triptych_and_eva_weld_torch_restores_orbital_hull_as_bare_metal() {
    // 1. Severe touchdown on an MCRN Dart breaches lower plating and triggers cockpit HULL BREACH on LaunchTriptych.
    let mut dart = VehicleAssembly::from_blueprint(
        McrnDartBlueprint::new().craft(),
        CraftPose::parked(Vec3::ZERO, Quat::IDENTITY, Vec3::Z),
    );
    assert!(!dart.hull_breach().impaired());
    assert!(dart.apply_touchdown_impact(26.0) >= 2, "Severe 26 m/s touchdown must strip lower hull plating");
    assert!(dart.hull_breach().breached(), "Severe impact must open bare Frame gaps on the hull");
    let triptych = dart.launch_triptych().expect("MCRN Dart cockpit triptych");
    assert!(
        triptych.hull_breach().breached(),
        "Cockpit LaunchTriptych must surface HULL BREACH whenever Frame gaps exist"
    );

    // 2. Painted aerospace hull in zero-G orbital space takes severe impact -> drops to Frame preserving RampWedge.
    let orbit_origin = Vec3::new(0.0, 90.0, 0.0);
    let painted_plate = RawAtom::molded(BlockMedium::TitaniumHull, MoldArchetype::RampWedge, WedgeHeading::East)
        .with_coat(SurfaceCoat::Charcoal);
    let mut hull = VehicleAssembly::new(
        orbit_origin,
        Quat::IDENTITY,
        Vec3::Z,
        vec![VehiclePart::new((0, 0), 0.0, painted_plate)],
    );
    assert!(hull.apply_touchdown_impact(26.0) >= 2);
    assert_eq!(hull.blueprint().parts()[0].hull_integrity(), HullIntegrity::Frame);
    assert_eq!(
        hull.blueprint().parts()[0].canonical_key().3[0],
        MoldArchetype::RampWedge.code(),
        "Damaged hull must retain exact MoldArchetype for EVA repair"
    );

    let mut world = OrbitalFleetWorld::wrapping(BiomedCubeWorld::barren(16));
    assert!(world.park_vehicle(hull));

    // 3. EVA astronaut with MagBoots + standalone Expanse WeldTorch floats beside orbital hull and welds patch.
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::WeldTorch, HeldRelic::EmptyPalm);
    let eva_pos = orbit_origin + Vec3::new(0.0, 1.5, 0.0);
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        eva_pos,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::terrestrial(1.0))),
        attire,
        bindings,
    );
    let mut manifest = inner.snapshot_manifest();
    manifest.credit_code(HeldRelic::WeldTorch.code(), 1);
    manifest.credit_code(HeldRelic::MagBoots.code(), 1);
    manifest.credit_code(HeldRelic::TitaniumHull.code(), 2);
    assert!(manifest.equip_suit_code(HeldRelic::MagBoots.code()));
    inner.commit_manifest(manifest);
    inner.rotate_degrees(0.0, 89.0);
    let mut eva = MultiToolAvatar::wrapping(Box::new(HoloSlateAvatar::wrapping(Box::new(inner), bindings)), bindings);

    let (eye, fwd, _, _, _) = SightCapture::from_avatar(&eva).aim_ray();
    assert_eq!(world.aimed_surface_medium(eye, fwd), Some(BlockMedium::TitaniumHull));
    assert_eq!(world.aimed_surface_integrity(eye, fwd), Some(HullIntegrity::Frame));

    let _ = eva.use_right_hand(&mut world);
    let mut repaired = false;
    for _ in 0..50 {
        if eva.step_digging(&mut world) {
            repaired = true;
            break;
        }
    }
    assert!(repaired, "EVA WeldTorch must repair orbital Frame hull plate within ~0.32 s");
    assert_eq!(world.aimed_surface_integrity(eye, fwd), Some(HullIntegrity::Intact));
    assert_eq!(
        world.aimed_surface_coat(eye, fwd),
        Some(SurfaceCoat::Bare),
        "Repaired EVA hull block must start as bare patch metal (SurfaceCoat::Bare, Rocinante look)"
    );
    assert_eq!(eva.snapshot_manifest().count_of(HeldRelic::TitaniumHull.code()), 1);

    // 4. Verify LaunchTriptych clears HULL BREACH once all hull parts are Intact.
    let repaired_body = world.fleet().bodies().first().expect("orbital hull body");
    assert!(!repaired_body.blueprint().hull_breach().impaired());
    let intact_triptych = LaunchTriptych::resolve(&McrnDartBlueprint::new().craft(), CraftPose::parked(Vec3::ZERO, Quat::IDENTITY, Vec3::Z))
        .expect("intact dart triptych");
    assert!(!intact_triptych.hull_breach().impaired());
}
