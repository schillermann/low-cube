use glam::Vec3;
use world::MeshTarget;
use super::super::super::limb::{AxialLimb, FacetedSolid, LimbFrame};
use super::super::nozzle::ToolNozzle;
use super::super::plinth::SquarePlinth;
use super::super::temper::ToolCondition;
use super::rotary_chassis::RotaryChassis;
use super::ToolSculpt;

/// Flat-shaded metal and glow palette for a snap-on bayonet nozzle module (`4` fields).
#[derive(Clone, Copy)]
struct NozzlePalette {
    slate: (Vec3, Vec3),
    alloy: Vec3,
    brass: Vec3,
    glow: Vec3,
}

impl NozzlePalette {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(slate: (Vec3, Vec3), alloy: Vec3, brass: Vec3, glow: Vec3) -> Self {
        Self { slate, alloy, brass, glow }
    }

    /// Secondary constructor matching the mounted nozzle's emissive color and finish wear.
    fn weathered(nozzle: ToolNozzle, condition: ToolCondition) -> Self {
        Self::new(
            (Vec3::new(0.18, 0.22, 0.29), Vec3::new(0.26, 0.31, 0.40)),
            condition.weather_metal(Vec3::new(0.76, 0.82, 0.90)),
            condition.weather_metal(Vec3::new(0.82, 0.67, 0.28)),
            nozzle.muzzle_glow(),
        )
    }
}

/// Snap-on hexagonal bayonet attachment sculpted for the Variant-D ("ROTARY-04") Multi-Tool (`2` fields).
#[derive(Clone, Copy)]
pub(super) struct NozzleModule {
    nozzle: ToolNozzle,
    condition: ToolCondition,
}

impl NozzleModule {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(nozzle: ToolNozzle, condition: ToolCondition) -> Self {
        Self { nozzle, condition }
    }

    /// Emits the mounted or satchel-held snap-on nozzle module starting at `(gx, gy, gz)`.
    pub(super) fn emit(self, gx: f32, gy: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let pal = NozzlePalette::weathered(self.nozzle, self.condition);
        match self.nozzle {
            ToolNozzle::RegolithNozzle => self.emit_regolith(gx, gy, gz, pal, frame, target),
            ToolNozzle::CarbideBore => self.emit_carbide_bore(gx, gy, gz, pal, frame, target),
            ToolNozzle::PlasmaCutter => self.emit_plasma_cutter(gx, gy, gz, pal, frame, target),
            ToolNozzle::PigmentNozzle => self.emit_pigment_nozzle(gx, gy, gz, pal, frame, target),
        }
    }

    fn emit_regolith(self, gx: f32, gy: f32, gz: f32, pal: NozzlePalette, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        AxialLimb::new(Vec3::new(gx, gy, gz), Vec3::new(gx, gy, gz + 0.012), 0.024, 0.023, pal.glow)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, gy, gz + 0.010), Vec3::new(gx, gy, gz + 0.072), 0.023, 0.021, pal.slate.0)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, gy, gz + 0.070), Vec3::new(gx, gy, gz + 0.082), 0.017, 0.015, pal.glow)
            .emit(frame, true, target);
        for (dx, dy) in [(0.0_f32, 0.021), (-0.019, -0.011), (0.019, -0.011)] {
            SquarePlinth::new(
                (Vec3::new(gx + dx - 0.004, gy + dy - 0.004, gz + 0.056), Vec3::new(gx + dx + 0.004, gy + dy + 0.004, gz + 0.078)),
                (pal.alloy, pal.alloy),
            )
            .emit(frame, true, target);
        }
    }

    fn emit_carbide_bore(self, gx: f32, gy: f32, gz: f32, pal: NozzlePalette, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        AxialLimb::new(Vec3::new(gx, gy, gz), Vec3::new(gx, gy, gz + 0.018), 0.025, 0.024, pal.brass)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, gy, gz + 0.018), Vec3::new(gx, gy, gz + 0.070), 0.025, 0.021, pal.slate.0)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, gy, gz + 0.068), Vec3::new(gx, gy, gz + 0.084), 0.017, 0.019, pal.slate.1)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, gy, gz + 0.082), Vec3::new(gx, gy, gz + 0.122), 0.018, 0.0025, pal.glow)
            .emit(frame, true, target);
        for flank in [-1.0_f32, 1.0_f32] {
            let fx = gx + flank * 0.024;
            SquarePlinth::new(
                (Vec3::new(fx - 0.004, gy - 0.007, gz + 0.020), Vec3::new(fx + 0.004, gy + 0.007, gz + 0.072)),
                (pal.alloy, pal.alloy),
            )
            .emit(frame, true, target);
            SquarePlinth::new(
                (Vec3::new(fx - 0.005, gy - 0.0025, gz + 0.028), Vec3::new(fx + 0.005, gy + 0.0025, gz + 0.064)),
                (pal.glow, pal.glow),
            )
            .emit(frame, true, target);
        }
        for vert in [-1.0_f32, 1.0_f32] {
            let fy = gy + vert * 0.024;
            SquarePlinth::new(
                (Vec3::new(gx - 0.005, fy - 0.006, gz + 0.026), Vec3::new(gx + 0.005, fy + 0.006, gz + 0.078)),
                (pal.alloy, pal.slate.1),
            )
            .emit(frame, true, target);
        }
    }

    fn emit_plasma_cutter(self, gx: f32, gy: f32, gz: f32, pal: NozzlePalette, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        AxialLimb::new(Vec3::new(gx, gy, gz), Vec3::new(gx, gy, gz + 0.032), 0.025, 0.023, pal.slate.0)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, gy, gz + 0.032), Vec3::new(gx, gy, gz + 0.072), 0.021, 0.018, pal.slate.1)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, gy, gz + 0.066), Vec3::new(gx, gy, gz + 0.078), 0.013, 0.011, pal.glow)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, gy, gz + 0.076), Vec3::new(gx, gy, gz + 0.136), 0.0055, 0.0040, pal.glow)
            .emit(frame, true, target);
        for (dx, dy) in [(0.0_f32, 0.020), (0.0, -0.020), (-0.020, 0.0), (0.020, 0.0)] {
            SquarePlinth::new(
                (Vec3::new(gx + dx - 0.004, gy + dy - 0.004, gz + 0.038), Vec3::new(gx + dx + 0.004, gy + dy + 0.004, gz + 0.072)),
                (pal.slate.0, pal.alloy),
            )
            .emit(frame, true, target);
            AxialLimb::new(
                Vec3::new(gx + dx, gy + dy, gz + 0.068),
                Vec3::new(gx + dx * 1.18, gy + dy * 1.18, gz + 0.096),
                0.0048,
                0.0038,
                pal.alloy,
            )
            .emit(frame, true, target);
            AxialLimb::new(
                Vec3::new(gx + dx * 1.18, gy + dy * 1.18, gz + 0.096),
                Vec3::new(gx + dx * 0.56, gy + dy * 0.56, gz + 0.128),
                0.0038,
                0.0022,
                pal.alloy,
            )
            .emit(frame, true, target);
        }
    }

    fn emit_pigment_nozzle(self, gx: f32, gy: f32, gz: f32, pal: NozzlePalette, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let charcoal = Vec3::new(0.08, 0.09, 0.11);
        AxialLimb::new(Vec3::new(gx, gy, gz), Vec3::new(gx, gy, gz + 0.020), 0.025, 0.023, pal.alloy)
            .emit(frame, true, target);
        AxialLimb::new(Vec3::new(gx, gy, gz + 0.020), Vec3::new(gx, gy, gz + 0.082), 0.019, 0.014, pal.slate.0)
            .emit(frame, true, target);
        // Twin matte-black pigment canisters flanking the spray barrel
        for flank in [-1.0_f32, 1.0_f32] {
            AxialLimb::new(
                Vec3::new(gx + flank * 0.022, gy - 0.006, gz + 0.018),
                Vec3::new(gx + flank * 0.022, gy - 0.006, gz + 0.072),
                0.010,
                0.010,
                charcoal,
            )
            .emit(frame, true, target);
        }
        // Wide flat electrostatic fan-spray nozzle tip + crisp indicator collar
        AxialLimb::new(Vec3::new(gx, gy, gz + 0.080), Vec3::new(gx, gy, gz + 0.092), 0.015, 0.013, pal.glow)
            .emit(frame, true, target);
        SquarePlinth::new(
            (Vec3::new(gx - 0.024, gy - 0.006, gz + 0.090), Vec3::new(gx + 0.024, gy + 0.006, gz + 0.114)),
            (pal.alloy, pal.slate.1),
        )
        .emit(frame, true, target);
    }
}

/// `ToolSculpt` decorator snapping a rotating `NozzleModule` onto the front bayonet collar of a chassis (`3` fields).
#[derive(Clone, Copy)]
pub(super) struct NozzleBayonet<T> {
    origin: T,
    module: NozzleModule,
    spin: f32,
}

impl<T> NozzleBayonet<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: T, module: NozzleModule, spin: f32) -> Self {
        Self { origin, module, spin }
    }
}

impl<T: ToolSculpt> ToolSculpt for NozzleBayonet<T> {
    fn sculpt(&self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.sculpt(gx, gz, frame, target);
        let bayonet = frame
            .shifted(gx, 0.066, gz + RotaryChassis::BAYONET_Z_OFFSET)
            .rolled(self.spin);
        self.module.emit(0.0, 0.0, 0.0, &bayonet, target);
    }
}
