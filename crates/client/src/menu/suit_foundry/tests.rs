use std::cell::RefCell;
use std::rc::Rc;
use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, CosmicFrame, HeliosphereWorld,
    MeshTarget, MoldArchetype, OrbitalFleetWorld, PlanetaryWorld, Quad, SatchelManifest,
    SolarEphemeris, SolarProportions, WorldEarthworks, EVA_JETPACK_CODE, MAG_BOOTS_CODE,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, AvatarOptics, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger, KeyboardControls, LocomotionTarget};
use crate::flight::SurfaceFlight;
use crate::menu::{EscapeMenu, SessionModal};
use crate::session::HeadlessSurface;
use crate::zero_g_flight::ZeroGFlight;
use super::SuitFoundryModal;

struct IdleControls;
impl KeyboardControls for IdleControls {
    fn drive_locomotion(&self, _forward: Vec3, _right: Vec3, _target: &mut dyn LocomotionTarget) {}
}

struct ThrustControls;
impl KeyboardControls for ThrustControls {
    fn drive_locomotion(&self, forward: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
        target.travel(forward);
        target.jump();
    }
}

struct QuadTally(usize);
impl MeshTarget for QuadTally {
    fn push_quad(&mut self, _quad: Quad) {
        self.0 += 1;
    }
}

#[test]
fn suit_foundry_crafts_gear_inventory_equips_onto_3d_avatar_and_unlocks_abilities() {
    let mut world = BiomedCubeWorld::barren(16);
    let ground = world.constrain_to_surface(Vec3::new(1.25, 10.0, 1.25), 1.0);
    let place_eye = ground + Vec3::Y * 1.62;
    let foundry_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::SuitFoundry);
    assert!(world.place_molded_surface_block(place_eye, Vec3::NEG_Y, ground + Vec3::X * 2.0, foundry_mold));

    let stand = ground + Vec3::new(-1.0, 0.0, 0.0);
    let mut avatar = PlanetaryAvatar::with_attire_and_bindings(
        stand,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
        EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm),
        ActionBindings::seeded(),
    );
    let mut starter = SatchelManifest::empty();
    starter.credit_code(HeldRelic::IronOre.code(), 2);
    starter.credit_code(HeldRelic::CopperOre.code(), 2);
    starter.credit_code(HeldRelic::TitaniumHull.code(), 2);
    starter.credit_code(HeldRelic::GoldOre.code(), 2);
    avatar.commit_manifest(starter);

    // Baseline player starts without Mag-Boots: KeyB must remain locked
    assert!(!avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyB)));

    // Aim at placed SuitFoundry and open crafting modal empty-handed
    let eye = stand + Vec3::Y * 1.62;
    let to_bench = (ground + Vec3::Y * 0.25 - eye).normalize();
    let yaw_deg = to_bench.z.atan2(to_bench.x).to_degrees() + 90.0;
    let pitch_deg = (-to_bench.y).asin().to_degrees();
    avatar.rotate_degrees(yaw_deg, pitch_deg);

    let surface = HeadlessSurface::hd(Rc::new(RefCell::new(Vec::new())));
    let mut modal = SuitFoundryModal::wrapping(EscapeMenu::closed());
    assert!(modal.interact_hand(-1.0, &surface, &mut avatar, &world), "Clicking SuitFoundry must open modal");
    assert!(modal.open());

    // Craft Mag-Lock Boots (row 0), then Cold-Gas Jetpack (row 1)
    modal.handle_key(KeyCode::Enter, false, &surface, &mut avatar);
    modal.handle_key(KeyCode::KeyS, false, &surface, &mut avatar);
    modal.handle_key(KeyCode::Enter, false, &surface, &mut avatar);
    modal.toggle_escape(&surface);
    assert!(!modal.open());

    let crafted = avatar.snapshot_manifest();
    assert_eq!(crafted.count_of(MAG_BOOTS_CODE), 1, "Crafted Mag-Boots must land in inventory");
    assert_eq!(crafted.count_of(EVA_JETPACK_CODE), 1, "Crafted Jetpack must land in inventory");
    assert!(!crafted.suit_rig().any_equipped(), "Crafted gear must stay unequipped until worn in inventory");

    // Open inventory (Tab); KeyR must NOT switch tabs; Tab switches Cargo <-> EVA SUIT
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(!avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyR)), "KeyR must not toggle inventory tabs");
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    avatar.step_motion(0.25, &IdleControls, &world);
    let mut bare_tab = QuadTally(0);
    avatar.emit_inspection(&mut bare_tab);
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)), "Tab must switch back to Cargo tab");
    let mut cargo_tab = QuadTally(0);
    avatar.emit_inspection(&mut cargo_tab);
    assert_ne!(cargo_tab.0, bare_tab.0, "Cargo tab and EVA Suit tab must render distinct views");
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)), "Tab must switch back to EVA Suit tab");

    // Equip BOOTS (default slot cursor = 3) via Enter, then step up twice to BACK (slot 1) and equip Jetpack
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyW)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyW)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));

    let mut geared_tab = QuadTally(0);
    avatar.emit_inspection(&mut geared_tab);
    assert!(
        geared_tab.0 > bare_tab.0 + 40,
        "Equipping Mag-Boots + Jetpack must visibly add 3D gear geometry onto the inventory avatar (bare={}, geared={})",
        bare_tab.0,
        geared_tab.0
    );

    // Close inventory and verify both abilities are now unlocked!
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Escape)));
    let worn = avatar.snapshot_manifest();
    assert!(worn.suit_rig().mag_boots_equipped());
    assert!(worn.suit_rig().jetpack_equipped());
    assert_eq!(worn.count_of(MAG_BOOTS_CODE), 0);
    assert_eq!(worn.count_of(EVA_JETPACK_CODE), 0);
    assert!(
        avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyB)),
        "Equipped Mag-Boots must unlock KeyB arming"
    );

    // Verify Cold-Gas Jetpack propels astronaut in 0g deep space!
    let eph = SolarEphemeris::with_frame(
        SolarProportions::true_scale(16),
        0.0,
        CosmicFrame::DeepSpace([10, 0, 0]),
    );
    let space = OrbitalFleetWorld::wrapping(HeliosphereWorld::assembled(
        BiomedCubeWorld::barren(16),
        eph,
        true,
    ));
    let mut eva = PlanetaryAvatar::with_attire_and_bindings(
        Vec3::new(0.0, 2000.0, 0.0),
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
        EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm),
        ActionBindings::seeded(),
    );
    eva.commit_manifest(worn);
    let before = eva.sight_cone().gaze(|e, _| e);
    for _ in 0..20 {
        eva.step_motion(0.02, &ThrustControls, &space);
    }
    let after = eva.sight_cone().gaze(|e, _| e);
    assert!(
        (after - before).length() > 0.60,
        "Equipped Cold-Gas Jetpack must propel astronaut in 0g space (moved {:.3} m)",
        (after - before).length()
    );
}
