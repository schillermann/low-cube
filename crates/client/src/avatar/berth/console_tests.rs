use glam::{Mat4, Quat, Vec3};
use world::{BiomedCubeWorld, CraftPose, McrnDartBlueprint, MeshTarget, Quad, VehicleAssembly, VehicleAxes};
use crate::controls::ActionBindings;
use crate::drive::VehiclePilot;
use crate::lens::PerspectiveLens;
use crate::orientation::{MouseLook, SensitivityLook};
use crate::posture::AvatarPosture;
use crate::surface::DisplayFrame;
use super::super::sight::AvatarSight;
use super::console::CockpitConsole;

struct LayerProbe {
    trailing_vignette: usize,
}

impl MeshTarget for LayerProbe {
    fn push_quad(&mut self, quad: Quad) {
        if quad.radiate(|g| g < 0.0) {
            self.trailing_vignette += 1;
        } else {
            self.trailing_vignette = 0;
        }
    }
}

#[test]
fn rocket_hud_emits_high_g_tunnel_vision_and_perish_blackout_above_all_hud_layers() {
    let world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let dart = McrnDartBlueprint::new().craft();
    let pose = CraftPose::parked(Vec3::new(0.0, 20.0, 0.0), VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z);
    let assembly = VehicleAssembly::from_blueprint(dart, pose);
    let mut pilot = VehiclePilot::Pedestrian;
    pilot.mount_with_momentum(assembly, Vec3::Y * 50.0, Vec3::ZERO, &world);
    let console = CockpitConsole::cockpit();
    let look = SensitivityLook::calibrated(Box::new(MouseLook::idle()));
    let sight = AvatarSight::new(Quat::IDENTITY, Quat::IDENTITY, look, PerspectiveLens::human_eye());
    let bindings = ActionBindings::seeded();

    let mut strained = AvatarPosture::crouching();
    for _ in 0..40 {
        strained = strained.sustain_high_g(16.5, 13.5, 0.05);
    }
    let mut high_g_probe = LayerProbe { trailing_vignette: 0 };
    console.emit_hud(&pilot, strained, (false, false), &sight, &bindings, Mat4::IDENTITY, DisplayFrame::hd(), &mut high_g_probe);
    assert!(high_g_probe.trailing_vignette >= 224, "High-G tunnel vision must render above all rocket HUD layers");

    let (perished, _) = AvatarPosture::crouching().perish().advance_perish(1.2);
    let mut perish_probe = LayerProbe { trailing_vignette: 0 };
    console.emit_hud(&pilot, perished, (false, false), &sight, &bindings, Mat4::IDENTITY, DisplayFrame::hd(), &mut perish_probe);
    assert!(perish_probe.trailing_vignette >= 320, "Cardiac blackout must render above all rocket HUD layers");
}
