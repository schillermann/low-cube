mod hologram;

use glam::Vec3;
use world::MeshTarget;
use super::super::limb::{AxialLimb, FacetedSolid, LimbFrame, TaperedPrism};
use super::nozzle::ToolNozzle;
use super::plinth::SquarePlinth;
use super::temper::ToolCondition;
use super::HeldRelic;
pub use self::hologram::ToolHologram;

/// Sculpted 3D Space-Age EVA Multi-Tool gun, barrel attachments, and transceiver geometry (`3` fields).
#[derive(Clone, Copy)]
pub(crate) struct ToolSculpture {
    relic: HeldRelic,
    condition: ToolCondition,
    nozzle: ToolNozzle,
}

impl ToolSculpture {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(relic: HeldRelic, condition: ToolCondition, nozzle: ToolNozzle) -> Self {
        Self { relic, condition, nozzle }
    }

    fn emit_multi_tool_gun(self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let grip = Vec3::new(0.16, 0.20, 0.26);
        let receiver_dark = Vec3::new(0.22, 0.26, 0.34);
        let alloy_mid = self.condition.weather_metal(Vec3::new(0.62, 0.69, 0.78));
        let alloy_bright = self.condition.weather_metal(Vec3::new(0.84, 0.90, 0.96));
        let holo_cyan = Vec3::new(0.24, 0.88, 0.98);
        let amber_band = Vec3::new(0.96, 0.70, 0.18);

        // Ergonomic angled pistol grip, power-cell heel, trigger guard, and trigger
        TaperedPrism::new(6, Vec3::new(gx, -0.104, gz - 0.024), Vec3::new(gx, -0.090, gz - 0.020), 0.017, 0.024, 0.015, 0.022, receiver_dark)
            .emit(frame, true, target);
        TaperedPrism::new(6, Vec3::new(gx, -0.090, gz - 0.020), Vec3::new(gx, 0.036, gz + 0.008), 0.014, 0.021, 0.015, 0.022, grip)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, -0.014, gz + 0.008), Vec3::new(gx, -0.014, gz + 0.068), 0.0042, 0.0042, receiver_dark)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, -0.014, gz + 0.068), Vec3::new(gx, 0.034, gz + 0.072), 0.0042, 0.0042, receiver_dark)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, 0.030, gz + 0.036), Vec3::new(gx, 0.004, gz + 0.028), 0.0038, 0.0030, amber_band)
            .emit(frame, true, target);

        // Main horizontal gun receiver, weathered titanium upper shroud, rear cell cap, and flank conduits
        SquarePlinth::new((Vec3::new(gx - 0.021, 0.032, gz - 0.056), Vec3::new(gx + 0.021, 0.066, gz + 0.140)), (receiver_dark, alloy_mid))
            .emit(frame, true, target);
        SquarePlinth::new((Vec3::new(gx - 0.018, 0.066, gz - 0.066), Vec3::new(gx + 0.018, 0.096, gz + 0.132)), (alloy_mid, alloy_bright))
            .emit(frame, true, target);
        SquarePlinth::new((Vec3::new(gx - 0.015, 0.050, gz - 0.076), Vec3::new(gx + 0.015, 0.088, gz - 0.066)), (amber_band, amber_band))
            .emit(frame, true, target);
        for flank in [-1.0_f32, 1.0_f32] {
            let fx = gx + flank * 0.020;
            SquarePlinth::new((Vec3::new(fx - 0.002, 0.056, gz - 0.032), Vec3::new(fx + 0.002, 0.064, gz + 0.112)), (holo_cyan, holo_cyan))
                .emit(frame, true, target);
        }

        // Forward emitter barrel, focus rails, and mounted attachment muzzle
        let muzzle_glow = self.nozzle.muzzle_glow();
        AxialLimb::new(Vec3::new(gx, 0.066, gz + 0.132), Vec3::new(gx, 0.066, gz + 0.224), 0.015, 0.012, alloy_bright)
            .emit(frame, true, target);
        SquarePlinth::new((Vec3::new(gx - 0.007, 0.082, gz + 0.132), Vec3::new(gx + 0.007, 0.092, gz + 0.214)), (receiver_dark, alloy_bright))
            .emit(frame, true, target);
        SquarePlinth::new((Vec3::new(gx - 0.009, 0.040, gz + 0.132), Vec3::new(gx + 0.009, 0.052, gz + 0.198)), (receiver_dark, alloy_mid))
            .emit(frame, true, target);
        self.emit_muzzle_attachment(gx, 0.066, gz + 0.220, muzzle_glow, alloy_bright, receiver_dark, frame, target);

        // Top holo-projector emitter deck (base cradle, cyan lens pad, and 4 upward emitter prongs)
        let deck_z = gz + 0.036;
        SquarePlinth::new((Vec3::new(gx - 0.020, 0.096, deck_z - 0.034), Vec3::new(gx + 0.020, 0.105, deck_z + 0.034)), (receiver_dark, alloy_mid))
            .emit(frame, true, target);
        TaperedPrism::new(8, Vec3::new(gx, 0.105, deck_z), Vec3::new(gx, 0.110, deck_z), 0.018, 0.018, 0.015, 0.015, holo_cyan)
            .emit(frame, true, target);
        for (px, pz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            AxialLimb::new(
                Vec3::new(gx + px * 0.016, 0.104, deck_z + pz * 0.016),
                Vec3::new(gx + px * 0.020, 0.120, deck_z + pz * 0.020),
                0.0032,
                0.0020,
                alloy_bright,
            )
            .emit(frame, true, target);
        }
    }

    fn emit_suit_radio(gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let chassis = Vec3::new(0.20, 0.25, 0.32);
        let bezel = Vec3::new(0.56, 0.64, 0.74);
        let screen = Vec3::new(0.22, 0.88, 0.62);
        let whip = Vec3::new(0.84, 0.88, 0.94);

        TaperedPrism::new(4, Vec3::new(gx, -0.045, gz), Vec3::new(gx, 0.115, gz), 0.028, 0.018, 0.028, 0.018, chassis)
            .emit(frame, true, target);
        TaperedPrism::new(4, Vec3::new(gx, 0.038, gz + 0.014), Vec3::new(gx, 0.092, gz + 0.014), 0.020, 0.006, 0.020, 0.006, screen)
            .emit(frame, true, target);
        TaperedPrism::hexagonal(Vec3::new(gx + 0.012, 0.114, gz), Vec3::new(gx + 0.012, 0.132, gz), 0.008, 0.007, bezel)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx - 0.014, 0.114, gz), Vec3::new(gx - 0.016, 0.258, gz - 0.006), 0.0045, 0.0022, whip)
            .emit(frame, true, target);
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_muzzle_attachment(
        self,
        gx: f32,
        gy: f32,
        gz: f32,
        glow: Vec3,
        alloy: Vec3,
        dark: Vec3,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        match self.nozzle {
            ToolNozzle::RegolithNozzle => {
                AxialLimb::new(Vec3::new(gx, gy, gz), Vec3::new(gx, gy, gz + 0.016), 0.016, 0.013, glow)
                    .emit(frame, true, target);
            }
            ToolNozzle::CarbideBore => {
                AxialLimb::new(Vec3::new(gx, gy, gz - 0.006), Vec3::new(gx, gy, gz + 0.018), 0.020, 0.018, dark)
                    .emit(frame, true, target);
                AxialLimb::new(Vec3::new(gx, gy, gz + 0.018), Vec3::new(gx, gy, gz + 0.046), 0.016, 0.006, glow)
                    .emit(frame, true, target);
                for flank in [-1.0_f32, 1.0_f32] {
                    SquarePlinth::new(
                        (Vec3::new(gx + flank * 0.016 - 0.003, gy - 0.006, gz), Vec3::new(gx + flank * 0.016 + 0.003, gy + 0.006, gz + 0.032)),
                        (alloy, glow),
                    )
                    .emit(frame, true, target);
                }
            }
            ToolNozzle::PlasmaCutter => {
                AxialLimb::new(Vec3::new(gx, gy, gz - 0.008), Vec3::new(gx, gy, gz + 0.022), 0.022, 0.019, dark)
                    .emit(frame, true, target);
                AxialLimb::new(Vec3::new(gx, gy, gz + 0.022), Vec3::new(gx, gy, gz + 0.056), 0.011, 0.008, glow)
                    .emit(frame, true, target);
                for (dx, dy) in [(-0.018_f32, 0.0), (0.018, 0.0), (0.0, 0.018), (0.0, -0.018)] {
                    AxialLimb::new(
                        Vec3::new(gx + dx, gy + dy, gz),
                        Vec3::new(gx + dx * 0.65, gy + dy * 0.65, gz + 0.052),
                        0.0042,
                        0.0028,
                        alloy,
                    )
                    .emit(frame, true, target);
                }
            }
        }
    }

    /// Exact world-space emitter tip of a gripped Multi-Tool (`RigWrench`) matching `emit_multi_tool_gun`.
    pub(crate) fn muzzle_tip(side: f32, nozzle: ToolNozzle, frame: &LimbFrame) -> Vec3 {
        let (gx, gz) = (-side * 0.025, 0.054);
        frame.point(gx, 0.066, gz + 0.220 + nozzle.tip_reach())
    }

    pub(super) fn emit_in_palm(self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let dark = Vec3::new(0.22, 0.26, 0.34);
        let alloy = self.condition.weather_metal(Vec3::new(0.76, 0.82, 0.90));
        match self.relic {
            HeldRelic::RigWrench => self.emit_multi_tool_gun(gx, gz, frame, target),
            HeldRelic::SuitRadio => Self::emit_suit_radio(gx, gz, frame, target),
            HeldRelic::CarbideBore => {
                Self::new(self.relic, self.condition, ToolNozzle::CarbideBore)
                    .emit_muzzle_attachment(gx, 0.056, gz + 0.04, ToolNozzle::CarbideBore.muzzle_glow(), alloy, dark, frame, target);
            }
            HeldRelic::PlasmaCutter => {
                Self::new(self.relic, self.condition, ToolNozzle::PlasmaCutter)
                    .emit_muzzle_attachment(gx, 0.056, gz + 0.04, ToolNozzle::PlasmaCutter.muzzle_glow(), alloy, dark, frame, target);
            }
            _ => {}
        }
    }
}
