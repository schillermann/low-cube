use glam::Vec3;
use crate::block::CoatedMeshTarget;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad, SurfaceCoat};
use super::super::super::cell::GridCell;
use super::super::super::mold::MoldArchetype;
use super::super::super::wedge::WedgeHeading;
use super::{RocketCameraMesh, SensorPodAxis};

struct ExtentProbe {
    min_pt: Vec3,
    max_pt: Vec3,
    glowing_quads: usize,
}

impl ExtentProbe {
    const fn empty() -> Self {
        Self {
            min_pt: Vec3::splat(f32::INFINITY),
            max_pt: Vec3::splat(f32::NEG_INFINITY),
            glowing_quads: 0,
        }
    }
}

impl MeshTarget for ExtentProbe {
    fn push_quad(&mut self, quad: Quad) {
        if quad.radiate(|g| g > 0.8) {
            self.glowing_quads += 1;
        }
        quad.transfer(|v0, v1, v2, v3, _, _| {
            for v in [v0, v1, v2, v3] {
                self.min_pt = self.min_pt.min(v);
                self.max_pt = self.max_pt.max(v);
            }
        });
    }
}

struct ToneAudit {
    matte: Vec<Vec3>,
    glowing: Vec<Vec3>,
}

impl ToneAudit {
    const fn empty() -> Self {
        Self { matte: Vec::new(), glowing: Vec::new() }
    }

    fn neutral_light_alloy(&self) -> bool {
        if self.matte.is_empty() || self.glowing.is_empty() {
            return false;
        }
        let all_neutral = self.matte.iter().all(|c| {
            let hi = c.x.max(c.y).max(c.z);
            let lo = c.x.min(c.y).min(c.z);
            (hi - lo) < 0.12
        });
        let has_light_body = self.matte.iter().any(|c| c.x > 0.72 && c.y > 0.75 && c.z > 0.80);
        all_neutral && has_light_body
    }

    fn tinted_cobalt(&self) -> bool {
        !self.matte.is_empty() && self.matte.iter().all(|c| c.z > c.x * 2.0)
    }

    fn same_optics(&self, other: &Self) -> bool {
        !self.glowing.is_empty() && self.glowing == other.glowing
    }
}

impl MeshTarget for ToneAudit {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        quad.transfer(|_, _, _, _, _, col| {
            if glow > 0.5 {
                self.glowing.push(col);
            } else {
                self.matte.push(col);
            }
        });
    }
}

#[test]
fn v1_rocket_camera_dome_is_exactly_half_block_tall_across_all_mounts() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::new(0, 0);
    let (mut nose, mut belly, mut side) = (ExtentProbe::empty(), ExtentProbe::empty(), ExtentProbe::empty());

    RocketCameraMesh::new(SensorPodAxis::NoseCone, false).emit(cell, 1.0, &frame, &mut nose);
    assert!((nose.min_pt.y - 1.0).abs() < 1e-4 && (nose.max_pt.y - 1.25).abs() < 1e-4);
    assert!(nose.glowing_quads >= 16);

    RocketCameraMesh::new(SensorPodAxis::BellyPod, false).emit(cell, 1.0, &frame, &mut belly);
    assert!((belly.max_pt.y - 1.50).abs() < 1e-4 && (belly.min_pt.y - 1.25).abs() < 1e-4);

    RocketCameraMesh::new(SensorPodAxis::SideFairing(WedgeHeading::South), false).emit(cell, 1.0, &frame, &mut side);
    assert!((side.min_pt.z - 0.0).abs() < 1e-4 && (side.max_pt.z - 0.25).abs() < 1e-4);
}

#[test]
fn v2_stealth_apex_camera_is_uniform_half_block_tall_across_all_mounts() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::new(0, 0);
    let (mut nose, mut belly, mut side) = (ExtentProbe::empty(), ExtentProbe::empty(), ExtentProbe::empty());

    RocketCameraMesh::for_archetype(MoldArchetype::SteppedStair, WedgeHeading::North).emit(cell, 1.0, &frame, &mut nose);
    assert!((nose.min_pt.y - 1.0).abs() < 1e-4 && (nose.max_pt.y - 1.25).abs() < 1e-4);
    assert!((nose.max_pt.x - nose.min_pt.x - 0.50).abs() < 1e-4 && nose.glowing_quads >= 8);

    RocketCameraMesh::for_archetype(MoldArchetype::PyramidApex, WedgeHeading::North).emit(cell, 0.0, &frame, &mut belly);
    assert!((belly.max_pt.y - 0.50).abs() < 1e-4 && (belly.min_pt.y - 0.25).abs() < 1e-4);
    assert!((belly.max_pt.x - belly.min_pt.x - 0.50).abs() < 1e-4 && belly.glowing_quads >= 8);

    RocketCameraMesh::for_archetype(MoldArchetype::ConvexRidge, WedgeHeading::South).emit(cell, 1.0, &frame, &mut side);
    assert!((side.min_pt.z - 0.0).abs() < 1e-4 && (side.max_pt.z - 0.25).abs() < 1e-4);
}

#[test]
fn bare_rocket_camera_emits_neutral_light_alloy_metal() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::new(0, 0);
    for arch in [MoldArchetype::FullCube, MoldArchetype::PyramidApex] {
        let mut bare = ToneAudit::empty();
        RocketCameraMesh::for_archetype(arch, WedgeHeading::North).emit(cell, 0.0, &frame, &mut bare);
        assert!(bare.neutral_light_alloy(), "Unpainted {arch:?} RocketCamera must be neutral light-grey alloy");
    }
}

#[test]
fn coated_rocket_camera_adopts_pigment_while_preserving_optics() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::new(0, 0);
    for arch in [MoldArchetype::FullCube, MoldArchetype::PyramidApex] {
        let mut bare = ToneAudit::empty();
        RocketCameraMesh::for_archetype(arch, WedgeHeading::North).emit(cell, 0.0, &frame, &mut bare);
        let mut painted = ToneAudit::empty();
        let mut target = CoatedMeshTarget::new(&mut painted, SurfaceCoat::HullBlue);
        RocketCameraMesh::for_archetype(arch, WedgeHeading::North).emit(cell, 0.0, &frame, &mut target);
        assert!(painted.tinted_cobalt(), "Coated {arch:?} RocketCamera must adopt HullBlue surface coat");
        assert!(painted.same_optics(&bare), "Sapphire optics & ruby tally RGBs must stay untinted");
    }
}
