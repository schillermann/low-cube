use world::{MeshTarget, PlanetaryWorld, SightCone};
use crate::attire::SightMode;
use crate::avatar::Avatar;
use crate::companion::CompanionFigure;
use crate::surface::PlatformSurface;
use super::vessel_stage::SceneActors;

/// Polymorphic viewing lens distinguishing live frame rendering from Polaroid sight captures.
#[derive(Clone, Copy, Debug)]
pub(super) enum StageLens {
    Live(f32),
    Capture(SightMode, f32),
}

impl StageLens {
    fn sight_cone(self, avatar: &dyn Avatar) -> SightCone {
        match self {
            Self::Live(scale) => avatar.sight_cone().scaled(scale),
            Self::Capture(sight, scale) => avatar.sight_cone_for_mode(sight).scaled(scale),
        }
    }

    fn emit_avatar_figure(self, avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        match self {
            Self::Live(_) => avatar.emit_figure(target),
            Self::Capture(sight, _) => avatar.emit_figure_for_sight(sight, target),
        }
    }

    fn emit_preview(self, avatar: &dyn Avatar, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        if matches!(self, Self::Live(_)) {
            avatar.emit_placement_preview(world, target);
        }
    }
}

/// Focused contract populating a frame's dynamic scene streams and physical point-light cluster.
pub(super) trait DynamicStage {
    fn populate(
        &self,
        lens: StageLens,
        surface: &dyn PlatformSurface,
        world: &dyn PlanetaryWorld,
        avatar: &dyn Avatar,
        actors: &mut SceneActors,
    );
}

/// Physical world-body stage routing vessels, avatar, and companions through `LuminanceHarvestTarget`.
#[derive(Clone, Copy, Debug)]
pub(super) struct PhysicalFigureStage;

impl PhysicalFigureStage {
    /// Primary constructor doing nothing except returning the stateless stage instance.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl DynamicStage for PhysicalFigureStage {
    fn populate(
        &self,
        lens: StageLens,
        surface: &dyn PlatformSurface,
        world: &dyn PlanetaryWorld,
        avatar: &dyn Avatar,
        actors: &mut SceneActors,
    ) {
        let viewer = lens.sight_cone(avatar).observe_from(|eye| eye);
        actors.reset(viewer);
        actors.collect_vessels(surface, |sink| {
            avatar.present_vessel(sink);
            world.present_vessels_near(viewer, 2_400.0, sink);
        });
        actors.emit_actors(|figures| {
            lens.emit_avatar_figure(avatar, figures);
            CompanionFigure::emit_figures(world, figures);
        });
    }
}

/// Yegor `DynamicStage` decorator layering non-physical diegetic cues without harvesting phantom point lights (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct DiegeticCueStage<S> {
    origin: S,
}

impl<S> DiegeticCueStage<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S) -> Self {
        Self { origin }
    }
}

impl<S: DynamicStage> DynamicStage for DiegeticCueStage<S> {
    fn populate(
        &self,
        lens: StageLens,
        surface: &dyn PlatformSurface,
        world: &dyn PlanetaryWorld,
        avatar: &dyn Avatar,
        actors: &mut SceneActors,
    ) {
        self.origin.populate(lens, surface, world, avatar, actors);
        let cone = lens.sight_cone(avatar);
        actors.emit_diegetic_cues(|cues| {
            lens.emit_preview(avatar, world, cues);
            world.emit_cosmic_field(cone, cues);
        });
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;
    use glam::Vec3;
    use engine::{
        BlendPassMode, BufferSlot, FirmamentUniform, FramePass, Mesh, ModuleInstance,
        PointLightCluster, QuadBatch, StreamingMesh,
    };
    use world::{
        BlockMold, GridCell, MountBearing, MountDomain, MountSite, PlannedMount, Quad, SurfaceFrame,
        WorldSeed,
    };
    use crate::attire::{EvaAttire, HeldRelic, SightMode};
    use crate::avatar::{Avatar, AvatarPresence, PlanetaryAvatar};
    use crate::session::headless::HeadlessSurface;
    use super::super::vessel_stage::VesselStage;
    use super::*;

    struct StreamQuadTally {
        total_quads: usize,
    }

    impl StreamQuadTally {
        const fn new() -> Self {
            Self { total_quads: 0 }
        }
    }

    impl FramePass for StreamQuadTally {
        fn clear_sky(&mut self, _: glam::Vec4) {}
        fn clear_depth_layer(&mut self) {}
        fn bind_camera(&mut self, _: glam::Mat4, _: Vec3) {}
        fn apply_model(&mut self, _: glam::Mat4) {}
        fn select_blend(&mut self, _: BlendPassMode) {}
        fn upload_sky_lut(&mut self, _: &[u8]) {}
        fn draw_sky_lut(&mut self, _: FirmamentUniform) {}
        fn draw_packed_quads(&mut self, _: BufferSlot, _: u32, _: [f32; 4]) {}
        fn draw_free_quads(&mut self, _: BufferSlot, _: u32) {}
        fn stream_quads(&mut self, batch: &QuadBatch) {
            self.total_quads += batch.packed_slice().len() + batch.free_slice().len();
        }
        fn draw_module_instances(&mut self, _: &[ModuleInstance]) {}
    }

    fn empty_actors() -> SceneActors {
        SceneActors::new(
            StreamingMesh::with_quad_capacity(1_024),
            StreamingMesh::with_quad_capacity(256),
            VesselStage::empty(),
            PointLightCluster::centered_on(Vec3::ZERO),
        )
    }

    fn headless_surface() -> HeadlessSurface {
        HeadlessSurface::hd(Rc::new(RefCell::new(Vec::new())))
    }

    #[test]
    fn test_diegetic_cue_stage_keeps_lights_stable_across_full_rotation_with_active_hologram() {
        let world = world::BiomedCubeWorld::seeded(16, WorldSeed::new(7));
        let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
        avatar.land_on_world(&world);
        avatar.apply_attire(
            EvaAttire::astronaut().with_relics(HeldRelic::ExcavatedEarth, HeldRelic::EmptyPalm),
        );
        avatar.rotate_degrees(0.0, 48.0);

        let surface = headless_surface();
        let stage = DiegeticCueStage::new(PhysicalFigureStage::new());
        let mut actors = empty_actors();
        let mut saw_planned_mount = false;

        for _ in 0..16 {
            if avatar.planned_mount(&world).is_some() {
                saw_planned_mount = true;
            }
            stage.populate(StageLens::Live(1.0), &surface, &world, &avatar, &mut actors);
            assert_eq!(
                actors.lights().active_count(),
                0,
                "Placement hologram brackets (glow 0.94) must never inject phantom point lights during rotation"
            );
            avatar.rotate_degrees(22.5, 0.0);
        }

        assert!(saw_planned_mount, "Test must exercise at least one active PlannedMount hologram");
        let mut tally = StreamQuadTally::new();
        actors.draw(&mut tally);
        assert!(
            tally.total_quads > 0,
            "DiegeticCueStage must still stream hologram geometry for visual rendering"
        );
    }

    #[test]
    fn test_physical_figure_stage_still_harvests_helmet_lamp_in_third_person() {
        let world = world::BiomedCubeWorld::seeded(16, WorldSeed::new(7));
        let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
        avatar.land_on_world(&world);
        avatar.apply_attire(EvaAttire::astronaut());

        let surface = headless_surface();
        let mut actors = empty_actors();
        DiegeticCueStage::new(PhysicalFigureStage::new()).populate(
            StageLens::Capture(SightMode::LookingGlassSight, 1.0),
            &surface,
            &world,
            &avatar,
            &mut actors,
        );

        assert!(
            actors.lights().active_count() >= 1,
            "Physical HelmetLampHead in LookingGlassSight must still harvest a real point light"
        );
    }

    #[test]
    fn test_direct_hologram_emitted_as_diegetic_cue_adds_zero_lights_despite_radiant_brackets() {
        let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 8.0);
        let site = MountSite::new(frame, GridCell::at_planar(0.0, 0.0), 8.0);
        let planned = PlannedMount::new(
            site,
            BlockMold::cube(),
            MountBearing::new(Vec3::new(0.25, 9.5, 0.25), Vec3::NEG_Y, Vec3::new(0.25, 8.0, 0.25)),
            MountDomain::WorldCube,
        );
        let mut actors = empty_actors();
        actors.reset(Vec3::new(0.0, 9.0, 0.0));
        actors.emit_diegetic_cues(|cues| {
            planned.emit_hologram(cues);
            cues.push_quad(Quad::glowing(
                Vec3::new(0.0, 8.5, 0.0),
                Vec3::new(0.5, 8.5, 0.0),
                Vec3::new(0.5, 9.0, 0.0),
                Vec3::new(0.0, 9.0, 0.0),
                Vec3::Z,
                Vec3::new(0.4, 1.0, 0.8),
                1.9,
            ));
        });

        assert_eq!(
            actors.lights().active_count(),
            0,
            "Diegetic cues must never register in PointLightCluster regardless of glow intensity"
        );
        let mut tally = StreamQuadTally::new();
        actors.draw(&mut tally);
        assert!(tally.total_quads > 10, "Hologram quads must still be streamed to the GPU");
    }
}
