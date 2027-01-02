use glam::{Mat4, Vec3};
use winit::keyboard::KeyCode;
use world::MeshTarget;
use crate::attire::{LimbFrame, TabletPresentation};
use crate::controls::{
    ActionBindings, ControlAction, InputTrigger, KeyboardControls, MouseFlightControls,
};
use crate::drive::{CraneDockStatus, VehiclePilot};
use crate::menu::{
    ControlsSlate, ControlsTablet, GuidanceReadout, HaloInkTarget, IntercomPortrait,
    ShortcutDockHud, SlateContext, SuitTelemetry, VisorHud, VisorNoticeKind,
};
use crate::posture::AvatarPosture;
use super::super::helm_optics::HelmOptics;
use super::super::sight::AvatarSight;

/// Encapsulated cockpit optics channels, handheld controls glass tablet, EVA visor HUD, and dock status (`4` private fields).
pub(super) struct CockpitConsole {
    optics: HelmOptics,
    slate: ControlsSlate,
    visor: VisorHud,
    dock: CraneDockStatus,
}

impl CockpitConsole {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(optics: HelmOptics, slate: ControlsSlate, visor: VisorHud) -> Self {
        Self { optics, slate, visor, dock: CraneDockStatus::Unavailable }
    }

    pub(super) fn sync_dock(&mut self, dock: CraneDockStatus) {
        self.dock = dock;
    }

    pub(super) fn cockpit() -> Self {
        Self::new(HelmOptics::cockpit(), ControlsSlate::stowed(), VisorHud::online())
    }

    pub(super) fn reset(&mut self) {
        self.optics.reset();
        self.visor.trigger_boot();
    }

    pub(super) fn trigger_visor_boot(&mut self) {
        self.visor.trigger_boot();
    }

    pub(super) fn post_visor_notice(&mut self, kind: VisorNoticeKind) {
        self.visor.post_notice(kind);
    }

    pub(super) fn reconcile_jetpack_notice(&mut self, equipped: bool) {
        self.visor.reconcile_jetpack(equipped);
    }

    pub(super) fn step(&mut self, dt: f32) {
        self.slate = self.slate.step(dt);
        self.visor.advance(dt);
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
        match pilot.helmed_identity() {
            Some(id) => self.optics.helmed_stance(id),
            None => world::SurvivorStance::Pedestrian,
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
        canvas: crate::menu::AspectCanvas,
        bindings: &ActionBindings,
        target: &mut dyn MeshTarget,
    ) {
        if self.slate.visible() {
            let context = SlateContext::for_berth(
                pilot.driving(),
                pilot.guidance_readout() != GuidanceReadout::Absent,
            );
            ControlsTablet::new(bindings, context, self.slate.presentation())
                .emit_for_canvas(view_frame, canvas, target);
        }
    }

    pub(super) fn emit_hud(
        &self,
        pilot: &VehiclePilot,
        posture: AvatarPosture,
        suit: SuitTelemetry,
        sight: &AvatarSight,
        bindings: &ActionBindings,
        vp: Mat4,
        frame: crate::surface::DisplayFrame,
        target: &mut dyn MeshTarget,
    ) {
        let aspect = frame.aspect();
        {
            let mut halo = HaloInkTarget::hud(target);
            self.optics.emit_hud(pilot, posture, self.dock, sight, bindings, vp, frame, &mut halo);
            if !pilot.driving() && !posture.perished() {
                self.visor.emit(suit, bindings, frame, &mut halo);
            }
        }
        ShortcutDockHud::new(bindings).emit_for_frame(frame, target);
        posture.emit_vital_overlay_for_aspect(aspect, target);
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
        if bindings.matches(ControlAction::DriveOverdrive, trigger) {
            return pilot.toggle_overdrive();
        }
        if bindings.matches(ControlAction::EnginePower, trigger) {
            let toggled = pilot.toggle_engine();
            if toggled && !pilot.engine_ignition().live() {
                self.optics.center_stick();
            }
            return toggled;
        }
        if self.optics.active() && bindings.matches(ControlAction::ToolMode, trigger) {
            self.optics.cycle_zoom();
            return true;
        }
        if (self.optics.cockpit_view() && bindings.matches(ControlAction::ToolMode, trigger))
            || bindings.matches(ControlAction::RetroFlip, trigger)
        {
            return match pilot.toggle_retro_flip() {
                crate::drive::RetroFlipOutcome::Engaged => {
                    self.optics.select_mount(&pilot.collected_views(), world::OpticMount::RocketBelly);
                    true
                }
                crate::drive::RetroFlipOutcome::Cancelled => true,
                crate::drive::RetroFlipOutcome::Rejected => false,
            };
        }
        false
    }
}
