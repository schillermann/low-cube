use glam::Vec3;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, HullIntegrity, MeshTarget, PlanetaryWorld, Quad,
    SurfaceCoat, WorldEarthworks, WorldFact,
};
use crate::attire::{EvaAttire, HeldRelic, LimbFrame};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::ActionBindings;
use crate::holo_slate::{HoloSlateAvatar, SightCapture};
use super::ToolBeltAvatar;

struct HueProbe {
    quads: usize,
    amber_or_hot: usize,
    cold_cyan: usize,
}

impl HueProbe {
    const fn empty() -> Self { Self { quads: 0, amber_or_hot: 0, cold_cyan: 0 } }
}

impl MeshTarget for HueProbe {
    fn push_quad(&mut self, quad: Quad) {
        self.quads += 1;
        quad.transfer(|_, _, _, _, _, col| {
            if col.x > 0.85 && col.x > col.z * 1.15 {
                self.amber_or_hot += 1;
            } else if col.z > 0.78 && col.x < 0.45 {
                self.cold_cyan += 1;
            }
        });
    }
}

fn two_hand_avatar(
    world: &dyn PlanetaryWorld,
    right: HeldRelic,
    left: HeldRelic,
    stock: &[(HeldRelic, u32)],
) -> ToolBeltAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(right, left);
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let mut manifest = inner.snapshot_manifest();
    for &(item, qty) in stock {
        manifest.credit_code(item.code(), qty);
    }
    inner.commit_manifest(manifest);
    inner.rotate_degrees(0.0, 48.0);
    let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    ToolBeltAvatar::wrapping(Box::new(slated), bindings)
}

#[test]
fn natural_blocks_render_in_hand_project_austere_amber_lines_and_place_in_one_click() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut palm = HueProbe::empty();
    HeldRelic::QuarriedStone.figure(BlockMold::cube()).emit_in_palm(-1.0, &frame, &mut palm);
    assert!(palm.quads > 0, "Hand-placed natural stone must render physically in palm");

    let mut hull_palm = HueProbe::empty();
    HeldRelic::AlloyHull.figure(BlockMold::cube()).emit_in_palm(-1.0, &frame, &mut hull_palm);
    assert!(
        hull_palm.quads > 0 && hull_palm.amber_or_hot > 0,
        "Weld-assembled structural hull blocks must render the amber-rimmed Expanse hand-terminal in palm"
    );

    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = two_hand_avatar(
        &world,
        HeldRelic::QuarriedStone,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::QuarriedStone, 2)],
    );
    let mut preview = HueProbe::empty();
    avatar.emit_placement_preview(&world, &mut preview);
    assert!(preview.amber_or_hot > 0, "Natural block preview must emit austere amber alignment lines");
    assert_eq!(preview.cold_cyan, 0, "Natural block preview must emit zero blue sci-fi hologram fill");

    let before = avatar.snapshot_manifest().count_of(HeldRelic::QuarriedStone.code());
    assert!(avatar.use_right_hand(&mut world), "Right hand 1-click must mechanically place finished natural block");
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::QuarriedStone.code()), before - 1);
    let (eye, fwd, _, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert_eq!(world.aimed_surface_medium(eye, fwd), Some(BlockMedium::QuarriedStone));
    assert_eq!(world.aimed_surface_integrity(eye, fwd), Some(HullIntegrity::Intact));
}

#[test]
fn expanse_weld_torch_sculpts_standalone_and_welds_metal_skeletons_with_feedstock_check() {
    let local = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut torch_probe = HueProbe::empty();
    HeldRelic::WeldTorch.figure(BlockMold::cube()).emit_in_palm(1.0, &local, &mut torch_probe);
    assert!(torch_probe.quads > 40, "Standalone Expanse WeldTorch must sculpt full 3D twin-jaw chassis");

    let mut world = BiomedCubeWorld::barren(16);
    // Right work hand places AlloyHull skeleton, then draws WeldTorch in right hand (left hand reserved for defense).
    let mut avatar = two_hand_avatar(
        &world,
        HeldRelic::AlloyHull,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::WeldTorch, 1)],
    );
    let alloy_before = avatar.snapshot_manifest().count_of(HeldRelic::AlloyHull.code());
    assert!(avatar.use_right_hand(&mut world), "Right hand must snap open AlloyHull metal skeleton");
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::AlloyHull.code()),
        alloy_before,
        "Placing an open structural Frame must consume zero feedstock"
    );
    let (eye, fwd, _, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert_eq!(world.aimed_surface_medium(eye, fwd), Some(BlockMedium::AlloyHull));
    assert_eq!(world.aimed_surface_integrity(eye, fwd), Some(HullIntegrity::Frame));

    // Switch right hand to WeldTorch with zero stowed AlloyHull -> fail-fast FeedstockNotice!
    let mut empty_satchel = avatar.snapshot_manifest();
    empty_satchel.reconcile_hands(HeldRelic::WeldTorch.code(), 0);
    empty_satchel.deduct_medium_if_present(BlockMedium::AlloyHull);
    avatar.commit_manifest(empty_satchel);
    assert!(!avatar.use_right_hand(&mut world));
    assert!(avatar.feedstock_notice().active(), "Welding without feedstock must fail fast with visor alert");
    assert_eq!(world.aimed_surface_integrity(eye, fwd), Some(HullIntegrity::Frame));

    // Stock 2 AlloyHull feedstock and hold right hand (WeldTorch) -> hot orange-white seam -> completes in ~0.32s!
    let mut stocked = avatar.snapshot_manifest();
    stocked.credit_code(HeldRelic::AlloyHull.code(), 2);
    avatar.commit_manifest(stocked);
    let _ = avatar.use_right_hand(&mut world);
    assert!(!avatar.feedstock_notice().active());
    assert!(!avatar.step_digging(&mut world));
    assert!(avatar.active_weld_progress().is_some());

    let mut sparks = HueProbe::empty();
    avatar.emit_placement_preview(&world, &mut sparks);
    assert!(sparks.amber_or_hot >= 8, "Active WeldTorch must emit hot orange-white seam & arc sparks");
    assert_eq!(sparks.cold_cyan, 0, "WeldTorch must never emit cold blue sci-fi holograms");

    let mut welded = false;
    for _ in 0..45 {
        if avatar.step_digging(&mut world) {
            welded = true;
            break;
        }
    }
    assert!(welded, "Hull block skeleton must finish welding within ~0.32s");
    assert_eq!(world.aimed_surface_integrity(eye, fwd), Some(HullIntegrity::Intact));
    assert_eq!(world.aimed_surface_coat(eye, fwd), Some(SurfaceCoat::Bare));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::AlloyHull.code()), 1);
}

#[test]
fn frame_placement_weld_and_hull_damage_roundtrip_through_world_fact_wire_codec() {
    let mut world = BiomedCubeWorld::barren(16);
    let ground = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 0.0);
    let eye = ground + Vec3::Y * 1.6;
    let dir = Vec3::NEG_Y;
    let frame_mold = BlockMold::cube().in_medium(BlockMedium::TitaniumHull).as_frame();

    let facts = [
        WorldFact::MoldPlaced { eye, direction: dir, avatar_pos: ground + Vec3::Z * 2.5, mold: frame_mold },
        WorldFact::FrameWelded { eye, direction: dir },
        WorldFact::HullDamaged { eye, direction: dir },
    ];
    let mut wire = Vec::new();
    for fact in &facts {
        fact.inscribe(&mut wire);
    }

    let mut cursor = 0;
    let mut decoded = Vec::new();
    while cursor < wire.len() {
        let (fact, used) = WorldFact::decode(&wire[cursor..]).expect("valid wire fact");
        cursor += used;
        decoded.push(fact);
    }
    assert_eq!(decoded, facts);

    assert!(decoded[0].enact_on(&mut world));
    assert_eq!(world.aimed_surface_integrity(eye, dir), Some(HullIntegrity::Frame));
    assert!(decoded[1].enact_on(&mut world));
    assert_eq!(world.aimed_surface_integrity(eye, dir), Some(HullIntegrity::Intact));
    assert!(decoded[2].enact_on(&mut world));
    assert_eq!(world.aimed_surface_integrity(eye, dir), Some(HullIntegrity::Damaged));
}

#[test]
fn unwelded_frame_dismantles_without_duping_and_heavy_machine_welds_slower_than_hull() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = two_hand_avatar(
        &world,
        HeldRelic::AlloyHull,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::AlloyHull, 1), (HeldRelic::ArcFurnace, 1), (HeldRelic::WeldTorch, 1)],
    );
    let before = avatar.snapshot_manifest().count_of(HeldRelic::AlloyHull.code());
    assert!(avatar.use_right_hand(&mut world), "Right hand must place unwelded AlloyHull skeleton");
    let (eye, fwd, _, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert_eq!(world.aimed_surface_integrity(eye, fwd), Some(HullIntegrity::Frame));

    // Free right-hand 1-click dismantle of an unwelded Frame must remove it with zero duplicated material.
    let mut cleared = avatar.snapshot_manifest();
    cleared.reconcile_hands(0, 0);
    avatar.commit_manifest(cleared);
    assert!(avatar.use_right_hand(&mut world), "Free palm must dismantle unwelded Frame in 1 click");
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::AlloyHull.code()),
        before,
        "Dismantling an unwelded Frame must never duplicate AlloyHull feedstock"
    );
    assert_ne!(world.aimed_surface_medium(eye, fwd), Some(BlockMedium::AlloyHull));

    // Heavy 2x2x3 machine (ArcFurnace) places from right hand as Frame, then WeldTorch in right hand welds in ~1.75 s.
    assert!(BlockMedium::ArcFurnace.heavy_machine());
    assert!((BlockMedium::ArcFurnace.weld_duration_secs() - 1.75).abs() < 1e-3);
    let mut furnace_avatar = two_hand_avatar(
        &world,
        HeldRelic::ArcFurnace,
        HeldRelic::EmptyPalm,
        &[(HeldRelic::WeldTorch, 1)],
    );
    assert!(furnace_avatar.use_right_hand(&mut world), "Right hand must place ArcFurnace skeleton");
    assert_eq!(
        furnace_avatar.snapshot_manifest().held_codes(),
        (0, 0),
        "Placing the only crafted ArcFurnace must clear the hand-terminal from the right hand"
    );
    assert_eq!(
        furnace_avatar.snapshot_manifest().count_of(HeldRelic::ArcFurnace.code()),
        1,
        "Clearing the hand-terminal must preserve ArcFurnace feedstock in satchel until welding completes"
    );
    let (f_eye, f_fwd, _, _, _) = SightCapture::from_avatar(&furnace_avatar).aim_ray();
    assert_eq!(world.aimed_surface_medium(f_eye, f_fwd), Some(BlockMedium::ArcFurnace));
    assert_eq!(world.aimed_surface_integrity(f_eye, f_fwd), Some(HullIntegrity::Frame));

    let mut torch_ready = furnace_avatar.snapshot_manifest();
    torch_ready.reconcile_hands(HeldRelic::WeldTorch.code(), 0);
    furnace_avatar.commit_manifest(torch_ready);
    let _ = furnace_avatar.use_right_hand(&mut world);
    for _ in 0..60 {
        assert!(
            !furnace_avatar.step_digging(&mut world),
            "Heavy 2x2x3 ArcFurnace must still be bolting at 0.50 s (120 Hz)"
        );
    }
    let mut completed = false;
    for _ in 0..170 {
        if furnace_avatar.step_digging(&mut world) {
            completed = true;
            break;
        }
    }
    assert!(completed, "ArcFurnace must finish mechanical bolting & welding by ~1.75 s");
    assert_eq!(world.aimed_surface_integrity(f_eye, f_fwd), Some(HullIntegrity::Intact));
}
