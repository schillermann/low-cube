use glam::Vec3;
use engine::{
    CoarseMesh, CompositeMesh, GraphicPipeline, PlanetaryMesh, PointLightCluster, QuadBatch,
    SectorGridMesh, StreamingMesh,
};
use world::{MeadowRing, PlanetaryWorld, MEADOW_RING_SLOTS};
use crate::attire::SightMode;
use crate::avatar::Avatar;
use crate::menu::SessionModal;
use crate::surface::PlatformSurface;
use super::allowance::FrameAllowance;
use super::pass::ScenePass;
use super::radiance::{LocalRadianceRing, SceneRadiance};
use super::stage_cues::{
    CosmicCueStage, DynamicStage, HoloAuraStage, PhysicalFigureStage, StageLens,
};
use super::scene_actors::SceneFigures;
use super::vessel_stage::VesselStage;

/// Primary `wgpu` diurnal scene pass using `8-Byte` `PackedQuad`s, `16×16` sector grids, `VesselStage`, and `32³` radiance (`4` fields).
pub struct ShadedScenePass {
    pipeline: Box<dyn GraphicPipeline>,
    mesh: PlanetaryMesh,
    actors: SceneFigures,
    horizon: LocalRadianceRing,
}

impl ShadedScenePass {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn with_stage(
        pipeline: Box<dyn GraphicPipeline>,
        mesh: PlanetaryMesh,
        actors: SceneFigures,
        horizon: LocalRadianceRing,
    ) -> Self {
        Self { pipeline, mesh, actors, horizon }
    }

    pub fn new(
        pipeline: Box<dyn GraphicPipeline>,
        mesh: PlanetaryMesh,
        figures: StreamingMesh,
        meadow_ring: MeadowRing,
    ) -> Self {
        let actors = SceneFigures::new(
            figures,
            StreamingMesh::with_quad_capacity(1_024),
            VesselStage::empty(),
            PointLightCluster::centered_on(Vec3::ZERO),
        );
        Self::with_stage(pipeline, mesh, actors, LocalRadianceRing::new(meadow_ring, SceneRadiance::dormant()))
    }

    fn ensure_meadow_grid(&mut self, surface: &dyn PlatformSurface, meadow_idx: usize) {
        let empty = QuadBatch::empty();
        self.mesh.ensure_slice(meadow_idx, || surface.upload_mesh(&empty));
        if self.mesh.patch_at(meadow_idx, 0).is_some() {
            return;
        }
        let patches = (0..MEADOW_RING_SLOTS).map(|_| surface.upload_mesh(&empty)).collect();
        self.mesh.store_slice(meadow_idx, Box::new(SectorGridMesh::new(patches)));
        self.horizon.meadow_mut().invalidate_all();
    }

    fn populate_actors(
        &mut self,
        surface: &dyn PlatformSurface,
        world: &dyn PlanetaryWorld,
        avatar: &dyn Avatar,
        sight_scale: f32,
    ) {
        CosmicCueStage::new(HoloAuraStage::new(PhysicalFigureStage::new())).populate(
            StageLens::Live(sight_scale),
            surface,
            world,
            avatar,
            &mut self.actors,
        );
    }

    fn populate_sight_actors(
        &mut self,
        surface: &dyn PlatformSurface,
        world: &dyn PlanetaryWorld,
        avatar: &dyn Avatar,
        sight: SightMode,
        sight_scale: f32,
    ) {
        CosmicCueStage::new(HoloAuraStage::new(PhysicalFigureStage::new())).populate(
            StageLens::Capture(sight, sight_scale),
            surface,
            world,
            avatar,
            &mut self.actors,
        );
    }

    fn ensure_horizon_slices(&mut self, surface: &dyn PlatformSurface, world: &dyn PlanetaryWorld, mask: u32) {
        self.mesh.select_visible(mask);
        let mut missing = self.mesh.missing_slices(mask, world.face_count() * 2);
        while missing != 0 {
            let idx = missing.trailing_zeros() as usize;
            missing &= !(1u32 << idx);
            self.refresh_face_slice(surface, world, idx);
        }
    }
}

impl ScenePass for ShadedScenePass {
    fn select_visible(&mut self, mask: u32) {
        self.mesh.select_visible(mask);
    }

    fn reset_horizon(&mut self) {
        self.mesh.reset_uploaded();
        self.horizon.radiance_mut().mark_world_changed();
    }

    fn refresh_face_slice(&mut self, surface: &dyn PlatformSurface, world: &dyn PlanetaryWorld, idx: usize) {
        self.mesh.mark_uploaded(idx);
        let empty_init = QuadBatch::empty();
        self.mesh.ensure_slice(idx, || surface.upload_mesh(&empty_init));
        let patch_count = world.face_patch_count(idx);
        if patch_count > 0 {
            if idx == 0 {
                self.horizon.meadow_mut().invalidate_all();
            }
            let mut patch_buf = QuadBatch::with_quad_capacity(2_048);
            let mut patches = Vec::with_capacity(patch_count);
            for slot in 0..patch_count {
                patch_buf.clear();
                world.emit_face_patch(idx, slot, &mut patch_buf);
                patches.push(surface.upload_mesh(&patch_buf));
            }
            let prev = self.mesh.slice_at(idx);
            let _ = surface.replace_mesh(prev, &QuadBatch::empty());
            self.mesh.store_slice(idx, Box::new(SectorGridMesh::new(patches)));
            return;
        }
        let mut cpu_buf = QuadBatch::with_quad_capacity(65_536);
        world.emit_face(idx, &mut cpu_buf);
        let next = surface.replace_mesh(self.mesh.slice_at(idx), &cpu_buf);
        self.mesh.store_slice(idx, next);
    }

    fn refresh_meadow_slice(&mut self, surface: &dyn PlatformSurface, world: &dyn PlanetaryWorld, avatar: &dyn Avatar) {
        let meadow_idx = world.face_count() * 2;
        self.ensure_meadow_grid(surface, meadow_idx);
        self.horizon.meadow_mut().reopen();
        let mut patch_buf = QuadBatch::with_quad_capacity(2_048);
        while let Some(slot) = avatar.drain_meadow(world, self.horizon.meadow_mut(), &mut patch_buf) {
            if let Some(prev) = self.mesh.patch_at(meadow_idx, slot) {
                let next = surface.replace_mesh(prev, &patch_buf);
                self.mesh.store_patch(meadow_idx, slot, next);
            }
            patch_buf.clear();
        }
    }

    fn stream_meadow_slice(
        &mut self,
        surface: &dyn PlatformSurface,
        world: &dyn PlanetaryWorld,
        avatar: &dyn Avatar,
        reopen: bool,
    ) {
        if reopen {
            self.horizon.meadow_mut().reopen();
        }
        if !self.horizon.meadow_mut().streaming() {
            return;
        }
        let meadow_idx = world.face_count() * 2;
        self.ensure_meadow_grid(surface, meadow_idx);
        let allowance = FrameAllowance::micros(1_500);
        let mut patch_buf = QuadBatch::with_quad_capacity(2_048);
        for step in 0..4 {
            if step > 0 && !allowance.remaining() {
                break;
            }
            let Some(slot) = avatar.drain_meadow(world, self.horizon.meadow_mut(), &mut patch_buf) else {
                break;
            };
            if let Some(prev) = self.mesh.patch_at(meadow_idx, slot) {
                let next = surface.replace_mesh(prev, &patch_buf);
                self.mesh.store_patch(meadow_idx, slot, next);
            }
            patch_buf.clear();
        }
    }

    fn refresh_modified_face(&mut self, surface: &dyn PlatformSurface, world: &mut dyn PlanetaryWorld) {
        self.horizon.radiance_mut().mark_world_changed();
        let mut updated_patch = false;
        let mut patch_buf = QuadBatch::with_quad_capacity(2_048);
        while let Some((slice_idx, patch_slot)) = world.drain_modified_patch(&mut patch_buf) {
            if let Some(prev) = self.mesh.patch_at(slice_idx, patch_slot) {
                let next = surface.replace_mesh(prev, &patch_buf);
                self.mesh.store_patch(slice_idx, patch_slot, next);
                updated_patch = true;
            }
            patch_buf.clear();
        }
        if !world.pending_slices() {
            if !updated_patch && self.mesh.patch_at(0, 0).is_none() {
                let mut cpu_buf = QuadBatch::with_quad_capacity(65_536);
                let idx = world.emit_modified_face(&mut cpu_buf);
                self.mesh.mark_uploaded(idx);
                let next = surface.replace_mesh(self.mesh.slice_at(idx), &cpu_buf);
                self.mesh.store_slice(idx, next);
            }
            return;
        }
        while world.pending_slices() {
            let mut cpu_buf = QuadBatch::with_quad_capacity(65_536);
            if let Some(idx) = world.drain_modified_slice(&mut cpu_buf) {
                self.mesh.mark_uploaded(idx);
                let next = surface.replace_mesh(self.mesh.slice_at(idx), &cpu_buf);
                self.mesh.store_slice(idx, next);
            }
        }
    }

    fn capture_sight(
        &mut self,
        surface: &dyn PlatformSurface,
        (world, avatar): (&dyn PlanetaryWorld, &dyn Avatar),
        sight: SightMode,
        sight_scale: f32,
    ) -> Vec<Vec3> {
        let mask = avatar.visible_slices(world);
        self.ensure_horizon_slices(surface, world, mask);
        self.populate_sight_actors(surface, world, avatar, sight, sight_scale);
        let viewer = avatar.sight_cone_for_mode(sight).observe_from(|eye| eye);
        let radiance = self.horizon.radiance_mut().sync(surface, world, viewer, self.actors.steady_lights());
        use crate::rayleigh_shell::{EphemerisSync, SkyProjection, SolarSkyProjection};
        SolarSkyProjection::from_atlas(world.celestial_atlas())
            .project_from(viewer)
            .sync_pipeline(self.pipeline.as_ref());
        let composed = CompositeMesh::new(&self.mesh, &self.actors);
        surface.capture_sight_frame(
            self.pipeline.as_ref(),
            &composed,
            (self.actors.lights(), radiance),
            avatar,
            sight,
            sight.photo_label(),
        )
    }

    fn draw_frame(
        &mut self,
        surface: &dyn PlatformSurface,
        (world, avatar): (&dyn PlanetaryWorld, &dyn Avatar),
        modal: &dyn SessionModal,
        sight_scale: f32,
    ) {
        let t0 = std::time::Instant::now();
        let mask = avatar.visible_slices(world);
        self.ensure_horizon_slices(surface, world, mask);
        let t1 = std::time::Instant::now();
        self.populate_actors(surface, world, avatar, sight_scale);
        let t2 = std::time::Instant::now();
        let viewer = avatar.sight_cone().observe_from(|eye| eye);
        let radiance = self.horizon.radiance_mut().sync(surface, world, viewer, self.actors.steady_lights());
        let t3 = std::time::Instant::now();
        use crate::rayleigh_shell::{EphemerisSync, SkyProjection, SolarSkyProjection};
        SolarSkyProjection::from_atlas(world.celestial_atlas())
            .project_from(viewer)
            .sync_pipeline(self.pipeline.as_ref());
        let composed = CompositeMesh::new(&self.mesh, &self.actors);
        let coarse_terrain = CoarseMesh::new(&self.mesh, world.face_count() * 2);
        let coarse_composed = CompositeMesh::new(&coarse_terrain, &self.actors);
        surface.render_frame(
            self.pipeline.as_ref(),
            (&composed, &coarse_composed),
            (self.actors.lights(), radiance, self.actors.cockpit_screen()),
            avatar,
            modal,
        );
        let t4 = std::time::Instant::now();
        self.horizon.probe_mut().record(
            [
                t1.duration_since(t0).as_micros() as u64,
                t2.duration_since(t1).as_micros() as u64,
                t3.duration_since(t2).as_micros() as u64,
                t4.duration_since(t3).as_micros() as u64,
                t4.duration_since(t0).as_micros() as u64,
            ],
            viewer,
        );
    }
}
