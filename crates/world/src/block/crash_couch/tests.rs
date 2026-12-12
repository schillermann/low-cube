use glam::Vec3;
use crate::block::{CoatedMeshTarget, GridCell, SurfaceCoat, WedgeHeading};
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::CrashCouchMesh;

struct CouchProbe {
    tally: (usize, f32),
    lateral: (f32, f32),
    y_span: (f32, f32),
    min_z: f32,
}

impl CouchProbe {
    fn at(cell: GridCell) -> Self {
        let (uc, _) = cell.center();
        Self {
            tally: (0, 0.0),
            lateral: (uc, 0.0),
            y_span: (f32::MAX, f32::MIN),
            min_z: f32::MAX,
        }
    }

    fn avg_luma(&self) -> f32 {
        self.tally.1 / (self.tally.0.max(1) as f32)
    }
}

impl MeshTarget for CouchProbe {
    fn push_quad(&mut self, quad: Quad) {
        self.tally.0 += 1;
        quad.transfer(|v0, v1, v2, v3, _, color| {
            self.tally.1 += (color.x + color.y + color.z) / 3.0;
            for v in [v0, v1, v2, v3] {
                self.lateral.1 = self.lateral.1.max((v.x - self.lateral.0).abs());
                self.y_span.0 = self.y_span.0.min(v.y);
                self.y_span.1 = self.y_span.1.max(v.y);
                self.min_z = self.min_z.min(v.z);
            }
        });
    }
}

fn flat_frame() -> SurfaceFrame {
    SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0)
}

#[test]
fn parked_crash_couch_emits_sculpted_geometry_within_lateral_cell_footprint() {
    let cell = GridCell::new(0, 0);
    let mut probe = CouchProbe::at(cell);
    CrashCouchMesh::parked(WedgeHeading::North).emit(cell, 0.0, &flat_frame(), &mut probe);
    assert!(probe.tally.0 >= 180, "CrashCouch must emit detailed pedestal, shell, gel pads, and armrest sticks");
    assert!(
        probe.lateral.1 <= 0.255,
        "CrashCouch width must stay within single 0.50m cell (got {:.3}m)",
        probe.lateral.1
    );
}

#[test]
fn full_throttle_reclines_cradle_backward_while_pedestal_stays_deck_bolted() {
    let frame = flat_frame();
    let cell = GridCell::new(0, 0);
    let mut parked = CouchProbe::at(cell);
    CrashCouchMesh::parked(WedgeHeading::North).emit(cell, 0.0, &frame, &mut parked);

    let mut burning = CouchProbe::at(cell);
    CrashCouchMesh::in_flight(WedgeHeading::North, 1.0).emit(cell, 0.0, &frame, &mut burning);

    assert!(burning.y_span.0.abs() < 0.01, "Gimbal pedestal must stay bolted to floor at y=0");
    assert!(
        burning.y_span.1 < parked.y_span.1 - 0.30,
        "Full-throttle burn must recline headrest lower (parked={:.2}m, burn={:.2}m)",
        parked.y_span.1,
        burning.y_span.1
    );
    assert!(
        burning.min_z < parked.min_z - 0.30,
        "Full-throttle burn must recline headrest further aft (parked={:.2}m, burn={:.2}m)",
        parked.min_z,
        burning.min_z
    );
}

#[test]
fn surface_coat_repaints_crash_couch_for_other_factions() {
    let frame = flat_frame();
    let cell = GridCell::new(0, 0);
    let mut bare = CouchProbe::at(cell);
    CrashCouchMesh::parked(WedgeHeading::North).emit(cell, 0.0, &frame, &mut bare);

    let mut unn = CouchProbe::at(cell);
    let mut coated = CoatedMeshTarget::new(&mut unn, SurfaceCoat::CeramicWhite);
    CrashCouchMesh::parked(WedgeHeading::North).emit(cell, 0.0, &frame, &mut coated);

    assert!(
        unn.avg_luma() > bare.avg_luma() + 0.25,
        "CeramicWhite coat must repaint dark MCRN couch into UNN white"
    );
}
