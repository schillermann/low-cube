use glam::Vec3;
use world::MeshTarget;
use super::super::super::limb::{AxialLimb, FacetedSolid, LimbFrame, TaperedPrism};
use super::super::plinth::SquarePlinth;
use super::super::temper::ToolCondition;
use super::ToolSculpt;

/// Weathered flat-shaded color palette for the Variant-D ("ROTARY-04") bullpup chassis (`4` fields).
#[derive(Clone, Copy)]
struct RotaryPalette {
    slate: (Vec3, Vec3),
    alloy: (Vec3, Vec3),
    brass: (Vec3, Vec3),
    accents: (Vec3, Vec3),
}

impl RotaryPalette {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(slate: (Vec3, Vec3), alloy: (Vec3, Vec3), brass: (Vec3, Vec3), accents: (Vec3, Vec3)) -> Self {
        Self { slate, alloy, brass, accents }
    }

    /// Secondary constructor tinting titanium and brass tones according to the tool's surface finish.
    fn weathered(condition: ToolCondition) -> Self {
        Self::new(
            (Vec3::new(0.16, 0.20, 0.27), Vec3::new(0.24, 0.29, 0.37)),
            (
                condition.weather_metal(Vec3::new(0.68, 0.74, 0.82)),
                condition.weather_metal(Vec3::new(0.84, 0.89, 0.95)),
            ),
            (
                condition.weather_metal(Vec3::new(0.64, 0.50, 0.20)),
                condition.weather_metal(Vec3::new(0.82, 0.67, 0.28)),
            ),
            (Vec3::new(0.96, 0.66, 0.12), Vec3::new(0.24, 0.88, 0.98)),
        )
    }
}

/// Variant-D ("ROTARY-04") bullpup EVA Multi-Tool chassis sculpted from flat-shaded faceted primitives (`1` field).
#[derive(Clone, Copy)]
pub(super) struct RotaryChassis {
    condition: ToolCondition,
}

impl RotaryChassis {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(condition: ToolCondition) -> Self {
        Self { condition }
    }

    /// Front Z coordinate of the hexagonal brass bayonet collar relative to palm grip `gz`.
    pub(super) const BAYONET_Z_OFFSET: f32 = 0.146;

    /// Top holo-deck Z offset relative to palm grip `gz` (`0.054 + 0.036 = 0.090`).
    pub(super) const HOLO_DECK_Z_OFFSET: f32 = 0.036;

    /// Local `(dx, y, dz)` tip coordinates of the four titanium emitter prongs framing the holo lens.
    pub(super) const HOLO_PRONG_TIP: (f32, f32, f32) = (0.019, 0.118, 0.020);

    fn emit_rear_battery(self, gx: f32, gz: f32, pal: RotaryPalette, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let amber_cap = Vec3::new(0.99, 0.78, 0.22);
        SquarePlinth::new(
            (Vec3::new(gx - 0.022, -0.036, gz - 0.114), Vec3::new(gx + 0.022, 0.094, gz - 0.068)),
            (pal.accents.0, amber_cap),
        )
        .emit(frame, true, target);
        SquarePlinth::new(
            (Vec3::new(gx - 0.016, -0.028, gz - 0.122), Vec3::new(gx + 0.016, 0.086, gz - 0.114)),
            (amber_cap, amber_cap),
        )
        .emit(frame, true, target);
        SquarePlinth::new(
            (Vec3::new(gx - 0.018, -0.044, gz - 0.110), Vec3::new(gx + 0.018, -0.036, gz - 0.072)),
            (pal.slate.0, pal.slate.0),
        )
        .emit(frame, true, target);
        SquarePlinth::new(
            (Vec3::new(gx - 0.018, 0.094, gz - 0.110), Vec3::new(gx + 0.018, 0.100, gz - 0.072)),
            (pal.slate.0, pal.slate.0),
        )
        .emit(frame, true, target);
    }

    fn emit_grip_and_guard(self, gx: f32, gz: f32, pal: RotaryPalette, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        TaperedPrism::new(
            6,
            Vec3::new(gx, -0.106, gz - 0.026),
            Vec3::new(gx, -0.090, gz - 0.022),
            0.018,
            0.025,
            0.016,
            0.023,
            pal.brass.1,
        )
        .emit(frame, true, target);
        TaperedPrism::new(
            6,
            Vec3::new(gx, -0.090, gz - 0.022),
            Vec3::new(gx, 0.034, gz + 0.008),
            0.014,
            0.021,
            0.016,
            0.022,
            pal.slate.0,
        )
        .emit(frame, true, target);
        AxialLimb::new(
            Vec3::new(gx, -0.096, gz - 0.012),
            Vec3::new(gx, -0.082, gz + 0.030),
            0.0060,
            0.0056,
            pal.brass.0,
        )
        .emit(frame, true, target);
        AxialLimb::new(
            Vec3::new(gx, -0.082, gz + 0.030),
            Vec3::new(gx, 0.032, gz + 0.068),
            0.0056,
            0.0056,
            pal.brass.1,
        )
        .emit(frame, true, target);
        AxialLimb::new(
            Vec3::new(gx, 0.030, gz + 0.034),
            Vec3::new(gx, 0.004, gz + 0.024),
            0.0042,
            0.0032,
            pal.accents.0,
        )
        .emit(frame, true, target);
    }

    fn emit_bullpup_body(self, gx: f32, gz: f32, pal: RotaryPalette, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        SquarePlinth::new(
            (Vec3::new(gx - 0.020, 0.028, gz - 0.068), Vec3::new(gx + 0.020, 0.056, gz + 0.132)),
            pal.slate,
        )
        .emit(frame, true, target);
        SquarePlinth::new(
            (Vec3::new(gx - 0.016, 0.018, gz + 0.058), Vec3::new(gx + 0.016, 0.030, gz + 0.136)),
            pal.brass,
        )
        .emit(frame, true, target);
        SquarePlinth::new(
            (Vec3::new(gx - 0.021, 0.054, gz - 0.068), Vec3::new(gx + 0.021, 0.092, gz + 0.132)),
            pal.alloy,
        )
        .emit(frame, true, target);
        SquarePlinth::new(
            (Vec3::new(gx - 0.015, 0.092, gz - 0.064), Vec3::new(gx + 0.015, 0.099, gz + 0.128)),
            pal.alloy,
        )
        .emit(frame, true, target);
        AxialLimb::new(
            Vec3::new(gx, 0.068, gz - 0.064),
            Vec3::new(gx, 0.068, gz - 0.044),
            0.028,
            0.028,
            pal.brass.1,
        )
        .emit(frame, true, target);
        AxialLimb::new(
            Vec3::new(gx, 0.066, gz + 0.122),
            Vec3::new(gx, 0.066, gz + Self::BAYONET_Z_OFFSET),
            0.029,
            0.027,
            pal.brass.1,
        )
        .emit(frame, true, target);
    }

    fn emit_holo_pad(self, gx: f32, gz: f32, pal: RotaryPalette, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let deck_z = gz + Self::HOLO_DECK_Z_OFFSET;
        let (tip_x, tip_y, tip_z) = Self::HOLO_PRONG_TIP;
        TaperedPrism::new(
            8,
            Vec3::new(gx, 0.098, deck_z),
            Vec3::new(gx, 0.106, deck_z),
            0.023,
            0.026,
            0.021,
            0.024,
            pal.slate.0,
        )
        .emit(frame, true, target);
        TaperedPrism::new(
            8,
            Vec3::new(gx, 0.106, deck_z),
            Vec3::new(gx, 0.113, deck_z),
            0.017,
            0.020,
            0.015,
            0.018,
            pal.accents.1,
        )
        .emit(frame, true, target);
        for (px, pz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            AxialLimb::new(
                Vec3::new(gx + px * 0.016, 0.105, deck_z + pz * 0.017),
                Vec3::new(gx + px * tip_x, tip_y, deck_z + pz * tip_z),
                0.0028,
                0.0018,
                pal.alloy.1,
            )
            .emit(frame, true, target);
        }
    }
}

impl ToolSculpt for RotaryChassis {
    fn sculpt(&self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let pal = RotaryPalette::weathered(self.condition);
        self.emit_rear_battery(gx, gz, pal, frame, target);
        self.emit_grip_and_guard(gx, gz, pal, frame, target);
        self.emit_bullpup_body(gx, gz, pal, frame, target);
        self.emit_holo_pad(gx, gz, pal, frame, target);
    }
}
