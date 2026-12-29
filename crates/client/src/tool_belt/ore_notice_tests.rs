use glam::Vec3;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CountedMeshTarget, CubePlanet, MeshTarget,
    PlanetaryWorld, Quad, WorldEarthworks,
};
use crate::attire::{DrillBit, EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, KeyMotion};
use crate::holo_slate::{HoloSlateAvatar, SightCapture};
use super::ToolBeltAvatar;

struct ColorProbe {
    red_quads: usize,
    amber_quads: usize,
    total_quads: usize,
}

impl ColorProbe {
    const fn new() -> Self {
        Self { red_quads: 0, amber_quads: 0, total_quads: 0 }
    }
}

impl MeshTarget for ColorProbe {
    fn push_quad(&mut self, quad: Quad) {
        self.total_quads += 1;
        quad.transfer(|_, _, _, _, _, col| {
            if col.x > 0.70 && col.y < 0.35 && col.z < 0.35 {
                self.red_quads += 1;
            } else if col.x > 0.60 && col.y > 0.45 && col.z < 0.35 {
                self.amber_quads += 1;
            }
        });
    }
}

struct VoidTarget;
impl MeshTarget for VoidTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

fn ore_test_stage(medium: BlockMedium, owned: &[(HeldRelic, u32)]) -> (CubePlanet, ToolBeltAvatar) {
    let mut world = BiomedCubeWorld::barren(16);
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::CoreDrill, HeldRelic::EmptyPalm);
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let mut manifest = inner.snapshot_manifest();
    for &(item, qty) in owned {
        manifest.credit_code(item.code(), qty);
    }
    inner.commit_manifest(manifest);
    inner.rotate_degrees(0.0, 48.0);
    let (eye, forward, foot_pos, _, _) = SightCapture::from_avatar(&inner).aim_ray();
    let placed = world.place_molded_surface_block(eye, forward, foot_pos, BlockMold::cube().in_medium(medium));
    assert!(placed, "Test setup must place {medium:?} directly under crosshair");
    let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    (world, ToolBeltAvatar::wrapping(Box::new(slated), bindings))
}

#[test]
fn test_crust_rock_shows_red_marking_without_carbide_bore_and_amber_with_it() {
    let (world, mut avatar) = ore_test_stage(BlockMedium::CrustRock, &[]);
    let mut red_probe = ColorProbe::new();
    avatar.emit_placement_preview(&world, &mut red_probe);
    assert_eq!(red_probe.total_quads, 4, "CoreDrill heavy-stratum warning must emit 4-strip target bracket");
    assert_eq!(red_probe.red_quads, 4, "Unbreakable CrustRock must render in crimson warning red");
    assert_eq!(red_probe.amber_quads, 0);

    avatar.mount_bit(DrillBit::CarbideBore);
    let mut amber_probe = ColorProbe::new();
    avatar.emit_placement_preview(&world, &mut amber_probe);
    assert_eq!(amber_probe.total_quads, 4);
    assert_eq!(amber_probe.amber_quads, 4, "CarbideBore must turn CrustRock bracket to industrial amber");
    assert_eq!(amber_probe.red_quads, 0);
}

#[test]
fn test_gold_ore_stays_red_with_carbide_bore_and_turns_amber_with_plasma_cutter() {
    let (world, mut avatar) = ore_test_stage(BlockMedium::GoldOre, &[]);
    avatar.mount_bit(DrillBit::CarbideBore);
    let mut red_probe = ColorProbe::new();
    avatar.emit_placement_preview(&world, &mut red_probe);
    assert_eq!(red_probe.red_quads, 4, "GoldOre must remain red under CarbideBore");

    avatar.mount_bit(DrillBit::PlasmaCutter);
    let mut amber_probe = ColorProbe::new();
    avatar.emit_placement_preview(&world, &mut amber_probe);
    assert_eq!(amber_probe.amber_quads, 4, "PlasmaCutter must turn GoldOre bracket amber");
}

#[test]
fn test_mining_crust_rock_without_bit_shows_bench_hint_and_clears_after_upgrade_or_timeout() {
    let (mut world, mut avatar) = ore_test_stage(BlockMedium::CrustRock, &[]);
    let mut base_sink = VoidTarget;
    let mut base_hud = CountedMeshTarget::new(&mut base_sink);
    avatar.emit_reticle_for_aspect(16.0 / 9.0, &mut base_hud);

    avatar.act_hand(1.0, &mut world);
    avatar.release_hand(&mut world);
    let (head, action) = avatar
        .active_notice()
        .captions("B", "TAB")
        .expect("Failed CrustRock mining attempt must trigger drill bit guidance notice");
    assert_eq!(head, "CARBIDE BORE REQUIRED FOR CRUST ROCK");
    assert_eq!(action, "FABRICATE CARBIDE BORE AT ASSEMBLY BENCH");

    let mut warn_sink = VoidTarget;
    let mut warn_hud = CountedMeshTarget::new(&mut warn_sink);
    avatar.emit_reticle_for_aspect(16.0 / 9.0, &mut warn_hud);
    assert!(
        warn_hud.count() > base_hud.count() + 40,
        "Active ore notice must emit framed HUD banner and readable guidance glyphs"
    );

    avatar.mount_bit(DrillBit::CarbideBore);
    avatar.step_motion(0.016, &KeyMotion::idle(), &world);
    assert!(!avatar.active_notice().active(), "Mounting required CarbideBore must immediately clear notice");
}

#[test]
fn test_mining_gold_ore_when_plasma_cutter_owned_guides_player_to_cycle_or_satchel() {
    let (mut world, mut avatar) = ore_test_stage(BlockMedium::GoldOre, &[(HeldRelic::PlasmaCutter, 1)]);
    avatar.act_hand(1.0, &mut world);
    avatar.release_hand(&mut world);
    let (head, action) = avatar
        .active_notice()
        .captions("B", "TAB")
        .expect("Owned but unmounted PlasmaCutter must display equip hint");
    assert_eq!(head, "PLASMA CUTTER REQUIRED FOR GOLD ORE");
    assert_eq!(action, "PRESS [B] OR [TAB] TO MOUNT PLASMA CUTTER");

    avatar.step_motion(5.1, &KeyMotion::idle(), &world);
    assert!(!avatar.active_notice().active(), "Notice must auto-dismiss after 5 seconds");
}
