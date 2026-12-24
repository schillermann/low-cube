use glam::{Mat4, Vec3};
use winit::keyboard::KeyCode;
use world::MeshTarget;
use crate::attire::{LimbFrame, TabletPresentation};
use crate::controls::{
    ActionBindings, ControlAction, InputTrigger, KeyboardControls, MouseFlightControls,
};
use crate::drive::VehiclePilot;
use crate::menu::{
    ControlsSlate, ControlsTablet, GuidanceReadout, HaloInkTarget, IntercomPortrait, PixelStamp,
    ShortcutDockHud, SlateContext,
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
        mag_boots: (bool, bool),
        sight: &AvatarSight,
        bindings: &ActionBindings,
        vp: Mat4,
        frame: crate::surface::DisplayFrame,
        target: &mut dyn MeshTarget,
    ) {
        let aspect = frame.aspect();
        {
            let mut halo = HaloInkTarget::hud(target);
            self.optics.emit_hud(pilot, posture, sight, vp, frame, &mut halo);
        }
        if !pilot.driving() && mag_boots.0 {
            let key = bindings.label_for(ControlAction::MagBoots);
            let label = if mag_boots.1 {
                format!("[{key}] MAG BOOTS: LOCKED")
            } else {
                format!("[{key}] MAG BOOTS: ARMED")
            };
            let ink = if mag_boots.1 { Vec3::new(0.32, 0.96, 1.0) } else { Vec3::new(1.0, 0.72, 0.24) };
            let (sx, sy) = frame.dialog_canvas().scale();
            PixelStamp::caption(Vec3::new(0.05, 0.07, 0.11))
                .scaled(sx, sy)
                .emit_centered(&label, 0.003 * sx, -0.945 - 0.006 * sy, target);
            PixelStamp::caption(ink).scaled(sx, sy).emit_centered(&label, 0.0, -0.945, target);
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
