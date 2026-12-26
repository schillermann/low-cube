use glam::Vec3;
use voxel_prism::{HologramProjection, MeshTarget, Quad};
use crate::{HoloAuraTarget, LuminanceHarvestTarget, PointLightCluster, QuadBatch};

fn unit_axis_quad(glow: f32) -> Quad {
    Quad::glowing(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.5, 0.0, 0.0),
        Vec3::new(0.5, 0.0, 0.5),
        Vec3::new(0.0, 0.0, 0.5),
        Vec3::Y,
        Vec3::new(0.98, 0.80, 0.22),
        glow,
    )
}

fn subgrid_quad(glow: f32) -> Quad {
    Quad::glowing(
        Vec3::new(0.03, 0.01, 0.03),
        Vec3::new(0.17, 0.01, 0.03),
        Vec3::new(0.17, 0.01, 0.17),
        Vec3::new(0.03, 0.01, 0.17),
        Vec3::Y,
        Vec3::new(0.22, 0.94, 0.98),
        glow,
    )
}

#[test]
fn test_quad_batch_packs_steady_axis_quad_and_keeps_hologram_unpacked_with_gpu_flag() {
    let mut batch = QuadBatch::empty();
    batch.push_quad(unit_axis_quad(0.88));
    assert_eq!(batch.packed_slice().len(), 1, "Steady axis-aligned radiant quad must pack cleanly");
    assert!(batch.free_slice().is_empty());

    HologramProjection::new(&mut batch).push_quad(unit_axis_quad(0.88));
    assert_eq!(batch.packed_slice().len(), 1, "Holographic quad must never be packed into static PackedQuad");
    assert_eq!(batch.free_slice().len(), 1);
    assert!(batch.free_slice()[0].holographic(), "Holographic FreeQuad must set color_pad[3] flag");
}

#[test]
fn test_quad_batch_keeps_steady_subgrid_quad_unflagged_in_free_buffer() {
    let mut batch = QuadBatch::empty();
    batch.push_quad(subgrid_quad(0.72));
    assert!(batch.packed_slice().is_empty());
    assert_eq!(batch.free_slice().len(), 1);
    assert!(!batch.free_slice()[0].holographic(), "Steady physical sub-grid block detail must not set holo flag");
}

#[test]
fn test_luminance_harvest_excludes_holograms_while_holo_aura_exclusively_harvests_them() {
    let mut phys_lights = PointLightCluster::centered_on(Vec3::ZERO);
    let mut batch = QuadBatch::empty();
    {
        let mut harvest = LuminanceHarvestTarget::new(&mut batch, &mut phys_lights);
        HologramProjection::new(&mut harvest).push_quad(subgrid_quad(0.94));
    }
    assert_eq!(phys_lights.active_count(), 0, "LuminanceHarvestTarget must ignore holographic projections");

    let mut aura_lights = PointLightCluster::centered_on(Vec3::ZERO);
    {
        let mut aura = HoloAuraTarget::new(&mut batch, &mut aura_lights);
        aura.push_quad(subgrid_quad(0.88));
    }
    assert_eq!(aura_lights.active_count(), 0, "HoloAuraTarget must ignore steady physical glowing blocks");
    {
        let mut aura = HoloAuraTarget::new(&mut batch, &mut aura_lights);
        HologramProjection::new(&mut aura).push_quad(subgrid_quad(0.94));
    }
    assert_eq!(aura_lights.active_count(), 1, "HoloAuraTarget must harvest explicit holographic projections");
}
