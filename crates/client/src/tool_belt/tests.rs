use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{
    AimedFace, BiomedCubeWorld, BlockMedium, CountedMeshTarget, MeshTarget, PlanetaryWorld, Quad,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger};
use crate::holo_slate::HoloSlateAvatar;
use super::{
    BeltTool, CoatSprayProjection, ExtractionParticles, FaceGlowProjection, HoloProjection,
    ToolBeltAvatar, SilentProjection,
};

struct VoidTarget;
impl MeshTarget for VoidTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

fn equipped_belt_avatar(world: &dyn PlanetaryWorld, items: &[(HeldRelic, u32)]) -> ToolBeltAvatar {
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
    let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    ToolBeltAvatar::wrapping(Box::new(slated), bindings)
}

#[test]
fn test_e_cycles_through_owned_expanse_belt_tools_and_holsters_to_hands_free() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_belt_avatar(
        &world,
        &[(HeldRelic::WeldTorch, 1), (HeldRelic::CoatGun, 1)],
    );
    assert_eq!(avatar.belt_tool(), BeltTool::CoreDrill);

    // E cycles CoreDrill -> WeldTorch -> CoatGun -> HandsFree -> CoreDrill
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.belt_tool(), BeltTool::WeldTorch);
    assert_eq!(avatar.snapshot_manifest().held_codes(), (HeldRelic::WeldTorch.code(), 0));

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.belt_tool(), BeltTool::CoatGun);
    assert_eq!(avatar.snapshot_manifest().held_codes(), (HeldRelic::CoatGun.code(), 0));

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.belt_tool(), BeltTool::HandsFree);
    assert_eq!(avatar.snapshot_manifest().held_codes(), (0, 0));

    let mut sink = VoidTarget;
    let mut counter = CountedMeshTarget::new(&mut sink);
    avatar.emit_placement_preview(&world, &mut counter);
    assert_eq!(counter.count(), 0, "HandsFree must emit zero tool preview quads");

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.belt_tool(), BeltTool::CoreDrill);
    assert_eq!(avatar.snapshot_manifest().held_codes(), (HeldRelic::CoreDrill.code(), 0));
}

#[test]
fn test_core_drill_aim_emits_industrial_bracket_and_drilling_streams_sparks() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_belt_avatar(&world, &[]);
    assert_eq!(avatar.belt_tool(), BeltTool::CoreDrill);
    assert!(avatar.planned_mount(&world).is_none(), "CoreDrill must never project a sci-fi build hologram");

    let mut aim_sink = VoidTarget;
    let mut aim_quads = CountedMeshTarget::new(&mut aim_sink);
    avatar.emit_placement_preview(&world, &mut aim_quads);
    assert_eq!(aim_quads.count(), 4, "Idle CoreDrill aim must emit crisp 4-strip target bracket");

    assert!(!avatar.act_hand(1.0, &mut world));
    assert!(!avatar.step_digging(&mut world));

    let mut active_sink = VoidTarget;
    let mut active_quads = CountedMeshTarget::new(&mut active_sink);
    avatar.emit_placement_preview(&world, &mut active_quads);
    assert!(
        active_quads.count() > aim_quads.count(),
        "Active CoreDrill excavation must emit flying spark/chip debris atop bracket"
    );
}

#[test]
fn test_projection_decorators_compose_bracket_spray_and_extraction_particles() {
    let face = AimedFace::new(Vec3::ZERO, Vec3::Y, (Vec3::X, Vec3::Z), BlockMedium::TurfEarth);
    let muzzle = Vec3::new(0.2, 1.4, -0.8);

    let mut silent_sink = VoidTarget;
    let mut silent = CountedMeshTarget::new(&mut silent_sink);
    SilentProjection::new().project(&mut silent);
    assert_eq!(silent.count(), 0);

    let mut bracket_sink = VoidTarget;
    let mut bracket = CountedMeshTarget::new(&mut bracket_sink);
    FaceGlowProjection::amber(face, 0.25).project(&mut bracket);
    assert_eq!(bracket.count(), 4);

    let mut spray_sink = VoidTarget;
    let mut spray = CountedMeshTarget::new(&mut spray_sink);
    CoatSprayProjection::new(FaceGlowProjection::amber(face, 0.25), muzzle, face).project(&mut spray);
    assert_eq!(spray.count(), bracket.count() + 4, "CoatSprayProjection must emit 4 fan-spray sides");

    let mut sparks_sink = VoidTarget;
    let mut sparks = CountedMeshTarget::new(&mut sparks_sink);
    ExtractionParticles::new(FaceGlowProjection::amber(face, 0.25), muzzle, face, 0.35).project(&mut sparks);
    assert!(sparks.count() > bracket.count(), "ExtractionParticles must emit tumbling debris chunks");
}
