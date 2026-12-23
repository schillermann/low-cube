use glam::{Mat4, Vec3};
use world::{HullOptic, MeshTarget};
use crate::controls::MouseStick;
use crate::drive::{EngineIgnition, OpticTelemetry, VehiclePilot};
use crate::menu::{
    ActiveChannel, AvionicsPanelOverlay, AvionicsStatus, BoresightReticleOverlay,
    ChannelStripOverlay, EngineBootOverlay, FlipBurnOverlay, HullSchematicHud,
    MasterCautionOverlay, MouseStickOverlay, OpticOverlay, ScreenPoint, ShipOpticHud, StripDeck,
    VectorTraceTarget, ViewfinderHud,
};
use crate::posture::AvatarPosture;
use super::sight::AvatarSight;

/// Polymorphic optical telescope magnification stages for spacecraft hull cameras (`1×`, `6×`, `24×`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OpticZoom {
    Wide,
    Medium,
    Telephoto,
}

impl OpticZoom {
    pub(super) const fn cycled(self) -> Self {
        match self {
            Self::Wide => Self::Medium,
            Self::Medium => Self::Telephoto,
            Self::Telephoto => Self::Wide,
        }
    }

    pub(super) const fn factor(self) -> f32 {
        match self {
            Self::Wide => 1.0,
            Self::Medium => 6.0,
            Self::Telephoto => 24.0,
        }
    }
}

/// Immutable 3D gimbaled camera lens and fixed physical hull boresight target.
#[derive(Clone, Copy, Debug)]
pub(super) struct HullBoresight {
    eye: Vec3,
    aimed_fwd: Vec3,
    aimed_up: Vec3,
    aim_world: Vec3,
}

impl HullBoresight {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(eye: Vec3, aimed_fwd: Vec3, aimed_up: Vec3, aim_world: Vec3) -> Self {
        Self { eye, aimed_fwd, aimed_up, aim_world }
    }

    pub(super) fn lens_with_zoom(self, zoom: OpticZoom) -> (Vec3, Vec3, Vec3, f32) {
        (self.eye, self.aimed_fwd, self.aimed_up, zoom.factor())
    }

    pub(super) fn sight_rays(self) -> ((Vec3, Vec3), (Vec3, Vec3)) {
        ((self.eye, (self.aim_world - self.eye).normalize_or_zero()), (self.eye, self.aimed_fwd))
    }

    pub(super) fn reticle_point(self, sight: &AvatarSight, aspect: f32, zoom: OpticZoom) -> ScreenPoint {
        let ndc = sight
            .project_zoomed_lens(aspect, self.lens_with_zoom(zoom))
            .project_point3(self.aim_world);
        ScreenPoint::new(ndc.x.clamp(-0.96, 0.96), ndc.y.clamp(-0.96, 0.96))
    }
}

/// Encapsulated cockpit camera channel, optical zoom, and boresight-locked virtual mouse-stick (`3` fields).
pub(super) struct HelmOptics {
    channel: u8,
    zoom: OpticZoom,
    stick: MouseStick,
}

impl HelmOptics {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(channel: u8, zoom: OpticZoom, stick: MouseStick) -> Self {
        Self { channel, zoom, stick }
    }

    pub(super) const fn cockpit() -> Self {
        Self::new(0, OpticZoom::Wide, MouseStick::centered())
    }

    pub(super) const fn cockpit_view(&self) -> bool {
        self.channel == 0
    }

    pub(super) const fn active(&self) -> bool {
        self.channel > 0
    }

    pub(super) const fn helmed_stance(&self, craft: world::CraftIdentity) -> world::SurvivorStance {
        world::SurvivorStance::helmed(craft, self.channel)
    }

    pub(super) const fn zoom(&self) -> OpticZoom {
        self.zoom
    }

    pub(super) fn cycle_zoom(&mut self) {
        self.zoom = self.zoom.cycled();
    }

    pub(super) fn select_channel(&mut self, channel: u8) {
        self.channel = channel;
        self.zoom = OpticZoom::Wide;
        self.stick = MouseStick::centered();
    }

    pub(super) fn reset(&mut self) {
        self.select_channel(0);
    }

    /// Advances the active channel according to the craft's polymorphic `StripDeck`.
    pub(super) fn cycle_on(&mut self, strip: &dyn StripDeck, forward: bool) {
        self.select_channel(strip.next_channel(self.channel, forward));
    }

    pub(super) fn rotate(&mut self, dx: f32, dy: f32) {
        let s = 1.0 / self.zoom.factor();
        self.stick = self.stick.nudged(dx * s, dy * s);
    }

    pub(super) fn center_stick(&mut self) {
        self.stick = MouseStick::centered();
    }

    pub(super) const fn mouse_stick(&self) -> MouseStick {
        if self.active() {
            self.stick
        } else {
            MouseStick::centered()
        }
    }

    pub(super) fn gimbal_head_angles(&self) -> Option<(f32, f32)> {
        if self.cockpit_view() {
            return None;
        }
        self.stick.transfer(|yaw, pitch| Some((-yaw * 0.35, pitch * 0.35)))
    }

    pub(super) fn push_preview_rays(&self, views: &[HullOptic], out: &mut Vec<(Vec3, Vec3, Vec3)>) -> u8 {
        for optic in views {
            let (eye, base_fwd, base_up) = optic.transfer(|e, f, u, _| (e, f, u));
            let fwd = base_fwd.normalize_or_zero();
            let raw_right = fwd.cross(base_up);
            let right = if raw_right.length_squared() > 1e-6 {
                raw_right.normalize()
            } else {
                fwd.any_orthonormal_vector()
            };
            let up = right.cross(fwd).normalize_or_zero();
            out.push((eye, fwd, up));
        }
        self.channel
    }

    fn active_channel(&self, views: &[HullOptic]) -> Option<ActiveChannel> {
        if views.is_empty() {
            return None;
        }
        if self.cockpit_view() {
            return Some(ActiveChannel::Cockpit);
        }
        let selected = *views.get((self.channel as usize).saturating_sub(1))?;
        Some(ActiveChannel::Camera(self.channel, selected.transfer(|_, _, _, m| m)))
    }

    pub(super) fn resolve_boresight(&self, views: &[HullOptic]) -> Option<HullBoresight> {
        if self.cockpit_view() {
            return None;
        }
        let selected = *views.get((self.channel as usize).saturating_sub(1))?;
        let (eye, base_fwd, base_up) = selected.transfer(|e, f, u, _| (e, f, u));
        let fwd = base_fwd.normalize_or_zero();
        let raw_right = fwd.cross(base_up);
        let right = if raw_right.length_squared() > 1e-6 {
            raw_right.normalize()
        } else {
            fwd.any_orthonormal_vector()
        };
        let up = right.cross(fwd).normalize_or_zero();
        Some(HullBoresight::new(eye, fwd, up, eye + fwd))
    }

    fn optic_telemetry(&self, views: &[HullOptic], pilot: &VehiclePilot) -> OpticTelemetry {
        if self.cockpit_view() {
            return OpticTelemetry::Silent;
        }
        let Some(selected) = views.get((self.channel as usize).saturating_sub(1)) else {
            return OpticTelemetry::Silent;
        };
        pilot.optic_telemetry(selected.transfer(|_, _, _, m| m))
    }

    fn emit_flight_layers(
        &self,
        pilot: &VehiclePilot,
        views: &[HullOptic],
        posture: AvatarPosture,
        sight: &AvatarSight,
        vp: Mat4,
        frame: crate::surface::DisplayFrame,
        target: &mut dyn MeshTarget,
    ) {
        let aspect = frame.aspect();
        let aim = self
            .resolve_boresight(views)
            .map_or_else(ScreenPoint::center, |b| b.reticle_point(sight, aspect, self.zoom));
        if pilot.guidance_readout() != crate::menu::GuidanceReadout::Absent {
            if !posture.perished() {
                BoresightReticleOverlay::new(crate::menu::SilentOverlay, aim, aspect).emit(target);
            }
        } else {
            posture.emit_crosshair_for_aspect(aim, aspect, target);
        }
        let ship_hud = ShipOpticHud::for_frame(self.optic_telemetry(views, pilot), vp, aim, frame);
        let active_stick = if pilot.engine_ignition().live() {
            self.mouse_stick()
        } else {
            MouseStick::centered()
        };
        let stick_hud = MouseStickOverlay::new(ship_hud, active_stick, aspect);
        FlipBurnOverlay::new(stick_hud, pilot.flip_burn_readout(), aspect).emit(target);
        let caution = pilot.launch_caution();
        if let Some(active) = self.active_channel(views) {
            let strip = pilot.optic_strip(views.len().min(u8::MAX as usize) as u8);
            let hud = ViewfinderHud::new(strip, active, aspect);
            MasterCautionOverlay::new(
                ChannelStripOverlay::new(crate::menu::SilentOverlay, hud),
                caution,
                aspect,
            )
            .emit(target);
        } else {
            MasterCautionOverlay::new(crate::menu::SilentOverlay, caution, aspect).emit(target);
        }
    }

    fn emit_boot_panels(&self, pilot: &VehiclePilot, views: &[HullOptic], frame: crate::surface::DisplayFrame, target: &mut dyn MeshTarget) {
        let ignition = pilot.engine_ignition();
        HullSchematicHud::new(self.optic_telemetry(views, pilot), ignition, frame.aspect()).emit(target);
        let status = AvionicsStatus::new(pilot.guidance_readout(), ignition, pilot.gear_stowed(), self.zoom.factor());
        AvionicsPanelOverlay::for_frame(crate::menu::SilentOverlay, status, frame).emit(target);
    }

    pub(super) fn emit_hud(
        &self,
        pilot: &VehiclePilot,
        posture: AvatarPosture,
        sight: &AvatarSight,
        vp: Mat4,
        frame: crate::surface::DisplayFrame,
        target: &mut dyn MeshTarget,
    ) {
        let aspect = frame.aspect();
        if !pilot.driving() {
            posture.emit_crosshair_for_aspect(ScreenPoint::center(), aspect, target);
            return;
        }
        let ignition = pilot.engine_ignition();
        match ignition {
            EngineIgnition::Offline => {
                EngineBootOverlay::new(crate::menu::SilentOverlay, ignition, aspect).emit(target);
            }
            EngineIgnition::Booting(_) => {
                let views = pilot.collected_views();
                let mut trace = VectorTraceTarget::new(ignition.progress());
                self.emit_flight_layers(pilot, &views, posture, sight, vp, frame, &mut trace);
                trace.flush(target);
                self.emit_boot_panels(pilot, &views, frame, target);
                EngineBootOverlay::new(crate::menu::SilentOverlay, ignition, aspect).emit(target);
            }
            EngineIgnition::Online => {
                let views = pilot.collected_views();
                self.emit_flight_layers(pilot, &views, posture, sight, vp, frame, target);
                self.emit_boot_panels(pilot, &views, frame, target);
            }
        }
    }

    pub(super) fn nose_sight_rays(&self, views: &[HullOptic]) -> Option<((Vec3, Vec3), (Vec3, Vec3))> {
        let selected = (!self.cockpit_view())
            .then(|| views.get((self.channel as usize).saturating_sub(1)))
            .flatten()?;
        if !matches!(selected.transfer(|_, _, _, m| m), world::OpticMount::RocketNose) {
            return None;
        }
        Some(self.resolve_boresight(views)?.sight_rays())
    }
}
