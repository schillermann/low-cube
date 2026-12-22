use glam::{Quat, Vec3};
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, PalmMolds};
use crate::avatar::{
    Avatar as _, AvatarMotor as _, AvatarOptics as _, AvatarPresence as _, PlanetaryAvatar,
};
use crate::controls::{ActionBindings, InputTrigger, KeyMotion};
use crate::holo_slate::HoloSlateAvatar;
use super::super::{
    BodyPose, CrewPhysique, EvaAttire, HeldRelic, LiftedTabletFrame, MoldedWardrobe,
    ReadingTabletFrame, SightMode, StrideRhythm, TabletFrame, TabletPresentation, Wardrobe,
};
use super::QuadLedger;

fn level_pose() -> BodyPose {
    BodyPose::new(
        Vec3::new(0.0, 9.0, 0.0),
        Quat::IDENTITY,
        Quat::IDENTITY,
        0.8,
        StrideRhythm::idle(),
        CrewPhysique::OrbitalCadet,
    )
}

#[test]
fn test_right_hand_stows_downward_in_phase_one_and_lifts_tablet_in_phase_two() {
    let pose = level_pose();
    let style = HeldRelic::RigWrench.martial_style();
    let (_, _, rest_hand, _) = SightMode::FirstPersonSight.arm_joints(
        &pose,
        1.0,
        true,
        style,
        TabletPresentation::stowed(),
    );
    let (_, _, stowing_hand, _) = SightMode::FirstPersonSight.arm_joints(
        &pose,
        1.0,
        true,
        style,
        TabletPresentation::new(0.40),
    );
    let (_, _, raised_hand, _) = SightMode::FirstPersonSight.arm_joints(
        &pose,
        1.0,
        true,
        style,
        TabletPresentation::raised(),
    );
    let rest_y = rest_hand.point(0.0, 0.0, 0.0).y;
    let stowing_y = stowing_hand.point(0.0, 0.0, 0.0).y;
    let raised_y = raised_hand.point(0.0, 0.0, 0.0).y;
    assert!(
        stowing_y < rest_y - 0.15,
        "Phase 1 must lower the right hand and its held tool below view ({stowing_y} vs {rest_y})"
    );
    assert!(
        raised_y > stowing_y + 0.15,
        "Phase 2 must raise the empty right hand back up to hold the tablet ({raised_y} vs {stowing_y})"
    );
}

#[test]
fn test_lifted_tablet_frame_rises_from_below_to_reading_eye_level() {
    let pose = level_pose();
    let reading = ReadingTabletFrame::new(pose.view_frame(), Vec3::new(0.0, 0.005, 0.44));
    let low = LiftedTabletFrame::new(reading, TabletPresentation::new(0.45)).frame();
    let mid = LiftedTabletFrame::new(reading, TabletPresentation::new(0.72)).frame();
    let high = LiftedTabletFrame::new(reading, TabletPresentation::raised()).frame();
    let low_y = low.point(0.0, 0.0, 0.0).y;
    let mid_y = mid.point(0.0, 0.0, 0.0).y;
    let high_y = high.point(0.0, 0.0, 0.0).y;
    assert!(low_y < mid_y && mid_y < high_y, "Tablet must rise monotonically from below ({low_y} < {mid_y} < {high_y})");
    assert!(
        (high.point(0.0, 0.0, 0.0) - reading.frame().point(0.0, 0.0, 0.0)).length() < 1e-5,
        "Fully raised LiftedTabletFrame must match ReadingTabletFrame exactly"
    );
}

#[test]
fn test_right_hand_relic_geometry_is_stowed_once_tablet_rises() {
    let pose = level_pose();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
    let mut held_mesh = QuadLedger::empty();
    let mut stowed_mesh = QuadLedger::empty();
    MoldedWardrobe::new(attire, PalmMolds::cubes(), TabletPresentation::stowed())
        .emit(&pose, SightMode::FirstPersonSight, &mut held_mesh);
    MoldedWardrobe::new(attire, PalmMolds::cubes(), TabletPresentation::raised())
        .emit(&pose, SightMode::FirstPersonSight, &mut stowed_mesh);
    assert!(
        stowed_mesh.quads.len() < held_mesh.quads.len(),
        "Right-hand held tool must be stowed away while the player holds up the glass tablet"
    );
}

#[test]
fn test_inventory_and_holo_slate_animate_tablet_up_and_reverse_on_close() {
    let world = BiomedCubeWorld::barren(16);
    let controls = KeyMotion::idle();
    let mut inner = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    inner.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm));
    let mut avatar = HoloSlateAvatar::wrapping(Box::new(inner), ActionBindings::seeded());

    let mean_y = |ledger: &QuadLedger| -> f32 {
        let sum: f32 = ledger.quads.iter().map(|q| q.transfer(|v0, _, _, _, _, _| v0.y)).sum();
        sum / (ledger.quads.len().max(1) as f32)
    };

    // 1. Open Crafting Table (HoloSlate) with KeyC and verify tablet rises from below while right-hand tool stows.
    let mut armed_mesh = QuadLedger::empty();
    avatar.emit_appearance(&mut armed_mesh);
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    let mut start_slate = QuadLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut start_slate).is_some());
    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    let mut raised_slate = QuadLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut raised_slate).is_some());
    assert!(
        mean_y(&raised_slate) > mean_y(&start_slate) + 0.15,
        "Crafting glass slate must rise upward from below into reading position"
    );
    let mut holding_slate_mesh = QuadLedger::empty();
    avatar.emit_appearance(&mut holding_slate_mesh);
    assert!(
        holding_slate_mesh.quads.len() < armed_mesh.quads.len(),
        "Opening Crafting Table must stow the right-hand tool"
    );

    // 2. Close Crafting Table with Escape: tablet stays visible briefly while lowering, then stows and restores tool.
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Escape)));
    avatar.step_motion(0.05, &controls, &world);
    let mut lowering_slate = QuadLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut lowering_slate).is_some());
    assert!(mean_y(&lowering_slate) < mean_y(&raised_slate), "Closing slate must smoothly lower downward");
    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    let mut closed_slate = QuadLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut closed_slate).is_none());
    let mut restored_mesh = QuadLedger::empty();
    avatar.emit_appearance(&mut restored_mesh);
    assert_eq!(restored_mesh.quads.len(), armed_mesh.quads.len(), "Closing slate must restore the right-hand tool");

    // 3. Open Inventory (Satchel) with Tab and verify identical lift + right-hand stow behavior.
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    let mut start_inv = QuadLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut start_inv).is_some());
    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    let mut raised_inv = QuadLedger::empty();
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut raised_inv).is_some());
    assert!(
        mean_y(&raised_inv) > mean_y(&start_inv) + 0.15,
        "Inventory glass tablet must rise upward from below into reading position"
    );
    let mut holding_inv_mesh = QuadLedger::empty();
    avatar.emit_appearance(&mut holding_inv_mesh);
    assert!(
        holding_inv_mesh.quads.len() < armed_mesh.quads.len(),
        "Opening Inventory must stow the right-hand tool"
    );

    // 4. Switching directly from open Inventory to Crafting Table and then closing must not flash Inventory.
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Escape)));
    for _ in 0..30 {
        avatar.step_motion(1.0 / 60.0, &controls, &world);
    }
    let mut final_closed = QuadLedger::empty();
    assert!(
        avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut final_closed).is_none(),
        "Closing Crafting Table after switching from Inventory must stow cleanly without flashing Inventory"
    );
}
