mod frame;

use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::wedge::WedgeHeading;
use self::frame::CrateFrame;

const CHARCOAL: Vec3 = Vec3::new(0.10, 0.11, 0.13);
const OBSIDIAN_RIB: Vec3 = Vec3::new(0.15, 0.16, 0.19);
const RECESS_DARK: Vec3 = Vec3::new(0.06, 0.07, 0.09);
const STEEL_BAND: Vec3 = Vec3::new(0.56, 0.60, 0.65);
const STEEL_LATCH: Vec3 = Vec3::new(0.74, 0.78, 0.84);
const KHAKI_STRAP: Vec3 = Vec3::new(0.58, 0.54, 0.42);
const PUCK_ALLOY: Vec3 = Vec3::new(0.76, 0.78, 0.80);
const HAZARD_YELLOW: Vec3 = Vec3::new(0.92, 0.74, 0.14);
const LED_CRIMSON: Vec3 = Vec3::new(0.98, 0.18, 0.28);

/// Focused 1-method contract for composable Expanse zero-G cargo crate sculpture decorators.
trait CrateSculpture {
    fn emit(&self, frame: &CrateFrame, target: &mut dyn MeshTarget);
}

/// Origin `CrateSculpture` building the matte-charcoal waffle-ribbed exoskeleton body and top skids (`0` fields).
struct RibbedShell;

impl RibbedShell {
    const fn new() -> Self {
        Self
    }
}

impl CrateSculpture for RibbedShell {
    fn emit(&self, f: &CrateFrame, target: &mut dyn MeshTarget) {
        f.emit_prism([-0.44, -0.44, 0.05], [0.44, 0.44, 0.91], CHARCOAL, target);
        f.emit_prism([-0.48, -0.48, 0.00], [0.48, 0.48, 0.065], OBSIDIAN_RIB, target);
        f.emit_prism([-0.38, -0.38, 0.91], [0.38, 0.38, 0.94], RECESS_DARK, target);
        for sx in [-1.0_f32, 1.0] {
            for sy in [-1.0_f32, 1.0] {
                f.emit_prism(
                    [sx * 0.44 - 0.045, sy * 0.44 - 0.045, 0.05],
                    [sx * 0.44 + 0.045, sy * 0.44 + 0.045, 0.955],
                    OBSIDIAN_RIB,
                    target,
                );
            }
            f.emit_prism([sx * 0.44 - 0.035, -0.055, 0.05], [sx * 0.44 + 0.035, 0.055, 0.945], OBSIDIAN_RIB, target);
            for rx in [-0.16_f32, 0.16] {
                f.emit_prism([rx - 0.032, sx * 0.44 - 0.035, 0.05], [rx + 0.032, sx * 0.44 + 0.035, 0.945], OBSIDIAN_RIB, target);
            }
        }
        for z in [0.22_f32, 0.71] {
            f.emit_prism([-0.47, -0.47, z], [0.47, 0.47, z + 0.05], OBSIDIAN_RIB, target);
        }
        for sy in [-0.32_f32, 0.32] {
            f.emit_prism([-0.48, sy - 0.07, 0.91], [0.48, sy + 0.07, 0.995], OBSIDIAN_RIB, target);
        }
    }
}

/// `CrateSculpture` decorator wrapping the horizontal brushed-titanium mid-seam cinch band (`1` field).
struct SteelCinchBand<S> {
    origin: S,
}

impl<S> SteelCinchBand<S> {
    const fn new(origin: S) -> Self {
        Self { origin }
    }
}

impl<S: CrateSculpture> CrateSculpture for SteelCinchBand<S> {
    fn emit(&self, f: &CrateFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(f, target);
        f.emit_prism([-0.49, -0.49, 0.445], [0.49, 0.49, 0.535], STEEL_BAND, target);
        for sx in [-1.0_f32, 1.0] {
            for sy in [-1.0_f32, 1.0] {
                f.emit_prism(
                    [sx * 0.47 - 0.03, sy * 0.47 - 0.03, 0.42],
                    [sx * 0.47 + 0.03, sy * 0.47 + 0.03, 0.56],
                    STEEL_LATCH,
                    target,
                );
            }
        }
    }
}

/// `CrateSculpture` decorator strapping khaki zero-G cargo restraint webbing over flanks and lid (`1` field).
struct ZeroGWebbing<S> {
    origin: S,
}

impl<S> ZeroGWebbing<S> {
    const fn new(origin: S) -> Self {
        Self { origin }
    }
}

impl<S: CrateSculpture> CrateSculpture for ZeroGWebbing<S> {
    fn emit(&self, f: &CrateFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(f, target);
        for x in [-0.28_f32, 0.0, 0.28] {
            f.emit_prism([x - 0.022, -0.495, 0.065], [x + 0.022, 0.495, 0.925], KHAKI_STRAP, target);
        }
        for z in [0.32_f32, 0.63] {
            f.emit_prism([-0.495, -0.36, z], [-0.46, 0.36, z + 0.036], KHAKI_STRAP, target);
            f.emit_prism([0.46, -0.36, z], [0.495, 0.36, z + 0.036], KHAKI_STRAP, target);
        }
    }
}

/// `CrateSculpture` decorator mounting the top magnetic grapple collar, front LED transponder puck, and hazard stencil (`1` field).
struct MagLockTransponder<S> {
    origin: S,
}

impl<S> MagLockTransponder<S> {
    const fn new(origin: S) -> Self {
        Self { origin }
    }
}

impl<S: CrateSculpture> CrateSculpture for MagLockTransponder<S> {
    fn emit(&self, f: &CrateFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(f, target);
        let (rn, fn_, un, unit) = f.axes();
        f.emit_ring_disc([0.0, 0.0, 0.965], (rn, fn_, un), 0.16 * unit, STEEL_BAND, 0.0, target);
        f.emit_ring_disc([0.0, 0.0, 0.975], (rn, fn_, un), 0.10 * unit, RECESS_DARK, 0.0, target);
        let front_axes = (rn, un, -fn_);
        f.emit_ring_disc([0.0, -0.492, 0.27], front_axes, 0.13 * unit, PUCK_ALLOY, 0.0, target);
        f.emit_ring_disc([0.0, -0.497, 0.27], front_axes, 0.09 * unit, CHARCOAL, 0.0, target);
        f.emit_ring_disc([0.0, -0.502, 0.27], front_axes, 0.042 * unit, LED_CRIMSON, 0.96, target);
        let hc = f.point(0.32, -0.496, 0.79);
        let d = 0.055 * unit;
        target.push_quad(Quad::new(
            hc - un * d,
            hc + rn * d,
            hc + un * d,
            hc - rn * d,
            -fn_,
            HAZARD_YELLOW,
        ));
    }
}

/// Expanse-inspired ribbed zero-G `CargoPod` container mesh (`1` private field).
pub struct CargoPodMesh {
    heading: WedgeHeading,
}

impl CargoPodMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let local = CrateFrame::mounted(cell, floor_elev, self.heading, frame);
        MagLockTransponder::new(ZeroGWebbing::new(SteelCinchBand::new(RibbedShell::new())))
            .emit(&local, target);
    }
}

/// Multi-block Expanse `CargoPod` container mesh spanning arbitrary `[u0, u1, v0, v1, h0, h1]` bounds (`1` field).
pub struct SpanCargoPod {
    bounds: [f32; 6],
}

impl SpanCargoPod {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(bounds: [f32; 6]) -> Self {
        Self { bounds }
    }

    pub fn emit(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let local = CrateFrame::from_bounds(self.bounds, frame);
        MagLockTransponder::new(ZeroGWebbing::new(SteelCinchBand::new(RibbedShell::new())))
            .emit(&local, target);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::block::{GridCell, WedgeHeading};
    use crate::frame::SurfaceFrame;
    use crate::{MeshTarget, Quad};
    use super::{CargoPodMesh, SpanCargoPod};

    struct QuadStats {
        total: usize,
        glowing: usize,
    }
    impl MeshTarget for QuadStats {
        fn push_quad(&mut self, q: Quad) {
            self.total += 1;
            if q.radiate(|g| g) > 0.5 {
                self.glowing += 1;
            }
        }
    }

    #[test]
    fn expanse_cargo_pod_emits_ribbed_body_webbing_and_glowing_transponder_led() {
        let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
        let mut stats = QuadStats { total: 0, glowing: 0 };
        CargoPodMesh::new(WedgeHeading::North).emit(GridCell::new(0, 0), 0.0, &frame, &mut stats);
        assert!(stats.total > 120 && stats.glowing >= 8);

        let mut large = QuadStats { total: 0, glowing: 0 };
        SpanCargoPod::new([0.0, 1.5, 0.0, 1.0, 0.0, 1.0]).emit(&frame, &mut large);
        assert!(large.total > 120 && large.glowing >= 8);
    }
}
