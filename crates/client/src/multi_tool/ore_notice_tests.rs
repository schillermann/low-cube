use glam::Vec3;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CountedMeshTarget, CubePlanet, MeshTarget,
    PlanetaryWorld, Quad, WorldEarthworks,
};
use crate::attire::{EvaAttire, HeldRelic, ToolNozzle};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, KeyMotion};
use crate::holo_slate::{HoloSlateAvatar, SightCapture};
use super::MultiToolAvatar;

struct ColorProbe {
    red_quads: usize,
    cyan_quads: usize,
    total_quads: usize,
}

impl ColorProbe {
    const fn new() -> Self {
        Self { red_quads: 0, cyan_quads: 0, total_quads: 0 }
    }
}

impl MeshTarget for ColorProbe {
    fn push_quad(&mut self, quad: Quad) {
        self.total_quads += 1;
        quad.transfer(|_, _, _, _, _, col| {
            if col.x > 0.50 && col.x > col.z * 3.0 {
                self.red_quads += 1;
            }
            if col.z > 0.50 && col.z > col.x * 3.0 {
                self.cyan_quads += 1;
            }
        });
    }
}

struct VoidTarget;
impl MeshTarget for VoidTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

fn ore_test_stage(medium: BlockMedium, owned: &[(HeldRelic, u32)]) -> (CubePlanet, MultiToolAvatar) {
    let mut world = BiomedCubeWorld::barren(16);
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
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
    (world, MultiToolAvatar::wrapping(Box::new(slated), bindings))
}

#[test]
fn test_copper_ore_shows_red_marking_without_carbide_bore_and_cyan_with_it() {
    let (world, mut avatar) = ore_test_stage(BlockMedium::CopperOre, &[]);
    let mut red_probe = ColorProbe::new();
    avatar.emit_placement_preview(&world, &mut red_probe);
    assert_eq!(red_probe.total_quads, 21, "Ore marking must emit 17 face quads + 4 pyramid sides");
    assert_eq!(red_probe.red_quads, 21, "Unbreakable ore must render completely in crimson red");
    assert_eq!(red_probe.cyan_quads, 0);

    avatar.mount_nozzle(ToolNozzle::CarbideBore);
    let mut cyan_probe = ColorProbe::new();
    avatar.emit_placement_preview(&world, &mut cyan_probe);
    assert_eq!(cyan_probe.total_quads, 21);
    assert_eq!(cyan_probe.cyan_quads, 21, "CarbideBore must turn CopperOre marking back to cyan");
    assert_eq!(cyan_probe.red_quads, 0);
}

#[test]
fn test_gold_ore_stays_red_with_carbide_bore_and_turns_cyan_with_plasma_cutter() {
    let (world, mut avatar) = ore_test_stage(BlockMedium::GoldOre, &[]);
    avatar.mount_nozzle(ToolNozzle::CarbideBore);
    let mut red_probe = ColorProbe::new();
    avatar.emit_placement_preview(&world, &mut red_probe);
    assert_eq!(red_probe.red_quads, 21, "GoldOre must remain red under CarbideBore");

    avatar.mount_nozzle(ToolNozzle::PlasmaCutter);
    let mut cyan_probe = ColorProbe::new();
    avatar.emit_placement_preview(&world, &mut cyan_probe);
    assert_eq!(cyan_probe.cyan_quads, 21, "PlasmaCutter must turn GoldOre marking cyan");
}

#[test]
fn test_mining_copper_ore_without_nozzle_shows_craft_hint_and_clears_after_upgrade_or_timeout() {
    let (mut world, mut avatar) = ore_test_stage(BlockMedium::CopperOre, &[]);
    let mut base_sink = VoidTarget;
    let mut base_hud = CountedMeshTarget::new(&mut base_sink);
    avatar.emit_reticle_for_aspect(16.0 / 9.0, &mut base_hud);

    avatar.act_hand(1.0, &mut world);
    avatar.release_hand(&mut world);
    let (head, action) = avatar
        .active_notice()
        .captions("C", "TAB")
        .expect("Failed ore mining attempt must trigger nozzle guidance notice");
    assert_eq!(head, "CARBIDE BORE REQUIRED FOR COPPER ORE");
    assert_eq!(action, "PRESS [C] -> MODS -> CRAFT CARBIDE BORE (4 EARTH)");

    let mut warn_sink = VoidTarget;
    let mut warn_hud = CountedMeshTarget::new(&mut warn_sink);
    avatar.emit_reticle_for_aspect(16.0 / 9.0, &mut warn_hud);
    assert!(
        warn_hud.count() > base_hud.count() + 40,
        "Active ore notice must emit framed HUD banner and readable guidance glyphs"
    );

    // Mounting CarbideBore automatically dismisses the warning on the next motion step
    avatar.mount_nozzle(ToolNozzle::CarbideBore);
    avatar.step_motion(0.05, &KeyMotion::idle(), &world);
    assert!(!avatar.active_notice().active(), "Mounting required nozzle must clear ore notice");
}

#[test]
fn test_mining_gold_ore_switches_between_craft_and_mount_hint_and_expires_after_duration() {
    let (mut world, mut unowned_avatar) = ore_test_stage(BlockMedium::GoldOre, &[]);
    unowned_avatar.mount_nozzle(ToolNozzle::CarbideBore);
    unowned_avatar.act_hand(1.0, &mut world);
    let (head, action) = unowned_avatar.active_notice().captions("C", "TAB").expect("GoldOre notice expected");
    assert_eq!(head, "PLASMA CUTTER REQUIRED FOR GOLD ORE");
    assert_eq!(action, "PRESS [C] -> MODS -> CRAFT PLASMA CUTTER (2 IRON + 2 COPPER)");

    // Expires naturally after 5 seconds
    unowned_avatar.step_motion(5.1, &KeyMotion::idle(), &world);
    assert!(!unowned_avatar.active_notice().active(), "Notice must auto-expire after 5 seconds");

    // When PlasmaCutter is already owned in satchel, hint instructs to select it in inventory
    let (mut world2, mut owned_avatar) =
        ore_test_stage(BlockMedium::GoldOre, &[(HeldRelic::PlasmaCutter, 1)]);
    owned_avatar.mount_nozzle(ToolNozzle::CarbideBore);
    owned_avatar.act_hand(1.0, &mut world2);
    let (_, mount_action) = owned_avatar.active_notice().captions("C", "TAB").expect("Mount notice expected");
    assert_eq!(mount_action, "PRESS [TAB] -> SELECT PLASMA CUTTER");
}
