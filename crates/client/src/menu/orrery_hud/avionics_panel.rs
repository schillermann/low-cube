use glam::{Vec2, Vec3};
use world::MeshTarget;
use crate::controls::{ActionBindings, ControlAction};
use crate::drive::{CraneDockStatus, EngineIgnition};
use crate::menu::glyph::{FittedInk, PixelStamp, TextInk};
use crate::menu::viewfinder::GuidanceReadout;
use super::hud_pen::HudPen;
use super::overlays::OpticOverlay;
use super::panel_frame::BootFrameOverlay;
use super::phosphor::PhosphorTone;

const RIM_HUD: Vec3 = PhosphorTone::SpineRule.color();
const CORNER_HUD: Vec3 = PhosphorTone::NominalBeam.color();
const LABEL_HUD: Vec3 = PhosphorTone::StationLabel.color();
const VALUE_ON: Vec3 = PhosphorTone::CautionBeam.color();
const VALUE_DIM: Vec3 = PhosphorTone::NearBand.color();
const VALUE_WARN: Vec3 = Vec3::new(0.98, 0.32, 0.20);
const VALUE_DOCK: Vec3 = Vec3::new(0.42, 0.98, 0.72);

/// Immutable dynamic key badges displayed beside each avionics row (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct AvionicsShortcuts {
    guidance: &'static str,
    engine: &'static str,
    gear: &'static str,
    optic: &'static str,
}

impl AvionicsShortcuts {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        guidance: &'static str,
        engine: &'static str,
        gear: &'static str,
        optic: &'static str,
    ) -> Self {
        Self { guidance, engine, gear, optic }
    }

    pub fn from_bindings(bindings: &ActionBindings) -> Self {
        Self::new(
            bindings.badge_for(ControlAction::FlightGuidance),
            bindings.badge_for(ControlAction::EnginePower),
            bindings.badge_for(ControlAction::LandingGear),
            bindings.badge_for(ControlAction::ToolMode),
        )
    }

    pub fn transfer<R>(
        self,
        f: impl FnOnce(&'static str, &'static str, &'static str, &'static str) -> R,
    ) -> R {
        f(self.guidance, self.engine, self.gear, self.optic)
    }
}

/// Cohesive avionics shortcut set and boarding-bridge dock cue (`2` fields).
#[derive(Clone, Copy, Debug)]
struct AvionicsControls {
    shortcuts: AvionicsShortcuts,
    dock: (CraneDockStatus, &'static str),
}

/// Immutable spacecraft avionics status snapshot rendered in the bottom-right HUD frame (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct AvionicsStatus {
    guidance: GuidanceReadout,
    ignition: EngineIgnition,
    gear_optic: (bool, f32),
    controls: AvionicsControls,
}

impl AvionicsStatus {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_shortcuts(
        guidance: GuidanceReadout,
        ignition: EngineIgnition,
        gear_optic: (bool, f32),
        shortcuts: AvionicsShortcuts,
    ) -> Self {
        Self {
            guidance,
            ignition,
            gear_optic,
            controls: AvionicsControls { shortcuts, dock: (CraneDockStatus::Unavailable, "") },
        }
    }

    pub const fn with_dock(self, dock_status: CraneDockStatus, dock_key: &'static str) -> Self {
        Self {
            controls: AvionicsControls { shortcuts: self.controls.shortcuts, dock: (dock_status, dock_key) },
            ..self
        }
    }

    pub const fn dock_cue(self) -> (CraneDockStatus, &'static str) {
        self.controls.dock
    }

    #[cfg(test)]
    pub fn new(
        guidance: GuidanceReadout,
        ignition: EngineIgnition,
        gear_stowed: bool,
        zoom_factor: f32,
    ) -> Self {
        Self::with_shortcuts(
            guidance,
            ignition,
            (gear_stowed, zoom_factor),
            AvionicsShortcuts::from_bindings(&ActionBindings::seeded()),
        )
    }

    /// Transfers encapsulated status fields to a consumer without exposing getters.
    pub fn transfer<R>(
        self,
        f: impl FnOnce(GuidanceReadout, EngineIgnition, bool, f32, AvionicsShortcuts) -> R,
    ) -> R {
        f(self.guidance, self.ignition, self.gear_optic.0, self.gear_optic.1, self.controls.shortcuts)
    }
}

/// Inner `OpticOverlay` rendering the flush-aligned avionics table rows inside `BootFrameOverlay` (`4` fields).
#[derive(Clone, Copy, Debug)]
struct AvionicsRows {
    status: AvionicsStatus,
    bounds: (f32, f32, f32, f32),
    inv_aspect: f32,
    text_gain: f32,
}

impl AvionicsRows {
    const fn new(
        status: AvionicsStatus,
        bounds: (f32, f32, f32, f32),
        inv_aspect: f32,
        text_gain: f32,
    ) -> Self {
        Self { status, bounds, inv_aspect, text_gain }
    }

    fn emit_row(
        &self,
        y: f32,
        key: &str,
        label: &str,
        value: &str,
        value_col: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let ux = self.inv_aspect;
        let inner_w = (self.bounds.2 - self.bounds.0).max(0.10);
        let pad = (0.022 * ux).min(inner_w * 0.07);
        let avail = (inner_w - pad * 2.0).max(0.06);
        let cell_h = 0.0052 * self.text_gain;
        let tagged = format!("[{key}] {label}");
        FittedInk::new(PixelStamp::metric(cell_h, ux, LABEL_HUD), avail * 0.64)
            .emit_left(&tagged, self.bounds.0 + pad, y, target);
        FittedInk::new(PixelStamp::metric(cell_h, ux, value_col), avail * 0.33)
            .emit_right(value, self.bounds.2 - pad, y, target);
    }
}

impl OpticOverlay for AvionicsRows {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let (x0, _, x1, y1) = self.bounds;
        let ux = self.inv_aspect;
        let inner_w = (x1 - x0 - 0.03 * ux).max(0.08);
        self.status.transfer(|guidance, ignition, gear_stowed, zoom_factor, shortcuts| {
            let fc_engaged = matches!(guidance, GuidanceReadout::Engaged);
            FittedInk::new(PixelStamp::metric(0.0058 * self.text_gain, ux, CORNER_HUD), inner_w)
                .emit_centered("AVIONICS", (x0 + x1) * 0.5, y1 - 0.026, target);
            HudPen::new(Vec2::ZERO, ux).emit_beam(
                Vec2::new(x0 + 0.018 * ux, y1 - 0.048),
                Vec2::new(x1 - 0.018 * ux, y1 - 0.048),
                0.0010,
                RIM_HUD,
                -0.65,
                target,
            );
            shortcuts.transfer(|k_fc, k_eng, k_gear, k_optic| {
                let (fc_val, fc_col) = if fc_engaged { ("ON", VALUE_ON) } else { ("OFF", VALUE_WARN) };
                self.emit_row(y1 - 0.082, k_fc, "FLIGHT COMP", fc_val, fc_col, target);
                let (eng_val, eng_col) = match ignition {
                    EngineIgnition::Online => ("ONLINE", VALUE_ON),
                    EngineIgnition::Booting(_) => ("BOOTING", CORNER_HUD),
                    EngineIgnition::Offline => ("OFFLINE", VALUE_DIM),
                };
                self.emit_row(y1 - 0.136, k_eng, "ENGINE", eng_val, eng_col, target);
                let (gear_val, gear_col) = if gear_stowed { ("STOWED", LABEL_HUD) } else { ("DEPLOYED", VALUE_ON) };
                self.emit_row(y1 - 0.190, k_gear, "GEAR", gear_val, gear_col, target);
                let zoom_val = format!("{}X", zoom_factor.round() as u32);
                let zoom_col = if zoom_factor > 1.5 { VALUE_ON } else { LABEL_HUD };
                self.emit_row(y1 - 0.244, k_optic, "OPTIC", &zoom_val, zoom_col, target);
                match self.status.dock_cue() {
                    (CraneDockStatus::GateInRange(gate, dist), k_dock) => {
                        let label = format!("DOCK G{gate:02}");
                        let val = format!("{:.1}M", dist.max(0.0));
                        self.emit_row(y1 - 0.298, k_dock, &label, &val, VALUE_DOCK, target);
                    }
                    (CraneDockStatus::GateDocked(gate), k_dock) => {
                        let label = format!("UNDOCK G{gate:02}");
                        self.emit_row(y1 - 0.298, k_dock, &label, "SEALED", VALUE_ON, target);
                    }
                    _ => {}
                }
            });
        });
    }
}

/// `OpticOverlay` decorator framing spacecraft avionics status (`FLIGHT COMP`, `ENGINE`, `GEAR`, `OPTIC`)
/// in the bottom-right corner with expanding corner brackets on boot and flush-aligned columns (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct AvionicsPanelOverlay<O> {
    origin: O,
    status: AvionicsStatus,
    inv_aspect: f32,
    text_gain: f32,
}

impl<O> AvionicsPanelOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(origin: O, status: AvionicsStatus, inv_aspect: f32, text_gain: f32) -> Self {
        Self { origin, status, inv_aspect, text_gain }
    }

    #[cfg(test)]
    pub fn new(origin: O, status: AvionicsStatus, aspect: f32) -> Self {
        Self::from_parts(origin, status, (1.0 / aspect.max(0.5)).clamp(0.25, 1.5), 1.0)
    }

    pub fn for_frame(origin: O, status: AvionicsStatus, frame: crate::surface::DisplayFrame) -> Self {
        Self::from_parts(origin, status, frame.inv_aspect(), frame.hud_text_gain(0.0056, 12.0))
    }
}

impl<O: OpticOverlay> OpticOverlay for AvionicsPanelOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        self.status.transfer(|guidance, ignition, _, _, _| {
            if guidance == GuidanceReadout::Absent {
                return;
            }
            let ux = self.inv_aspect;
            let x1 = 0.945;
            let y1 = if self.status.dock_cue().0.gate_prompt() { -0.556 } else { -0.610 };
            let bounds = ((x1 - 0.80 * ux).max(0.40), -0.885, x1, y1);
            let rows = AvionicsRows::new(self.status, bounds, ux, self.text_gain);
            BootFrameOverlay::new(rows, bounds, ignition, ux).emit(target);
        });
    }
}
