use std::cell::RefCell;
use std::rc::Rc;
use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CountedMeshTarget, PlanetaryWorld, Quad,
    SatchelManifest, WorldEarthworks,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarOptics, PlanetaryAvatar, SatchelPort};
use crate::controls::ActionBindings;
use crate::flight::SurfaceFlight;
use crate::holo_slate::{SlateCatalog, SlateCategory, SpaceAgeCatalog};
use crate::menu::{OverlayGate, OverlayInput, OverlayStage, OverlayWorldSync};
use crate::session::HeadlessSurface;
use super::AssemblyBenchOverlay;

struct VoidTarget;
impl world::MeshTarget for VoidTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

fn bench_avatar(world: &dyn PlanetaryWorld, items: &[(HeldRelic, u32)]) -> PlanetaryAvatar {
    let pos = world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0);
    let mut avatar = PlanetaryAvatar::with_attire_and_bindings(
        pos,
        Box::new(SurfaceFlight::terrestrial(1.0)),
        EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm),
        ActionBindings::seeded(),
    );
    let mut manifest = avatar.snapshot_manifest();
    for &(item, qty) in items {
        manifest.credit_code(item.code(), qty);
    }
    avatar.commit_manifest(manifest);
    avatar.rotate_degrees(0.0, 50.0);
    avatar
}

#[test]
fn assembly_bench_opens_and_fabricates_expanse_weld_torch_and_avionics_from_smelted_feedstock() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = bench_avatar(
        &world,
        &[(HeldRelic::AlloyHull, 6), (HeldRelic::CopperOre, 4), (HeldRelic::GoldOre, 4)],
    );
    let (eye, fwd) = avatar.sight_cone().gaze(|e, d| (e, d));
    let foot = world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 0.0);
    assert!(world.place_molded_surface_block(
        eye,
        fwd,
        foot,
        BlockMold::cube().in_medium(BlockMedium::AssemblyBench),
    ));

    let surface = HeadlessSurface::hd(Rc::new(RefCell::new(Vec::new())));
    let mut overlay = AssemblyBenchOverlay::closed();
    assert!(overlay.interact_hand(1.0, &surface, &mut avatar, &world));
    assert!(overlay.open());

    let mut sink = VoidTarget;
    let mut ui = CountedMeshTarget::new(&mut sink);
    overlay.emit_active_ui(&avatar, &mut ui, &mut |_| {});
    assert!(ui.count() > 40, "AssemblyBench tablet must emit Expanse glass & CNC UI quads");

    // Default tab is TOOLS, row 0 is WeldTorch (2 AlloyHull + 1 CopperOre)
    let weld_before = avatar.snapshot_manifest().count_of(HeldRelic::WeldTorch.code());
    overlay.handle_key(KeyCode::Enter, &surface, &mut avatar);
    overlay.sync_world(&avatar, &mut world);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::WeldTorch.code()), weld_before + 1);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::AlloyHull.code()), 4);

    // Switch to DRIVES tab (KeyD wraps Tools -> Drives), craft RocketNozzle (2 AlloyHull + 1 GoldOre -> +2)
    overlay.handle_key(KeyCode::KeyD, &surface, &mut avatar);
    overlay.handle_key(KeyCode::Enter, &surface, &mut avatar);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::RocketNozzle.code()), 2);

    // Switch through AIRLOCKS -> AVIONICS tab (KeyD x2), craft FlightConsole (2 AlloyHull + 2 GoldOre -> +1)
    overlay.handle_key(KeyCode::KeyD, &surface, &mut avatar);
    overlay.handle_key(KeyCode::KeyD, &surface, &mut avatar);
    overlay.handle_key(KeyCode::Enter, &surface, &mut avatar);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::FlightConsole.code()), 1);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::AlloyHull.code()), 0);
}

#[test]
fn glass_slate_moves_precision_propulsion_avionics_and_upgrades_to_assembly_bench() {
    let manifest = SatchelManifest::empty();
    let mut field_slate = Vec::new();
    for cat in SlateCategory::all() {
        let mut entries = Vec::new();
        SpaceAgeCatalog::new().collect_category(cat, &manifest, &mut entries);
        field_slate.extend(entries.into_iter().filter(|e| e.field_craftable()));
    }
    for moved in [
        HeldRelic::CarbideBore,
        HeldRelic::PlasmaCutter,
        HeldRelic::CoatGun,
        HeldRelic::RocketNozzle,
        HeldRelic::FusionTorch,
        HeldRelic::PropulsionBell,
        HeldRelic::PropellantTank,
        HeldRelic::ThermalFin,
        HeldRelic::AircraftEngine,
        HeldRelic::FlightConsole,
        HeldRelic::PhosphorConsole,
        HeldRelic::CockpitHatch,
        HeldRelic::DockingRing,
        HeldRelic::AirlockChamber,
        HeldRelic::ArmoredViewport,
    ] {
        assert!(
            !field_slate.iter().any(|e| e.produces(moved)),
            "{moved:?} must be fabricated at AssemblyBench Machine Shop, not field-crafted in Glass Slate"
        );
    }
    assert!(
        field_slate.iter().any(|e| e.produces(HeldRelic::WeldTorch)),
        "WeldTorch must remain field-craftable from Glass Slate EVA tab for physical Frame assembly"
    );
    assert!(
        field_slate.iter().any(|e| e.produces(HeldRelic::AssemblyBench)),
        "AssemblyBench itself must remain buildable from Glass Slate MACHINES tab"
    );
    assert!(
        field_slate.iter().any(|e| e.produces(HeldRelic::CantileverCrane)),
        "CantileverRig must remain buildable from Glass Slate HULL tab"
    );
}
