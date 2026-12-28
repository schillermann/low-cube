use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad, SurfaceCoat};
use super::cell::GridCell;
use super::mold::CardinalTurn;
use super::wedge::WedgeHeading;

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.15);
const GUNMETAL: Vec3 = Vec3::new(0.21, 0.24, 0.30);
const TITANIUM: Vec3 = Vec3::new(0.60, 0.66, 0.74);
const HANDRAIL_AMBER: Vec3 = Vec3::new(0.92, 0.56, 0.14);
const HAZARD_ORANGE: Vec3 = Vec3::new(0.86, 0.34, 0.12);
const CYAN_GLOW: Vec3 = Vec3::new(0.22, 0.90, 1.00);
const EMERALD_GLOW: Vec3 = Vec3::new(0.24, 0.96, 0.62);

const CARTRIDGE_COATS: [SurfaceCoat; 5] = [
    SurfaceCoat::SignalRed,
    SurfaceCoat::HazardYellow,
    SurfaceCoat::HullBlue,
    SurfaceCoat::CeramicWhite,
    SurfaceCoat::Charcoal,
];

/// Scaled orthonormal local frame of a `ChromaSynth` machine spanning `[x∈-0.5..0.5, y∈-0.5..0.5, z∈0..1]` (`4` fields).
struct ChromaFrame {
    origin: Vec3,
    right: Vec3,
    forward: Vec3,
    up: Vec3,
}

impl ChromaFrame {
    const fn new(origin: Vec3, right: Vec3, forward: Vec3, up: Vec3) -> Self {
        Self { origin, right, forward, up }
    }

    fn mounted(cell: GridCell, floor_elev: f32, heading: WedgeHeading, frame: &SurfaceFrame) -> Self {
        let (uc, vc) = cell.center();
        let origin = frame.point_at(uc, vc, floor_elev);
        let up = frame.normal().normalize_or_zero();
        let forward = heading.forward_vector(frame).normalize_or_zero();
        let right = forward.cross(up).normalize_or_zero();
        let span = GridCell::SPAN;
        Self::new(origin, right * span, forward * span, up * (span * 1.5))
    }

    fn from_bounds(bounds: [f32; 6], turn: CardinalTurn, frame: &SurfaceFrame) -> Self {
        let [u0, u1, v0, v1, h0, h1] = bounds;
        let origin = frame.point_at((u0 + u1) * 0.5, (v0 + v1) * 0.5, h0);
        let up = frame.normal().normalize_or_zero();
        let heading = WedgeHeading::from_code(turn.code());
        let fwd_dir = heading.forward_vector(frame).normalize_or_zero();
        let right_dir = fwd_dir.cross(up).normalize_or_zero();
        let (du, dv, dh) = (u1 - u0, v1 - v0, h1 - h0);
        let (span_r, span_f) = if (turn.code() & 1) == 1 { (dv, du) } else { (du, dv) };
        Self::new(origin, right_dir * span_r, fwd_dir * span_f, up * dh)
    }

    fn point(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.origin + self.right * x + self.forward * y + self.up * z
    }

    fn emit_prism(&self, min: [f32; 3], max: [f32; 3], col: Vec3, target: &mut dyn MeshTarget) {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        let (rn, fn_, un) = (
            self.right.normalize_or_zero(),
            self.forward.normalize_or_zero(),
            self.up.normalize_or_zero(),
        );
        let [b0, b1, b2, b3] = [
            self.point(x0, y0, z0), self.point(x1, y0, z0),
            self.point(x1, y1, z0), self.point(x0, y1, z0),
        ];
        let [t0, t1, t2, t3] = [
            self.point(x0, y0, z1), self.point(x1, y0, z1),
            self.point(x1, y1, z1), self.point(x0, y1, z1),
        ];
        target.push_quad(Quad::new(t0, t1, t2, t3, un, col));
        target.push_quad(Quad::new(b0, b3, b2, b1, -un, col));
        target.push_quad(Quad::new(b0, b1, t1, t0, -fn_, col));
        target.push_quad(Quad::new(b2, b3, t3, t2, fn_, col));
        target.push_quad(Quad::new(b1, b2, t2, t1, rn, col));
        target.push_quad(Quad::new(b3, b0, t0, t3, -rn, col));
    }

    fn emit_front_glow(&self, min: [f32; 3], max: [f32; 3], col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        let p0 = self.point(x0, y0, z0);
        let p1 = self.point(x1, y0, z0);
        let p2 = self.point(x1, y1, z1);
        let p3 = self.point(x0, y1, z1);
        let normal = (p1 - p0).cross(p3 - p0).normalize_or_zero();
        target.push_quad(Quad::glowing(p0, p1, p2, p3, normal, col, glow));
    }

    fn emit_cartridge(&self, idx: usize, coat: SurfaceCoat, target: &mut dyn MeshTarget) {
        let cx = -0.30 + (idx as f32) * 0.15;
        let pigment = if coat == SurfaceCoat::Charcoal { Vec3::new(0.10, 0.11, 0.14) } else { coat.swatch_rgb() };
        // Top & bottom titanium bayonet locking collars + matte ISO pigment band
        self.emit_prism([cx - 0.056, 0.04, 0.84], [cx + 0.056, 0.34, 0.89], TITANIUM, target);
        self.emit_prism([cx - 0.058, 0.036, 0.855], [cx + 0.058, 0.344, 0.875], pigment, target);
        self.emit_prism([cx - 0.056, 0.04, 0.56], [cx + 0.056, 0.34, 0.61], TITANIUM, target);
        // Armored gunmetal side-cages shielding the pressure cylinder (Expanse high-G rating)
        self.emit_prism([cx - 0.052, 0.08, 0.61], [cx - 0.022, 0.32, 0.84], GUNMETAL, target);
        self.emit_prism([cx + 0.022, 0.08, 0.61], [cx + 0.052, 0.32, 0.84], GUNMETAL, target);
        self.emit_prism([cx - 0.046, 0.18, 0.61], [cx + 0.046, 0.33, 0.84], CHARCOAL, target);
        // Matte saturated pigment fill visible through armored sight-glass slit (no neon tube glow)
        self.emit_prism([cx - 0.024, 0.078, 0.61], [cx + 0.024, 0.18, 0.84], pigment, target);
        // Rigid bolted titanium feed pipe + color-coded ISO collar descending into mixing drum
        self.emit_prism([cx - 0.018, 0.14, 0.49], [cx + 0.018, 0.22, 0.56], TITANIUM, target);
        self.emit_prism([cx - 0.024, 0.13, 0.52], [cx + 0.024, 0.23, 0.545], pigment, target);
        // Top manifold elbow to overhead pressure rail
        self.emit_prism([cx - 0.020, 0.16, 0.89], [cx + 0.020, 0.24, 0.93], GUNMETAL, target);
    }

    fn emit_handrails(&self, target: &mut dyn MeshTarget) {
        for side in [-1.0_f32, 1.0_f32] {
            let inner = side * 0.44;
            let outer = side * 0.49;
            let (x0, x1) = (inner.min(outer), inner.max(outer));
            // Zero-G vertical grab bar + top/bottom titanium mounting standoffs
            self.emit_prism([x0, -0.22, 0.24], [x1, -0.17, 0.62], HANDRAIL_AMBER, target);
            self.emit_prism([x0, -0.22, 0.23], [x1, -0.14, 0.27], TITANIUM, target);
            self.emit_prism([x0, -0.22, 0.59], [x1, -0.14, 0.63], TITANIUM, target);
        }
    }

    fn emit_chassis(&self, target: &mut dyn MeshTarget) {
        // Heavy stepped charcoal armored plinth & deck-bolted corner bumper pads
        self.emit_prism([-0.48, -0.46, 0.00], [0.48, 0.46, 0.07], CHARCOAL, target);
        for sx in [-0.44_f32, 0.36_f32] {
            for sy in [-0.43_f32, 0.35_f32] {
                self.emit_prism([sx, sy, 0.06], [sx + 0.08, sy + 0.08, 0.09], TITANIUM, target);
            }
        }
        // Left & right armored pedestals framing recessed central pressurized filling bay
        self.emit_prism([-0.45, -0.40, 0.07], [-0.15, 0.42, 0.34], GUNMETAL, target);
        self.emit_prism([0.15, -0.40, 0.07], [0.45, 0.42, 0.34], GUNMETAL, target);
        self.emit_prism([-0.16, 0.08, 0.07], [0.16, 0.42, 0.36], CHARCOAL, target);
        // Upright rear armored gantry pillars & top pressure header bridge
        self.emit_prism([-0.45, 0.14, 0.34], [-0.37, 0.42, 0.96], GUNMETAL, target);
        self.emit_prism([0.37, 0.14, 0.34], [0.45, 0.42, 0.96], GUNMETAL, target);
        self.emit_prism([-0.46, 0.12, 0.92], [0.46, 0.43, 0.99], TITANIUM, target);
        // Armored side hazard trim & Zero-G EVA handrails
        self.emit_prism([-0.46, 0.20, 0.64], [-0.44, 0.36, 0.80], HAZARD_ORANGE, target);
        self.emit_prism([0.44, 0.20, 0.64], [0.46, 0.36, 0.80], HAZARD_ORANGE, target);
        self.emit_handrails(target);
        // 5 armored cylindrical hull-coat cartridges (matte pigment fill + ISO band) & crisp pressure/ready LEDs
        for (idx, coat) in CARTRIDGE_COATS.into_iter().enumerate() {
            self.emit_cartridge(idx, coat, target);
        }
        self.emit_front_glow([-0.425, 0.136, 0.76], [-0.395, 0.136, 0.795], EMERALD_GLOW, 0.92, target);
        self.emit_front_glow([0.395, 0.136, 0.76], [0.425, 0.136, 0.795], HANDRAIL_AMBER, 0.90, target);
        // Horizontal armored mixing drum with MCRN hazard collar band
        self.emit_prism([-0.37, -0.14, 0.36], [0.37, 0.28, 0.51], TITANIUM, target);
        self.emit_prism([-0.33, -0.16, 0.42], [0.33, -0.13, 0.48], CHARCOAL, target);
        for stripe in 0..5 {
            let sx = -0.30 + (stripe as f32) * 0.13;
            self.emit_prism([sx, -0.165, 0.425], [sx + 0.065, -0.145, 0.475], HAZARD_ORANGE, target);
        }
        // Recessed pressurized front canister filling bay + locked spray canister
        self.emit_prism([-0.045, -0.14, 0.30], [0.045, -0.02, 0.36], CHARCOAL, target);
        self.emit_prism([-0.12, -0.30, 0.07], [0.12, 0.02, 0.11], TITANIUM, target);
        self.emit_prism([-0.08, -0.24, 0.11], [0.08, -0.06, 0.27], TITANIUM, target);
        self.emit_prism([-0.084, -0.244, 0.15], [0.084, -0.056, 0.21], SurfaceCoat::SignalRed.swatch_rgb(), target);
        // Angled Expanse cyan touch console (front-left) + status diagnostics (front-right)
        self.emit_prism([-0.41, -0.43, 0.16], [-0.19, -0.38, 0.31], CHARCOAL, target);
        self.emit_front_glow([-0.39, -0.435, 0.18], [-0.21, -0.405, 0.30], CYAN_GLOW, 0.94, target);
        self.emit_front_glow([0.20, -0.406, 0.22], [0.40, -0.406, 0.29], CYAN_GLOW, 0.90, target);
        self.emit_front_glow([0.21, -0.408, 0.14], [0.30, -0.408, 0.18], EMERALD_GLOW, 0.95, target);
        self.emit_front_glow([0.33, -0.408, 0.14], [0.40, -0.408, 0.18], HANDRAIL_AMBER, 0.92, target);
    }
}

/// Showcase miniature mesh for `ChromaSynth` in Glass Slate and inventory (`1` field).
pub struct ChromaSynthMesh {
    heading: WedgeHeading,
}

impl ChromaSynthMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        ChromaFrame::mounted(cell, floor_elev, self.heading, frame).emit_chassis(target);
    }
}

/// Multi-block Expanse `ChromaSynth` (`2×2×3` = `1.0m × 1.0m × 1.5m`) machine mesh (`2` fields).
pub(crate) struct SpanChromaSynth {
    bounds: [f32; 6],
    turn: CardinalTurn,
}

impl SpanChromaSynth {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(bounds: [f32; 6], turn: CardinalTurn) -> Self {
        Self { bounds, turn }
    }

    pub(crate) fn emit(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        ChromaFrame::from_bounds(self.bounds, self.turn, frame).emit_chassis(target);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::block::{CardinalTurn, GridCell, WedgeHeading};
    use crate::frame::SurfaceFrame;
    use crate::{MeshTarget, Quad};
    use super::{ChromaSynthMesh, SpanChromaSynth};

    struct ChromaSink {
        quads: usize,
        glowing: usize,
        max_z: f32,
    }

    impl MeshTarget for ChromaSink {
        fn push_quad(&mut self, quad: Quad) {
            self.quads += 1;
            if quad.radiate(|g| g) > 0.1 {
                self.glowing += 1;
            }
            quad.transfer(|v0, v1, v2, v3, _, _| {
                for v in [v0, v1, v2, v3] {
                    self.max_z = self.max_z.max(v.y);
                }
            });
        }
    }

    #[test]
    fn chroma_synth_emits_armored_expanse_cartridges_handrails_and_full_multiblock_span() {
        let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 8.0);
        let mut mini = ChromaSink { quads: 0, glowing: 0, max_z: 0.0 };
        ChromaSynthMesh::new(WedgeHeading::North).emit(GridCell::new(0, 0), 0.0, &frame, &mut mini);
        assert!(mini.quads >= 260, "ChromaSynth must emit armored cartridges, handrails, drum, and console");
        assert_eq!(mini.glowing, 6, "ChromaSynth must emit 2 crisp gantry status LEDs + 4 console readouts (zero neon vials)");

        let mut full = ChromaSink { quads: 0, glowing: 0, max_z: 0.0 };
        SpanChromaSynth::new([0.0, 1.0, 0.0, 1.0, 0.0, 1.5], CardinalTurn::Forward).emit(&frame, &mut full);
        assert_eq!(full.quads, mini.quads);
        assert!(full.max_z >= 9.45, "Full 2x2x3 ChromaSynth must rise ~1.5 m above datum 8.0, got {:.2}", full.max_z);
    }
}
