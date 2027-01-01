use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use glam::Vec3;
use shipyard::EarthCapsuleBlueprint;
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, CraneDockQueryOrder,
    CraneDockQueryReply, MeshTarget, MoldArchetype, PlanetaryWorld, Quad, SatchelManifest,
    WorldEarthworks,
};
use crate::attire::{BeltSatchel, EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarOptics, PlanetaryAvatar, SatchelPort};
use crate::controls::ActionBindings;
use crate::flight::SurfaceFlight;
use crate::menu::{
    CargoAnchor, CargoLedger, ChromaSynthOverlay, OverlayGate, OverlayInput, OverlayStage,
    OverlayStream, OverlayWorldSync,
};
use crate::session::HeadlessSurface;
use super::{BlueprintArchive, BlueprintFolio, CraneWeldSweep, FolioView, MemoryBlueprints, SavedBlueprint};

struct MemoryCargoLedger {
    pods: HashMap<CargoAnchor, SatchelManifest>,
}

impl MemoryCargoLedger {
    fn empty() -> Self { Self { pods: HashMap::new() } }
}

impl CargoLedger for MemoryCargoLedger {
    fn load_pod(&self, anchor: CargoAnchor) -> SatchelManifest {
        self.pods.get(&anchor).copied().unwrap_or_else(SatchelManifest::empty)
    }

    fn save_pod(&mut self, anchor: CargoAnchor, manifest: &SatchelManifest) {
        self.pods.insert(anchor, *manifest);
    }

    fn visit_pods(&self, visitor: &mut dyn FnMut(CargoAnchor, &SatchelManifest)) {
        for (&anchor, manifest) in &self.pods {
            visitor(anchor, manifest);
        }
    }
}

struct QuadCounter(usize);
impl MeshTarget for QuadCounter {
    fn push_quad(&mut self, _quad: Quad) { self.0 += 1; }
}

#[test]
fn crane_blueprint_requires_strict_resources_draws_nearby_cargo_pod_and_auto_welds_layer_by_layer() {
    let mut world = BiomedCubeWorld::barren(16);
    let spot = world.constrain_to_surface(Vec3::new(1.25, 16.0, 1.25), 0.0);
    let rig_eye = spot + Vec3::Y * 1.62;
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(rig_eye, Vec3::NEG_Y, spot + Vec3::X * 2.0, rig_mold));

    // Place a CargoPod within 14m of the crane to supply bulk hull plates.
    let pod_eye = spot + Vec3::new(2.5, 1.62, 0.0);
    assert!(world.place_molded_surface_block(
        pod_eye,
        Vec3::NEG_Y,
        spot + Vec3::new(4.0, 0.0, 0.0),
        BlockMold::cube().in_medium(BlockMedium::CargoPod),
    ));
    let mut pod_sites = Vec::new();
    world.collect_medium_sites(BlockMedium::CargoPod, &mut pod_sites);
    let pod_anchor = CargoAnchor::from_world_point(pod_sites[0].0);

    let capsule = SavedBlueprint::new(EarthCapsuleBlueprint::TITLE.to_owned(), EarthCapsuleBlueprint::new().craft());
    let mut mem_bp = MemoryBlueprints::empty();
    mem_bp.store(&capsule);

    // 1. Short by 1 part -> crane MUST fail fast without exception!
    let mut ledger = MemoryCargoLedger::empty();
    let mut pod_manifest = SatchelManifest::empty();
    let manifest_list = capsule.manifest();
    for (idx, &(relic, qty)) in manifest_list.iter().enumerate() {
        let stocked = if idx == 0 { qty.saturating_sub(1) } else { qty };
        pod_manifest.credit_code(relic.code(), stocked);
    }
    ledger.save_pod(pod_anchor, &pod_manifest);

    let attire = EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm);
    let empty_satchel = BeltSatchel::empty();
    let mut folio = BlueprintFolio::with_shipyard(
        FolioView::Closed,
        Box::new(mem_bp),
        Box::new(ledger),
        CraneWeldSweep::idle(),
    );
    folio.open_rig_catalog(rig_eye, Vec3::NEG_Y);
    let (_, _, built_short, _) = folio.act_open(empty_satchel, attire, &mut world);
    assert!(!built_short, "Crane blueprint build MUST fail fast when short by even 1 block (no sandbox bypass)");

    // 2. Supply the missing 1 part in the player's satchel -> combined satchel + CargoPod strictly funds build!
    let funded_satchel = BeltSatchel::empty().with_stowed_relic(manifest_list[0].0, 1);
    assert_eq!(funded_satchel.resource_tally(manifest_list[0].0, attire), 1);
    let can_fund = super::shipyard::ShipyardStock::new(&mut MemoryCargoLedger {
        pods: [(pod_anchor, pod_manifest)].into_iter().collect(),
    })
    .can_fund(&capsule, &funded_satchel, attire, &world, rig_eye);
    assert!(can_fund, "ShipyardStock::can_fund must succeed when satchel + CargoPod cover all manifest items");
    let (_, _, built_ok, _) = folio.act_open(funded_satchel, attire, &mut world);
    assert!(built_ok, "Funded satchel + nearby CargoPod must mount skeleton and start automated crane welding arm");

    // Verify mounted craft starts as unwelded metal skeleton (frame_parts > 0) and crane arc emits glow quads.
    let before_frames = match world.query_crane_mooring(CraneDockQueryOrder::NearbyOccupied(rig_eye)) {
        CraneDockQueryReply::OccupiedRig { frame_parts, .. } => frame_parts,
        other => panic!("Expected OccupiedRig with skeleton frames, got {other:?}"),
    };
    assert!(before_frames > 10, "AutoWeld must hang full metal skeleton first, got {before_frames} frames");
    let mut arc_quads = QuadCounter(0);
    folio.emit_crane_weld(&mut arc_quads);
    assert!(arc_quads.0 >= 2, "Active crane welding arm must emit glowing arc beam");

    // Step automated layer-by-layer welding arm bottom-to-top until every layer is welded Intact!
    for _ in 0..40 {
        if !folio.step_crane_weld(0.20, &mut world) {
            break;
        }
    }
    let (after_paintable, after_frames) = match world.query_crane_mooring(CraneDockQueryOrder::NearbyOccupied(rig_eye)) {
        CraneDockQueryReply::OccupiedRig { paintable_parts, frame_parts, .. } => (paintable_parts, frame_parts),
        other => panic!("Expected finished OccupiedRig, got {other:?}"),
    };
    assert_eq!(after_frames, 0, "Automated crane welding arm must weld all skeleton layers to Intact");
    assert!(after_paintable > 10, "Finished docked rocket must expose paintable hull blocks");

    let mut welded_snaps = Vec::new();
    world.collect_sector_snapshots(&mut welded_snaps);
    let welded_coats: std::collections::HashSet<world::SurfaceCoat> = welded_snaps
        .iter()
        .flat_map(|s| s.columns().rigs().iter())
        .flat_map(|r| r.craft_cells().iter())
        .map(|&(_, _, _, st)| world::SurfaceCoat::from_packed(st[1]))
        .collect();
    for expected in [
        world::SurfaceCoat::Charcoal,
        world::SurfaceCoat::CeramicWhite,
        world::SurfaceCoat::HullBlue,
        world::SurfaceCoat::AlloySlate,
    ] {
        assert!(
            welded_coats.contains(&expected),
            "Automated crane welding must preserve blueprint {expected:?} coat (got {welded_coats:?})"
        );
    }

    // 3. Place ChromaSynth beside the CantileverRig -> sprays docked rocket with exact ml deduction!
    let chroma_pos = world.constrain_to_surface(Vec3::new(-1.75, 16.0, 2.25), 1.0);
    let mut avatar = PlanetaryAvatar::with_attire_and_bindings(
        chroma_pos,
        Box::new(SurfaceFlight::terrestrial(1.0)),
        attire,
        ActionBindings::seeded(),
    );
    avatar.rotate_degrees(0.0, 50.0);
    let (c_eye, c_fwd) = avatar.sight_cone().gaze(|e, d| (e, d));
    let c_foot = world.constrain_to_surface(Vec3::new(-1.75, 16.0, 2.25), 0.0);
    assert!(world.place_molded_surface_block(
        c_eye,
        c_fwd,
        c_foot,
        BlockMold::cube().in_medium(BlockMedium::ChromaSynth),
    ));
    let mut paint_stock = avatar.snapshot_manifest();
    paint_stock.credit_code(HeldRelic::WhitePigment.code(), after_paintable + 10);
    avatar.commit_manifest(paint_stock);

    let surface = HeadlessSurface::hd(Rc::new(RefCell::new(Vec::new())));
    let mut chroma = ChromaSynthOverlay::closed();
    assert!(chroma.interact_hand(1.0, &surface, &mut avatar, &world));
    // Press L to spray UNN CERAMIC whole-hull livery onto the docked rocket!
    chroma.handle_key(KeyCode::KeyL, &surface, &mut avatar);
    chroma.sync_world(&avatar, &mut world);
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::WhitePigment.code()),
        10,
        "Whole-hull livery spray must deduct exact 1 ml per paintable hull part"
    );
    let mut sweep_quads = QuadCounter(0);
    chroma.emit_passive_ui(&avatar, &mut sweep_quads);
    assert!(sweep_quads.0 >= 4, "Whole-hull spray must emit vertical primer sweep glow on docked hull");
    chroma.step(2.0);
    let mut cooled = QuadCounter(0);
    chroma.emit_passive_ui(&avatar, &mut cooled);
    assert_eq!(cooled.0, 0, "Vertical primer sweep must extinguish once complete");
}
