use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::corner::CornerHeading;
use super::shape::VoxelShape;
use super::wedge::WedgeHeading;

/// Tier profile of a 2-layer steep 2:1 aerospace slope (`Lower` 1.0→0.5 or `Upper` 0.5→0.0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SteepTier {
    Lower,
    Upper,
}

impl SteepTier {
    const fn fraction_range(self) -> (f32, f32) {
        match self {
            Self::Lower => (0.0, 0.5),
            Self::Upper => (0.5, 1.0),
        }
    }

    const fn capped_top(self) -> bool {
        matches!(self, Self::Lower)
    }

    fn scaled_height(self, frac: f32) -> f32 {
        let raw = match self {
            Self::Lower => frac * 2.0,
            Self::Upper => (frac - 0.5) * 2.0,
        };
        raw.clamp(0.0, 1.0) * GridCell::SPAN
    }
}

/// Steep 2:1 vertical aerospace slope wedge (`~63.4°`) stacking `lower` + `upper` across 2 layers (`2` fields).
pub struct SteepWedge {
    heading: WedgeHeading,
    tier: SteepTier,
}

impl SteepWedge {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn with_tier(heading: WedgeHeading, tier: SteepTier) -> Self {
        Self { heading, tier }
    }

    /// Lower half of a 2-layer steep 2:1 nose or shoulder taper (`1.0` base to `0.5` top).
    pub const fn lower(heading: WedgeHeading) -> Self {
        Self::with_tier(heading, SteepTier::Lower)
    }

    /// Upper half of a 2-layer steep 2:1 nose or shoulder taper (`0.5` base to `0.0` ridge).
    pub const fn upper(heading: WedgeHeading) -> Self {
        Self::with_tier(heading, SteepTier::Upper)
    }

    fn uv_strip(&self, cell: GridCell, start_frac: f32) -> (f32, f32, f32, f32) {
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        let span = GridCell::SPAN * start_frac;
        match self.heading {
            WedgeHeading::North => (u0, u1, v0 + span, v1),
            WedgeHeading::South => (u0, u1, v0, v1 - span),
            WedgeHeading::East => (u0 + span, u1, v0, v1),
            WedgeHeading::West => (u0, u1 - span, v0, v1),
        }
    }

    fn slope_normal(&self, frame: &SurfaceFrame) -> Vec3 {
        match self.heading {
            WedgeHeading::North => (frame.normal() - frame.bitangent() * 2.0).normalize(),
            WedgeHeading::South => (frame.normal() + frame.bitangent() * 2.0).normalize(),
            WedgeHeading::East => (frame.normal() - frame.tangent() * 2.0).normalize(),
            WedgeHeading::West => (frame.normal() + frame.tangent() * 2.0).normalize(),
        }
    }

    fn emit_quad_prism(
        &self,
        bot: (f32, f32, f32, f32),
        top: (f32, f32, f32, f32),
        y_span: (f32, f32),
        frame: &SurfaceFrame,
        color: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let ((bu0, bu1, bv0, bv1), (tu0, tu1, tv0, tv1), (y0, y1)) = (bot, top, y_span);
        let [b0, b1, b2, b3] = [
            frame.point_at(bu0, bv0, y0), frame.point_at(bu1, bv0, y0),
            frame.point_at(bu1, bv1, y0), frame.point_at(bu0, bv1, y0),
        ];
        let [t0, t1, t2, t3] = [
            frame.point_at(tu0, tv0, y1), frame.point_at(tu1, tv0, y1),
            frame.point_at(tu1, tv1, y1), frame.point_at(tu0, tv1, y1),
        ];
        if self.tier.capped_top() {
            target.push_quad(Quad::new(t0, t1, t2, t3, frame.normal(), color));
        }
        target.push_quad(Quad::new(b0, b3, b2, b1, -frame.normal(), color));
        let sn = self.slope_normal(frame);
        let (ns, nn, nw, ne) = match self.heading {
            WedgeHeading::North => (sn, frame.bitangent(), -frame.tangent(), frame.tangent()),
            WedgeHeading::South => (-frame.bitangent(), sn, -frame.tangent(), frame.tangent()),
            WedgeHeading::East => (-frame.bitangent(), frame.bitangent(), sn, frame.tangent()),
            WedgeHeading::West => (-frame.bitangent(), frame.bitangent(), -frame.tangent(), sn),
        };
        target.push_quad(Quad::new(b0, b1, t1, t0, ns, color));
        target.push_quad(Quad::new(t3, t2, b2, b3, nn, color));
        target.push_quad(Quad::new(b3, b0, t0, t3, nw, color));
        target.push_quad(Quad::new(b1, b2, t2, t1, ne, color));
    }
}

impl VoxelShape for SteepWedge {
    fn elevation_at(&self, local_u: f32, local_v: f32) -> f32 {
        self.tier.scaled_height(self.heading.elevation_at(local_u, local_v))
    }

    fn flat_base_envelope(&self) -> bool {
        false
    }

    fn shape_color(&self) -> Vec3 {
        Vec3::new(0.24, 0.27, 0.32)
    }

    fn rotate_quarter(&mut self) {
        self.heading = self.heading.rotated_ccw();
    }

    fn emit_shape(
        &self,
        cell: GridCell,
        base_elevation: f32,
        frame: &SurfaceFrame,
        color: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let (b_frac, t_frac) = self.tier.fraction_range();
        let bot = self.uv_strip(cell, b_frac);
        let top = self.uv_strip(cell, t_frac);
        self.emit_quad_prism(bot, top, (base_elevation, base_elevation + GridCell::SPAN), frame, color, target);
    }
}

/// Steep 2:1 faceted triangular corner wedge bridging adjacent `SteepWedge` nose facets (`1` field).
pub struct SteepCornerWedge {
    heading: CornerHeading,
}

impl SteepCornerWedge {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: CornerHeading) -> Self {
        Self { heading }
    }
}

impl VoxelShape for SteepCornerWedge {
    fn elevation_at(&self, local_u: f32, local_v: f32) -> f32 {
        (self.heading.ridge_elevation(local_u, local_v) * 2.0).clamp(0.0, 1.0) * GridCell::SPAN
    }

    fn flat_base_envelope(&self) -> bool {
        false
    }

    fn shape_color(&self) -> Vec3 {
        Vec3::new(0.22, 0.25, 0.30)
    }

    fn rotate_quarter(&mut self) {
        self.heading = self.heading.rotated_ccw();
    }

    fn emit_shape(
        &self,
        cell: GridCell,
        base_elevation: f32,
        frame: &SurfaceFrame,
        color: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let [b0, b1, b2, b3] = cell.corner_points(frame, base_elevation);
        let [t0, t1, t2, t3] = cell.corner_points(frame, base_elevation + GridCell::SPAN);
        let ((b_pk, b_1, b_2), (t_pk, t_1_full, t_2_full), w1, w2) = match self.heading {
            CornerHeading::NorthEast => ((b2, b1, b3), (t2, t1, t3), frame.tangent(), frame.bitangent()),
            CornerHeading::NorthWest => ((b3, b2, b0), (t3, t2, t0), frame.bitangent(), -frame.tangent()),
            CornerHeading::SouthEast => ((b1, b0, b2), (t1, t0, t2), -frame.bitangent(), frame.tangent()),
            CornerHeading::SouthWest => ((b0, b3, b1), (t0, t3, t1), -frame.tangent(), -frame.bitangent()),
        };
        let t_1 = t_pk.lerp(t_1_full, 0.5);
        let t_2 = t_pk.lerp(t_2_full, 0.5);
        let diag_norm = ((frame.normal() * 0.5) - (w1 + w2)).normalize_or_zero();

        target.push_quad(Quad::new(t_1, t_pk, t_2, t_2, frame.normal(), color));
        target.push_quad(Quad::new(b_2, b_pk, b_1, b_1, -frame.normal(), color));
        target.push_quad(Quad::new(b_1, b_pk, t_pk, t_1, w1, color));
        target.push_quad(Quad::new(b_pk, b_2, t_2, t_pk, w2, color));
        target.push_quad(Quad::new(b_2, b_1, t_1, t_2, diag_norm, color));
    }
}
