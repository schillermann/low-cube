use glam::{Mat4, Vec3};
use winit::keyboard::KeyCode;
use world::MeshTarget;
use crate::attire::{LimbFrame, TabletPresentation};
use crate::controls::{
    ActionBindings, ControlAction, InputTrigger, KeyboardControls, MouseFlightControls,
};
use crate::drive::VehiclePilot;
use crate::menu::{
    ControlsSlate, ControlsTablet, GuidanceReadout, IntercomPortrait, ShortcutDockHud, SlateContext,
};
use crate::posture::AvatarPosture;
use super::super::helm_optics::HelmOptics;
use super::super::sight::AvatarSight;

/// Encapsulated cockpit optics channels and toggleable handheld controls glass tablet (`2` private fields).
pub(super) struct CockpitConsole {
    optics: HelmOptics,
    slate: ControlsSlate,
}

impl CockpitConsole {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(optics: HelmOptics, slate: ControlsSlate) -> Self {
        Self { optics, slate }
    }

    pub(super) fn cockpit() -> Self {
        Self::new(HelmOptics::cockpit(), ControlsSlate::stowed())
    }

    pub(super) fn reset(&mut self) {
        self.optics.reset();
    }

    pub(super) fn step(&mut self, dt: f32) {
        self.slate = self.slate.step(dt);
    }

    pub(super) fn close_slate(&mut self) {
        self.slate = self.slate.closed();
    }

    pub(super) fn snap_stowed_slate(&mut self) {
        self.slate = self.slate.snapped_stowed();
    }

    pub(super) const fn slate_open(&self) -> bool {
        self.slate.open()
    }

    pub(super) const fn slate_visible(&self) -> bool {
        self.slate.visible()
    }

    pub(super) const fn slate_presentation(&self) -> TabletPresentation {
        self.slate.presentation()
    }

    pub(super) fn select_channel(&mut self, channel: u8) {
        self.optics.select_channel(channel);
    }

    pub(super) fn survivor_stance(&self, pilot: &VehiclePilot) -> world::SurvivorStance {
        match pilot.pilot_craft() {
            world::PilotCraft::Driving(driven) => self.optics.helmed_stance(driven.identity()),
            world::PilotCraft::Pedestrian => world::SurvivorStance::Pedestrian,
        }
    }

    pub(super) fn push_hull_camera_rays(
        &self,
        pilot: &VehiclePilot,
        out: &mut Vec<(Vec3, Vec3, Vec3)>,
    ) -> u8 {
        if !pilot.driving() {
            return 0;
        }
        self.optics.push_preview_rays(&pilot.collected_views(), out)
    }

    pub(super) fn cockpit_screen_feed(
        &self,
        pilot: &VehiclePilot,
    ) -> Option<(world::CockpitScreen, (Vec3, Vec3, Vec3, f32))> {
        if !self.optics.cockpit_view() {
            return None;
        }
        let (screen, ray) = pilot.cockpit_screen_feed()?;
        Some((screen, (ray.0, ray.1, ray.2, 1.0)))
    }

    pub(super) fn intercom_portrait(&self, pilot: &VehiclePilot) -> IntercomPortrait {
        let views = pilot.collected_views();
        if views.is_empty() {
            return IntercomPortrait::Absent;
        }
        pilot
            .optic_strip(views.len().min(u8::MAX as usize) as u8)
            .portrait(self.optics.gimbal_head_angles())
    }

    pub(super) fn nose_sight_rays(&self, pilot: &VehiclePilot) -> Option<((Vec3, Vec3), (Vec3, Vec3))> {
        let views = pilot.collected_views();
        self.optics.nose_sight_rays(&views)
    }

    pub(super) fn hull_camera_lens(&self, pilot: &VehiclePilot) -> Option<(Vec3, Vec3, Vec3, f32)> {
        if self.optics.cockpit_view() || !pilot.driving() {
            return None;
        }
        let zoom = self.optics.zoom();
        self.optics
            .resolve_boresight(&pilot.collected_views())
            .map(|b| b.lens_with_zoom(zoom))
    }

    pub(super) fn decorate_controls<'a>(
        &self,
        pilot: &VehiclePilot,
        origin: &'a dyn KeyboardControls,
    ) -> MouseFlightControls<'a> {
        let stick = if pilot.engine_ignition().live() {
            self.optics.mouse_stick()
        } else {
            crate::controls::MouseStick::centered()
        };
        MouseFlightControls::new(origin, stick)
    }

    pub(super) fn rotate_view(
        &mut self,
        pilot: &VehiclePilot,
        dx: f32,
        dy: f32,
        sight_line: &mut AvatarSight,
    ) {
        if pilot.driving() && self.optics.active() {
            if pilot.engine_ignition().live() {
                self.optics.rotate(dx, dy);
            }
        } else {
            sight_line.rotate(dx, dy);
        }
    }

    pub(super) fn emit_controls_tablet(
        &self,
        pilot: &VehiclePilot,
        view_frame: &LimbFrame,
        bindings: &ActionBindings,
        target: &mut dyn MeshTarget,
    ) {
        if self.slate.visible() {
            let context = SlateContext::for_berth(
                pilot.driving(),
                pilot.guidance_readout() != GuidanceReadout::Absent,
            );
            ControlsTablet::new(bindings, context, self.slate.presentation()).emit(view_frame, target);
        }
    }

    pub(super) fn emit_hud(
        &self,
        pilot: &VehiclePilot,
        posture: AvatarPosture,
        sight: &AvatarSight,
        bindings: &ActionBindings,
        vp: Mat4,
        aspect: f32,
        target: &mut dyn MeshTarget,
    ) {
        self.optics.emit_hud(pilot, posture, sight, vp, aspect, target);
        ShortcutDockHud::new(bindings).emit(target);
        posture.emit_vital_overlay(target);
    }

    pub(super) fn handle_trigger(
        &mut self,
        pilot: &mut VehiclePilot,
        trigger: InputTrigger,
        bindings: &ActionBindings,
    ) -> bool {
        if bindings.matches(ControlAction::ControlsLegend, trigger) {
            self.slate = self.slate.toggled();
            return true;
        }
        if self.slate.open() {
            if trigger == InputTrigger::Key(KeyCode::Escape) {
                self.slate = self.slate.closed();
                return true;
            }
            if bindings.matches(ControlAction::Satchel, trigger) {
                self.slate = self.slate.closed();
                return false;
            }
            return true;
        }
        if !pilot.driving() {
            return false;
        }
        if bindings.matches(ControlAction::MoldRight, trigger)
            || bindings.matches(ControlAction::MoldLeft, trigger)
        {
            let mut views = Vec::new();
            pilot.camera_views(&mut views);
            if !views.is_empty() {
                let forward = bindings.matches(ControlAction::MoldRight, trigger);
                let strip = pilot.optic_strip(views.len().min(u8::MAX as usize) as u8);
                self.optics.cycle_on(&strip, forward);
                return true;
            }
        }
        if bindings.matches(ControlAction::FlightGuidance, trigger) {
            return pilot.toggle_flight_guidance();
        }
        if bindings.matches(ControlAction::LandingGear, trigger) {
            return pilot.toggle_landing_gear();
        }
        if bindings.matches(ControlAction::BoardingLadder, trigger) {
            return pilot.toggle_boarding_ladder();
        }
        if bindings.matches(ControlAction::DriveOverdrive, trigger) {
            return pilot.toggle_overdrive();
        }
        if trigger == InputTrigger::Key(KeyCode::KeyX) {
            let toggled = pilot.toggle_engine();
            if toggled && !pilot.engine_ignition().live() {
                self.optics.center_stick();
            }
            return toggled;
        }
        if self.optics.active() && bindings.matches(ControlAction::MoldForm, trigger) {
            self.optics.cycle_zoom();
            return true;
        }
        if (self.optics.cockpit_view() && bindings.matches(ControlAction::MoldForm, trigger))
            || bindings.matches(ControlAction::RetroFlip, trigger)
        {
            return pilot.toggle_retro_flip();
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Quat, Vec3};
    use world::{BiomedCubeWorld, CraftPose, McrnDartBlueprint, MeshTarget, Quad, VehicleAssembly, VehicleAxes};
    use crate::controls::ActionBindings;
    use crate::drive::VehiclePilot;
    use crate::lens::PerspectiveLens;
    use crate::orientation::{MouseLook, SensitivityLook};
    use crate::posture::AvatarPosture;
    use super::super::super::sight::AvatarSight;
    use super::CockpitConsole;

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
        console.emit_hud(&pilot, strained, &sight, &bindings, Mat4::IDENTITY, 16.0 / 9.0, &mut high_g_probe);
        assert!(high_g_probe.trailing_vignette >= 224, "High-G tunnel vision must render above all rocket HUD layers");

        let (perished, _) = AvatarPosture::crouching().perish().advance_perish(1.2);
        let mut perish_probe = LayerProbe { trailing_vignette: 0 };
        console.emit_hud(&pilot, perished, &sight, &bindings, Mat4::IDENTITY, 16.0 / 9.0, &mut perish_probe);
        assert!(perish_probe.trailing_vignette >= 320, "Cardiac blackout must render above all rocket HUD layers");
    }
}
