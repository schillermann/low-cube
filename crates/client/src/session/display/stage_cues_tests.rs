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
use crate::avatar::{Avatar, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::session::headless::HeadlessSurface;
use super::scene_actors::SceneFigures;
use super::stage_cues::{CosmicCueStage, DynamicStage, HoloAuraStage, PhysicalFigureStage, StageLens};
use super::vessel_stage::VesselStage;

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

fn empty_actors() -> SceneFigures {
    SceneFigures::new(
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
fn test_holo_aura_stage_emits_soft_local_light_for_active_hologram() {
    let mut world = world::BiomedCubeWorld::seeded(16, WorldSeed::new(7));
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    avatar.land_on_world(&mut world);
    let mut manifest = world::SatchelManifest::empty();
    manifest.credit_code(HeldRelic::ExcavatedEarth.code(), 4);
    avatar.commit_manifest(manifest);
    avatar.apply_attire(
        EvaAttire::astronaut().with_relics(HeldRelic::ExcavatedEarth, HeldRelic::EmptyPalm),
    );
    avatar.rotate_degrees(0.0, 48.0);

    let surface = headless_surface();
    let stage = CosmicCueStage::new(HoloAuraStage::new(PhysicalFigureStage::new()));
    let mut actors = empty_actors();
    let mut saw_planned_mount = false;

    for _ in 0..16 {
        let mounted = avatar.planned_mount(&world).is_some();
        stage.populate(StageLens::Live(1.0), &surface, &world, &avatar, &mut actors);
        if mounted {
            saw_planned_mount = true;
            assert!(
                actors.lights().active_count() >= 1 && actors.lights().active_count() <= 2,
                "Active hologram must cast a bounded soft local aura, got {} lights",
                actors.lights().active_count()
            );
            let first = actors.lights().entries()[0];
            assert!(first.radius() <= 3.5, "Holo aura radius must stay local, got {}", first.radius());
        }
        avatar.rotate_degrees(22.5, 0.0);
    }

    assert!(saw_planned_mount, "Test must exercise at least one active PlannedMount hologram");
    let mut tally = StreamQuadTally::new();
    actors.draw(&mut tally);
    assert!(tally.total_quads > 0, "HoloAuraStage must stream hologram geometry for visual rendering");
}

#[test]
fn test_physical_figure_stage_still_harvests_helmet_lamp_in_third_person() {
    let mut world = world::BiomedCubeWorld::seeded(16, WorldSeed::new(7));
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    avatar.land_on_world(&mut world);
    avatar.apply_attire(EvaAttire::astronaut());

    let surface = headless_surface();
    let mut actors = empty_actors();
    CosmicCueStage::new(HoloAuraStage::new(PhysicalFigureStage::new())).populate(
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
fn test_cosmic_cues_never_inject_local_point_lights_while_holo_aura_does() {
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
    actors.emit_cosmic_cues(|cues| {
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
    assert_eq!(actors.lights().active_count(), 0, "Cosmic cues must never inject local point lights");

    actors.emit_holo_aura(|holos| planned.emit_hologram(holos));
    assert_eq!(actors.lights().active_count(), 1, "3D hologram must emit one deduplicated soft aura light");
    assert!(actors.lights().entries()[0].radius() <= 3.5);
}

#[test]
fn test_crane_terminal_and_wall_display_emit_sdf_near_and_cull_far() {
    use world::{
        ClampReadout, CockpitScreen, CraneBeam, CraneMetrics, CraneTerminal, DeskFocus,
        DeskReadout, DisplayTone, MeshTarget, RigJoystick, SignInscription, WallDisplayBoard,
    };
    use super::crane_terminal::CraneTerminalFace;
    use super::digital_screen::WallDisplayFace;

    struct SdfCount {
        total: usize,
        glyphs: usize,
    }
    impl MeshTarget for SdfCount {
        fn push_quad(&mut self, quad: Quad) {
            self.total += 1;
            if quad.radiate(|g| g <= -15.5) {
                self.glyphs += 1;
            }
        }
    }

    let screen = CockpitScreen::new(Vec3::new(-0.34, 1.40, 0.0), Vec3::X * 0.68, Vec3::Y * 0.34, 2.0);
    let term = CraneTerminal::new(
        screen,
        CraneMetrics::new(2.0, 2.5, 90, false),
        DeskReadout::new(DeskFocus::Aimed(RigJoystick::Hoist), ClampReadout::TargetInRange),
        [CraneBeam::extinguished(); 2],
    );
    let mut near = SdfCount { total: 0, glyphs: 0 };
    CraneTerminalFace::new(term, Vec3::new(0.0, 1.5, 2.0)).emit(&mut near);
    assert!(near.glyphs > 30, "Eye-level crane terminal must emit live SDF telemetry near player");

    let mut far = SdfCount { total: 0, glyphs: 0 };
    CraneTerminalFace::new(term, Vec3::new(0.0, 1.5, 45.0)).emit(&mut far);
    assert_eq!(far.glyphs, 0, "Distant crane terminal must cull SDF text quads");
    assert!(far.total >= 6, "Distant crane terminal must retain glowing backing and bezel");

    let board = WallDisplayBoard::new(screen, SignInscription::sanitized("BAY 01\nLAGER", DisplayTone::Emerald));
    let mut sign_near = SdfCount { total: 0, glyphs: 0 };
    WallDisplayFace::new(&board, Vec3::new(0.0, 1.5, 2.0)).emit(&mut sign_near);
    assert_eq!(sign_near.glyphs, 10, "Auto-fit WallDisplayFace must emit exact SDF glyphs for BAY 01 / LAGER");

    let mut sign_far = SdfCount { total: 0, glyphs: 0 };
    WallDisplayFace::new(&board, Vec3::new(0.0, 1.5, 45.0)).emit(&mut sign_far);
    assert_eq!(sign_far.glyphs, 0, "Distant WallDisplayFace must cull SDF text quads");
}

#[test]
fn test_physical_figure_stage_injects_crane_boom_floodlights_into_light_cluster() {
    use world::{BlockMedium, CardinalTurn, MoldArchetype, PlanetaryWorld, WorldEarthworks};

    let mut world = world::BiomedCubeWorld::barren(16);
    let spot = world.constrain_to_surface(Vec3::new(0.25, 16.0, 0.25), 0.0);
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(spot + Vec3::Y * 1.62, Vec3::NEG_Y, spot - Vec3::X * 2.0, rig_mold));

    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.25, spot.y + 0.5, -2.0));
    avatar.land_on_world(&mut world);
    let surface = headless_surface();
    let mut actors = empty_actors();

    PhysicalFigureStage::new().populate(StageLens::Live(1.0), &surface, &world, &avatar, &mut actors);

    let spotlights = actors.lights().entries()[..actors.lights().active_count()]
        .iter()
        .filter(|entry| entry.directional())
        .count();
    assert_eq!(spotlights, 2, "Nearby shipyard crane must inject both directional boom floodlights");
    assert_eq!(
        actors.steady_lights().active_count(),
        actors.lights().active_count(),
        "Crane floodlights must synchronize into steady_lights for RadianceVolume"
    );
}
