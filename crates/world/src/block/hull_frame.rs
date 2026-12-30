use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{BlockMedium, GridCell, MeshTarget, MoldArchetype, Quad, WedgeHeading};

const GUNMETAL: Vec3 = Vec3::new(0.20, 0.24, 0.29);
const STEEL_TOP: Vec3 = Vec3::new(0.42, 0.47, 0.54);
const CLIP_YELLOW: Vec3 = Vec3::new(0.92, 0.72, 0.14);
const BEAM: f32 = 0.044;
const CLIP: f32 = 0.062;

/// Open gunmetal angle-iron girder skeleton + yellow assembly clips matching any `MoldArchetype` (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct HullFrameMesh {
    archetype: MoldArchetype,
    heading: WedgeHeading,
}

impl HullFrameMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(archetype: MoldArchetype, heading: WedgeHeading) -> Self {
        Self { archetype, heading }
    }

    /// Emits an open, visually transparent structural frame occupying the exact `0.5 m` cell envelope.
    pub fn emit(self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        let h0 = floor_elev;
        let h1 = floor_elev + GridCell::SPAN;
        match self.archetype {
            MoldArchetype::HalfSlab => {
                Self::emit_cage((u0, u1), (v0, v1), (h0, h0 + GridCell::SPAN * 0.5), frame, target);
            }
            MoldArchetype::HullPlate | MoldArchetype::FinPlate => {
                self.emit_plate_frame((u0, u1), (v0, v1), (h0, h1), frame, target);
            }
            MoldArchetype::RampWedge
            | MoldArchetype::GentleLowerWedge
            | MoldArchetype::GentleUpperWedge
            | MoldArchetype::SteepLowerWedge
            | MoldArchetype::SteepUpperWedge
            | MoldArchetype::FinWedge
            | MoldArchetype::InvertedWedge
            | MoldArchetype::InvertedFinWedge => {
                self.emit_wedge_frame((u0, u1), (v0, v1), (h0, h1), frame, target);
            }
            MoldArchetype::VerticalChamfer
            | MoldArchetype::ConvexRidge
            | MoldArchetype::ConcaveValley
            | MoldArchetype::DiagonalRamp
            | MoldArchetype::SteepCornerWedge => {
                self.emit_chamfer_frame((u0, u1), (v0, v1), (h0, h1), frame, target);
            }
            _ => Self::emit_cage((u0, u1), (v0, v1), (h0, h1), frame, target),
        }
    }

    fn emit_cage((u0, u1): (f32, f32), (v0, v1): (f32, f32), (h0, h1): (f32, f32), frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        // 4 vertical corner angle posts
        for &(ua, ub) in &[(u0, u0 + BEAM), (u1 - BEAM, u1)] {
            for &(va, vb) in &[(v0, v0 + BEAM), (v1 - BEAM, v1)] {
                BlockMedium::emit_box(ua, ub, va, vb, h0, h1, frame, GUNMETAL, STEEL_TOP, true, target);
            }
        }
        // 8 horizontal bottom & top perimeter rails
        for &(ha, hb) in &[(h0, h0 + BEAM), (h1 - BEAM, h1)] {
            BlockMedium::emit_box(u0 + BEAM, u1 - BEAM, v0, v0 + BEAM, ha, hb, frame, GUNMETAL, STEEL_TOP, true, target);
            BlockMedium::emit_box(u0 + BEAM, u1 - BEAM, v1 - BEAM, v1, ha, hb, frame, GUNMETAL, STEEL_TOP, true, target);
            BlockMedium::emit_box(u0, u0 + BEAM, v0 + BEAM, v1 - BEAM, ha, hb, frame, GUNMETAL, STEEL_TOP, true, target);
            BlockMedium::emit_box(u1 - BEAM, u1, v0 + BEAM, v1 - BEAM, ha, hb, frame, GUNMETAL, STEEL_TOP, true, target);
        }
        // Yellow industrial mounting clips at upper & lower corners
        for &(ua, ub) in &[(u0 - 0.004, u0 + CLIP), (u1 - CLIP, u1 + 0.004)] {
            for &(va, vb) in &[(v0 - 0.004, v0 + CLIP), (v1 - CLIP, v1 + 0.004)] {
                BlockMedium::emit_box(ua, ub, va, vb, h0, h0 + CLIP * 0.72, frame, CLIP_YELLOW, CLIP_YELLOW, true, target);
                BlockMedium::emit_box(ua, ub, va, vb, h1 - CLIP * 0.72, h1, frame, CLIP_YELLOW, CLIP_YELLOW, true, target);
            }
        }
    }

    fn emit_plate_frame(self, (u0, u1): (f32, f32), (v0, v1): (f32, f32), (h0, h1): (f32, f32), frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let thick = 0.09;
        let (pu, pv) = match self.heading {
            WedgeHeading::North => ((u0, u1), (v1 - thick, v1)),
            WedgeHeading::South => ((u0, u1), (v0, v0 + thick)),
            WedgeHeading::East => ((u1 - thick, u1), (v0, v1)),
            WedgeHeading::West => ((u0, u0 + thick), (v0, v1)),
        };
        Self::emit_cage(pu, pv, (h0, h1), frame, target);
    }

    fn emit_wedge_frame(self, (u0, u1): (f32, f32), (v0, v1): (f32, f32), (h0, h1): (f32, f32), frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        // Base perimeter ring + high-edge upright posts + sloped diagonal stringer rails
        BlockMedium::emit_box(u0, u1, v0, v0 + BEAM, h0, h0 + BEAM, frame, GUNMETAL, STEEL_TOP, true, target);
        BlockMedium::emit_box(u0, u1, v1 - BEAM, v1, h0, h0 + BEAM, frame, GUNMETAL, STEEL_TOP, true, target);
        BlockMedium::emit_box(u0, u0 + BEAM, v0, v1, h0, h0 + BEAM, frame, GUNMETAL, STEEL_TOP, true, target);
        BlockMedium::emit_box(u1 - BEAM, u1, v0, v1, h0, h0 + BEAM, frame, GUNMETAL, STEEL_TOP, true, target);

        let (high_u, high_v, lo_pts, hi_pts) = match self.heading {
            WedgeHeading::North => (
                (u0, u1), (v1 - BEAM, v1),
                [(u0 + 0.02, v0 + 0.02), (u1 - 0.02, v0 + 0.02)],
                [(u0 + 0.02, v1 - 0.02), (u1 - 0.02, v1 - 0.02)],
            ),
            WedgeHeading::South => (
                (u0, u1), (v0, v0 + BEAM),
                [(u0 + 0.02, v1 - 0.02), (u1 - 0.02, v1 - 0.02)],
                [(u0 + 0.02, v0 + 0.02), (u1 - 0.02, v0 + 0.02)],
            ),
            WedgeHeading::East => (
                (u1 - BEAM, u1), (v0, v1),
                [(u0 + 0.02, v0 + 0.02), (u0 + 0.02, v1 - 0.02)],
                [(u1 - 0.02, v0 + 0.02), (u1 - 0.02, v1 - 0.02)],
            ),
            WedgeHeading::West => (
                (u0, u0 + BEAM), (v0, v1),
                [(u1 - 0.02, v0 + 0.02), (u1 - 0.02, v1 - 0.02)],
                [(u0 + 0.02, v0 + 0.02), (u0 + 0.02, v1 - 0.02)],
            ),
        };
        // High-side header beam + uprights + yellow mounting clips
        BlockMedium::emit_box(high_u.0, high_u.1, high_v.0, high_v.1, h1 - BEAM, h1, frame, GUNMETAL, STEEL_TOP, true, target);
        for &(hu, hv) in &hi_pts {
            BlockMedium::emit_box(hu - 0.022, hu + 0.022, hv - 0.022, hv + 0.022, h0, h1, frame, GUNMETAL, STEEL_TOP, true, target);
            BlockMedium::emit_box(hu - 0.030, hu + 0.030, hv - 0.030, hv + 0.030, h1 - 0.044, h1, frame, CLIP_YELLOW, CLIP_YELLOW, true, target);
        }
        // Two sloped stringers joining low lip to high header
        for i in 0..2 {
            let a = frame.point_at(lo_pts[i].0, lo_pts[i].1, h0 + 0.02);
            let b = frame.point_at(hi_pts[i].0, hi_pts[i].1, h1 - 0.02);
            Self::emit_strut(a, b, 0.024, frame.normal(), GUNMETAL, target);
        }
    }

    fn emit_chamfer_frame(self, (u0, u1): (f32, f32), (v0, v1): (f32, f32), (h0, h1): (f32, f32), frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        // Vertical 3-post triangular prism frame + diagonal brace matching corner chamfer
        let corners = match self.heading {
            WedgeHeading::North => [(u0 + 0.02, v1 - 0.02), (u1 - 0.02, v1 - 0.02), (u0 + 0.02, v0 + 0.02)],
            WedgeHeading::East => [(u1 - 0.02, v1 - 0.02), (u1 - 0.02, v0 + 0.02), (u0 + 0.02, v1 - 0.02)],
            WedgeHeading::South => [(u1 - 0.02, v0 + 0.02), (u0 + 0.02, v0 + 0.02), (u1 - 0.02, v1 - 0.02)],
            WedgeHeading::West => [(u0 + 0.02, v0 + 0.02), (u0 + 0.02, v1 - 0.02), (u1 - 0.02, v0 + 0.02)],
        };
        for &(cu, cv) in &corners {
            BlockMedium::emit_box(cu - 0.022, cu + 0.022, cv - 0.022, cv + 0.022, h0, h1, frame, GUNMETAL, STEEL_TOP, true, target);
            BlockMedium::emit_box(cu - 0.030, cu + 0.030, cv - 0.030, cv + 0.030, h1 - 0.044, h1, frame, CLIP_YELLOW, CLIP_YELLOW, true, target);
        }
        for i in 0..3 {
            let (au, av) = corners[i];
            let (bu, bv) = corners[(i + 1) % 3];
            Self::emit_strut(frame.point_at(au, av, h0 + 0.02), frame.point_at(bu, bv, h0 + 0.02), 0.022, frame.normal(), GUNMETAL, target);
            Self::emit_strut(frame.point_at(au, av, h1 - 0.02), frame.point_at(bu, bv, h1 - 0.02), 0.022, frame.normal(), STEEL_TOP, target);
        }
    }

    fn emit_strut(a: Vec3, b: Vec3, radius: f32, up_hint: Vec3, col: Vec3, target: &mut dyn MeshTarget) {
        let dir = (b - a).normalize_or_zero();
        let side = dir.cross(up_hint).normalize_or_zero();
        let side = if side.length_squared() < 1e-4 { Vec3::X } else { side };
        let perp = side.cross(dir).normalize_or_zero();
        for &(n, t) in &[(perp, side), (-perp, -side), (side, -perp), (-side, perp)] {
            let p0 = a + n * radius - t * radius;
            let p1 = a + n * radius + t * radius;
            let p2 = b + n * radius + t * radius;
            let p3 = b + n * radius - t * radius;
            target.push_quad(Quad::new(p0, p1, p2, p3, n, col));
        }
    }
}

/// Multi-block `2×2×3` open girder base frame emitted for unwelded shipyard machines (`1` private field).
#[derive(Clone, Copy, Debug)]
pub struct SpanFrameMesh {
    bounds: [f32; 6],
}

impl SpanFrameMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(bounds: [f32; 6]) -> Self {
        Self { bounds }
    }

    pub fn emit(self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let [u0, u1, v0, v1, h0, h1] = self.bounds;
        HullFrameMesh::emit_cage((u0, u1), (v0, v1), (h0, h1), frame, target);
        let mid_h = (h0 + h1) * 0.5;
        BlockMedium::emit_box(u0, u1, v0, v0 + BEAM, mid_h - 0.02, mid_h + 0.02, frame, GUNMETAL, STEEL_TOP, true, target);
        BlockMedium::emit_box(u0, u1, v1 - BEAM, v1, mid_h - 0.02, mid_h + 0.02, frame, GUNMETAL, STEEL_TOP, true, target);
        let mid_u = (u0 + u1) * 0.5;
        let beacon_amber = Vec3::new(1.00, 0.62, 0.14);
        BlockMedium::emit_box(mid_u - 0.05, mid_u + 0.05, v1 - 0.06, v1 + 0.01, h1 - 0.09, h1 - 0.01, frame, GUNMETAL, STEEL_TOP, true, target);
        let [l0, l1, l2, l3] = [
            frame.point_at(mid_u - 0.032, v1 + 0.014, h1 - 0.072),
            frame.point_at(mid_u + 0.032, v1 + 0.014, h1 - 0.072),
            frame.point_at(mid_u + 0.032, v1 + 0.014, h1 - 0.028),
            frame.point_at(mid_u - 0.032, v1 + 0.014, h1 - 0.028),
        ];
        target.push_quad(Quad::glowing(l0, l1, l2, l3, frame.bitangent(), beacon_amber, 1.4));
    }
}

/// `MeshTarget` decorator scorching and indenting outer hull plating on `HullIntegrity::Damaged` atoms (`2` fields).
pub struct DamagedHullTarget<'a> {
    origin: &'a mut dyn MeshTarget,
    pivot: Vec3,
}

impl<'a> DamagedHullTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: &'a mut dyn MeshTarget, pivot: Vec3) -> Self {
        Self { origin, pivot }
    }
}

impl MeshTarget for DamagedHullTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let pivot = self.pivot;
        let scorched = quad.transfer(|v0, v1, v2, v3, n, col| {
            let shrink = |v: Vec3| pivot + (v - pivot) * 0.84;
            let charred = col * Vec3::new(0.58, 0.52, 0.48);
            Quad::new(shrink(v0), shrink(v1), shrink(v2), shrink(v3), n, charred)
        });
        self.origin.push_quad(scorched);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::frame::SurfaceFrame;
    use crate::{GridCell, MeshTarget, MoldArchetype, Quad, WedgeHeading};
    use super::{HullFrameMesh, SpanFrameMesh};

    struct FrameTally(usize);
    impl MeshTarget for FrameTally {
        fn push_quad(&mut self, _quad: Quad) { self.0 += 1; }
    }

    #[test]
    fn hull_frame_mesh_emits_distinct_open_girder_skeletons_per_archetype_and_machine_span() {
        let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 8.0);
        for arch in [
            MoldArchetype::FullCube,
            MoldArchetype::HalfSlab,
            MoldArchetype::RampWedge,
            MoldArchetype::HullPlate,
            MoldArchetype::VerticalChamfer,
        ] {
            let mut tally = FrameTally(0);
            HullFrameMesh::new(arch, WedgeHeading::North).emit(GridCell::new(0, 0), 0.0, &frame, &mut tally);
            assert!(tally.0 >= 24, "Archetype {arch:?} skeleton must emit crisp girder rails & clips, got {}", tally.0);
        }
        let mut span = FrameTally(0);
        SpanFrameMesh::new([0.0, 1.0, 0.0, 1.0, 0.0, 1.5]).emit(&frame, &mut span);
        assert!(span.0 >= 100, "2x2x3 machine skeleton frame must emit full girder cage");
    }
}
