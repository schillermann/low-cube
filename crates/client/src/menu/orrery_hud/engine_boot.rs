use glam::{Vec2, Vec3};
use world::MeshTarget;
use crate::drive::EngineIgnition;
use crate::menu::glyph::PixelStamp;
use super::hud_pen::HudPen;
use super::overlays::OpticOverlay;
use super::phosphor::PhosphorTone;

const TEXT_STANDBY: Vec3 = PhosphorTone::StationLabel.color();
const TEXT_CLAMPED: Vec3 = Vec3::new(1.00, 0.76, 0.24);
const PHOSPHOR_DIM: Vec3 = PhosphorTone::NearBand.color();
const PHOSPHOR_LIVE: Vec3 = PhosphorTone::NominalBeam.color();
const PHOSPHOR_HOT: Vec3 = PhosphorTone::PeakPhosphor.color();
const LOGO_HUD: Vec3 = PhosphorTone::CautionBeam.color();

const BOOT_LOG_LINES: [&str; 14] = [
    "LOW-CUBE BIOS v1.984 // ORBITAL",
    "CPU: 6DOF-VECTOR 16MHZ ...... OK",
    "MEM: 640K BASE RAM .......... OK",
    "PSU FAN & SPINDLE ........... OK",
    "MOUNT /DEV/GYRO0 ............ OK",
    "MOUNT /DEV/RCS_MANIFOLD ..... OK",
    "OPTIC BUS: HULL CAMERAS ..... OK",
    "LOAD KERNEL: FLIGHT_OS.BIN .. OK",
    "INIT TELEMETRY VECTOR ....... OK",
    "CALIBRATE HORIZON ........... OK",
    "PRIME FUEL VALVES ........... OK",
    "CHECK THRUSTER BELLS ........ OK",
    "ARM IGNITION BUS ............ OK",
    "POST COMPLETE // HANDOFF",
];

/// Polymorphic offline standby prompt distinguishing ignition readiness from a crane-clamped interlock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandbyPrompt {
    Ready(&'static str),
    CraneClamped(&'static str),
}

/// `OpticOverlay` decorator projecting a frameless standby prompt, rattling center OS boot log,
/// and the vector Low Cube logo upon POST completion (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct EngineBootOverlay<O> {
    origin: O,
    ignition: EngineIgnition,
    inv_aspect: f32,
    prompt: StandbyPrompt,
}

impl<O> EngineBootOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(
        origin: O,
        ignition: EngineIgnition,
        inv_aspect: f32,
        prompt: StandbyPrompt,
    ) -> Self {
        Self { origin, ignition, inv_aspect, prompt }
    }

    pub fn with_prompt(origin: O, ignition: EngineIgnition, prompt: StandbyPrompt, aspect: f32) -> Self {
        Self::from_parts(origin, ignition, (1.0 / aspect.max(0.5)).clamp(0.25, 1.5), prompt)
    }

    #[cfg(test)]
    pub fn new(origin: O, ignition: EngineIgnition, aspect: f32) -> Self {
        Self::with_prompt(origin, ignition, StandbyPrompt::Ready("X"), aspect)
    }

    fn emit_standby(&self, target: &mut dyn MeshTarget) {
        let ux = self.inv_aspect;
        let (prompt, tone) = match self.prompt {
            StandbyPrompt::Ready(key) => (format!("ENGINE OFFLINE // [{key}] IGNITE"), TEXT_STANDBY),
            StandbyPrompt::CraneClamped(key) => {
                (format!("CRANE CLAMPED // [{key}] UNDOCK FIRST"), TEXT_CLAMPED)
            }
        };
        PixelStamp::metric(0.0074, ux, tone)
            .emit_centered(&prompt, 0.0, -0.78, target);
    }

    fn emit_os_boot_scroll(&self, progress: f32, target: &mut dyn MeshTarget) {
        let ux = self.inv_aspect;
        let u = ((progress - 0.02) / 0.70).clamp(0.0, 1.0);
        let count = ((u * (BOOT_LOG_LINES.len() as f32)).ceil() as usize)
            .clamp(1, BOOT_LOG_LINES.len());
        let visible_cap = 8usize;
        let start = count.saturating_sub(visible_cap);
        let visible = &BOOT_LOG_LINES[start..count];
        let row_step = 0.056;
        let top_y = 0.20;
        let blink_on = ((progress * 18.0) as u32) % 2 == 0;

        for (i, line) in visible.iter().enumerate() {
            let y = top_y - (i as f32) * row_step;
            let newest = i + 1 == visible.len();
            let color = if newest {
                PHOSPHOR_HOT
            } else {
                let age = (i as f32) / (visible.len().max(1) as f32);
                PHOSPHOR_DIM.lerp(PHOSPHOR_LIVE, age)
            };
            let stamp = PixelStamp::metric(0.0064, ux, color);
            if newest && blink_on {
                let cursor_line = format!("{line}_");
                stamp.emit_centered(&cursor_line, 0.0, y, target);
            } else {
                stamp.emit_centered(line, 0.0, y, target);
            }
        }
    }

    fn emit_low_cube_logo(&self, progress: f32, target: &mut dyn MeshTarget) {
        let v = ((progress - 0.72) / 0.28).clamp(0.0, 1.0);
        let fade_out = if v > 0.80 {
            1.0 - ((v - 0.80) / 0.20).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if fade_out <= 0.05 {
            return;
        }
        let ease = 1.0 - (1.0 - v.min(0.45) / 0.45).powi(3);
        let r = 0.145 * (0.82 + 0.18 * ease);
        let flash = (1.0 - v * 3.5).clamp(0.0, 1.0);
        let center = Vec2::new(0.0, 0.08);
        let pen = HudPen::new(center, self.inv_aspect);

        let dx = r * 0.866;
        let dy = r * 0.50;
        let top = pen.step_ndc(center, Vec2::new(0.0, r));
        let top_r = pen.step_ndc(center, Vec2::new(dx, dy));
        let bot_r = pen.step_ndc(center, Vec2::new(dx, -dy));
        let bot = pen.step_ndc(center, Vec2::new(0.0, -r));
        let bot_l = pen.step_ndc(center, Vec2::new(-dx, -dy));
        let top_l = pen.step_ndc(center, Vec2::new(-dx, dy));

        let outer_col = LOGO_HUD.lerp(PHOSPHOR_HOT, flash * 0.75) * fade_out;
        let inner_col = PHOSPHOR_LIVE.lerp(PHOSPHOR_HOT, flash * 0.65) * fade_out;
        let glow = 0.96 * fade_out;

        for (a, b) in [
            (top, top_r),
            (top_r, bot_r),
            (bot_r, bot),
            (bot, bot_l),
            (bot_l, top_l),
            (top_l, top),
        ] {
            pen.emit_beam(a, b, 0.0046, outer_col, glow, target);
        }
        for spoke in [top_l, top_r, bot] {
            pen.emit_beam(center, spoke, 0.0034, inner_col, glow, target);
        }
        // Subtle inner facet accent cube
        let ir = r * 0.42;
        let idx = ir * 0.866;
        let idy = ir * 0.50;
        let itop = pen.step_ndc(center, Vec2::new(0.0, ir));
        let itr = pen.step_ndc(center, Vec2::new(idx, idy));
        let itl = pen.step_ndc(center, Vec2::new(-idx, idy));
        pen.emit_beam(itl, itop, 0.0022, inner_col, glow, target);
        pen.emit_beam(itop, itr, 0.0022, inner_col, glow, target);

        let ux = self.inv_aspect;
        let title_col = PHOSPHOR_HOT.lerp(LOGO_HUD, 0.35 * (1.0 - flash)) * fade_out;
        PixelStamp::metric(0.0150, ux, title_col)
            .emit_centered("LOW CUBE", 0.0, -0.145, target);
        PixelStamp::metric(0.0064, ux, inner_col)
            .emit_centered("FLIGHT OS // ONLINE", 0.0, -0.225, target);
    }
}

impl<O: OpticOverlay> OpticOverlay for EngineBootOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        match self.ignition {
            EngineIgnition::Online => {}
            EngineIgnition::Offline => self.emit_standby(target),
            EngineIgnition::Booting(_) => {
                let p = self.ignition.progress();
                if p < 0.72 {
                    self.emit_os_boot_scroll(p, target);
                } else {
                    self.emit_low_cube_logo(p, target);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use world::{MeshTarget, Quad};
    use crate::drive::EngineIgnition;
    use super::super::overlays::{OpticOverlay, SilentOverlay};
    use super::EngineBootOverlay;

    struct CountTarget(usize);
    impl MeshTarget for CountTarget {
        fn push_quad(&mut self, _: Quad) {
            self.0 += 1;
        }
    }

    #[test]
    fn overlay_rattles_os_boot_text_then_presents_low_cube_logo_and_clears_online() {
        let mut online = CountTarget(0);
        EngineBootOverlay::new(SilentOverlay, EngineIgnition::Online, 16.0 / 9.0).emit(&mut online);
        assert_eq!(online.0, 0);

        let mut offline = CountTarget(0);
        EngineBootOverlay::new(SilentOverlay, EngineIgnition::Offline, 16.0 / 9.0).emit(&mut offline);
        assert!(offline.0 > 20, "Offline standby prompt must emit legible text");

        let mut clamped = CountTarget(0);
        EngineBootOverlay::with_prompt(
            SilentOverlay,
            EngineIgnition::Offline,
            super::StandbyPrompt::CraneClamped("K"),
            16.0 / 9.0,
        )
        .emit(&mut clamped);
        assert!(
            clamped.0 > offline.0,
            "Crane-clamped standby overlay must emit longer undock-first warning text (got {} vs {})",
            clamped.0,
            offline.0
        );

        let mut early = CountTarget(0);
        let mut mid = CountTarget(0);
        let mut logo = CountTarget(0);
        EngineBootOverlay::new(SilentOverlay, EngineIgnition::Booting(0.15), 16.0 / 9.0).emit(&mut early);
        EngineBootOverlay::new(SilentOverlay, EngineIgnition::Booting(1.05), 16.0 / 9.0).emit(&mut mid);
        EngineBootOverlay::new(SilentOverlay, EngineIgnition::Booting(1.50), 16.0 / 9.0).emit(&mut logo);
        assert!(mid.0 > early.0 + 40, "OS boot text must rattle down with more lines over time");
        assert!(logo.0 >= 30, "End of boot must render isometric Low Cube logo and wordmark (got {})", logo.0);
    }
}
