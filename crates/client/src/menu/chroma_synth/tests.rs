use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, MeshTarget, MoldArchetype,
    PlanetaryWorld, Quad, WorldEarthworks,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, AvatarOptics, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger};
use crate::flight::SurfaceFlight;
use crate::holo_slate::{HoloSlateAvatar, SlateCatalog, SlateCategory, SpaceAgeCatalog};
use crate::menu::tests::FakeSurface;
use crate::menu::{EscapeMenu, ModalFrame, ModalGameplay, ModalKeyboard, ModalStage, OverlayDeck};
use crate::tool_belt::ToolBeltAvatar;
use super::ChromaSynthOverlay;

/// Probe tallying emitted UI and hologram quads (`1` private field).
struct QuadTally {
    total: usize,
}

impl QuadTally {
    const fn empty() -> Self {
        Self { total: 0 }
    }

    const fn total(&self) -> usize {
        self.total
    }
}

impl MeshTarget for QuadTally {
    fn push_quad(&mut self, _quad: Quad) {
        self.total += 1;
    }
}

#[test]
fn chroma_synth_opens_on_placed_machine_and_synthesizes_primary_pigment_into_inventory() {
    let mut world = BiomedCubeWorld::barren(16);
    let place_spot = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 1.0);
    let synth_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::ChromaSynth);
    assert!(world.place_molded_surface_block(
        place_spot + Vec3::Y * 1.6,
        Vec3::NEG_Y,
        place_spot + Vec3::Z * 3.0,
        synth_mold,
    ));

    let stand = world.constrain_to_surface(Vec3::new(0.25, 22.0, 1.55), 1.0);
    let mut avatar = PlanetaryAvatar::with_attire_and_bindings(
        stand,
        Box::new(SurfaceFlight::terrestrial(1.0)),
        EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm),
        ActionBindings::seeded(),
    );
    let mut manifest = avatar.snapshot_manifest();
    manifest.credit_code(HeldRelic::ExcavatedEarth.code(), 4);
    manifest.credit_code(HeldRelic::IronOre.code(), 2);
    manifest.credit_code(HeldRelic::QuarriedStone.code(), 2);
    manifest.credit_code(HeldRelic::CrustBlock.code(), 1);
    avatar.commit_manifest(manifest);

    let eye = stand + Vec3::Y * 1.62;
    let to_bench = (place_spot + Vec3::Y * 0.25 - eye).normalize();
    let yaw_deg = to_bench.z.atan2(to_bench.x).to_degrees() + 90.0;
    let pitch_deg = (-to_bench.y).asin().to_degrees();
    avatar.rotate_degrees(yaw_deg, pitch_deg);
    let aimed = avatar.sight_cone().gaze(|e, d| world.aimed_surface_face(e, d));
    assert_eq!(aimed.map(|f| f.medium()), Some(BlockMedium::ChromaSynth));

    let surface = FakeSurface::active();
    let mut modal = OverlayDeck::single(Box::new(EscapeMenu::closed()), Box::new(ChromaSynthOverlay::closed()));
    assert!(modal.interact_hand(-1.0, &surface, &mut avatar, &world), "Clicking ChromaSynth must open modal");
    assert!(modal.open());

    let mut tally = QuadTally::empty();
    modal.emit_ui(&avatar, &mut tally);
    assert!(tally.total() > 80, "ChromaSynth tablet must emit glowing UI quads");

    // Default selection (idx 0) is Signal Red: 1x IronOre + 1x Earth -> +32 ml RedPigment
    modal.handle_key(KeyCode::Enter, false, &surface, &mut avatar);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::RedPigment.code()), 32);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::IronOre.code()), 1);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), 3);

    // Step down to idx 1 (Hazard Yellow): 1x IronOre + 1x QuarriedStone (no GoldOre!) -> +32 ml YellowPigment
    modal.handle_key(KeyCode::KeyS, false, &surface, &mut avatar);
    modal.handle_key(KeyCode::Enter, false, &surface, &mut avatar);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::YellowPigment.code()), 32);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::IronOre.code()), 0);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::QuarriedStone.code()), 1);

    // Step up twice wraps to idx 4 (Charcoal): 1x CrustBlock + 1x Earth -> +32 ml BlackPigment
    modal.handle_key(KeyCode::KeyW, false, &surface, &mut avatar);
    modal.handle_key(KeyCode::KeyW, false, &surface, &mut avatar);
    modal.handle_key(KeyCode::Enter, false, &surface, &mut avatar);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::BlackPigment.code()), 32);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::CrustBlock.code()), 0);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), 2);

    modal.toggle_escape(&surface);
    assert!(!modal.open());
}

#[test]
fn glass_slate_moves_pigments_to_chroma_synth_and_lists_machine_in_machines_tab() {
    let catalog = SpaceAgeCatalog::new();
    let manifest = world::SatchelManifest::empty();
    let mut entries = Vec::new();
    let mut found_machine = false;
    for category in SlateCategory::all() {
        catalog.collect_category(category, &manifest, &mut entries);
        for entry in &entries {
            assert!(
                entry.product().pigment_coat().is_none(),
                "Pigment canisters must only be synthesized inside ChromaSynth, not Glass Slate"
            );
            if category == SlateCategory::MachinesHab && entry.product() == HeldRelic::ChromaSynth {
                found_machine = true;
            }
        }
    }
    assert!(found_machine, "ChromaSynth must be buildable from the Glass Slate MACHINES tab");

    let mut empty = world::SatchelManifest::empty();
    assert!(!empty.apply_recipe(53), "ChromaSynth recipe #53 must fail without smelted AlloyHull + CopperOre");
    let mut stock = world::SatchelManifest::empty();
    stock.credit_code(HeldRelic::AlloyHull.code(), 2);
    stock.credit_code(HeldRelic::CopperOre.code(), 2);
    assert!(stock.apply_recipe(53), "ChromaSynth recipe #53 must craft from 2x AlloyHull + 2x CopperOre");
    assert_eq!(stock.count_of(HeldRelic::ChromaSynth.code()), 1);
    assert_eq!(stock.count_of(HeldRelic::AlloyHull.code()), 0);
    assert_eq!(stock.count_of(HeldRelic::CopperOre.code()), 0);
}

#[test]
fn fabricating_chroma_synth_in_glass_slate_equips_free_hand_and_projects_3d_ground_preview() {
    let mut world = BiomedCubeWorld::barren(16);
    let bindings = ActionBindings::seeded();
    let inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(SurfaceFlight::terrestrial(1.0)),
        EvaAttire::astronaut().with_relics(HeldRelic::CoatGun, HeldRelic::EmptyPalm),
        bindings,
    );
    let slate = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    let mut avatar = ToolBeltAvatar::wrapping(Box::new(slate), bindings);
    avatar.land_on_world(&mut world);
    let mut manifest = avatar.snapshot_manifest();
    manifest.credit_code(HeldRelic::AlloyHull.code(), 2);
    manifest.credit_code(HeldRelic::CopperOre.code(), 2);
    manifest.credit_code(HeldRelic::CoatGun.code(), 1);
    manifest.reconcile_hands(HeldRelic::CoatGun.code(), 0);
    avatar.commit_manifest(manifest);
    avatar.rotate_view(0.0, 42.0_f32.to_radians() / 0.0025);

    // Open Glass Slate (C -> HullParts), move right to MACHINES (ChromaSynth floats first), press Enter to fabricate, then close slate
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyD)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Escape)));

    assert_eq!(
        avatar.snapshot_manifest().held_codes(),
        (HeldRelic::CoatGun.code(), HeldRelic::ChromaSynth.code()),
        "Fabricating ChromaSynth with free left hand must equip it for physical Frame placement"
    );
    let planned = avatar.planned_mount(&world).expect("Held ChromaSynth must project a ground PlannedMount");
    assert!((planned.build_height() - 1.5).abs() < 1e-4, "2x2x3 ChromaSynth must report 1.5m build height");

    let mut tally = QuadTally::empty();
    avatar.emit_placement_preview(&world, &mut tally);
    assert!(
        tally.total() > 16,
        "Multi-block ChromaSynth ground preview must emit alignment/frame geometry, got {} quads",
        tally.total()
    );

    // Place an obstacle inside the secondary cell (+1, 0) of the 2x2x3 footprint -> must flag Obstructed and refuse mount
    let (u, v, _) = planned.cell_coordinates();
    let blocker_spot = world.constrain_to_surface(Vec3::new((u + 1) as f32 * 0.5 + 0.25, 22.0, v as f32 * 0.5 + 0.25), 1.0);
    assert!(world.place_molded_surface_block(
        blocker_spot + Vec3::Y * 1.6,
        Vec3::NEG_Y,
        blocker_spot + Vec3::Z * 3.0,
        BlockMold::cube().in_medium(BlockMedium::QuarriedStone),
    ));
    let blocked = avatar.planned_mount(&world).expect("Obstructed mount must still project a warning hologram");
    assert!(blocked.obstructed(), "Obstacle in 2x2x3 span must mark PlannedMount Obstructed");
    assert!(!blocked.mount_into(&mut world), "Obstructed PlannedMount must fail fast on commit");
}
