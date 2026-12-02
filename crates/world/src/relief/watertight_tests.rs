use glam::Vec3;
use crate::block::GridCell;
use crate::frame::SurfaceFrame;
use crate::topology::ClimateZone;
use crate::{MeshTarget, Quad};
use super::{ReliefElevation, ReliefFacet, ReliefPalette, TerracedRelief};

struct QuadLedger {
    quads: Vec<Quad>,
}

impl QuadLedger {
    fn new() -> Self {
        Self { quads: Vec::new() }
    }
}

impl MeshTarget for QuadLedger {
    fn push_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }
}

struct TestReliefGrid(fn(i32, i32) -> i32);

impl ReliefElevation for TestReliefGrid {
    fn elevation_at(&self, u: i32, v: i32) -> i32 {
        (self.0)(u, v)
    }

    fn surface_height_at(&self, u: f32, v: f32) -> f32 {
        (self.0)(u as i32, v as i32) as f32
    }
}

#[test]
fn test_stacked_cubes_adjacent_to_ramp_wedge_seals_lower_cube() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let facet = ReliefFacet::new();
    let mut collector = QuadLedger::new();
    let palette = ReliefPalette::for_zone(ClimateZone::Temperate);

    // Cell (0, 0) has height 2 (two stacked Full-Cubes).
    // Cell (1, 0) has height 1 and slopes North towards (1, 1) which has height 0.
    let relief = TestReliefGrid(|u, v| {
        if (u, v) == (0, 0) {
            2
        } else if (u, v) == (1, 0) {
            1
        } else if (u, v) == (1, 1) {
            0
        } else {
            2
        }
    });

    let cell = GridCell::new(0, 0);
    facet.emit_facet(cell, &frame, &relief, 16, &palette, &mut collector);

    // Find the East wall quad (normal along Vec3::X, tangent)
    let east_wall = collector
        .quads
        .iter()
        .find(|q| q.transfer(|_, _, _, _, norm, _| norm.dot(Vec3::X) > 0.9))
        .expect("Cell (0, 0) must emit East wall facing cell (1, 0)");

    let min_elevation = east_wall.transfer(|v0, v1, v2, v3, _, _| {
        [frame.height_of(v0), frame.height_of(v1), frame.height_of(v2), frame.height_of(v3)]
            .into_iter()
            .fold(f32::MAX, f32::min)
    });

    // The East wall must reach down to 0.0 (the ramp's low edge) to seal the lower cube
    assert!(
        min_elevation <= 0.001,
        "East wall must extend down to elevation 0.0 to seal interior of lower Full-Cube, observed min_elevation = {min_elevation}"
    );
}

#[test]
fn test_ramp_wedge_seals_against_higher_neighbor() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let facet = ReliefFacet::new();
    let mut collector = QuadLedger::new();
    let palette = ReliefPalette::for_zone(ClimateZone::Temperate);

    // Cell (0, 0) has height 3 (three Full-Cubes high).
    // South neighbor (0, -1) has height 1 and slopes East towards (1, -1) which has height 0.
    let relief = TestReliefGrid(|u, v| {
        if (u, v) == (0, 0) {
            3
        } else if (u, v) == (0, -1) {
            1
        } else if (u, v) == (1, -1) {
            0
        } else {
            3
        }
    });

    let cell = GridCell::new(0, 0);
    facet.emit_facet(cell, &frame, &relief, 16, &palette, &mut collector);

    // Find the South wall quad (normal along -Vec3::Z, -bitangent)
    let south_wall = collector
        .quads
        .iter()
        .find(|q| q.transfer(|_, _, _, _, norm, _| norm.dot(-Vec3::Z) > 0.9))
        .expect("Cell (0, 0) must emit South wall facing cell (0, -1)");

    let min_elevation = south_wall.transfer(|v0, v1, v2, v3, _, _| {
        [frame.height_of(v0), frame.height_of(v1), frame.height_of(v2), frame.height_of(v3)]
            .into_iter()
            .fold(f32::MAX, f32::min)
    });

    // The South wall must reach down to 0.0 at the low corner of the ramp wedge
    assert!(
        min_elevation <= 0.001,
        "South wall must extend down to elevation 0.0 to follow ramp wedge slope, observed min_elevation = {min_elevation}"
    );
}

#[test]
fn test_single_full_cube_adjacent_to_ramp_wedge_seals_cube_wall() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let facet = ReliefFacet::new();
    let mut collector = QuadLedger::new();
    let palette = ReliefPalette::for_zone(ClimateZone::Temperate);

    // Cell (0, 0) has height 1 (single Full-Cube, with cliff at (0, 1) of height 2).
    // Cell (1, 0) has height 1 and slopes North towards (1, 1) which has height 0.
    let relief = TestReliefGrid(|u, v| {
        if (u, v) == (0, 1) {
            2
        } else if (u, v) == (1, 1) {
            0
        } else {
            1
        }
    });

    let cell = GridCell::new(0, 0);
    facet.emit_facet(cell, &frame, &relief, 16, &palette, &mut collector);

    // Find the East wall quad (normal along Vec3::X, tangent)
    let east_wall = collector
        .quads
        .iter()
        .find(|q| q.transfer(|_, _, _, _, norm, _| norm.dot(Vec3::X) > 0.9))
        .expect("Cell (0, 0) must emit East wall facing Ramp-Wedge neighbor cell (1, 0)");

    let min_elevation = east_wall.transfer(|v0, v1, v2, v3, _, _| {
        [frame.height_of(v0), frame.height_of(v1), frame.height_of(v2), frame.height_of(v3)]
            .into_iter()
            .fold(f32::MAX, f32::min)
    });

    // The East wall must reach down to 0.0 (the ramp's low edge) to seal the cube interior
    assert!(
        min_elevation <= 0.001,
        "East wall must extend down to elevation 0.0 to seal interior of Full-Cube, observed min_elevation = {min_elevation}"
    );
}

#[test]
fn test_floating_lateral_block_dig_animation_on_floating_block_not_ground() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let facet = ReliefFacet::new();
    let palette = ReliefPalette::for_zone(ClimateZone::Temperate);
    let mut terraced = TerracedRelief::in_span(Box::new(TestReliefGrid(|_, _| 0)), 16);

    // Place a floating block at (0, 0) at base = 1.0 (air in 0.0..1.0 above ground 0.0)
    assert!(terraced.stack_molded_cell(0, 0, 1.0, crate::RawAtom::turf_cube()));
    let mut idle_col = QuadLedger::new();
    facet.emit_facet(GridCell::new(0, 0), &frame, &terraced, 16, &palette, &mut idle_col);

    // Mark dig stage 2 on the floating block layer (1.0..1.5, midpoint = 1.25)
    terraced.mark_dig_layer(0, 0, 1.25, 2);
    let mut dug_col = QuadLedger::new();
    facet.emit_facet(GridCell::new(0, 0), &frame, &terraced, 16, &palette, &mut dug_col);

    let below_ground = dug_col.quads.iter().any(|q| q.transfer(|v0, v1, v2, v3, _, _| {
        [frame.height_of(v0), frame.height_of(v1), frame.height_of(v2), frame.height_of(v3)].into_iter().any(|h| h < -0.01)
    }));
    assert!(!below_ground, "Ground underneath a floating block must not show a recessed dig crater");
    assert!(dug_col.quads.len() >= 1 + 6 * 9, "Floating block itself must emit 9-quad 3D digging craters across all 6 faces");
}

#[test]
fn test_size_one_face_outer_sector_seam_remains_watertight() {
    use std::collections::HashMap;
    use crate::{Face, WorldSeed};
    use super::FacetedReliefFace;

    let face = FacetedReliefFace::seeded_in_zone(ClimateZone::Temperate, 64.0, 256, WorldSeed::new(31278086));
    let mut ledger = QuadLedger::new();
    // Adjacent sectors (su=4, sv=11) and (su=5, sv=11) straddling x = -24.0 (dist 4 vs dist 3 from face center)
    face.emit_terrain_patch(11 * 16 + 4, &mut ledger);
    face.emit_terrain_patch(11 * 16 + 5, &mut ledger);

    let quant = |p: Vec3| -> (i32, i32, i32) {
        ((p.x * 100.0).round() as i32, (p.y * 100.0).round() as i32, (p.z * 100.0).round() as i32)
    };
    let mut edges: HashMap<((i32, i32, i32), (i32, i32, i32)), usize> = HashMap::new();
    for q in &ledger.quads {
        q.transfer(|v0, v1, v2, v3, _, _| {
            for (a, b, c) in [(v0, v1, v2), (v0, v2, v3)] {
                if (b - a).cross(c - a).length_squared() < 1e-8 {
                    continue;
                }
                for (p, r) in [(a, b), (b, c), (c, a)] {
                    let (qp, qr) = (quant(p), quant(r));
                    if qp != qr {
                        let key = if qp < qr { (qp, qr) } else { (qr, qp) };
                        *edges.entry(key).or_insert(0) += 1;
                    }
                }
            }
        });
    }
    let seam_open = edges
        .iter()
        .filter(|&(&(a, b), &count)| count % 2 == 1 && (a.0 + 2400).abs() <= 2 && (b.0 + 2400).abs() <= 2)
        .count();
    assert_eq!(seam_open, 0, "Shared sector seam at x = -24.0 must have zero open edges");
}

