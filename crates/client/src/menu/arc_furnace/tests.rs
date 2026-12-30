use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, BodyId, CardinalTurn, CelestialSystem, CosmicFrame,
    MeshTarget, MoldArchetype, PlanetaryWorld, Quad, SolarProportions,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarOptics, PlanetaryAvatar, SatchelPort};
use crate::controls::ActionBindings;
use crate::flight::SurfaceFlight;
use crate::holo_slate::{SlateCatalog, SlateCategory, SpaceAgeCatalog};
use crate::menu::tests::FakeSurface;
use crate::menu::{EscapeMenu, ModalFrame, ModalGameplay, ModalKeyboard, ModalStage, OverlayDeck};
use super::catalog::ChamberAtmosphere;
use super::ArcFurnaceOverlay;

/// Probe tallying emitted furnace tablet & crucible arc quads (`1` private field).
struct FurnaceQuadTally {
    total: usize,
}

impl FurnaceQuadTally {
    const fn empty() -> Self {
        Self { total: 0 }
    }

    const fn total(&self) -> usize {
        self.total
    }
}

impl MeshTarget for FurnaceQuadTally {
    fn push_quad(&mut self, _quad: Quad) {
        self.total += 1;
    }
}

fn aim_avatar_at_furnace(
    world: &mut dyn PlanetaryWorld,
    place_probe: Vec3,
    stand_probe: Vec3,
    stock: &[(HeldRelic, u32)],
) -> PlanetaryAvatar {
    let place_spot = world.constrain_to_surface(place_probe, 1.0);
    let furnace_mold = BlockMold::with_medium(
        MoldArchetype::FullCube,
        CardinalTurn::Forward,
        BlockMedium::ArcFurnace,
    );
    assert!(world.place_molded_surface_block(
        place_spot + Vec3::Y * 1.6,
        Vec3::NEG_Y,
        place_spot + Vec3::Z * 3.0,
        furnace_mold,
    ));

    let stand = world.constrain_to_surface(stand_probe, 1.0);
    let mut avatar = PlanetaryAvatar::with_attire_and_bindings(
        stand,
        Box::new(SurfaceFlight::terrestrial(1.0)),
        EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm),
        ActionBindings::seeded(),
    );
    let mut manifest = avatar.snapshot_manifest();
    for &(item, qty) in stock {
        manifest.credit_code(item.code(), qty);
    }
    avatar.commit_manifest(manifest);

    let eye = stand + Vec3::Y * 1.62;
    let to_furnace = (place_spot + Vec3::Y * 0.25 - eye).normalize();
    let yaw_deg = to_furnace.z.atan2(to_furnace.x).to_degrees() + 90.0;
    let pitch_deg = (-to_furnace.y).asin().to_degrees();
    avatar.rotate_degrees(yaw_deg, pitch_deg);
    let aimed = avatar.sight_cone().gaze(|e, d| world.aimed_surface_face(e, d));
    assert_eq!(aimed.map(|f| f.medium()), Some(BlockMedium::ArcFurnace));
    avatar
}

#[test]
fn arc_furnace_in_atmosphere_smelts_alloys_pulses_crucible_and_locks_vacuum_titanium() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = aim_avatar_at_furnace(
        &mut world,
        Vec3::new(0.25, 22.0, 0.25),
        Vec3::new(0.25, 22.0, 1.55),
        &[
            (HeldRelic::IronOre, 4),
            (HeldRelic::CopperOre, 2),
            (HeldRelic::QuarriedStone, 2),
            (HeldRelic::CrustBlock, 3),
        ],
    );

    let surface = FakeSurface::active();
    let mut modal = OverlayDeck::single(Box::new(EscapeMenu::closed()), Box::new(ArcFurnaceOverlay::closed()));
    assert!(modal.interact_hand(-1.0, &surface, &mut avatar, &world), "Clicking ArcFurnace must open modal");
    assert!(modal.open());

    let mut ui_quads = FurnaceQuadTally::empty();
    modal.emit_ui(&avatar, &mut ui_quads);
    assert!(ui_quads.total() > 80, "ArcFurnace tablet must emit status banner and recipe rows");

    // Row 0 = AlloyHull (2 IronOre + 1 CopperOre -> 4 AlloyHull)
    modal.handle_key(KeyCode::Enter, false, &surface, &mut avatar);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::AlloyHull.code()), 4);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::IronOre.code()), 2);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::CopperOre.code()), 1);

    // Row 1 = CarbonSilicate (2 QuarriedStone + 1 CrustBlock -> 4 CarbonSilicate, zero GoldOre)
    modal.handle_key(KeyCode::KeyS, false, &surface, &mut avatar);
    modal.handle_key(KeyCode::Enter, false, &surface, &mut avatar);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::CarbonSilicate.code()), 4);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::QuarriedStone.code()), 0);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::CrustBlock.code()), 2);

    // Row 2 = TitaniumBillet (#103) MUST remain locked in Earth atmosphere
    modal.handle_key(KeyCode::KeyS, false, &surface, &mut avatar);
    modal.handle_key(KeyCode::Enter, false, &surface, &mut avatar);
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::TitaniumBillet.code()),
        0,
        "Atmospheric ArcFurnace must refuse vacuum-only TitaniumBillet"
    );
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::CrustBlock.code()), 2);

    // Close modal immediately after smelting -> white-blue crucible arc pulse emits 3 quads above passive HUD
    modal.toggle_escape(&surface);
    assert!(!modal.open());
    let mut active_pulse = FurnaceQuadTally::empty();
    modal.emit_ui(&avatar, &mut active_pulse);

    // Stepping past 1.60 s extinguishes the crucible arc flash cleanly back to passive HUD baseline
    modal.step(1.8);
    let mut cooled = FurnaceQuadTally::empty();
    modal.emit_ui(&avatar, &mut cooled);
    assert_eq!(
        active_pulse.total(),
        cooled.total() + 3,
        "Smelting must emit 3 physical crucible arc quads and extinguish cleanly after 1.6s"
    );
}

#[test]
fn arc_furnace_in_lunar_vacuum_unlocks_space_titanium_smelting() {
    let prop = SolarProportions::compressed(16, 0.002);
    let mut cosmos = CelestialSystem::barren_heliosphere(prop, 0.5);
    cosmos.anchor_to_frame(CosmicFrame::Body(BodyId::LUNA), Vec3::new(0.25, 10.0, 0.25));
    let mut avatar = aim_avatar_at_furnace(
        cosmos.as_mut(),
        Vec3::new(0.25, 12.0, 0.25),
        Vec3::new(0.25, 12.0, 1.55),
        &[(HeldRelic::CrustBlock, 2), (HeldRelic::IronOre, 2)],
    );

    let surface = FakeSurface::active();
    let mut modal = OverlayDeck::single(Box::new(EscapeMenu::closed()), Box::new(ArcFurnaceOverlay::closed()));
    assert!(modal.interact_hand(-1.0, &surface, &mut avatar, cosmos.as_ref()));

    // Step up once wraps from idx 0 to idx 2 (TitaniumBillet)
    modal.handle_key(KeyCode::KeyW, false, &surface, &mut avatar);
    modal.handle_key(KeyCode::Enter, false, &surface, &mut avatar);
    modal.sync_world(&avatar, cosmos.as_mut());

    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::TitaniumBillet.code()),
        2,
        "Lunar vacuum (0.00 ATM) ArcFurnace must smelt 2 TitaniumBillet"
    );
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::CrustBlock.code()), 1);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::IronOre.code()), 1);
    assert!(ChamberAtmosphere::from_vacuum(true).banner().contains("0.00 ATM"));
    assert!(ChamberAtmosphere::from_vacuum(false).banner().contains("1.00 ATM"));
}

#[test]
fn glass_slate_moves_smelt_recipes_to_arc_furnace_and_keeps_furnace_craftable_from_raw_ore() {
    let catalog = SpaceAgeCatalog::new();
    let manifest = world::SatchelManifest::empty();
    let mut entries = Vec::new();
    let mut found_furnace = false;
    for category in SlateCategory::all() {
        catalog.collect_category(category, &manifest, &mut entries);
        for entry in &entries {
            if entry.field_craftable() {
                assert!(
                    !entry.produces(HeldRelic::AlloyHull)
                        && !entry.produces(HeldRelic::CarbonSilicate)
                        && !entry.produces(HeldRelic::TitaniumBillet),
                    "Smelted alloys/billets must live in ArcFurnace, not field-crafted in Glass Slate"
                );
            }
            if category == SlateCategory::MachinesHab && entry.produces(HeldRelic::ArcFurnace) {
                found_furnace = true;
            }
        }
    }
    assert!(found_furnace, "ArcFurnace must remain buildable from Glass Slate MACHINES tab");

    let mut starter_ores = world::SatchelManifest::empty();
    starter_ores.credit_code(HeldRelic::IronOre.code(), 2);
    starter_ores.credit_code(HeldRelic::CopperOre.code(), 2);
    assert!(
        starter_ores.apply_recipe(19),
        "ArcFurnace (#19) must craft from raw 2x IronOre + 2x CopperOre with zero chicken-and-egg lock"
    );
    assert_eq!(starter_ores.count_of(HeldRelic::ArcFurnace.code()), 1);
}
