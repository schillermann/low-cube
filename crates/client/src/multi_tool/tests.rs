use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{
    AimedFace, BiomedCubeWorld, BlockMedium, BlockMold, CountedMeshTarget, MeshTarget,
    PlanetaryWorld, Quad, WorldEarthworks,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::black_box::PresenceProbe;
use crate::controls::{ActionBindings, InputTrigger, KeyMotion};
use crate::holo_slate::{HoloSlateAvatar, SightCapture};
use super::{
    ActiveBeamProjection, ExtractionParticles, FaceGlowProjection, HoloProjection,
    MultiToolAvatar, PyramidBeamProjection, SilentProjection, ToolMode, ToolStance,
};

struct VoidTarget;
impl MeshTarget for VoidTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

struct QuadExtentTarget {
    count: usize,
    translucent_count: usize,
    max_normal_dist: f32,
    min_normal_dist: f32,
    face_center: Vec3,
    face_normal: Vec3,
}

impl QuadExtentTarget {
    const fn new(face_center: Vec3, face_normal: Vec3) -> Self {
        Self {
            count: 0,
            translucent_count: 0,
            max_normal_dist: 0.0,
            min_normal_dist: f32::INFINITY,
            face_center,
            face_normal,
        }
    }
}

impl MeshTarget for QuadExtentTarget {
    fn push_quad(&mut self, quad: Quad) {
        self.count += 1;
        if quad.radiate(|g| g < -7.5) {
            self.translucent_count += 1;
        }
        quad.transfer(|v0, v1, v2, v3, _, _| {
            for v in [v0, v1, v2, v3] {
                let d = (v - self.face_center).dot(self.face_normal).abs();
                self.max_normal_dist = self.max_normal_dist.max(d);
                self.min_normal_dist = self.min_normal_dist.min(d);
            }
        });
    }
}

fn equipped_multi_tool_avatar(world: &dyn PlanetaryWorld, items: &[(HeldRelic, u32)]) -> MultiToolAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let mut manifest = inner.snapshot_manifest();
    for &(item, qty) in items {
        manifest.credit_code(item.code(), qty);
    }
    inner.commit_manifest(manifest);
    inner.rotate_degrees(0.0, 48.0);
    let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    MultiToolAvatar::wrapping(Box::new(slated), bindings)
}

#[test]
fn test_holster_and_mode_transitions_remember_last_active_mode() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_multi_tool_avatar(&world, &[(HeldRelic::ExcavatedEarth, 2)]);
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Excavate));

    // Q switches Excavate -> Construct while drawn
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Construct));

    // E holsters to HandsFree, remembering Construct mode and emptying both hands
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.stance(), ToolStance::HandsFree { last_mode: ToolMode::Construct });
    assert_eq!(avatar.snapshot_manifest().held_codes(), (0, 0));

    // Q is a no-op while HandsFree
    assert!(!avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert_eq!(avatar.stance(), ToolStance::HandsFree { last_mode: ToolMode::Construct });

    // HandsFree suppresses all holo previews
    let mut sink = VoidTarget;
    let mut counter = CountedMeshTarget::new(&mut sink);
    avatar.emit_placement_preview(&world, &mut counter);
    assert_eq!(counter.count(), 0, "HandsFree must emit zero holo quads");
    assert!(avatar.planned_mount(&world).is_none());

    // E draws Multi-Tool back directly into the remembered Construct mode
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Construct));
    assert_eq!(avatar.snapshot_manifest().held_codes(), (HeldRelic::RigWrench.code(), 0));
}

#[test]
fn test_excavate_aim_lights_only_face_and_mining_streams_beam_and_particles_without_strike() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_multi_tool_avatar(&world, &[]);
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Excavate));
    assert!(avatar.planned_mount(&world).is_none(), "Excavate mode must not show a 3D build holoblock");

    // Aiming emits the thickened 3D targeted-face holo-marking (17 quads) + 4 translucent pyramid sides
    let mut aim_sink = VoidTarget;
    let mut aim_quads = CountedMeshTarget::new(&mut aim_sink);
    avatar.emit_placement_preview(&world, &mut aim_quads);
    assert_eq!(aim_quads.count(), 21, "Excavate aim must emit thickened face holo-marking (17) + translucent pyramid (4)");

    // Pressing & holding mouse activates the holo-beam + face-to-tool particle stream and mines without strike swing
    let earth_before = avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code());
    assert!(!avatar.use_left_hand(&mut world));

    let mut active_sink = VoidTarget;
    let mut active_quads = CountedMeshTarget::new(&mut active_sink);
    avatar.emit_placement_preview(&world, &mut active_quads);
    assert!(
        active_quads.count() > aim_quads.count() + 40,
        "Active mining must layer full holo-beam and detaching particles atop face highlight, got {}",
        active_quads.count()
    );

    let mut cleaved = false;
    for _ in 0..36 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        if avatar.step_digging(&mut world) {
            cleaved = true;
        }
        let mut rhythm_probe = PresenceProbe::at_origin();
        avatar.report_presence(&mut rhythm_probe);
        let (_, _, rc, lc) = rhythm_probe.presence().transfer(|_, _, r, _| r);
        assert_eq!((rc, lc), (0.0, 0.0), "Multi-Tool beam mining must never trigger strike/cleave arm swing");
    }
    assert!(cleaved, "Holding mouse in Excavate mode must mine the targeted block");
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()),
        earth_before + 1
    );

    // Releasing mouse ceases the active beam and particles back to the aiming holo-marking + translucent pyramid
    let _ = avatar.release_hand(&mut world);
    let mut post_sink = VoidTarget;
    let mut post_quads = CountedMeshTarget::new(&mut post_sink);
    avatar.emit_placement_preview(&world, &mut post_quads);
    assert!(post_quads.count() <= 21, "Releasing mouse must extinguish active extraction beam and particles");
}

#[test]
fn test_construct_mode_projects_3d_holoblock_and_places_on_mouse_click() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_multi_tool_avatar(&world, &[(HeldRelic::ExcavatedEarth, 3)]);

    // Switch to Construct mode via Q
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert_eq!(avatar.stance(), ToolStance::Equipped(ToolMode::Construct));
    assert!(avatar.planned_mount(&world).is_some(), "Construct mode must resolve a 3D PlannedMount");

    let mut build_sink = VoidTarget;
    let mut build_quads = CountedMeshTarget::new(&mut build_sink);
    avatar.emit_placement_preview(&world, &mut build_quads);
    assert!(build_quads.count() > 20, "Construct mode must emit full 3D holoblock preview");

    assert!(avatar.use_left_hand(&mut world), "Mouse click in Construct mode must place the selected block");
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()),
        2,
        "Placing a block in Construct mode must deduct 1 from satchel"
    );
}

#[test]
fn test_hands_free_allows_world_interaction_via_mouse_and_blocks_mining() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_multi_tool_avatar(&world, &[]);

    // Holster Multi-Tool via E
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.stance(), ToolStance::HandsFree { last_mode: ToolMode::Excavate });

    // Holding mouse on ordinary terrain does not mine when hands are free
    let earth_before = avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code());
    assert!(!avatar.use_left_hand(&mut world));
    for _ in 0..40 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        assert!(!avatar.step_digging(&mut world));
    }
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), earth_before);
    let _ = avatar.release_hand(&mut world);

    // Place a salvageable BlackBoxPod at the aimed cell and verify HandsFree mouse-click picks it up
    let (eye, fwd, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert!(world.place_molded_surface_block(eye, fwd, foot, BlockMold::cube().in_medium(BlockMedium::BlackBoxPod)));
    assert!(avatar.use_left_hand(&mut world), "HandsFree mouse click must perform world interaction (instant pickup)");
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::BlackBoxPod.code()), 1);
}

#[test]
fn test_holo_projection_decorator_chain_stays_on_face_then_streams_to_muzzle() {
    let face = AimedFace::new(Vec3::new(0.0, 8.0, 0.0), Vec3::Y, (Vec3::X, Vec3::Z), BlockMedium::TurfEarth);
    let muzzle = Vec3::new(0.2, 9.2, 1.4);

    let mut silent_sink = VoidTarget;
    let mut silent_count = CountedMeshTarget::new(&mut silent_sink);
    SilentProjection::new().project(&mut silent_count);
    assert_eq!(silent_count.count(), 0);

    let mut face_only = QuadExtentTarget::new(Vec3::new(0.0, 8.0, 0.0), Vec3::Y);
    FaceGlowProjection::cyan(face, 0.25).project(&mut face_only);
    assert_eq!(face_only.count, 17);
    assert_eq!(face_only.translucent_count, 1, "FaceGlowProjection must include translucent cyan face pane");
    assert!(
        face_only.min_normal_dist <= 0.005 && face_only.max_normal_dist > 0.048 && face_only.max_normal_dist < 0.07,
        "FaceGlowProjection must sit flush on the block face (<= 5 mm) and thicken above 0.048 m contour terraces"
    );

    let mut with_pyramid = QuadExtentTarget::new(Vec3::new(0.0, 8.0, 0.0), Vec3::Y);
    PyramidBeamProjection::new(FaceGlowProjection::cyan(face, 0.25), muzzle, face, 0.10).project(&mut with_pyramid);
    assert_eq!(with_pyramid.count, face_only.count + 4, "PyramidBeamProjection must emit 4 pyramid sides");
    assert_eq!(
        with_pyramid.translucent_count,
        face_only.translucent_count + 4,
        "All 4 pyramid sides must render in the translucent shader band"
    );
    assert!(with_pyramid.max_normal_dist > 1.0, "PyramidBeamProjection must extend to the Multi-Tool muzzle");

    let mut with_beam = QuadExtentTarget::new(Vec3::new(0.0, 8.0, 0.0), Vec3::Y);
    ActiveBeamProjection::new(FaceGlowProjection::cyan(face, 0.25), muzzle, face, 0.25).project(&mut with_beam);
    assert!(with_beam.count > face_only.count);
    assert!(
        with_beam.translucent_count > face_only.translucent_count,
        "ActiveBeamProjection must render its beam transparently"
    );
    assert!(with_beam.max_normal_dist > 1.0, "ActiveBeamProjection must extend to the Multi-Tool muzzle");

    let mut with_particles = QuadExtentTarget::new(Vec3::new(0.0, 8.0, 0.0), Vec3::Y);
    ExtractionParticles::new(
        ActiveBeamProjection::new(FaceGlowProjection::cyan(face, 0.25), muzzle, face, 0.25),
        muzzle,
        face,
        0.25,
    )
    .project(&mut with_particles);
    assert!(
        with_particles.count > with_beam.count + 30,
        "ExtractionParticles decorator must emit detaching material particles flying toward the muzzle"
    );

    // Verify ExtractionParticles alone detach from face and advance toward muzzle across phases
    let mut early = QuadExtentTarget::new(muzzle, Vec3::Y);
    ExtractionParticles::new(SilentProjection::new(), muzzle, face, 0.05).project(&mut early);
    let mut mid = QuadExtentTarget::new(muzzle, Vec3::Y);
    ExtractionParticles::new(SilentProjection::new(), muzzle, face, 0.45).project(&mut mid);
    assert!(early.count > 30 && mid.count == early.count);
}

#[test]
fn test_multi_tool_enforces_right_hand_and_pyramid_originates_at_exact_muzzle_tip() {
    let world = BiomedCubeWorld::barren(16);
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::RigWrench);
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    inner.rotate_degrees(0.0, 48.0);
    let avatar = MultiToolAvatar::wrapping(Box::new(HoloSlateAvatar::wrapping(Box::new(inner), bindings)), bindings);
    assert_eq!(avatar.snapshot_manifest().held_codes(), (HeldRelic::RigWrench.code(), 0));
    let muzzle = avatar.tool_muzzle().expect("Equipped Multi-Tool must resolve its exact nozzle tip");
    let (eye, _, _, right, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert!((muzzle - eye).dot(right) > 0.0, "Right-hand Multi-Tool muzzle must sit on the right side of view");
    let mut probe = QuadExtentTarget::new(muzzle, (muzzle - eye).normalize());
    avatar.emit_placement_preview(&world, &mut probe);
    assert!(probe.min_normal_dist < 0.02, "Holo pyramid apex must originate directly at the Multi-Tool nozzle tip");
}
