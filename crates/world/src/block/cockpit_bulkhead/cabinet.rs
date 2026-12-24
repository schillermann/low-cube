use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::super::cell::GridCell;
use super::super::mold::MoldArchetype;
use super::super::wedge::WedgeHeading;
use super::{ArmorBulkhead, BulkheadFixture, BulkheadFrame};

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
const GUNMETAL: Vec3 = Vec3::new(0.19, 0.21, 0.25);
const RECESS_DARK: Vec3 = Vec3::new(0.06, 0.07, 0.09);
const RAIL_STEEL: Vec3 = Vec3::new(0.58, 0.63, 0.69);
const MCRN_ORANGE: Vec3 = Vec3::new(0.84, 0.28, 0.11);
const CYAN_GLOW: Vec3 = Vec3::new(0.22, 0.88, 1.00);
const EMERALD_GLOW: Vec3 = Vec3::new(0.24, 0.94, 0.60);
const AMBER_GLOW: Vec3 = Vec3::new(0.96, 0.64, 0.18);

const HALF_W: f32 = 0.43;
const TOP_H: f32 = 1.98;
const FRAME_W: f32 = 0.065;

/// `BulkheadFixture` decorator emitting the outer beveled armor housing of the `0.86 m × 1.98 m` cabinet (`2` fields).
struct CabinetChassis<P> {
    origin: P,
    depth: (f32, f32),
}

impl<P> CabinetChassis<P> {
    const fn new(origin: P, y_front: f32, y_back: f32) -> Self {
        Self { origin, depth: (y_front, y_back) }
    }
}

impl<P: BulkheadFixture> BulkheadFixture for CabinetChassis<P> {
    fn emit(&self, wall: &BulkheadFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(wall, target);
        let (yf, yb) = self.depth;
        // Main enclosed backplate inside the cabinet surround
        wall.emit_prism([-HALF_W, yf + 0.045, 0.00], [HALF_W, yb, TOP_H], CHARCOAL, target);
        // Perimeter beveled gunmetal frame around the closed door recess
        wall.emit_prism([-HALF_W, yf, 0.00], [HALF_W, yf + 0.055, FRAME_W], GUNMETAL, target);
        wall.emit_prism([-HALF_W, yf, TOP_H - FRAME_W], [HALF_W, yf + 0.055, TOP_H], GUNMETAL, target);
        wall.emit_prism([-HALF_W, yf, FRAME_W], [-HALF_W + FRAME_W, yf + 0.055, TOP_H - FRAME_W], GUNMETAL, target);
        wall.emit_prism([HALF_W - FRAME_W, yf, FRAME_W], [HALF_W, yf + 0.055, TOP_H - FRAME_W], GUNMETAL, target);
        // MCRN safety-orange perimeter trim strips inset along the collar
        let tx = HALF_W - 0.026;
        wall.emit_prism([-tx, yf - 0.006, 0.020], [tx, yf + 0.012, 0.044], MCRN_ORANGE, target);
        wall.emit_prism([-tx, yf - 0.006, TOP_H - 0.044], [tx, yf + 0.012, TOP_H - 0.020], MCRN_ORANGE, target);
        wall.emit_prism([-tx, yf - 0.006, 0.044], [-tx + 0.022, yf + 0.012, TOP_H - 0.044], MCRN_ORANGE, target);
        wall.emit_prism([tx - 0.022, yf - 0.006, 0.044], [tx, yf + 0.012, TOP_H - 0.044], MCRN_ORANGE, target);
    }
}

/// `BulkheadFixture` decorator adding closed twin upper locker doors, lower stowage drawer, and steel handles (`2` fields).
struct CabinetDoors<P> {
    origin: P,
    y_front: f32,
}

impl<P> CabinetDoors<P> {
    const fn new(origin: P, y_front: f32) -> Self {
        Self { origin, y_front }
    }
}

impl<P: BulkheadFixture> BulkheadFixture for CabinetDoors<P> {
    fn emit(&self, wall: &BulkheadFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(wall, target);
        let yd = self.y_front + 0.016;
        let inner = HALF_W - FRAME_W - 0.014;
        // Dark recessed door shadow well
        wall.emit_prism([-inner - 0.01, yd + 0.018, FRAME_W], [inner + 0.01, yd + 0.036, TOP_H - FRAME_W], RECESS_DARK, target);
        // Upper twin vertical locker leaves
        wall.emit_prism([-inner, yd, 0.59], [-0.010, yd + 0.024, TOP_H - FRAME_W - 0.08], GUNMETAL, target);
        wall.emit_prism([0.010, yd, 0.59], [inner, yd + 0.024, TOP_H - FRAME_W - 0.08], GUNMETAL, target);
        // Horizontal armor stiffening ribs across upper leaves
        for z in [0.92_f32, 1.50] {
            wall.emit_prism([-inner + 0.02, yd - 0.008, z], [-0.025, yd + 0.004, z + 0.032], CHARCOAL, target);
            wall.emit_prism([0.025, yd - 0.008, z], [inner - 0.02, yd + 0.004, z + 0.032], CHARCOAL, target);
        }
        // Recessed brushed-steel dual pull handles and latch clasps
        wall.emit_prism([-0.056, yd - 0.022, 1.06], [-0.030, yd + 0.004, 1.32], RAIL_STEEL, target);
        wall.emit_prism([0.030, yd - 0.022, 1.06], [0.056, yd + 0.004, 1.32], RAIL_STEEL, target);
        // Lower compact stowage drawer & handle
        wall.emit_prism([-inner, yd, FRAME_W + 0.014], [inner, yd + 0.024, 0.55], GUNMETAL, target);
        wall.emit_prism([-0.14, yd - 0.020, 0.45], [0.14, yd + 0.004, 0.49], RAIL_STEEL, target);
        wall.emit_prism([-inner + 0.03, yd - 0.006, 0.14], [inner - 0.03, yd + 0.004, 0.17], MCRN_ORANGE, target);
    }
}

/// `BulkheadFixture` decorator adding the glowing top stowage strip and 4-slot status LED panel (`2` fields).
struct CabinetTelemetry<P> {
    origin: P,
    y_front: f32,
}

impl<P> CabinetTelemetry<P> {
    const fn new(origin: P, y_front: f32) -> Self {
        Self { origin, y_front }
    }
}

impl<P: BulkheadFixture> BulkheadFixture for CabinetTelemetry<P> {
    fn emit(&self, wall: &BulkheadFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(wall, target);
        let yf = self.y_front;
        // Subtle glowing cyan top header bar inside the upper door reveal
        wall.emit_inward_glow(-0.24, 0.24, yf + 0.020, TOP_H - FRAME_W - 0.055, TOP_H - FRAME_W - 0.022, CYAN_GLOW, 0.92, target);
        // Right-jamb vertical 4-slot stowage status bezel
        let px0 = HALF_W - 0.058;
        let px1 = HALF_W - 0.008;
        wall.emit_prism([px0, yf - 0.014, 1.02], [px1, yf + 0.010, 1.44], RECESS_DARK, target);
        let leds = [
            (1.34_f32, CYAN_GLOW),
            (1.25_f32, EMERALD_GLOW),
            (1.16_f32, EMERALD_GLOW),
            (1.07_f32, AMBER_GLOW),
        ];
        for (z, col) in leds {
            wall.emit_inward_glow(px0 + 0.010, px1 - 0.010, yf - 0.014, z, z + 0.048, col, 0.96, target);
        }
    }
}

/// Closed Expanse MCRN `0.86 m × 1.98 m` recessed wall stowage cabinet mesh (`2` private fields).
pub struct CabinCabinetMesh {
    heading: WedgeHeading,
    archetype: MoldArchetype,
}

impl CabinCabinetMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading, archetype: MoldArchetype) -> Self {
        Self { heading, archetype }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let wall = BulkheadFrame::mounted(cell, floor_elev, self.heading, frame);
        // Upper multi-layer proxy cells (`FinPlate`) emit only the airtight exterior hull backing plate
        if self.archetype == MoldArchetype::FinPlate {
            ArmorBulkhead::new().emit(&wall, target);
            return;
        }
        let (y_front, y_back) = if self.archetype == MoldArchetype::HullPlate {
            (-0.075, 0.122)
        } else {
            (-0.180, 0.240)
        };
        let chassis = CabinetChassis::new(ArmorBulkhead::new(), y_front, y_back);
        let doors = CabinetDoors::new(chassis, y_front);
        CabinetTelemetry::new(doors, y_front).emit(&wall, target);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::block::{GridCell, MoldArchetype, WedgeHeading};
    use crate::frame::SurfaceFrame;
    use crate::{MeshTarget, Quad};
    use super::CabinCabinetMesh;

    struct BoundsProbe {
        quads: usize,
        glowing: usize,
        min_z: f32,
        max_z: f32,
        min_x: f32,
        max_x: f32,
    }

    impl BoundsProbe {
        fn empty() -> Self {
            Self { quads: 0, glowing: 0, min_z: f32::MAX, max_z: f32::MIN, min_x: f32::MAX, max_x: f32::MIN }
        }
    }

    impl MeshTarget for BoundsProbe {
        fn push_quad(&mut self, quad: Quad) {
            self.quads += 1;
            if quad.radiate(|g| g) > 0.1 {
                self.glowing += 1;
            }
            quad.transfer(|a, b, c, d, _, _| {
                for p in [a, b, c, d] {
                    self.min_z = self.min_z.min(p.y);
                    self.max_z = self.max_z.max(p.y);
                    self.min_x = self.min_x.min(p.x);
                    self.max_x = self.max_x.max(p.x);
                }
            });
        }
    }

    #[test]
    fn hull_plate_cabinet_emits_two_meter_closed_locker_with_status_leds() {
        let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
        let mut probe = BoundsProbe::empty();
        CabinCabinetMesh::new(WedgeHeading::North, MoldArchetype::HullPlate)
            .emit(GridCell::new(0, 0), 0.0, &frame, &mut probe);
        assert!(probe.quads >= 60, "Cabinet must emit beveled doors, trim, and handles, got {}", probe.quads);
        assert_eq!(probe.glowing, 5, "Cabinet must emit 1 cyan header strip + 4 stowage LEDs");
        assert!(probe.max_z - probe.min_z >= 1.95, "Cabinet height must span ~2.0 m, got {:.2}", probe.max_z - probe.min_z);
        assert!(probe.max_x - probe.min_x >= 0.84, "Cabinet width must span ~0.86 m, got {:.2}", probe.max_x - probe.min_x);
    }

    #[test]
    fn fin_plate_proxy_emits_only_airtight_bulkhead_backing() {
        let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
        let mut probe = BoundsProbe::empty();
        CabinCabinetMesh::new(WedgeHeading::North, MoldArchetype::FinPlate)
            .emit(GridCell::new(0, 0), 0.0, &frame, &mut probe);
        assert_eq!(probe.quads, 6, "Upper FinPlate proxy slice must emit strictly the 6-quad ArmorBulkhead");
        assert_eq!(probe.glowing, 0);
    }
}
