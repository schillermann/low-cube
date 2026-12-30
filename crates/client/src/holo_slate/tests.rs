use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, CountedMeshTarget, MeshTarget, PlanetaryWorld, Quad};
use crate::attire::{DrillBit, EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger};
use super::station::FabricationStation;
use super::{HoloSlateAvatar, ReadyFirstCatalog, SlateCatalog, SlateCategory, SpaceAgeCatalog};

struct VoidTarget;
impl MeshTarget for VoidTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

struct GunBoundsProbe {
    max_z: f32,
    max_y: f32,
    quads: usize,
}

impl GunBoundsProbe {
    const fn new() -> Self {
        Self { max_z: f32::NEG_INFINITY, max_y: f32::NEG_INFINITY, quads: 0 }
    }
}

impl MeshTarget for GunBoundsProbe {
    fn push_quad(&mut self, quad: Quad) {
        self.quads += 1;
        quad.transfer(|v0, v1, v2, v3, _, _| {
            for v in [v0, v1, v2, v3] {
                self.max_z = self.max_z.max(v.z);
                self.max_y = self.max_y.max(v.y);
            }
        });
    }
}

fn equipped_avatar(world: &dyn PlanetaryWorld, items: &[(HeldRelic, u32)]) -> HoloSlateAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::CoreDrill, HeldRelic::EmptyPalm);
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let mut manifest = inner.snapshot_manifest();
    for &(item, qty) in items {
        manifest.credit_code(item.code(), qty);
    }
    inner.commit_manifest(manifest);
    inner.rotate_degrees(0.0, 48.0);
    HoloSlateAvatar::wrapping(Box::new(inner), bindings)
}

#[test]
fn test_ready_first_catalog_floats_affordable_blueprints_to_top_of_category() {
    let world = BiomedCubeWorld::barren(16);
    let avatar = equipped_avatar(&world, &[(HeldRelic::QuarriedStone, 2), (HeldRelic::CopperOre, 2)]);
    let manifest = avatar.snapshot_manifest();
    let catalog = ReadyFirstCatalog::new(SpaceAgeCatalog::new());
    let mut entries = Vec::new();
    catalog.collect_category(SlateCategory::HullParts, &manifest, &mut entries);
    assert!(!entries.is_empty(), "HullParts category must contain Space-Age recipes");
    let first_affordable = entries[0].affordable_in(&manifest);
    if entries.iter().any(|e| e.affordable_in(&manifest)) {
        assert!(first_affordable, "ReadyFirstCatalog must sort affordable blueprints first");
    }
}

#[test]
fn test_glass_slate_fabricates_directly_into_satchel_and_equips_free_hand() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_avatar(
        &world,
        &[(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 2)],
    );
    // Open Glass Slate (C -> HullParts), switch right to MachinesHab (ChromaSynth floats first), press Enter
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyD)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));

    let manifest = avatar.snapshot_manifest();
    assert_eq!(manifest.count_of(HeldRelic::ChromaSynth.code()), 1, "Glass Slate must fabricate ChromaSynth into satchel");
    assert_eq!(
        manifest.held_codes(),
        (HeldRelic::CoreDrill.code(), HeldRelic::ChromaSynth.code()),
        "Fabricated placeable block must equip into free left hand for physical Frame placement"
    );
}

#[test]
fn test_core_drill_and_coat_gun_render_distinct_3d_chassis_silhouettes() {
    let frame = crate::attire::LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut drill = GunBoundsProbe::new();
    HeldRelic::CoreDrill.figure(world::BlockMold::cube()).emit_in_palm(1.0, &frame, &mut drill);
    assert!(drill.max_z > 0.25, "CoreDrill chuck must project forward along +Z, got {}", drill.max_z);
    assert!(drill.quads > 40, "CoreDrill must emit rich faceted industrial geometry");

    let mut coat = GunBoundsProbe::new();
    HeldRelic::CoatGun.figure(world::BlockMold::cube()).emit_in_palm(1.0, &frame, &mut coat);
    assert!(coat.max_z > 0.22, "CoatGun spray lance must project forward along +Z, got {}", coat.max_z);
    assert!(coat.quads > 30, "CoatGun must emit standalone spray gun geometry");
}

#[test]
fn test_core_drill_excavates_terrain_in_ticks() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_avatar(&world, &[]);
    let earth_before = avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code());

    assert!(!avatar.act_hand(1.0, &mut world));
    let mut cleaved = false;
    for _ in 0..160 {
        if avatar.step_digging(&mut world) {
            cleaved = true;
            break;
        }
    }
    assert!(cleaved, "Holding CoreDrill must excavate regolith in ticks");
    assert!(
        avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()) > earth_before,
        "CoreDrill excavation must harvest terrain into satchel"
    );
}

#[test]
fn test_inventory_selects_and_swaps_crafted_core_drill_bits() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_avatar(&world, &[(HeldRelic::CarbideBore, 1), (HeldRelic::PlasmaCutter, 1)]);
    assert_eq!(avatar.mounted_bit(), DrillBit::RegolithBit);

    let frame = crate::attire::LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut reg_sink = VoidTarget;
    let mut reg_quads = CountedMeshTarget::new(&mut reg_sink);
    HeldRelic::CoreDrill
        .figure(DrillBit::RegolithBit.into_mold(crate::attire::ToolCondition::Pristine))
        .emit_in_palm(1.0, &frame, &mut reg_quads);

    let mut plasma_sink = VoidTarget;
    let mut plasma_quads = CountedMeshTarget::new(&mut plasma_sink);
    HeldRelic::CoreDrill
        .figure(DrillBit::PlasmaCutter.into_mold(crate::attire::ToolCondition::Pristine))
        .emit_in_palm(1.0, &frame, &mut plasma_quads);
    assert_ne!(
        reg_quads.count(),
        plasma_quads.count(),
        "Each drill bit must sculpt distinct 3D chuck geometry onto CoreDrill"
    );

    // Confirming highlighted PlasmaCutter in satchel mounts it on CoreDrill, then CarbideBore via KeyA
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert_eq!(avatar.mounted_bit(), DrillBit::PlasmaCutter);

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyA)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert_eq!(avatar.mounted_bit(), DrillBit::CarbideBore);
}

#[test]
fn test_glass_slate_crafts_weld_torch_in_eva_tab() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_avatar(&world, &[(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 1)]);
    let weld_before = avatar.snapshot_manifest().count_of(HeldRelic::WeldTorch.code());
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyA)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::WeldTorch.code()),
        weld_before + 1,
        "WeldTorch must be field-craftable from the Glass Slate EVA tab"
    );
}

#[test]
fn test_shops_index_lists_stationary_workshops_and_blocks_pocket_crafting() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_avatar(&world, &[(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 1)]);
    let alloy_before = avatar.snapshot_manifest().count_of(HeldRelic::AlloyHull.code());
    // HullParts -> KeyA (EVA) -> KeyA (SHOPS): row 0 is AlloyHull (REQ: ARC FURNACE)
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyA)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyA)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::AlloyHull.code()),
        alloy_before,
        "SHOPS reference entries must never pocket-craft from the handheld Glass Slate"
    );

    let mut shops = Vec::new();
    SpaceAgeCatalog::new().collect_category(SlateCategory::WorkshopIndex, &avatar.snapshot_manifest(), &mut shops);
    assert!(shops.iter().all(|e| !e.field_craftable()), "Every SHOPS entry must be read-only station reference");
    assert!(shops.iter().any(|e| e.built_at(FabricationStation::ArcFurnace)));
    assert!(shops.iter().any(|e| e.built_at(FabricationStation::AssemblyBench)));
    assert!(shops.iter().any(|e| e.built_at(FabricationStation::SuitFoundry)));
}
