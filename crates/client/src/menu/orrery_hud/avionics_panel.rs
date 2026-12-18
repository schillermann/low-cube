use glam::{Vec2, Vec3};
use world::{MeshTarget, Quad};
use crate::drive::EngineIgnition;
use crate::menu::glyph::PixelStamp;
use crate::menu::viewfinder::GuidanceReadout;
use super::hud_pen::HudPen;
use super::overlays::OpticOverlay;
use super::phosphor::PhosphorTone;

const WELL_HUD: Vec3 = PhosphorTone::GlassTint.color();
const RIM_HUD: Vec3 = PhosphorTone::SpineRule.color();
const CORNER_HUD: Vec3 = PhosphorTone::NominalBeam.color();
const LABEL_HUD: Vec3 = PhosphorTone::StationLabel.color();
const VALUE_ON: Vec3 = PhosphorTone::CautionBeam.color();
const VALUE_DIM: Vec3 = PhosphorTone::NearBand.color();
const VALUE_WARN: Vec3 = Vec3::new(0.98, 0.32, 0.20);

/// Immutable spacecraft avionics status snapshot rendered in the bottom-right HUD frame (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct AvionicsStatus {
    guidance: GuidanceReadout,
    ignition: EngineIgnition,
    gear_stowed: bool,
    zoom_factor: f32,
}

impl AvionicsStatus {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        guidance: GuidanceReadout,
        ignition: EngineIgnition,
        gear_stowed: bool,
        zoom_factor: f32,
    ) -> Self {
        Self { guidance, ignition, gear_stowed, zoom_factor }
    }

    /// Transfers encapsulated status fields to a consumer without exposing getters.
    pub fn transfer<R>(self, f: impl FnOnce(GuidanceReadout, EngineIgnition, bool, f32) -> R) -> R {
        f(self.guidance, self.ignition, self.gear_stowed, self.zoom_factor)
    }
}

/// `OpticOverlay` decorator framing spacecraft avionics status (`FLIGHT COMP`, `ENGINE`, `GEAR`, `OPTIC`)
/// in the bottom-right corner with expanding corner brackets on boot and flush-aligned columns (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct AvionicsPanelOverlay<O> {
    origin: O,
    status: AvionicsStatus,
    inv_aspect: f32,
}

impl<O> AvionicsPanelOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(origin: O, status: AvionicsStatus, inv_aspect: f32) -> Self {
        Self { origin, status, inv_aspect }
    }

    pub fn new(origin: O, status: AvionicsStatus, aspect: f32) -> Self {
        Self::from_parts(origin, status, (1.0 / aspect.max(0.5)).clamp(0.25, 1.5))
    }

    fn smoothstep(&self, t: f32) -> f32 {
        let _ = self.inv_aspect;
        let c = t.clamp(0.0, 1.0);
        c * c * (3.0 - 2.0 * c)
    }

    fn emit_corners(&self, bounds: (f32, f32, f32, f32), expand: f32, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = bounds;
        let ux = self.inv_aspect;
        let (mx, my) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let (hx, hy) = ((x1 - x0) * 0.5 * expand, (y1 - y0) * 0.5 * expand);
        let (cx, cy) = (0.024 * ux * (0.45 + 0.55 * expand), 0.024 * (0.45 + 0.55 * expand));
        let pen = HudPen::new(Vec2::ZERO, ux);
        for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let px = mx + sx * hx;
            let py = my + sy * hy;
            pen.emit_beam(Vec2::new(px, py), Vec2::new(px - sx * cx, py), 0.0022, CORNER_HUD, 0.94, target);
            pen.emit_beam(Vec2::new(px, py), Vec2::new(px, py - sy * cy), 0.0022, CORNER_HUD, 0.94, target);
        }
    }

    fn emit_inner_frame(&self, bounds: (f32, f32, f32, f32), fade: f32, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = bounds;
        let ux = self.inv_aspect;
        target.push_quad(Quad::glowing(
            Vec3::new(x0, y0, 0.0),
            Vec3::new(x1, y0, 0.0),
            Vec3::new(x1, y1, 0.0),
            Vec3::new(x0, y1, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            WELL_HUD * fade,
            -0.46 * fade,
        ));
        let pen = HudPen::new(Vec2::ZERO, ux);
        for (a, b) in [
            (Vec2::new(x0, y0), Vec2::new(x1, y0)),
            (Vec2::new(x1, y0), Vec2::new(x1, y1)),
            (Vec2::new(x1, y1), Vec2::new(x0, y1)),
            (Vec2::new(x0, y1), Vec2::new(x0, y0)),
        ] {
            pen.emit_beam(a, b, 0.0014, RIM_HUD * fade, -0.72 * fade, target);
        }
    }

    fn emit_row(
        &self,
        bounds: (f32, f32, f32, f32),
        y: f32,
        label: &str,
        value: &str,
        value_col: Vec3,
        fade: f32,
        target: &mut dyn MeshTarget,
    ) {
        let ux = self.inv_aspect;
        let pad = 0.028 * ux;
        PixelStamp::new(0.0040 * ux, 0.0056, LABEL_HUD * fade)
            .emit_left(label, bounds.0 + pad, y, target);
        PixelStamp::new(0.0040 * ux, 0.0056, value_col * fade)
            .emit_right(value, bounds.2 - pad, y, target);
    }
}

impl<O: OpticOverlay> OpticOverlay for AvionicsPanelOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        self.status.transfer(|guidance, ignition, gear_stowed, zoom_factor| {
            let fc_engaged = match guidance {
                GuidanceReadout::Absent => return,
                GuidanceReadout::Engaged => true,
                GuidanceReadout::Manual => false,
            };
            let ux = self.inv_aspect;
            let x1 = 0.945;
            let x0 = (x1 - 0.66 * ux).max(0.42);
            let (y0, y1) = (-0.920, -0.645);
            let bounds = (x0, y0, x1, y1);

            let (expand, fade) = match ignition {
                EngineIgnition::Offline => return,
                EngineIgnition::Online => (1.0, 1.0),
                EngineIgnition::Booting(_) => {
                    let p = ignition.progress();
                    let exp_raw = (p / 0.34).clamp(0.0, 1.0);
                    let exp = 0.14 + 0.86 * (1.0 - (1.0 - exp_raw).powi(3));
                    let content_fade = self.smoothstep((p - 0.28) / 0.64);
                    (exp, content_fade)
                }
            };

            if fade > 0.01 {
                self.emit_inner_frame(bounds, fade, target);
                let mid_x = (x0 + x1) * 0.5;
                PixelStamp::new(0.0042 * ux, 0.0058, CORNER_HUD * fade)
                    .emit_centered("AVIONICS", mid_x, y1 - 0.026, target);
                HudPen::new(Vec2::ZERO, ux).emit_beam(
                    Vec2::new(x0 + 0.018 * ux, y1 - 0.048),
                    Vec2::new(x1 - 0.018 * ux, y1 - 0.048),
                    0.0010,
                    RIM_HUD * fade,
                    -0.65 * fade,
                    target,
                );

                let (fc_val, fc_col) = if fc_engaged { ("ON", VALUE_ON) } else { ("OFF", VALUE_WARN) };
                self.emit_row(bounds, y1 - 0.082, "FLIGHT COMP", fc_val, fc_col, fade, target);

                let (eng_val, eng_col) = match ignition {
                    EngineIgnition::Online => ("ONLINE", VALUE_ON),
                    EngineIgnition::Booting(_) => ("BOOTING", CORNER_HUD),
                    EngineIgnition::Offline => ("OFFLINE", VALUE_DIM),
                };
                self.emit_row(bounds, y1 - 0.136, "ENGINE", eng_val, eng_col, fade, target);

                let (gear_val, gear_col) = if gear_stowed {
                    ("STOWED", LABEL_HUD)
                } else {
                    ("DEPLOYED", VALUE_ON)
                };
                self.emit_row(bounds, y1 - 0.190, "GEAR", gear_val, gear_col, fade, target);

                let zoom_val = format!("{}X", zoom_factor.round() as u32);
                let zoom_col = if zoom_factor > 1.5 { VALUE_ON } else { LABEL_HUD };
                self.emit_row(bounds, y1 - 0.244, "OPTIC", &zoom_val, zoom_col, fade, target);
            }
            self.emit_corners(bounds, expand, target);
        });
    }
}

#[cfg(test)]
mod tests {
    use world::{MeshTarget, Quad};
    use crate::drive::EngineIgnition;
    use crate::menu::viewfinder::GuidanceReadout;
    use super::super::overlays::{OpticOverlay, SilentOverlay};
    use super::{AvionicsPanelOverlay, AvionicsStatus};

    struct PanelProbe {
        quads: usize,
        min_x: f32,
        max_x: f32,
        green_value: bool,
        warn_value: bool,
    }
    impl MeshTarget for PanelProbe {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|v0, _, v2, _, _, col| {
                let c = (v0 + v2) * 0.5;
                assert!(c.x > 0.38 && c.y < -0.60, "Avionics panel must stay in bottom-right corner: {c:?}");
                self.quads += 1;
                self.min_x = self.min_x.min(v0.x.min(v2.x));
                self.max_x = self.max_x.max(v0.x.max(v2.x));
                if col.y > 0.90 && col.x < 0.30 {
                    self.green_value = true;
                }
                if col.x > 0.90 && col.y < 0.35 {
                    self.warn_value = true;
                }
            });
        }
    }

    fn probe_with(status: AvionicsStatus) -> PanelProbe {
        let mut p = PanelProbe {
            quads: 0,
            min_x: f32::INFINITY,
            max_x: f32::NEG_INFINITY,
            green_value: false,
            warn_value: false,
        };
        AvionicsPanelOverlay::new(SilentOverlay, status, 16.0 / 9.0).emit(&mut p);
        p
    }

    #[test]
    fn avionics_panel_expands_its_four_corners_outward_then_fades_in_details() {
        let absent = probe_with(AvionicsStatus::new(GuidanceReadout::Absent, EngineIgnition::Online, false, 1.0));
        assert_eq!(absent.quads, 0);

        let boot_start = probe_with(AvionicsStatus::new(GuidanceReadout::Engaged, EngineIgnition::Booting(0.05), false, 1.0));
        assert_eq!(boot_start.quads, 8, "Initial boot must emit only the 4 expanding corner brackets of the box");

        let boot_mid = probe_with(AvionicsStatus::new(GuidanceReadout::Engaged, EngineIgnition::Booting(0.80), false, 1.0));
        assert!(
            (boot_mid.max_x - boot_mid.min_x) > (boot_start.max_x - boot_start.min_x) + 0.12
                && boot_mid.quads > 40,
            "Box corners must expand outward and details must fade in"
        );

        let on = probe_with(AvionicsStatus::new(GuidanceReadout::Engaged, EngineIgnition::Online, false, 1.0));
        assert!(on.quads > 40 && on.green_value && !on.warn_value);

        let off = probe_with(AvionicsStatus::new(GuidanceReadout::Manual, EngineIgnition::Online, true, 6.0));
        assert!(off.quads > 40 && off.warn_value);
    }
}
