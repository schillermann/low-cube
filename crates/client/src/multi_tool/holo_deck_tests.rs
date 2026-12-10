use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, BlockMold, MeshTarget, PlanetaryWorld, Quad};
use crate::attire::{EvaAttire, HeldRelic, ToolHologram};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger, KeyMotion};
use crate::holo_slate::HoloSlateAvatar;
use super::deck_hologram::DarkDeckTarget;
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

    // Excavate mode projects the 2D amber pickaxe placard even with an empty satchel
    let mut before = HoloQuadCounter::empty();
    avatar.emit_figure(&mut before);
    assert_eq!(before.glowing_quads, 44, "Excavate mode must project the 2D pickaxe warning sign atop the Multi-Tool");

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
    assert_eq!(
        after_dig.glowing_quads, 44,
        "Excavate mode must keep showing only the 2D pickaxe sign even with blocks in satchel, got {}",
        after_dig.glowing_quads
    );

    // Switching to Construct mode projects the dirt holo block atop the emitter deck
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    let mut in_construct = HoloQuadCounter::empty();
    avatar.emit_figure(&mut in_construct);
    assert!(
        in_construct.glowing_quads > 16,
        "Construct mode must project the dirt holo block atop the Multi-Tool, got {}",
        in_construct.glowing_quads
    );

    // Arming a Holo-Slate blueprint in Construct mode must replace (not duplicate) the satchel dirt hologram
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    let mut armed = HoloQuadCounter::empty();
    avatar.emit_figure(&mut armed);
    assert!(
        armed.glowing_quads > 16 && armed.glowing_quads <= in_construct.glowing_quads + 24,
        "Armed blueprint hologram must not duplicate the satchel dirt hologram ({} vs {})",
        armed.glowing_quads,
        in_construct.glowing_quads
    );

    // Returning to Excavate mode replaces even the armed blueprint hologram with the 2D pickaxe sign
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    let mut back_in_excavate = HoloQuadCounter::empty();
    avatar.emit_figure(&mut back_in_excavate);
    assert_eq!(
        back_in_excavate.glowing_quads, 44,
        "Excavate mode must replace an armed blueprint hologram with the 2D pickaxe sign, got {}",
        back_in_excavate.glowing_quads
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
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));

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

#[test]
fn test_dark_deck_target_decorator_strips_only_deck_hologram_quads() {
    struct QuadCounter(usize);
    impl MeshTarget for QuadCounter {
        fn push_quad(&mut self, _quad: Quad) { self.0 += 1; }
    }

    let mut sink = QuadCounter(0);
    let mut masked = DarkDeckTarget::new(&mut sink);
    masked.push_quad(Quad::new(Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y, Vec3::Z, Vec3::ONE));
    masked.push_quad(Quad::glowing(Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y, Vec3::Z, Vec3::ONE, ToolHologram::DECK_GLOW));
    masked.push_quad(Quad::glowing(Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y, Vec3::Z, Vec3::ONE, 1.85));
    assert_eq!(sink.0, 2, "DarkDeckTarget must drop only Multi-Tool deck hologram quads while preserving suit and headlamp");
}

#[test]
fn test_selected_block_form_persists_on_multi_tool_hologram_after_building() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = fresh_tool_avatar(&world);
    let mut manifest = avatar.snapshot_manifest();
    manifest.credit_code(HeldRelic::ExcavatedEarth.code(), 3);
    avatar.commit_manifest(manifest);

    // Switch to Construct mode and pick a non-cube block form
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    let (relic_before, mold_before) = avatar
        .selected_satchel_block()
        .expect("Construct mode must resolve selected satchel block");
    assert_eq!(relic_before, HeldRelic::ExcavatedEarth);
    assert_ne!(
        mold_before,
        BlockMold::cube().in_medium(mold_before.medium()),
        "WheelDown must switch away from the basic cube form before building"
    );

    // Build one block with the chosen form
    assert!(!avatar.use_right_hand(&mut world));
    let mut committed = false;
    for _ in 0..60 {
        if avatar.step_digging(&mut world) {
            committed = true;
            break;
        }
    }
    let _ = avatar.release_hand(&mut world);
    assert!(committed, "Construct mode must place the selected molded block");

    // Selected block form on both Multi-Tool hologram and next PlannedMount must stay unchanged
    let (relic_after, mold_after) = avatar
        .selected_satchel_block()
        .expect("Multi-Tool must retain selected block after building");
    assert_eq!(relic_after, HeldRelic::ExcavatedEarth);
    assert_eq!(
        mold_after, mold_before,
        "Multi-Tool holo block must stay on the chosen form after building instead of resetting to cube"
    );
    let next_planned = avatar.planned_mount(&world).expect("Next PlannedMount must remain available");
    assert_eq!(
        next_planned.transfer_mold(|m| m),
        mold_before,
        "Next 3D world placement preview must also retain the chosen block form"
    );
}

#[test]
fn test_inventory_enter_projects_selected_item_as_multi_tool_hologram_without_hand_slots() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = fresh_tool_avatar(&world);
    let mut manifest = avatar.snapshot_manifest();
    manifest.credit_code(HeldRelic::IronOre.code(), 2);
    manifest.credit_code(HeldRelic::FieldCamera.code(), 1);
    avatar.commit_manifest(manifest);

    // Open inventory: legacy Q/E hand-equip keys must be ignored and never equip into hands
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(avatar.satchel_open());
    assert!(!avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));
    assert!(!avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    assert_eq!(
        avatar.snapshot_manifest().held_codes(),
        (HeldRelic::RigWrench.code(), HeldRelic::EmptyPalm.code()),
        "Inventory must never equip items into left/right hands via Q/E"
    );

    // Confirming IronOre with Enter closes inventory, enters Construct mode, and projects its hologram
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert!(!avatar.satchel_open());
    assert!(avatar.stance().constructing_mode());
    assert_eq!(avatar.selected_satchel_block().map(|(r, _)| r), Some(HeldRelic::IronOre));

    let mut ore_holo = HoloQuadCounter::empty();
    avatar.emit_figure(&mut ore_holo);
    assert!(
        ore_holo.glowing_quads > 8,
        "Selected non-block item (IronOre) must project as a hologram atop the Multi-Tool, got {}",
        ore_holo.glowing_quads
    );

    // Navigating to FieldCamera and confirming with Enter also projects its hologram without moving it to a hand
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyD)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert_eq!(avatar.selected_satchel_block().map(|(r, _)| r), Some(HeldRelic::FieldCamera));
    assert_eq!(avatar.snapshot_manifest().held_codes().1, HeldRelic::EmptyPalm.code());

    let mut cam_holo = HoloQuadCounter::empty();
    avatar.emit_figure(&mut cam_holo);
    assert!(
        cam_holo.glowing_quads > 8,
        "Selected FieldCamera must project as a hologram atop the Multi-Tool, got {}",
        cam_holo.glowing_quads
    );
}
