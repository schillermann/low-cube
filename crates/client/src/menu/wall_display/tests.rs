use std::cell::RefCell;
use std::rc::Rc;
use glam::{Quat, Vec3};
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CraftBlueprint, CraftPose, DisplayTone, MeshTarget,
    PlanetaryWorld, Quad, RawAtom, SignAnchor, SignInscription, VehiclePart, VesselDeck,
    WedgeHeading, WorldEarthworks, WorldFact,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarOptics, PlanetaryAvatar, SatchelPort};
use crate::menu::{OverlayGate, OverlayInput, OverlayStage, OverlayStream, OverlayWorldSync};
use crate::session::HeadlessSurface;
use super::WallDisplayOverlay;

struct QuadCount {
    total: usize,
    sdf_glyphs: usize,
}

impl MeshTarget for QuadCount {
    fn push_quad(&mut self, quad: Quad) {
        self.total += 1;
        if quad.radiate(|g| g <= -15.5) {
            self.sdf_glyphs += 1;
        }
    }
}

#[test]
fn sign_inscription_sanitizes_and_roundtrips_through_world_fact() {
    let raw = "HANGAR 01\nÜBERDRUCK\nL3\nL4\nL5\nL6_IGNORED";
    let ins = SignInscription::sanitized(raw, DisplayTone::Amber);
    ins.present(|text, tone| {
        assert_eq!(tone, DisplayTone::Amber);
        assert_eq!(text.lines().count(), 5);
        assert!(text.contains("ÜBERDRUCK"));
    });

    let fact = WorldFact::SignInscribed {
        probe: Vec3::new(1.0, 16.0, 2.0),
        anchor: SignAnchor::World((2, 32, 4)),
        inscription: ins.clone(),
    };
    let mut wire = Vec::new();
    fact.inscribe(&mut wire);
    let (decoded, used) = WorldFact::decode(&wire).expect("SignInscribed must decode cleanly");
    assert_eq!(used, wire.len());
    assert_eq!(decoded, fact);
}

#[test]
fn blueprint_preserves_shipboard_wall_display_signs_across_binary_codec() {
    let part = VehiclePart::new(
        (0, 0),
        0.0,
        RawAtom::molded(BlockMedium::WallDisplay, world::MoldArchetype::FullCube, WedgeHeading::South),
    );
    let mut bp = CraftBlueprint::commission(Vec3::new(0.0, 16.0, 0.0), vec![part]);
    let pose = CraftPose::parked(Vec3::new(0.0, 16.0, 0.0), Quat::IDENTITY, Vec3::Z);
    let key = SignAnchor::quantize(Vec3::new(0.0, 0.25, 0.0));
    bp.inscribe_sign(key, SignInscription::sanitized("MCRN TACHI", DisplayTone::Crimson));

    let mut bytes = Vec::new();
    bp.inscribe(&mut bytes);
    let (decoded, used) = CraftBlueprint::decode(&bytes).expect("Blueprint with signs must decode");
    assert_eq!(used, bytes.len());

    let mut boards = Vec::new();
    decoded.collect_wall_displays(pose, &mut boards);
    assert_eq!(boards.len(), 1);
    boards[0].transfer(|_, ins| {
        ins.present(|text, tone| {
            assert_eq!(text, "MCRN TACHI");
            assert_eq!(tone, DisplayTone::Crimson);
        });
    });
}

#[test]
fn wall_display_overlay_opens_types_switches_tone_and_commits_to_terrain_block() {
    let mut world = BiomedCubeWorld::barren(32);
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.25, 17.0, 1.4));
    avatar.land_on_world(&mut world);
    avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm));
    avatar.rotate_degrees(90.0, 42.0);
    let (eye, dir) = avatar.sight_cone().gaze(|e, d| (e, d));
    let placed = world.place_molded_surface_block(
        eye,
        dir,
        eye - Vec3::Y * 1.65,
        BlockMold::cube().in_medium(BlockMedium::WallDisplay),
    );
    assert!(placed, "WallDisplay must mount cleanly on terrain");
    let ground = world.constrain_to_surface(eye, 0.0);

    let (eye, dir) = avatar.sight_cone().gaze(|e, d| (e, d));
    let hit = world.aimed_surface_face(eye, dir);
    let grip = crate::multi_tool::GripManifest::new(avatar.snapshot_manifest()).palm_free_on_side(1.0);
    let surface = HeadlessSurface::hd(Rc::new(RefCell::new(Vec::new())));
    let mut overlay = WallDisplayOverlay::closed();
    assert!(
        overlay.interact_hand(1.0, &surface, &mut avatar, &world),
        "Expected WallDisplay open: eye={eye:?} dir={dir:?} ground={ground:?} hit={hit:?} grip={grip}"
    );
    assert!(overlay.open() && overlay.accepts_text());

    overlay.handle_text("BAY 01");
    overlay.handle_key(KeyCode::Enter, &surface, &mut avatar);
    overlay.handle_text("AIRLOCK");
    overlay.handle_key(KeyCode::Tab, &surface, &mut avatar);

    let mut ui_probe = QuadCount { total: 0, sdf_glyphs: 0 };
    overlay.emit_active_ui(&avatar, &mut ui_probe, &mut |_| {});
    assert!(ui_probe.sdf_glyphs > 20, "Open wall display editor must emit SDF dialog text");

    overlay.handle_key(KeyCode::F2, &surface, &mut avatar);
    assert!(!overlay.open(), "Saving must close editor");
    overlay.sync_world(&avatar, &mut world);

    let mut boards = Vec::new();
    world.collect_wall_displays(ground, 10.0, &mut boards);
    assert_eq!(boards.len(), 1, "Terrain must report the placed WallDisplayBoard");
    boards[0].transfer(|_, ins| {
        ins.present(|text, tone| {
            assert_eq!(text, "BAY 01\nAIRLOCK");
            assert_eq!(tone, DisplayTone::Amber);
        });
    });
}
