use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::aerospace_hull::HullCladding;
use super::cell::GridCell;
use super::cuboid::CuboidShape;
use super::shape::VoxelShape;

const PANEL_SEAM_WIDTH: f32 = 0.013;
const MIN_FRAMED_INRADIUS: f32 = 0.095;
const MAX_INSET_RATIO: f32 = 0.16;
const CAP_PANEL_TONE: Vec3 = Vec3::new(0.84, 0.87, 0.91);
const WALL_PANEL_TONE: Vec3 = Vec3::new(0.76, 0.79, 0.84);
const SEAM_BORDER_TONE: Vec3 = Vec3::new(0.36, 0.39, 0.44);

/// Focused 1-method contract emitting a single coplanar alloy skin facet into a `MeshTarget`.
trait AlloyFacet {
    fn emit(&self, target: &mut dyn MeshTarget);
}

/// Coplanar aerospace hull facet emitting a smooth inset panel framed by crisp border seams (`4` fields).
#[derive(Clone, Copy)]
struct PanelSeamFacet {
    verts: [Vec3; 4],
    normal: Vec3,
    panel_tone: Vec3,
    seam_tone: Vec3,
}

impl PanelSeamFacet {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(verts: [Vec3; 4], normal: Vec3, panel_tone: Vec3, seam_tone: Vec3) -> Self {
        Self { verts, normal, panel_tone, seam_tone }
    }

    fn emit_flat(&self, target: &mut dyn MeshTarget) {
        target.push_quad(Quad::new(
            self.verts[0],
            self.verts[1],
            self.verts[2],
            self.verts[3],
            self.normal,
            self.panel_tone,
        ));
    }

    fn emit_framed(&self, centroid: Vec3, min_inradius: f32, target: &mut dyn MeshTarget) {
        let ratio = (PANEL_SEAM_WIDTH / min_inradius).min(MAX_INSET_RATIO);
        let inner = [
            self.verts[0] + (centroid - self.verts[0]) * ratio,
            self.verts[1] + (centroid - self.verts[1]) * ratio,
            self.verts[2] + (centroid - self.verts[2]) * ratio,
            self.verts[3] + (centroid - self.verts[3]) * ratio,
        ];
        target.push_quad(Quad::new(inner[0], inner[1], inner[2], inner[3], self.normal, self.panel_tone));
        for k in 0..4 {
            let next = (k + 1) % 4;
            if (self.verts[next] - self.verts[k]).length_squared() > 1e-6 {
                target.push_quad(Quad::new(
                    self.verts[k],
                    self.verts[next],
                    inner[next],
                    inner[k],
                    self.normal,
                    self.seam_tone,
                ));
            }
        }
    }
}

impl AlloyFacet for PanelSeamFacet {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let mut sum = Vec3::ZERO;
        let mut unique = 0u32;
        for k in 0..4 {
            let prev = (k + 3) % 4;
            if (self.verts[k] - self.verts[prev]).length_squared() > 1e-6 {
                sum += self.verts[k];
                unique += 1;
            }
        }
        if unique < 3 {
            self.emit_flat(target);
            return;
        }
        let centroid = sum / (unique as f32);
        let mut min_dist = f32::INFINITY;
        for k in 0..4 {
            let next = (k + 1) % 4;
            let edge = self.verts[next] - self.verts[k];
            let len = edge.length();
            if len > 1e-4 {
                let dist = (centroid - self.verts[k]).cross(edge).length() / len;
                min_dist = min_dist.min(dist);
            }
        }
        if !min_dist.is_finite() || min_dist < MIN_FRAMED_INRADIUS {
            self.emit_flat(target);
        } else {
            self.emit_framed(centroid, min_dist, target);
        }
    }
}

/// Pure-OOP `MeshTarget` decorator framing every emitted alloy voxel facet with coplanar panel seams (`4` fields).
struct AlloyPanelTarget<'a> {
    inner: &'a mut dyn MeshTarget,
    up: Vec3,
    panel_tones: (Vec3, Vec3),
    seam_tone: Vec3,
}

impl<'a> AlloyPanelTarget<'a> {
    const fn new(inner: &'a mut dyn MeshTarget, up: Vec3, panel_tones: (Vec3, Vec3), seam_tone: Vec3) -> Self {
        Self { inner, up, panel_tones, seam_tone }
    }
}

impl MeshTarget for AlloyPanelTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let (cap, wall) = self.panel_tones;
        let up = self.up;
        let seam = self.seam_tone;
        quad.transfer(|v0, v1, v2, v3, norm, _| {
            let tone = if norm.dot(up) > 0.25 { cap } else { wall };
            PanelSeamFacet::new([v0, v1, v2, v3], norm, tone, seam).emit(self.inner);
        });
    }
}

/// Pure-OOP Earth-native smooth aerospace alloy panel `HullCladding` (`0` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct AlloyPanelCladding;

impl AlloyPanelCladding {
    /// Primary constructor initializing smooth alloy aerospace panel cladding.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl HullCladding for AlloyPanelCladding {
    fn emit_cube(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.emit_shaped(&CuboidShape::full_cube(), cell, floor_elev, frame, target);
    }

    fn emit_shaped(
        &self,
        inner: &dyn VoxelShape,
        cell: GridCell,
        floor_elev: f32,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let mut paneled = AlloyPanelTarget::new(
            target,
            frame.normal(),
            (CAP_PANEL_TONE, WALL_PANEL_TONE),
            SEAM_BORDER_TONE,
        );
        inner.emit_shape(cell, floor_elev, frame, WALL_PANEL_TONE, &mut paneled);
        if inner.flat_base_envelope() {
            let [b0, b1, b2, b3] = cell.corner_points(frame, floor_elev);
            paneled.push_quad(Quad::new(b0, b3, b2, b1, -frame.normal(), WALL_PANEL_TONE));
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use super::super::aerospace_hull::AerospacePlating;
    use crate::block::{BlockMedium, CoatedMeshTarget, GridCell, HullPlate, SurfaceCoat, WedgeHeading};
    use crate::frame::SurfaceFrame;
    use crate::{MeshTarget, Quad};

    struct PanelAudit {
        colors: Vec<Vec3>,
    }

    impl PanelAudit {
        const fn empty() -> Self {
            Self { colors: Vec::new() }
        }
    }

    impl MeshTarget for PanelAudit {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|_, _, _, _, _, col| self.colors.push(col));
        }
    }

    #[test]
    fn alloy_hull_cube_emits_framed_satin_panels_without_hex_bloat() {
        let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 8.0);
        let cell = GridCell::new(0, 0);
        let mut audit = PanelAudit::empty();
        AerospacePlating::new(BlockMedium::AlloyHull, false).emit_cube(cell, 0.0, &frame, &mut audit);
        assert_eq!(audit.colors.len(), 30, "AlloyHull cube must emit 6 framed panel faces (6 centers + 24 seam strips)");
        let panels = audit.colors.iter().filter(|c| c.x > 0.70 && c.y > 0.74 && c.z > 0.80).count();
        let seams = audit.colors.iter().filter(|c| c.x < 0.42 && c.y < 0.44 && c.z < 0.48).count();
        assert_eq!(panels, 6);
        assert_eq!(seams, 24);
    }

    #[test]
    fn coated_alloy_hull_plate_renders_smooth_ceramic_white_and_cobalt_seams() {
        let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 8.0);
        let cell = GridCell::new(0, 0);
        let plate = HullPlate::new(WedgeHeading::North);
        let mut white = PanelAudit::empty();
        AerospacePlating::new(BlockMedium::AlloyHull, false).emit_shaped(
            &plate,
            cell,
            0.0,
            &frame,
            &mut CoatedMeshTarget::new(&mut white, SurfaceCoat::CeramicWhite),
        );
        assert!(white.colors.len() <= 20, "Smooth AlloyHull plate must stay compact, got {} quads", white.colors.len());
        let bright = white.colors.iter().filter(|c| c.x > 0.78 && c.y > 0.79 && c.z > 0.81).count();
        let seam = white.colors.iter().filter(|c| c.x > 0.55 && c.x < 0.68).count();
        assert!(bright >= 2 && seam >= 8, "CeramicWhite AlloyHull plate must show bright panels and crisp seams");

        let mut blue = PanelAudit::empty();
        AerospacePlating::new(BlockMedium::AlloyHull, false).emit_shaped(
            &plate,
            cell,
            0.0,
            &frame,
            &mut CoatedMeshTarget::new(&mut blue, SurfaceCoat::HullBlue),
        );
        assert!(blue.colors.iter().all(|c| c.z > c.x * 2.5), "HullBlue AlloyHull plate must stay saturated UNN blue");
    }

    #[test]
    #[should_panic(expected = "AerospacePlating requires an aerospace hull medium")]
    fn aerospace_plating_fails_fast_on_non_aerospace_medium() {
        let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 8.0);
        let mut audit = PanelAudit::empty();
        AerospacePlating::new(BlockMedium::TurfEarth, false).emit_cube(GridCell::new(0, 0), 0.0, &frame, &mut audit);
    }
}
