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
    BrightenedProjection, ExtractionParticles, FaceGlowProjection, HoloProjection,
    MultiToolAvatar, PyramidBeamProjection, SilentProjection, ToolMode, ToolStance,
};

struct VoidTarget;
impl MeshTarget for VoidTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

struct QuadExtentTarget {
    counts: (usize, usize),
    normal_span: (f32, f32),
    face_center: Vec3,
    face_normal: Vec3,
}

impl QuadExtentTarget {
    const fn new(face_center: Vec3, face_normal: Vec3) -> Self {
        Self {
            counts: (0, 0),
            normal_span: (f32::INFINITY, 0.0),
            face_center,
            face_normal,
        }
    }

    const fn count(&self) -> usize { self.counts.0 }
    const fn translucent_count(&self) -> usize { self.counts.1 }
    const fn min_normal_dist(&self) -> f32 { self.normal_span.0 }
    const fn max_normal_dist(&self) -> f32 { self.normal_span.1 }
}

impl MeshTarget for QuadExtentTarget {
    fn push_quad(&mut self, quad: Quad) {
        self.counts.0 += 1;
        if quad.radiate(|g| g < -7.5) {
            self.counts.1 += 1;
        }
        quad.transfer(|v0, v1, v2, v3, _, _| {
            for v in [v0, v1, v2, v3] {
                let d = (v - self.face_center).dot(self.face_normal).abs();
                self.normal_span.0 = self.normal_span.0.min(d);
                self.normal_span.1 = self.normal_span.1.max(d);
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

    // Pressing & holding the Multi-Tool hand (right) activates the holo-beam + particle stream without strike swing
    let earth_before = avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code());
    assert!(!avatar.use_right_hand(&mut world));

    let mut active_sink = VoidTarget;
    let mut active_quads = CountedMeshTarget::new(&mut active_sink);
    avatar.emit_placement_preview(&world, &mut active_quads);
    assert!(
        active_quads.count() > aim_quads.count() + 40,
        "Active mining must layer full holo-beam and detaching particles atop face highlight, got {}",
        active_quads.count()
    );

    let mut cleaved = false;
    for _ in 0..144 {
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

    assert!(avatar.use_right_hand(&mut world), "Clicking the Multi-Tool hand in Construct mode must place the selected block");
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()),
        2,
        "Placing a block in Construct mode must deduct 1 from satchel"
    );
}

#[test]
fn test_hands_free_empty_mouse_clicks_are_strict_no_op() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_multi_tool_avatar(&world, &[]);

    // Holster Multi-Tool via E
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(avatar.stance(), ToolStance::HandsFree { last_mode: ToolMode::Excavate });

    // Holding mouse on ordinary terrain does not mine when hands are empty
    let earth_before = avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code());
    assert!(!avatar.use_left_hand(&mut world));
    assert!(!avatar.use_right_hand(&mut world));
    for _ in 0..40 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        assert!(!avatar.step_digging(&mut world));
    }
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), earth_before);
    let _ = avatar.release_hand(&mut world);

    // Place a salvageable BlackBoxPod at the aimed cell: empty hand clicks must do nothing
    let (eye, fwd, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert!(world.place_molded_surface_block(eye, fwd, foot, BlockMold::cube().in_medium(BlockMedium::BlackBoxPod)));
    assert!(!avatar.use_left_hand(&mut world), "Empty left hand click must do nothing");
    assert!(!avatar.use_right_hand(&mut world), "Empty right hand click must do nothing");
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::BlackBoxPod.code()), 0);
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
    assert_eq!(face_only.count(), 17);
    assert_eq!(face_only.translucent_count(), 1, "FaceGlowProjection must include translucent cyan face pane");
    assert!(
        face_only.min_normal_dist() <= 0.005 && face_only.max_normal_dist() > 0.048 && face_only.max_normal_dist() < 0.07,
        "FaceGlowProjection must sit flush on the block face (<= 5 mm) and thicken above 0.048 m contour terraces"
    );

    let mut with_pyramid = QuadExtentTarget::new(Vec3::new(0.0, 8.0, 0.0), Vec3::Y);
    PyramidBeamProjection::new(FaceGlowProjection::cyan(face, 0.25), muzzle, face).project(&mut with_pyramid);
    assert_eq!(with_pyramid.count(), face_only.count() + 4, "PyramidBeamProjection must emit 4 pyramid sides");
    assert_eq!(
        with_pyramid.translucent_count(),
        face_only.translucent_count() + 4,
        "All 4 pyramid sides must render in the translucent shader band"
    );
    assert!(with_pyramid.max_normal_dist() > 1.0, "PyramidBeamProjection must extend to the Multi-Tool muzzle");

    struct PyramidRadiance(f32, f32, usize);
    impl MeshTarget for PyramidRadiance {
        fn push_quad(&mut self, quad: Quad) {
            self.0 += quad.radiate(|g| (-g - 8.0).max(0.0));
            self.1 += quad.transfer(|_, _, _, _, _, c| c.x + c.y + c.z);
            self.2 += 1;
        }
    }
    let (mut aim_rad, mut extract_rad) = (PyramidRadiance(0.0, 0.0, 0), PyramidRadiance(0.0, 0.0, 0));
    PyramidBeamProjection::new(SilentProjection::new(), muzzle, face).project(&mut aim_rad);
    BrightenedProjection::new(PyramidBeamProjection::new(SilentProjection::new(), muzzle, face), 0.25)
        .project(&mut extract_rad);
    assert_eq!((aim_rad.2, extract_rad.2), (4, 4), "BrightenedProjection must brighten the 4-sided pyramid without adding a round beam");
    assert!(extract_rad.0 > aim_rad.0 * 2.0, "Brightened pyramid must be significantly more opaque");
    assert!(extract_rad.1 > aim_rad.1 * 1.2, "Brightened pyramid must be visibly brighter");

    let mut with_particles = QuadExtentTarget::new(Vec3::new(0.0, 8.0, 0.0), Vec3::Y);
    ExtractionParticles::new(
        BrightenedProjection::new(PyramidBeamProjection::new(FaceGlowProjection::cyan(face, 0.25), muzzle, face), 0.25),
        muzzle,
        face,
        0.25,
    )
    .project(&mut with_particles);
    assert!(
        with_particles.count() > with_pyramid.count() + 30,
        "ExtractionParticles decorator must emit detaching material particles flying toward the muzzle"
    );

    // Verify ExtractionParticles alone detach from face and advance toward muzzle across phases
    let mut early = QuadExtentTarget::new(muzzle, Vec3::Y);
    ExtractionParticles::new(SilentProjection::new(), muzzle, face, 0.05).project(&mut early);
    let mut mid = QuadExtentTarget::new(muzzle, Vec3::Y);
    ExtractionParticles::new(SilentProjection::new(), muzzle, face, 0.45).project(&mut mid);
    assert!(early.count() > 30 && mid.count() == early.count());
}

#[test]
fn test_left_hand_multi_tool_keeps_left_grip_and_pyramid_originates_at_left_muzzle() {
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
    assert_eq!(avatar.snapshot_manifest().held_codes(), (0, HeldRelic::RigWrench.code()));
    let muzzle = avatar.tool_muzzle().expect("Equipped left-hand Multi-Tool must resolve its exact nozzle tip");
    let (eye, _, _, right, _) = SightCapture::from_avatar(&avatar).aim_ray();
    assert!((muzzle - eye).dot(right) < 0.0, "Left-hand Multi-Tool muzzle must sit on the left side of view");
    let mut probe = QuadExtentTarget::new(muzzle, (muzzle - eye).normalize());
    avatar.emit_placement_preview(&world, &mut probe);
    assert!(probe.min_normal_dist() < 0.02, "Holo pyramid apex must originate directly at the left Multi-Tool nozzle tip");
}
