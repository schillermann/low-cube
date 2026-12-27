use glam::Vec3;
use engine::{
    BlendPassMode, FramePass, HoloAuraTarget, LuminanceHarvestTarget, Mesh, PointLightCluster,
    StreamingMesh,
};
use world::{MeshTarget, Quad, VesselSink};
use crate::surface::PlatformSurface;
use super::vessel_stage::{VesselFrameSink, VesselStage};

/// Decorator splitting opaque actor/hull quads from semi-transparent rocket plume quads (`glow < -1.5`, `2` fields).
pub(super) struct PlumeSplitTarget<'a> {
    opaque: &'a mut StreamingMesh,
    plumes: &'a mut StreamingMesh,
}

impl<'a> PlumeSplitTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(opaque: &'a mut StreamingMesh, plumes: &'a mut StreamingMesh) -> Self {
        Self { opaque, plumes }
    }
}

impl MeshTarget for PlumeSplitTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        if quad.radiate(|g| g < -1.5) {
            self.plumes.push_quad(quad);
        } else {
            self.opaque.push_quad(quad);
        }
    }
}

/// Dynamic opaque figure, translucent plume, and through-walls X-ray overlay streams (`3` fields).
struct FigureStreams {
    figures: StreamingMesh,
    plumes: StreamingMesh,
    xray: StreamingMesh,
}

impl FigureStreams {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(figures: StreamingMesh, plumes: StreamingMesh, xray: StreamingMesh) -> Self {
        Self { figures, plumes, xray }
    }

    fn clear(&mut self) {
        self.figures.clear();
        self.plumes.clear();
        self.xray.clear();
    }

    fn draw(&self, pass: &mut dyn FramePass) {
        self.figures.draw(pass);
        pass.select_blend(BlendPassMode::TranslucentPlume);
        self.plumes.draw(pass);
        pass.select_blend(BlendPassMode::OverlayHud);
        self.xray.draw(pass);
        pass.select_blend(BlendPassMode::OpaqueDepth);
    }

    fn release(&self, reclaim: &mut dyn engine::SlotReclamation) {
        self.figures.release(reclaim);
        self.plumes.release(reclaim);
        self.xray.release(reclaim);
    }
}

/// Cohesive dual light cluster separating steady physical emitters from ephemeral holo-aura lights (`2` fields).
struct RadiantLights {
    shader: PointLightCluster,
    steady: PointLightCluster,
}

impl RadiantLights {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(shader: PointLightCluster, steady: PointLightCluster) -> Self {
        Self { shader, steady }
    }

    fn uniform(lights: PointLightCluster) -> Self {
        let steady = lights.clone();
        Self::new(lights, steady)
    }

    fn reset(&mut self, viewer: Vec3) {
        self.shader.reset(viewer);
        self.steady.reset(viewer);
    }

    const fn shader(&self) -> &PointLightCluster {
        &self.shader
    }

    const fn steady(&self) -> &PointLightCluster {
        &self.steady
    }

    fn sync_steady(&mut self) {
        self.steady = self.shader.clone();
    }

    fn offer_steady(&mut self, light: engine::PointLightEntry) {
        self.shader.offer(light);
        self.steady.offer(light);
    }
}

/// Combined dynamic actor streams, `VesselStage`, and dual `RadiantLights` (`3` fields).
pub struct SceneFigures {
    streams: FigureStreams,
    vessels: VesselStage,
    lights: RadiantLights,
}

impl SceneFigures {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn from_parts(streams: FigureStreams, vessels: VesselStage, lights: RadiantLights) -> Self {
        Self { streams, vessels, lights }
    }

    /// Secondary constructor assembling streams, vessel stage, and light clusters.
    pub fn with_streams(
        figures: StreamingMesh,
        plumes: StreamingMesh,
        xray: StreamingMesh,
        vessels: VesselStage,
        lights: PointLightCluster,
    ) -> Self {
        Self::from_parts(FigureStreams::new(figures, plumes, xray), vessels, RadiantLights::uniform(lights))
    }

    /// Secondary constructor initializing a 512-quad through-walls X-ray overlay stream.
    pub fn new(
        figures: StreamingMesh,
        plumes: StreamingMesh,
        vessels: VesselStage,
        lights: PointLightCluster,
    ) -> Self {
        Self::with_streams(figures, plumes, StreamingMesh::with_quad_capacity(512), vessels, lights)
    }

    pub(super) fn reset(&mut self, viewer: Vec3) {
        self.streams.clear();
        self.vessels.clear_frame(viewer);
        self.lights.reset(viewer);
    }

    pub(super) const fn cockpit_screen(&self) -> world::PerchedOptic {
        self.vessels.cockpit_screen()
    }

    pub(super) const fn launch_triptych(&self) -> Option<world::LaunchTriptych> {
        self.vessels.launch_triptych()
    }

    pub(super) const fn lights(&self) -> &PointLightCluster {
        self.lights.shader()
    }

    pub(super) const fn steady_lights(&self) -> &PointLightCluster {
        self.lights.steady()
    }

    pub(super) fn offer_steady_light(&mut self, light: engine::PointLightEntry) {
        self.lights.offer_steady(light);
    }

    pub(super) fn emit_actors<F>(&mut self, f: F)
    where
        F: FnOnce(&mut dyn MeshTarget),
    {
        let mut split = PlumeSplitTarget::new(&mut self.streams.figures, &mut self.streams.plumes);
        let mut harvested = LuminanceHarvestTarget::new(&mut split, &mut self.lights.shader);
        f(&mut harvested);
        self.lights.sync_steady();
    }

    pub(super) fn emit_holo_aura<F>(&mut self, f: F)
    where
        F: FnOnce(&mut dyn MeshTarget),
    {
        let mut split = PlumeSplitTarget::new(&mut self.streams.figures, &mut self.streams.plumes);
        let mut aura = HoloAuraTarget::new(&mut split, &mut self.lights.shader);
        f(&mut aura);
    }

    pub(super) fn emit_cosmic_cues<F>(&mut self, f: F)
    where
        F: FnOnce(&mut dyn MeshTarget),
    {
        let mut split = PlumeSplitTarget::new(&mut self.streams.figures, &mut self.streams.plumes);
        f(&mut split);
    }

    pub(super) fn collect_vessels<F>(&mut self, surface: &dyn PlatformSurface, f: F)
    where
        F: FnOnce(&mut dyn VesselSink),
    {
        let mut split = PlumeSplitTarget::new(&mut self.streams.figures, &mut self.streams.plumes);
        let mut harvested = LuminanceHarvestTarget::new(&mut split, &mut self.lights.shader);
        let mut sink = VesselFrameSink::new(&mut self.vessels, surface, &mut harvested);
        f(&mut sink);
        self.lights.sync_steady();
    }
}

impl Mesh for SceneFigures {
    fn draw(&self, pass: &mut dyn FramePass) {
        self.vessels.draw(pass);
        self.streams.draw(pass);
    }

    fn release(&self, reclaim: &mut dyn engine::SlotReclamation) {
        self.vessels.release(reclaim);
        self.streams.release(reclaim);
    }
}
