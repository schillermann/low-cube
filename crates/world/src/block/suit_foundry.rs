use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::timber_grain::BlockMedium;
use super::wedge::WedgeHeading;

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
const GUNMETAL: Vec3 = Vec3::new(0.20, 0.23, 0.28);
const TITANIUM: Vec3 = Vec3::new(0.62, 0.68, 0.75);
const MCRN_ORANGE: Vec3 = Vec3::new(0.86, 0.30, 0.12);
const CYAN_GLOW: Vec3 = Vec3::new(0.22, 0.90, 1.00);
const EMERALD_GLOW: Vec3 = Vec3::new(0.24, 0.96, 0.62);

/// Orthonormal local frame of an EVA `SuitFoundry` machine bench (`4` fields).
struct FoundryFrame {
    origin: Vec3,
    right: Vec3,
    forward: Vec3,
    up: Vec3,
}

impl FoundryFrame {
    const fn new(origin: Vec3, right: Vec3, forward: Vec3, up: Vec3) -> Self {
        Self { origin, right, forward, up }
    }

    fn mounted(cell: GridCell, floor_elev: f32, heading: WedgeHeading, frame: &SurfaceFrame) -> Self {
        let (uc, vc) = cell.center();
        let origin = frame.point_at(uc, vc, floor_elev);
        let up = frame.normal().normalize_or_zero();
        let forward = heading.forward_vector(frame).normalize_or_zero();
        let right = forward.cross(up).normalize_or_zero();
        Self::new(origin, right, forward, up)
    }

    fn point(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.origin + self.right * x + self.forward * y + self.up * z
    }

    fn emit_prism(&self, min: [f32; 3], max: [f32; 3], col: Vec3, target: &mut dyn MeshTarget) {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        let b0 = self.point(x0, y0, z0);
        let b1 = self.point(x1, y0, z0);
        let b2 = self.point(x1, y1, z0);
        let b3 = self.point(x0, y1, z0);
        let t0 = self.point(x0, y0, z1);
        let t1 = self.point(x1, y0, z1);
        let t2 = self.point(x1, y1, z1);
        let t3 = self.point(x0, y1, z1);
        target.push_quad(Quad::new(t0, t1, t2, t3, self.up, col));
        target.push_quad(Quad::new(b0, b3, b2, b1, -self.up, col));
        target.push_quad(Quad::new(b0, b1, t1, t0, -self.forward, col));
        target.push_quad(Quad::new(b2, b3, t3, t2, self.forward, col));
        target.push_quad(Quad::new(b1, b2, t2, t1, self.right, col));
        target.push_quad(Quad::new(b3, b0, t0, t3, -self.right, col));
    }

    fn emit_glow(&self, min: [f32; 3], max: [f32; 3], col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        let p0 = self.point(x0, y0, z0);
        let p1 = self.point(x1, y0, z0);
        let p2 = self.point(x1, y1, z1);
        let p3 = self.point(x0, y1, z1);
        target.push_quad(Quad::glowing(p0, p1, p2, p3, -self.forward, col, glow));
    }
}

/// Dedicated Space-Age EVA equipment fabrication bench (`SuitFoundry`) mesh (`1` field).
pub struct SuitFoundryMesh {
    heading: WedgeHeading,
}

impl SuitFoundryMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let _ = BlockMedium::SuitFoundry;
        let f = FoundryFrame::mounted(cell, floor_elev, self.heading, frame);
        // Heavy stepped charcoal base plinth & titanium workdeck (`0.50 m × 0.50 m`, `0.98 m` tall)
        f.emit_prism([-0.24, -0.23, 0.00], [0.24, 0.24, 0.08], CHARCOAL, target);
        f.emit_prism([-0.22, -0.20, 0.08], [0.22, 0.22, 0.44], GUNMETAL, target);
        f.emit_prism([-0.24, -0.22, 0.44], [0.24, 0.23, 0.50], TITANIUM, target);
        // MCRN safety-orange side accent bands
        f.emit_prism([-0.23, -0.18, 0.36], [-0.21, 0.18, 0.42], MCRN_ORANGE, target);
        f.emit_prism([0.21, -0.18, 0.36], [0.23, 0.18, 0.42], MCRN_ORANGE, target);
        // Rear twin upright fabrication gantry rails + overhead laser emitter arch
        f.emit_prism([-0.21, 0.11, 0.50], [-0.14, 0.22, 0.94], GUNMETAL, target);
        f.emit_prism([0.14, 0.11, 0.50], [0.21, 0.22, 0.94], GUNMETAL, target);
        f.emit_prism([-0.22, 0.04, 0.90], [0.22, 0.22, 0.98], CHARCOAL, target);
        f.emit_prism([-0.19, 0.03, 0.92], [0.19, 0.06, 0.96], MCRN_ORANGE, target);
        // Central precision press emitter head
        f.emit_prism([-0.06, -0.04, 0.80], [0.06, 0.10, 0.90], TITANIUM, target);
        // Glowing cyan holographic fabrication plate & front console readout
        f.emit_glow([-0.14, -0.10, 0.505], [0.14, 0.08, 0.505], CYAN_GLOW, 0.94, target);
        f.emit_glow([-0.15, -0.205, 0.24], [0.15, -0.205, 0.36], CYAN_GLOW, 0.92, target);
        f.emit_glow([-0.12, -0.206, 0.16], [-0.04, -0.206, 0.20], EMERALD_GLOW, 0.96, target);
        f.emit_glow([0.04, -0.206, 0.16], [0.12, -0.206, 0.20], MCRN_ORANGE, 0.92, target);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::block::{GridCell, WedgeHeading};
    use crate::frame::SurfaceFrame;
    use crate::{MeshTarget, Quad};
    use super::SuitFoundryMesh;

    struct CountSink(usize, usize);
    impl MeshTarget for CountSink {
        fn push_quad(&mut self, quad: Quad) {
            self.0 += 1;
            if quad.radiate(|g| g) > 0.1 {
                self.1 += 1;
            }
        }
    }

    #[test]
    fn suit_foundry_emits_gantry_bench_and_glowing_console() {
        let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
        let mut sink = CountSink(0, 0);
        SuitFoundryMesh::new(WedgeHeading::North).emit(GridCell::new(0, 0), 0.0, &frame, &mut sink);
        assert!(sink.0 >= 50, "SuitFoundry must emit plinth, gantry, and emitter arch");
        assert_eq!(sink.1, 4, "SuitFoundry must emit cyan holo-plate + front console indicators");
    }
}
