use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, MeshTarget, PlanetaryWorld, Quad};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger, KeyMotion};
use crate::holo_slate::HoloSlateAvatar;
use super::MultiToolAvatar;

struct HoloQuadCounter {
    glowing_quads: usize,
}

impl HoloQuadCounter {
    const fn empty() -> Self {
        Self { glowing_quads: 0 }
    }
}

impl MeshTarget for HoloQuadCounter {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        if (0.60..0.78).contains(&glow) {
            self.glowing_quads += 1;
        }
    }
}

fn fresh_tool_avatar(world: &dyn PlanetaryWorld) -> MultiToolAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
    let mut inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    inner.rotate_degrees(0.0, 48.0);
    let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    MultiToolAvatar::wrapping(Box::new(slated), bindings)
}

#[test]
fn test_excavated_dirt_appears_as_holo_block_atop_multi_tool_without_duplicating_blueprint() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = fresh_tool_avatar(&world);

    let mut before = HoloQuadCounter::empty();
    avatar.emit_figure(&mut before);
    assert_eq!(before.glowing_quads, 0, "Empty satchel must not project a holo block atop the Multi-Tool");

    // Excavate a dirt block from the planet surface
    assert!(!avatar.use_right_hand(&mut world));
    let mut cleaved = false;
    for _ in 0..144 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        if avatar.step_digging(&mut world) {
            cleaved = true;
        }
    }
    let _ = avatar.release_hand(&mut world);
    assert!(cleaved, "Multi-Tool must excavate a dirt block from the surface");
    assert!(
        avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()) >= 1,
        "Excavated dirt block must enter the satchel"
    );

    let mut after_dig = HoloQuadCounter::empty();
    avatar.emit_figure(&mut after_dig);
    assert!(
        after_dig.glowing_quads > 16,
        "Excavated dirt block must appear as a glowing 3D holo block atop the Multi-Tool, got {}",
        after_dig.glowing_quads
    );

    // Switching to Construct mode keeps the dirt holo block projected atop the emitter deck
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    let mut in_construct = HoloQuadCounter::empty();
    avatar.emit_figure(&mut in_construct);
    assert_eq!(
        in_construct.glowing_quads, after_dig.glowing_quads,
        "Construct mode must preserve the dirt holo block atop the Multi-Tool"
    );

    // Arming a Holo-Slate blueprint must replace (not duplicate) the satchel dirt hologram
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    let mut armed = HoloQuadCounter::empty();
    avatar.emit_figure(&mut armed);
    assert!(
        armed.glowing_quads > 16 && armed.glowing_quads <= after_dig.glowing_quads + 24,
        "Armed blueprint hologram must not duplicate the satchel dirt hologram ({} vs {})",
        armed.glowing_quads,
        after_dig.glowing_quads
    );
}

#[test]
fn test_tool_hologram_stays_anchored_to_holo_pad_across_custom_physiques() {
    use crate::attire::{CrewPhysique, PartProportion};

    let world = BiomedCubeWorld::barren(16);
    let mut avatar = fresh_tool_avatar(&world);
    let broad = CrewPhysique::with_feminine(
        PartProportion::cadet(),
        PartProportion::new(4, 8),
        PartProportion::vanguard(),
        PartProportion::cadet(),
        false,
    );
    avatar.apply_attire(
        EvaAttire::astronaut()
            .with_physique(broad)
            .with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm),
    );
    let mut manifest = avatar.snapshot_manifest();
    manifest.credit_code(HeldRelic::ExcavatedEarth.code(), 2);
    avatar.commit_manifest(manifest);

    struct AlignmentProbe {
        gun_prongs: Vec<Vec3>,
        holo_vertices: Vec<Vec3>,
    }
    impl MeshTarget for AlignmentProbe {
        fn push_quad(&mut self, quad: Quad) {
            let glow = quad.radiate(|g| g);
            quad.transfer(|v0, v1, v2, v3, _, col| {
                let c = (v0 + v1 + v2 + v3) * 0.25;
                if glow == 0.0 && (col - Vec3::new(0.84, 0.89, 0.95)).length() < 0.04 {
                    self.gun_prongs.push(c);
                } else if (0.60..0.78).contains(&glow) {
                    self.holo_vertices.extend_from_slice(&[v0, v1, v2, v3]);
                }
            });
        }
    }

    let mut probe = AlignmentProbe { gun_prongs: Vec::new(), holo_vertices: Vec::new() };
    avatar.emit_figure(&mut probe);
    assert!(!probe.gun_prongs.is_empty() && !probe.holo_vertices.is_empty());

    // Closest distance between any holo beam vertex and the gun's alloy prong tips must be < 5 mm
    let min_gap = probe
        .holo_vertices
        .iter()
        .map(|h| {
            probe
                .gun_prongs
                .iter()
                .map(|p| (*h - *p).length())
                .fold(f32::INFINITY, f32::min)
        })
        .fold(f32::INFINITY, f32::min);
    assert!(
        min_gap < 0.005,
        "Tool hologram beams must anchor directly to the gun prongs even with custom physique, got min_gap={min_gap:.4}m"
    );

    // Muzzle tip must also shift with the custom physique rather than staying on OrbitalCadet
    let cadet_muzzle = fresh_tool_avatar(&world).tool_muzzle().expect("Cadet Multi-Tool muzzle");
    let broad_muzzle = avatar.tool_muzzle().expect("Broad physique Multi-Tool muzzle");
    assert!(
        (broad_muzzle - cadet_muzzle).length() > 0.03,
        "Multi-Tool muzzle tip must follow scaled CrewPhysique, got delta={:.4}m",
        (broad_muzzle - cadet_muzzle).length()
    );
}
