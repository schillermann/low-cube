use glam::Vec3;
use world::{BlockMedium, BlockMold, MeshTarget, Quad};
use crate::holo_slate::{DaylightInk, SlabInk, TabletInk};
use super::super::limb::{FacetedSolid, LimbFrame};
use super::mesh::RelicFigure;
use super::plinth::SquarePlinth;
use super::temper::ToolCondition;
use super::HeldRelic;

const GLASS_GLOW: f32 = -8.46;
const WELL_GLOW: f32 = -8.62;
const RIM_GLOW: f32 = -8.28;
const DIODE_GLOW: f32 = -8.24;
const HALF_W: f32 = 0.056;
const HALF_H: f32 = 0.070;

/// Expanse transparent glass hand-terminal held in the active EVA palm for blueprint & machine placement (`3` private fields).
#[derive(Clone, Copy)]
pub(super) struct HandTerminal {
    relic: HeldRelic,
    mold: BlockMold,
    condition: ToolCondition,
}

impl HandTerminal {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(relic: HeldRelic, mold: BlockMold, condition: ToolCondition) -> Self {
        Self { relic, mold, condition }
    }

    pub(super) fn emit_in_palm(self, side: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let (gx, gz) = (-side * 0.025, 0.054);
        let slate = frame
            .shifted(gx - side * 0.024, 0.088, gz + 0.012)
            .yawed(-side * 0.24)
            .pitched(0.20);
        let normal = (slate.point(0.0, 1.0, 0.0) - slate.point(0.0, 0.0, 0.0))
            .cross(slate.point(1.0, 0.0, 0.0) - slate.point(0.0, 0.0, 0.0))
            .normalize_or_zero();
        let accent = self.accent_tint();

        self.emit_grip_dock(&slate, accent, target);
        self.emit_glass_body(&slate, normal, accent, target);
        self.emit_header(&slate, normal, accent, target);
        self.emit_miniature(&slate, target);
        self.emit_footer(&slate, accent, target);
    }

    fn accent_tint(self) -> Vec3 {
        let medium = self.relic.block_medium();
        if medium.heavy_machine() || medium.weld_assembled() {
            Vec3::new(0.98, 0.64, 0.16)
        } else {
            Vec3::new(0.32, 0.88, 1.00)
        }
    }

    fn emit_grip_dock(self, slate: &LimbFrame, accent: Vec3, target: &mut dyn MeshTarget) {
        let chassis = Vec3::new(0.18, 0.21, 0.27);
        let titanium = Vec3::new(0.62, 0.68, 0.76);
        let emitter = Vec3::new(0.98, 0.68, 0.20);
        SquarePlinth::new(
            (Vec3::new(-HALF_W - 0.003, -HALF_H - 0.014, 0.010), Vec3::new(HALF_W + 0.003, -HALF_H + 0.002, 0.022)),
            (chassis, titanium),
        )
        .emit(slate, true, target);
        for sx in [-1.0_f32, 1.0] {
            let (x0, x1) = if sx < 0.0 {
                (-HALF_W - 0.004, -HALF_W + 0.001)
            } else {
                (HALF_W - 0.001, HALF_W + 0.004)
            };
            SquarePlinth::new(
                (Vec3::new(x0, -HALF_H, 0.012), Vec3::new(x1, -HALF_H + 0.032, 0.020)),
                (titanium, chassis),
            )
            .emit(slate, true, target);
        }
        SquarePlinth::new(
            (Vec3::new(-0.012, HALF_H - 0.001, 0.012), Vec3::new(0.012, HALF_H + 0.006, 0.021)),
            (chassis, accent),
        )
        .emit(slate, true, target);
        SquarePlinth::new(
            (Vec3::new(-0.005, HALF_H + 0.001, 0.020), Vec3::new(0.005, HALF_H + 0.005, 0.025)),
            (emitter, emitter),
        )
        .emit(slate, false, target);
    }

    fn emit_glass_body(self, slate: &LimbFrame, normal: Vec3, accent: Vec3, target: &mut dyn MeshTarget) {
        Self::emit_quad(slate, normal, (-HALF_W, -HALF_H, HALF_W, HALF_H), 0.0156, Vec3::new(0.03, 0.08, 0.13), GLASS_GLOW, target);
        Self::emit_quad(
            slate,
            normal,
            (-HALF_W + 0.007, -HALF_H + 0.022, HALF_W - 0.007, HALF_H - 0.026),
            0.0152,
            Vec3::new(0.02, 0.05, 0.09),
            WELL_GLOW,
            target,
        );
        let b = 0.0018;
        for rect in [
            (-HALF_W, HALF_H - b, HALF_W, HALF_H),
            (-HALF_W, -HALF_H, HALF_W, -HALF_H + b),
            (-HALF_W, -HALF_H, -HALF_W + b, HALF_H),
            (HALF_W - b, -HALF_H, HALF_W, HALF_H),
        ] {
            Self::emit_quad(slate, normal, rect, 0.0148, accent, RIM_GLOW, target);
        }
    }

    fn emit_header(self, slate: &LimbFrame, normal: Vec3, accent: Vec3, target: &mut dyn MeshTarget) {
        let pip_y = HALF_H - 0.008;
        for (idx, col) in [
            Vec3::new(0.76, 0.90, 1.00),
            accent,
            Vec3::new(0.26, 0.92, 0.72),
        ]
        .into_iter()
        .enumerate()
        {
            let x0 = -HALF_W + 0.007 + (idx as f32) * 0.009;
            Self::emit_quad(slate, normal, (x0, pip_y - 0.0022, x0 + 0.0055, pip_y + 0.0022), 0.0146, col, DIODE_GLOW, target);
        }
        let title = self.relic.title();
        let ink = DaylightInk::new(SlabInk::fitted(title, 0.00165, (HALF_W - 0.008) * 2.0, Vec3::new(0.94, 0.98, 1.00)));
        ink.center(title, 0.0, HALF_H - 0.019, slate, target);
    }

    fn emit_miniature(self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let showcase_frame = slate.shifted(0.0, -0.002, 0.010).scaled(0.76);
        RelicFigure::new(self.relic, self.mold, self.condition).emit_showcase(&showcase_frame, target);
    }

    fn emit_footer(self, slate: &LimbFrame, accent: Vec3, target: &mut dyn MeshTarget) {
        let mut buf = [0u8; 32];
        let cue = self.status_cue(&mut buf);
        let ink = DaylightInk::new(SlabInk::fitted(cue, 0.00130, (HALF_W - 0.008) * 2.0, accent));
        ink.center(cue, 0.0, -HALF_H + 0.011, slate, target);
    }

    fn status_cue(self, buf: &mut [u8; 32]) -> &str {
        let medium = self.relic.block_medium();
        let molded = self.mold.in_medium(medium);
        if let Some(spec) = molded.module_spec() {
            let (du, dv, dw) = spec.span().dimensions();
            return Self::format_span_cue(du, dv, dw, buf);
        }
        if medium.timber_framed() {
            return "TIMBER FRAME";
        }
        if medium.weld_assembled() {
            return "FRAME - WELD TORCH";
        }
        if medium == BlockMedium::VehicleBlueprint {
            return "CRAFT BLUEPRINT";
        }
        "READY TO MOUNT"
    }

    fn format_span_cue(du: u8, dv: u8, dw: u8, buf: &mut [u8; 32]) -> &str {
        let mut idx = 0usize;
        for (val, sep) in [(du, b'X'), (dv, b'X'), (dw, b' ')] {
            if val >= 10 {
                buf[idx] = b'0' + (val / 10);
                idx += 1;
            }
            buf[idx] = b'0' + (val % 10);
            idx += 1;
            buf[idx] = sep;
            idx += 1;
        }
        for &byte in b"- WELD FRAME" {
            buf[idx] = byte;
            idx += 1;
        }
        std::str::from_utf8(&buf[..idx]).unwrap_or("WELD FRAME")
    }

    fn emit_quad(
        slate: &LimbFrame,
        normal: Vec3,
        rect: (f32, f32, f32, f32),
        depth: f32,
        color: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let (x0, y0, x1, y1) = rect;
        target.push_quad(Quad::glowing(
            slate.point(x0, y0, depth),
            slate.point(x1, y0, depth),
            slate.point(x1, y1, depth),
            slate.point(x0, y1, depth),
            normal,
            color,
            glow,
        ));
    }
}
