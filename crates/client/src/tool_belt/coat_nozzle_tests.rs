use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, PlanetaryWorld, SurfaceCoat, WorldEarthworks,
};
use crate::attire::{DrillBit, EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger};
use crate::holo_slate::{HoloSlateAvatar, SightCapture};
use super::{BeltTool, ToolBeltAvatar};

fn coat_gun_avatar(world: &mut dyn PlanetaryWorld) -> ToolBeltAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::CoreDrill, HeldRelic::EmptyPalm);
    let inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let slate = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    let mut avatar = ToolBeltAvatar::wrapping(Box::new(slate), bindings);
    avatar.land_on_world(world);
    let mut manifest = avatar.snapshot_manifest();
    manifest.credit_code(HeldRelic::CoatGun.code(), 1);
    manifest.credit_code(HeldRelic::BlackPigment.code(), 4);
    manifest.credit_code(HeldRelic::RedPigment.code(), 4);
    manifest.reconcile_hands(HeldRelic::CoatGun.code(), 0);
    avatar.commit_manifest(manifest);
    avatar
}

#[test]
fn mmb_toggles_apply_and_strip_while_wheel_cycles_owned_pigments_on_standalone_coat_gun() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = coat_gun_avatar(&mut world);
    assert_eq!(avatar.belt_tool(), BeltTool::CoatGun);
    assert_eq!(avatar.active_coat(), SurfaceCoat::Charcoal);

    // Q stays free on foot for off-hand gear
    assert!(!avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));

    // MMB toggles from Apply to Strip
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    assert_eq!(avatar.active_coat(), SurfaceCoat::Bare);

    // MMB again returns to Apply matte black
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    assert_eq!(avatar.active_coat(), SurfaceCoat::Charcoal);

    // Mouse wheel cycles directly to next owned pigment canister (Signal Red)
    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    assert_eq!(avatar.active_coat(), SurfaceCoat::SignalRed);
}

#[test]
fn coat_gun_consumes_pigment_on_paint_strips_free_and_pipettes_with_mmb() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = coat_gun_avatar(&mut world);
    avatar.rotate_view(0.0, 48.0_f32.to_radians() / 0.0025);
    let (eye, dir, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    let titanium = BlockMold::cube().in_medium(BlockMedium::TitaniumHull);
    assert!(world.place_molded_surface_block(eye, dir, foot, titanium));

    // Select Signal Red via wheel and paint block -> consumes 2 ml RedPigment dose
    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    assert!(avatar.act_hand(1.0, &mut world));
    assert_eq!(world.aimed_surface_coat(eye, dir), Some(SurfaceCoat::SignalRed));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::RedPigment.code()), 2);

    // Switch back to Black via wheel, then pipette the Red block with middle mouse button
    assert!(avatar.dispatch_trigger(InputTrigger::WheelUp));
    assert_eq!(avatar.active_coat(), SurfaceCoat::Charcoal);
    assert!(avatar.adjust_aimed_rig(InputTrigger::WheelClick, &mut world));
    assert_eq!(avatar.active_coat(), SurfaceCoat::SignalRed);

    // Press MMB (mode toggle) to strip paint -> removes coat without consuming any canister
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    assert!(avatar.act_hand(1.0, &mut world));
    assert_eq!(world.aimed_surface_coat(eye, dir), Some(SurfaceCoat::Bare));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::RedPigment.code()), 2);
}

#[test]
fn bit_cycle_key_cycles_only_owned_core_drill_bits_excluding_coat_gun() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = coat_gun_avatar(&mut world);
    let mut manifest = avatar.snapshot_manifest();
    manifest.credit_code(HeldRelic::CarbideBore.code(), 1);
    manifest.reconcile_hands(HeldRelic::CoreDrill.code(), 0);
    avatar.commit_manifest(manifest);
    avatar.mount_bit(DrillBit::RegolithBit);

    // Owned drill bits: Regolith -> Carbide -> Regolith (CoatGun is standalone, PlasmaCutter unowned)
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyN)));
    assert_eq!(avatar.mounted_bit(), DrillBit::CarbideBore);
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyN)));
    assert_eq!(avatar.mounted_bit(), DrillBit::RegolithBit);
}

#[test]
fn coat_gun_self_mixes_secondary_colors_directly_from_base_pigment_vials() {
    let mut world = BiomedCubeWorld::barren(16);
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::CoreDrill, HeldRelic::EmptyPalm);
    let inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let slate = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    let mut avatar = ToolBeltAvatar::wrapping(Box::new(slate), bindings);
    avatar.land_on_world(&mut world);
    let mut manifest = avatar.snapshot_manifest();
    manifest.credit_code(HeldRelic::CoatGun.code(), 1);
    manifest.credit_code(HeldRelic::RedPigment.code(), 2);
    manifest.credit_code(HeldRelic::YellowPigment.code(), 2);
    manifest.reconcile_hands(HeldRelic::CoatGun.code(), 0);
    avatar.commit_manifest(manifest);

    avatar.rotate_view(0.0, 48.0_f32.to_radians() / 0.0025);
    let (eye, dir, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    let titanium = BlockMold::cube().in_medium(BlockMedium::TitaniumHull);
    assert!(world.place_molded_surface_block(eye, dir, foot, titanium));

    // Only Red + Yellow owned -> wheel unlocks SignalRed -> SafetyOrange -> HazardYellow
    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    assert!(avatar.act_hand(1.0, &mut world));
    assert_eq!(world.aimed_surface_coat(eye, dir), Some(SurfaceCoat::SafetyOrange));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::RedPigment.code()), 1);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::YellowPigment.code()), 1);

    // Cycle away to HazardYellow, then pipette SafetyOrange back via MMB using remaining Red + Yellow
    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    assert!(avatar.adjust_aimed_rig(InputTrigger::WheelClick, &mut world));
    assert!(world.coat_surface(eye, dir, SurfaceCoat::Bare));
    assert!(avatar.act_hand(1.0, &mut world));
    assert_eq!(world.aimed_surface_coat(eye, dir), Some(SurfaceCoat::SafetyOrange));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::RedPigment.code()), 0);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::YellowPigment.code()), 0);
}
