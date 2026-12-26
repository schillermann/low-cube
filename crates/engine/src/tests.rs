use std::time::Instant;
use glam::{Mat4, Vec3};
use voxel_prism::{
    BlockMedium, Brick8, BrickArena, BrickCell, BrickCoord, BrickVolume, CardinalTurn, CellCoord,
    LocalSlot, MachineKind, MeshTarget, ModuleSpan, ModuleSpec, Quad, RawAtom, ScalableKind,
    SpaceModule,
};
use crate::{
    ArenaNeighbors, BufferSlot, CubeFaceRay, FramePass, FrustumRayBasis, GpuPowerProfile,
    GreedyBrickQuads, LuminanceHarvestTarget, ModuleArchetypeBank, ModuleInstance, PacedCubemap,
    PackedQuad, PassDraft, PointLightCluster, PriorityUploadRing, QuadBatch, Rgb565Swatch,
    SkyCubeAtlas, SkyCubeCadence, SkyLutMedium, SkySightBasis, StagingTarget, StrictVramGuard,
    UploadBudgetRing, UploadRing, VacantNeighbors, VramAccount, VramLedger, MAX_POINT_LIGHTS,
    PCIE_FRAME_UPLOAD_CAP_BYTES, SKY_CUBE_FACES, SKY_CUBE_FACE_DIM, THINKPAD_VRAM_BUDGET_BYTES,
};

struct ByteCountStaging {
    written: usize,
    calls: usize,
}

impl StagingTarget for ByteCountStaging {
    fn write_chunk(&mut self, _slot: BufferSlot, _byte_offset: u64, payload: &[u8]) {
        self.written += payload.len();
        self.calls += 1;
    }
}

struct TestRayleighLut {
    sun: Vec3,
}

impl SkyLutMedium for TestRayleighLut {
    fn sample_sky_ray(&self, ray_dir: Vec3) -> [f32; 4] {
        let horizon = (1.0 - ray_dir.y.abs()).clamp(0.0, 1.0);
        let sun_glow = ray_dir.dot(self.sun).max(0.0);
        [0.18 + 0.55 * sun_glow, 0.42, 0.86 * (1.0 - 0.3 * horizon), 0.75]
    }
}

#[test]
fn test_packed_quad_is_exact_8_bytes_and_roundtrips_all_bitfields() {
    assert_eq!(core::mem::size_of::<PackedQuad>(), 8, "PackedQuad must be exact 8 Bytes (23x smaller than 184B)");
    let swatch = Rgb565Swatch::from_linear(Vec3::new(0.72, 0.78, 0.84)).code();
    let quad = PackedQuad::encoded([5, 12, 3], 2, [7, 3], 0b11_10_01_00, 1, swatch);
    quad.transfer(|coords, normal, span_m1, ao, tag, col| {
        assert_eq!(coords, [5, 12, 3]);
        assert_eq!(normal, 2);
        assert_eq!(span_m1, [7, 3]);
        assert_eq!(ao, 0b11_10_01_00);
        assert_eq!(tag, 1);
        assert_eq!(col, swatch);
    });
    let (corners, n) = quad.reconstruct_corners([4.0, -2.0, 8.0, 0.5]);
    assert_eq!(n, Vec3::Y);
    let cross = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize();
    assert!((cross - Vec3::Y).length() < 1e-5, "PackedQuad winding must match outward CCW normal");
}

#[test]
fn test_greedy_brick_quads_merges_512_solid_cubes_into_6_packed_quads_and_computes_corner_ao() {
    let mut brick = Brick8::empty();
    let titanium = BrickCell::RawAtom(RawAtom::full_cube(BlockMedium::TitaniumHull));
    for idx in 0..512u16 {
        let _ = brick.write_slot(LocalSlot::new(idx), titanium);
    }
    let mut quads = Vec::new();
    let mut modules = Vec::new();
    GreedyBrickQuads::new(&brick, BrickCoord::new(0, 0, 0), 0.0).extract(
        &VacantNeighbors::new(),
        &mut quads,
        &mut modules,
    );
    assert_eq!(quads.len(), 6, "512 uniform full-cubes in 8x8x8 Brick8 must merge into exact 6 8-Byte PackedQuads (48 B)");
    assert!(modules.is_empty());

    // Verify neighbor brick seam culling across two touching 8x8x8 bricks:
    let mut arena = BrickArena::untouched();
    for x in 0..16 {
        for z in 0..8 {
            for y in 0..8 {
                let _ = arena.place_atom(CellCoord::new(x, z, y), RawAtom::full_cube(BlockMedium::TitaniumHull));
            }
        }
    }
    let mut seam_quads = Vec::new();
    for bx in 0..2 {
        let bc = BrickCoord::new(bx, 0, 0);
        let b = arena.brick_at(bc).expect("brick present");
        GreedyBrickQuads::new(b, bc, 0.0).extract(&ArenaNeighbors::new(&arena, bc), &mut seam_quads, &mut modules);
    }
    assert_eq!(seam_quads.len(), 10, "Shared interior 8x8 brick face must be 100% culled (10 outer faces instead of 12)");

    // Verify 2-bit corner AO darkens concave L-step crease:
    let mut step_brick = Brick8::empty();
    for z in 0..4u8 {
        for x in 0..4u8 {
            let _ = step_brick.write_slot(LocalSlot::from_axes(x, z, 0), titanium);
        }
    }
    let _ = step_brick.write_slot(LocalSlot::from_axes(0, 0, 1), titanium);
    let mut ao_quads = Vec::new();
    GreedyBrickQuads::new(&step_brick, BrickCoord::new(0, 0, 0), 0.0).extract(
        &VacantNeighbors::new(),
        &mut ao_quads,
        &mut modules,
    );
    let has_occluded_corner = ao_quads.iter().any(|q| q.transfer(|_, n, _, ao, _, _| n == 2 && ao != 0xFF));
    assert!(has_occluded_corner, "Concave L-corner on +Y face must bake darkened 2-bit corner AO (< 0xFF)");
}

#[test]
fn test_greedy_brick_extraction_speed_and_module_anchor_routing() {
    let mut brick = Brick8::empty();
    let hull = BrickCell::RawAtom(RawAtom::full_cube(BlockMedium::TitaniumHull));
    let stone = BrickCell::RawAtom(RawAtom::full_cube(BlockMedium::CarbonSilicate));
    for lw in 0..4u8 {
        for lv in 0..8u8 {
            for lu in 0..8u8 {
                if !(2..6).contains(&lu) || !(2..6).contains(&lv) || lw == 0 {
                    let cell = if (lw & 1) == 0 { hull } else { stone };
                    let _ = brick.write_slot(LocalSlot::from_axes(lu, lv, lw), cell);
                }
            }
        }
    }
    let furnace = ModuleSpec::machine(MachineKind::ArcFurnace, CardinalTurn::from_code(0));
    let _ = brick.write_slot(LocalSlot::from_axes(3, 3, 1), BrickCell::ModuleAnchor(furnace));

    let mut quads = Vec::with_capacity(64);
    let mut modules = Vec::with_capacity(4);
    let start = Instant::now();
    for _ in 0..100 {
        quads.clear();
        modules.clear();
        GreedyBrickQuads::new(&brick, BrickCoord::new(0, 0, 0), 0.0).extract(
            &VacantNeighbors::new(),
            &mut quads,
            &mut modules,
        );
    }
    let avg_us = start.elapsed().as_secs_f64() * 1e6 / 100.0;
    assert!(!quads.is_empty() && quads.len() < 90, "Striped hollow courtyard must merge down < 90 quads, got {}", quads.len());
    assert_eq!(modules.len(), 1, "ModuleAnchor inside Brick8 must emit 1 hardware-instanced ModuleInstance");
    assert_eq!(modules[0].module(), SpaceModule::Machine(MachineKind::ArcFurnace));
    assert!(avg_us < 250.0, "GreedyBrickQuads must stay fast (<250us debug, ~15us release), got {avg_us:.2}us");
}

#[test]
fn test_all_11_space_module_archetypes_stay_under_150_triangles_and_scale_bht() {
    let bank = ModuleArchetypeBank::assembled();
    for code in 1..=11u8 {
        let Some(module) = SpaceModule::from_code(code) else {
            continue;
        };
        let slice = bank.slice_for(module);
        assert!(
            slice.triangle_count() >= 12 && slice.triangle_count() < 150,
            "{module:?} triangle count {} must stay strictly < 150",
            slice.triangle_count()
        );
    }
    let bell = ModuleSpec::scalable(ScalableKind::PropulsionBell, ModuleSpan::clamped(4, 2, 6), CardinalTurn::from_code(0));
    let inst = ModuleInstance::from_grid_anchor(CellCoord::new(2, 4, 0), bell, 0.0);
    let min_world = inst.model_matrix().transform_point3(Vec3::ZERO);
    let max_world = inst.model_matrix().transform_point3(Vec3::ONE);
    let span = (max_world - min_world).abs();
    assert!((span.x - 2.0).abs() < 1e-4 && (span.y - 3.0).abs() < 1e-4 && (span.z - 1.0).abs() < 1e-4);
}

#[test]
fn test_pcie_upload_budget_ring_caps_at_1_5_mb_per_frame_and_vram_stays_under_250_mb() {
    let mut ring = UploadBudgetRing::thinkpad_budget();
    let mut sink = ByteCountStaging { written: 0, calls: 0 };
    let four_mb = vec![0xABu8; 4 * 1024 * 1024];

    let f0 = ring.submit(BufferSlot::new(1), 0, &four_mb, &mut sink);
    assert_eq!(f0, PCIE_FRAME_UPLOAD_CAP_BYTES, "Frame 0 must cap PCIe upload strictly at 1.5 MB (1,572,864 B)");
    assert_eq!(ring.remaining_frame_bytes(), 0);
    assert_eq!(ring.queued_backlog_bytes(), four_mb.len() - PCIE_FRAME_UPLOAD_CAP_BYTES);

    let f1 = ring.begin_frame(&mut sink);
    assert_eq!(f1, PCIE_FRAME_UPLOAD_CAP_BYTES, "Frame 1 must drain at most 1.5 MB");
    let f2 = ring.begin_frame(&mut sink);
    assert_eq!(f2, four_mb.len() - 2 * PCIE_FRAME_UPLOAD_CAP_BYTES, "Frame 2 must finish remaining 1.0 MB cleanly");
    assert_eq!(ring.queued_backlog_bytes(), 0);
    assert_eq!(sink.written, four_mb.len());

    // Verify full ThinkPad T480 1080p scene VRAM stays well below 250 MB:
    let mut vram = StrictVramGuard::new(VramLedger::thinkpad_250mb());
    vram.credit_allocation(1920 * 1080 * 4); // 1080p Depth32Float (8.3 MB)
    vram.credit_allocation(1024 * 1024 * 4); // 1024^2 Sun Shadow (4.2 MB)
    vram.credit_allocation(128 * 64 * 4);    // 128x64 Sky LUT (32 KB)
    vram.credit_allocation(240 * 160 * 10 * 4); // Monitor Atlas + Tile (1.5 MB)
    vram.credit_allocation(2_000_000 * 8);   // 2,000,000 PackedQuads (16.0 MB)
    assert!(vram.within_budget());
    assert!(vram.live_bytes() < THINKPAD_VRAM_BUDGET_BYTES / 6, "ThinkPad scene VRAM must stay < 42 MB (<< 250 MB)");
}

#[test]
fn test_paced_sky_cubemap_and_point_light_16_cap_and_gpu_profiles() {
    let mut lut = PacedCubemap::cold();
    assert_eq!(lut.dimensions(), (SKY_CUBE_FACE_DIM, SKY_CUBE_FACE_DIM, SKY_CUBE_FACES));
    assert_eq!(SkyCubeAtlas::texel_bytes(&lut).len(), 32 * 32 * 6 * 4);
    let medium = TestRayleighLut { sun: Vec3::new(0.6, 0.8, 0.0).normalize() };
    assert!(lut.refresh_paced(0.0, [1, 2, 3, 4], &medium), "Cold cubemap must bake all 6 faces immediately");
    assert!(!lut.refresh_paced(0.04, [1, 2, 3, 4], &medium), "Paced cubemap must skip bake before 1/6 interval");
    assert!(lut.refresh_paced(0.09, [1, 2, 3, 4], &medium), "Paced cubemap must refresh one face per slice");
    assert!(lut.refresh_paced(0.10, [9, 2, 3, 4], &medium), "Signature shift must rebake immediately");

    let expected_axes = [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z];
    for (face, axis) in expected_axes.into_iter().enumerate() {
        assert!((CubeFaceRay::new(face as u32, 0.0, 0.0).unit_direction() - axis).length() < 1e-5);
    }

    let mut batch = QuadBatch::empty();
    let mut cluster = PointLightCluster::centered_on(Vec3::ZERO);
    {
        let mut decorated = LuminanceHarvestTarget::new(&mut batch, &mut cluster);
        for i in 0..24 {
            let x = (i as f32) * 2.0;
            decorated.push_quad(Quad::glowing(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(x + 0.5, 0.0, 0.0),
                Vec3::new(x + 0.5, 0.5, 0.0),
                Vec3::new(x, 0.5, 0.0),
                Vec3::Z,
                Vec3::new(1.0, 0.8, 0.4),
                1.85,
            ));
        }
    }
    assert_eq!(cluster.active_count(), MAX_POINT_LIGHTS, "LuminanceHarvestTarget must cap active lights at 16");
    assert_eq!(GpuPowerProfile::from_token("mx150"), Some(GpuPowerProfile::DiscreteHighPerformance));
    assert_eq!(GpuPowerProfile::from_token("low"), Some(GpuPowerProfile::IntegratedLowPower));
    assert_eq!(
        GpuPowerProfile::DiscreteHighPerformance.paced_present_mode(&[wgpu::PresentMode::Immediate, wgpu::PresentMode::Fifo]),
        wgpu::PresentMode::Fifo
    );
}

#[test]
fn test_priority_upload_ring_seals_interactive_edits_and_draft_exceeds_2048_patches() {
    struct SealedSink { bytes: usize, sealed: Vec<BufferSlot> }
    impl StagingTarget for SealedSink {
        fn write_chunk(&mut self, _: BufferSlot, _: u64, payload: &[u8]) { self.bytes += payload.len(); }
        fn seal_slot(&mut self, slot: BufferSlot) { self.sealed.push(slot); }
    }
    let mut sink = SealedSink { bytes: 0, sealed: Vec::new() };
    let mut ring = PriorityUploadRing::new(UploadBudgetRing::with_cap(1_024), 256);
    ring.submit(BufferSlot::new(1), 0, &vec![1u8; 800], &mut sink);
    assert_eq!(sink.sealed, vec![BufferSlot::new(1)]);
    ring.submit(BufferSlot::new(2), 0, &vec![2u8; 600], &mut sink);
    assert_eq!(sink.sealed, vec![BufferSlot::new(1)], "Partial streaming slot must not seal before final byte");
    ring.submit_interactive(BufferSlot::new(3), &vec![3u8; 128], &mut sink);
    assert_eq!(ring.begin_frame(&mut sink), 504);
    assert_eq!(sink.sealed, vec![BufferSlot::new(1), BufferSlot::new(3), BufferSlot::new(2)]);

    let mut draft = PassDraft::empty();
    for i in 1..=3_000u32 {
        draft.draw_packed_quads(BufferSlot::new(i), 4, [0.0, 0.0, 0.0, 0.25]);
    }
    draft.draw_free_quads(BufferSlot::new(3_001), 12);
    assert_eq!(draft.camera_spans()[0].ops().len(), 3_001, "Storage patch belt must retain all >2048 terrain + actor draws");
}

#[test]
fn test_frustum_ray_basis_never_inverts_sky_across_all_six_orientations() {
    let eye = Vec3::new(14.0, 65.5, -18.0);
    let proj = Mat4::perspective_rh(65.0_f32.to_radians(), 16.0 / 9.0, 0.03, 65_536.0);
    for (fwd, up) in [
        (Vec3::X, Vec3::Y),
        (Vec3::NEG_X, Vec3::Y),
        (Vec3::Z, Vec3::Y),
        (Vec3::NEG_Z, Vec3::Y),
        (Vec3::Y, Vec3::NEG_Z),
        (Vec3::NEG_Y, Vec3::Z),
    ] {
        let vp = proj * Mat4::look_to_rh(eye, fwd, up);
        let (basis, extracted_eye) = FrustumRayBasis::from_view_proj(vp);
        let right = fwd.cross(up);
        assert!((extracted_eye - eye).length() < 1e-2, "Extracted eye must match camera origin");
        assert!(basis.ray_at(0.0, 0.0).dot(fwd) > 0.999, "Center sky ray must point along +forward, never inverted");
        assert!(basis.ray_at(0.0, 1.0).dot(up) > 0.35, "Top sky ray must point toward +up");
        assert!(basis.ray_at(1.0, 0.0).dot(right) > 0.35, "Right sky ray must point toward +right");
    }
}

#[test]
fn test_axis_quad_pack_keeps_triangular_slope_walls_in_free_quads() {
    let mut batch = QuadBatch::empty();
    let (a, b, c) = (Vec3::new(0.5, 0.0, 0.0), Vec3::new(0.5, 0.0, 0.5), Vec3::new(0.5, 0.5, 0.5));
    batch.push_quad(voxel_prism::Quad::new(a, b, c, a, Vec3::X, Vec3::new(0.3, 0.6, 0.2)));
    assert!(batch.packed_slice().is_empty(), "Triangular slope side wall must never be inflated into a rectangular PackedQuad");
    assert_eq!(batch.free_slice().len(), 1, "Triangular slope side wall must stay in FreeQuad");
}
