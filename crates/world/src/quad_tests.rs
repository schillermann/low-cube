use glam::Vec3;
use crate::block::{
    BlockMedium, BlockMold, BlueprintBlockMesh, GridCell, MineralSeam, OriginPlinthMesh,
    SpawnPlinthMesh, WedgeHeading,
};
use crate::brick_arena::{CellCoord, ModuleSpan, ModuleSpec, ScalableKind, SpanHologram};
use crate::frame::SurfaceFrame;
use crate::relief::{MountBearing, MountDomain, MountSite, PlannedMount};
use crate::weather::CloudVeil;
use crate::{CardinalTurn, HologramProjection, MeshTarget, Quad};

struct HoloLedger {
    total: usize,
    holographic: usize,
}

impl HoloLedger {
    const fn empty() -> Self {
        Self { total: 0, holographic: 0 }
    }
}

impl MeshTarget for HoloLedger {
    fn push_quad(&mut self, quad: Quad) {
        self.total += 1;
        if quad.holographic() {
            self.holographic += 1;
        }
    }
}

#[test]
fn test_hologram_projection_decorator_opts_quads_in_and_shift_preserves_flag() {
    let steady = Quad::glowing(Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y, Vec3::Z, Vec3::ONE, 0.88);
    assert!(!steady.holographic(), "Physical glowing quads must be steady by default");

    let mut ledger = HoloLedger::empty();
    HologramProjection::new(&mut ledger).push_quad(steady);
    assert_eq!((ledger.total, ledger.holographic), (1, 1));
    assert!(steady.as_hologram().shifted(Vec3::Y).holographic());
}

#[test]
fn test_physical_yellow_and_blue_blocks_and_cloud_veil_never_mark_holographic() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::new(0, 0);
    let mut ledger = HoloLedger::empty();

    MineralSeam::new(BlockMedium::GoldOre).emit_ore_cube(cell, 0.0, &frame, &mut ledger);
    SpawnPlinthMesh::new(cell, 0.0).emit(&frame, &mut ledger);
    OriginPlinthMesh::new(cell, 0.0).emit(&frame, &mut ledger);
    BlueprintBlockMesh::new(WedgeHeading::North).emit(cell, 0.0, &frame, &mut ledger);
    CloudVeil::new(Vec3::ZERO, (0.8, 0.2)).emit(Vec3::Y, &mut ledger);

    assert!(ledger.total > 80, "Expected physical block and cloud quads");
    assert_eq!(ledger.holographic, 0, "Physical blocks and CloudVeil must emit zero holographic quads");
}

#[test]
fn test_planned_mount_and_span_hologram_mark_all_emitted_quads_holographic() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let site = MountSite::new(frame, GridCell::new(1, 1), 0.0);
    let bearing = MountBearing::new(Vec3::new(0.0, 2.0, 0.0), Vec3::NEG_Y, Vec3::ZERO);
    let mount = PlannedMount::new(site, BlockMold::cube(), bearing, MountDomain::CraftRig);

    let mut mount_ledger = HoloLedger::empty();
    mount.emit_hologram(&mut mount_ledger);
    assert!(mount_ledger.total > 20);
    assert_eq!(mount_ledger.holographic, mount_ledger.total);

    let spec = ModuleSpec::scalable(
        ScalableKind::PropellantTank,
        ModuleSpan::clamped(2, 2, 2),
        CardinalTurn::Forward,
    );
    let mut span_ledger = HoloLedger::empty();
    SpanHologram::new(CellCoord::new(0, 0, 0), spec, MountDomain::WorldCube)
        .emit(0.0, &frame, false, &mut span_ledger);
    assert!(span_ledger.total > 20);
    assert_eq!(span_ledger.holographic, span_ledger.total);
}
