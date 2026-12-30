use glam::Vec3;
use world::{MeshTarget, Quad};
use super::super::super::limb::{AxialLimb, FacetedSolid, LimbFrame, TaperedPrism};
use super::super::plinth::SquarePlinth;
use super::super::temper::ToolCondition;
use super::ToolSculpt;

/// Standalone *The Expanse* industrial EVA fastener driver & arc-welding torch (`WeldTorch`) sculpted in 3D (`2` fields).
///
/// Modeled after rugged Belt / MCRN EVA hull-welding torches (bulky charcoal-gunmetal transformer body,
/// underslung copper-banded capacitor cell, ceramic heat-shield shroud, twin angled copper-alloy
/// electrode jaws, amber safety trigger guard, and live white-orange plasma arc tip).
#[derive(Clone, Copy)]
pub(super) struct WeldTorchChassis {
    condition: ToolCondition,
    arc_lit: bool,
}

impl WeldTorchChassis {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(condition: ToolCondition, arc_lit: bool) -> Self {
        Self { condition, arc_lit }
    }

    /// Forward Z reach from palm grip `gz` to the twin electrode arc focal point.
    pub(super) const TIP_Z_OFFSET: f32 = 0.258;
    pub(super) const TIP_Y_OFFSET: f32 = 0.068;

    fn emit_arc_bead(self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let tip = Vec3::new(gx, Self::TIP_Y_OFFSET, gz + Self::TIP_Z_OFFSET);
        let (col, glow, span) = if self.arc_lit {
            (Vec3::new(1.00, 0.88, 0.62), 0.76, 0.015)
        } else {
            (Vec3::new(0.98, 0.52, 0.14), 0.34, 0.006)
        };
        let n = (frame.point(0.0, 0.0, 1.0) - frame.point(0.0, 0.0, 0.0)).normalize_or_zero();
        let p0 = frame.point(tip.x - span, tip.y - span, tip.z);
        let p1 = frame.point(tip.x + span, tip.y - span, tip.z);
        let p2 = frame.point(tip.x + span, tip.y + span, tip.z);
        let p3 = frame.point(tip.x - span, tip.y + span, tip.z);
        target.push_quad(Quad::glowing(p0, p1, p2, p3, n, col, glow));
    }
}

impl ToolSculpt for WeldTorchChassis {
    fn sculpt(&self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let charcoal = Vec3::new(0.13, 0.15, 0.19);
        let gunmetal = self.condition.weather_metal(Vec3::new(0.24, 0.28, 0.34));
        let steel = self.condition.weather_metal(Vec3::new(0.62, 0.67, 0.74));
        let copper = self.condition.weather_metal(Vec3::new(0.84, 0.48, 0.20));
        let ceramic = Vec3::new(0.86, 0.85, 0.80);
        let hazard_amber = Vec3::new(0.94, 0.56, 0.12);

        // Angled heavy EVA gloved pistol grip + rear pommel buttcap + amber safety trigger guard
        AxialLimb::new(
            Vec3::new(gx, -0.056, gz - 0.022),
            Vec3::new(gx, 0.044, gz + 0.012),
            0.020,
            0.022,
            charcoal,
        )
        .emit(frame, true, target);
        SquarePlinth::new(
            (Vec3::new(gx - 0.022, -0.068, gz - 0.040), Vec3::new(gx + 0.022, -0.046, gz + 0.002)),
            (gunmetal, steel),
        )
        .emit(frame, true, target);
        SquarePlinth::new(
            (Vec3::new(gx - 0.006, 0.006, gz + 0.010), Vec3::new(gx + 0.006, 0.044, gz + 0.052)),
            (hazard_amber, hazard_amber),
        )
        .emit(frame, true, target);

        // Bulky gunmetal high-current transformer housing + bolted top cooling ribs
        SquarePlinth::new(
            (Vec3::new(gx - 0.032, 0.032, gz - 0.072), Vec3::new(gx + 0.032, 0.104, gz + 0.118)),
            (gunmetal, steel),
        )
        .emit(frame, true, target);
        SquarePlinth::new(
            (Vec3::new(gx - 0.035, 0.046, gz - 0.042), Vec3::new(gx + 0.035, 0.064, gz + 0.092)),
            (charcoal, hazard_amber),
        )
        .emit(frame, true, target);
        for rib in 0..4 {
            let rz = gz - 0.048 + (rib as f32) * 0.036;
            SquarePlinth::new(
                (Vec3::new(gx - 0.026, 0.102, rz), Vec3::new(gx + 0.026, 0.116, rz + 0.016)),
                (charcoal, steel),
            )
            .emit(frame, true, target);
        }

        // Underslung high-discharge capacitor cell + copper thermal bands + power conduit loop
        TaperedPrism::hexagonal(
            Vec3::new(gx, 0.008, gz + 0.048),
            Vec3::new(gx, 0.008, gz + 0.146),
            0.022,
            0.020,
            charcoal,
        )
        .emit(frame, true, target);
        for band_z in [gz + 0.068, gz + 0.122] {
            TaperedPrism::hexagonal(
                Vec3::new(gx, 0.008, band_z),
                Vec3::new(gx, 0.008, band_z + 0.014),
                0.024,
                0.024,
                copper,
            )
            .emit(frame, true, target);
        }
        AxialLimb::new(
            Vec3::new(gx + 0.026, 0.008, gz + 0.060),
            Vec3::new(gx + 0.030, 0.062, gz - 0.048),
            0.008,
            0.008,
            hazard_amber,
        )
        .emit(frame, true, target);

        // Forward ceramic plasma heat-shield collar + armored blast shroud
        TaperedPrism::hexagonal(
            Vec3::new(gx, 0.068, gz + 0.118),
            Vec3::new(gx, 0.068, gz + 0.168),
            0.032,
            0.026,
            ceramic,
        )
        .emit(frame, true, target);
        TaperedPrism::hexagonal(
            Vec3::new(gx, 0.068, gz + 0.168),
            Vec3::new(gx, 0.068, gz + 0.194),
            0.026,
            0.022,
            gunmetal,
        )
        .emit(frame, true, target);

        // Twin angled copper-alloy electrode pincer jaws converging on the arc focal point
        for side in [-1.0_f32, 1.0_f32] {
            AxialLimb::new(
                Vec3::new(gx + side * 0.022, 0.068, gz + 0.186),
                Vec3::new(gx + side * 0.008, Self::TIP_Y_OFFSET, gz + Self::TIP_Z_OFFSET - 0.008),
                0.009,
                0.005,
                copper,
            )
            .emit(frame, true, target);
        }
        // Top protective spark visor above the jaws
        SquarePlinth::new(
            (Vec3::new(gx - 0.024, 0.092, gz + 0.168), Vec3::new(gx + 0.024, 0.102, gz + 0.228)),
            (hazard_amber, charcoal),
        )
        .emit(frame, true, target);

        self.emit_arc_bead(gx, gz, frame, target);
    }
}
