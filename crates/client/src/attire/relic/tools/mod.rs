mod hologram;
mod nozzle_module;
mod placard;
mod rotary_chassis;
mod weld_torch;

use glam::Vec3;
use world::MeshTarget;
use self::nozzle_module::{NozzleBayonet, NozzleModule};
use self::rotary_chassis::RotaryChassis;
use self::weld_torch::WeldTorchChassis;
use super::super::limb::{AxialLimb, FacetedSolid, LimbFrame, TaperedPrism};
use super::nozzle::ToolNozzle;
use super::temper::ToolCondition;
use super::HeldRelic;
pub use self::hologram::ToolHologram;

/// Narrow polymorphic contract for handheld Space-Age tool chassis composed via decorators.
pub(super) trait ToolSculpt {
    fn sculpt(&self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget);
}

/// Sculpted 3D Space-Age EVA Multi-Tool ("ROTARY-04"), snap-on nozzle modules, and transceiver geometry (`4` fields).
#[derive(Clone, Copy)]
pub(crate) struct ToolSculpture {
    relic: HeldRelic,
    condition: ToolCondition,
    nozzle: ToolNozzle,
    spin: f32,
}

/// Pressurized cylindrical spacecraft pigment canister sculpture implementing `ToolSculpt` (`1` field).
#[derive(Clone, Copy)]
struct PigmentCanister {
    coat: world::SurfaceCoat,
}

impl PigmentCanister {
    const fn new(coat: world::SurfaceCoat) -> Self {
        Self { coat }
    }
}

impl ToolSculpt for PigmentCanister {
    fn sculpt(&self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let steel = Vec3::new(0.62, 0.67, 0.74);
        let dark = Vec3::new(0.20, 0.24, 0.29);
        let swatch = self.coat.swatch_rgb();
        TaperedPrism::hexagonal(Vec3::new(gx, -0.055, gz), Vec3::new(gx, -0.032, gz), 0.028, 0.028, dark)
            .emit(frame, true, target);
        TaperedPrism::hexagonal(Vec3::new(gx, -0.032, gz), Vec3::new(gx, 0.058, gz), 0.029, 0.029, swatch)
            .emit(frame, true, target);
        TaperedPrism::hexagonal(Vec3::new(gx, 0.058, gz), Vec3::new(gx, 0.088, gz), 0.028, 0.017, steel)
            .emit(frame, true, target);
        TaperedPrism::hexagonal(Vec3::new(gx, 0.088, gz), Vec3::new(gx, 0.112, gz), 0.013, 0.011, dark)
            .emit(frame, true, target);
        TaperedPrism::hexagonal(Vec3::new(gx, 0.112, gz), Vec3::new(gx, 0.126, gz), 0.008, 0.008, swatch)
            .emit(frame, true, target);
    }
}

impl ToolSculpture {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn with_spin(
        relic: HeldRelic,
        condition: ToolCondition,
        nozzle: ToolNozzle,
        spin: f32,
    ) -> Self {
        Self { relic, condition, nozzle, spin }
    }

    fn emit_multi_tool_gun(self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        NozzleBayonet::new(
            RotaryChassis::new(self.condition),
            NozzleModule::new(self.nozzle, self.condition),
            self.spin,
        )
        .sculpt(gx, gz, frame, target);
    }

    fn emit_suit_radio(self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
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

    /// Exact world-space emitter tip of a gripped Multi-Tool (`RigWrench`) matching `NozzleBayonet<RotaryChassis>`.
    pub(crate) fn muzzle_tip(side: f32, nozzle: ToolNozzle, frame: &LimbFrame) -> Vec3 {
        let (gx, gz) = (-side * 0.025, 0.054);
        frame.point(gx, 0.066, gz + RotaryChassis::BAYONET_Z_OFFSET + nozzle.tip_reach())
    }

    /// Exact world-space twin-electrode arc focal point of the standalone Expanse `WeldTorch`.
    pub(crate) fn weld_tip(side: f32, frame: &LimbFrame) -> Vec3 {
        let (gx, gz) = (-side * 0.025, 0.054);
        frame.point(gx, WeldTorchChassis::TIP_Y_OFFSET, gz + WeldTorchChassis::TIP_Z_OFFSET)
    }

    pub(super) fn emit_in_palm(self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        if let Some(coat) = self.relic.pigment_coat() {
            PigmentCanister::new(coat).sculpt(gx, gz, frame, target);
            return;
        }
        match self.relic {
            HeldRelic::RigWrench => self.emit_multi_tool_gun(gx, gz, frame, target),
            HeldRelic::WeldTorch => WeldTorchChassis::new(self.condition, self.spin > 0.0).sculpt(gx, gz, frame, target),
            HeldRelic::SuitRadio => self.emit_suit_radio(gx, gz, frame, target),
            HeldRelic::CarbideBore => {
                NozzleModule::new(ToolNozzle::CarbideBore, self.condition).emit(gx, 0.056, gz + 0.01, frame, target);
            }
            HeldRelic::PlasmaCutter => {
                NozzleModule::new(ToolNozzle::PlasmaCutter, self.condition).emit(gx, 0.056, gz + 0.01, frame, target);
            }
            HeldRelic::PigmentNozzle => {
                NozzleModule::new(ToolNozzle::PigmentNozzle, self.condition).emit(gx, 0.056, gz + 0.01, frame, target);
            }
            _ => {}
        }
    }
}
