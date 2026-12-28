use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, BlockMold, CountedMeshTarget, MeshTarget, PlanetaryWorld, Quad, SatchelManifest};
use crate::attire::{EvaAttire, HeldRelic, LimbFrame};
use crate::avatar::{Avatar, AvatarOptics, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, ControlAction, InputTrigger};
use super::{HoloSlateAvatar, ReadyFirstCatalog, SlateCatalog, SlateCategory, SpaceAgeCatalog};

struct VoidTarget;
impl MeshTarget for VoidTarget {
    fn push_quad(&mut self, _quad: Quad) {}
}

fn equipped_slate_avatar(world: &dyn PlanetaryWorld, items: &[(HeldRelic, u32)]) -> HoloSlateAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::SuitRadio);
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
    HoloSlateAvatar::wrapping(Box::new(inner), bindings)
}

#[test]
fn test_glass_slate_opens_on_hotkey_emits_frameless_glass_and_closes_on_escape() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_slate_avatar(&world, &[]);
    let mut closed_sink = VoidTarget;
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut closed_sink).is_none());

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    let mut sink = VoidTarget;
    let mut open_quads = CountedMeshTarget::new(&mut sink);
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut open_quads).is_some());
    assert!(open_quads.count() > 120, "Open frameless glass slate must emit glass pane, tabs, rows, and 3D holo miniature");

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyD)), "D must advance category tab");
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyS)), "S must move selection down");
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Escape)), "Esc must stow glass slate");
    let mut closed_after = VoidTarget;
    assert!(avatar.emit_inspection_stage(crate::surface::DisplayFrame::hd(), &mut closed_after).is_none());
}

#[test]
fn test_ready_first_catalog_decorator_prioritizes_affordable_blueprints() {
    let mut manifest = SatchelManifest::empty();
    manifest.credit_code(HeldRelic::TitaniumBillet.code(), 2);
    manifest.credit_code(HeldRelic::IronOre.code(), 1);
    let catalog = ReadyFirstCatalog::new(SpaceAgeCatalog::new());
    let mut entries = Vec::new();
    catalog.collect_category(SlateCategory::HullParts, &manifest, &mut entries);
    assert_eq!(
        entries[0].product(),
        HeldRelic::TitaniumHull,
        "ReadyFirstCatalog decorator must float affordable TitaniumHull above unaffordable entries"
    );
}

#[test]
fn test_multi_tool_holo_prints_selected_blueprint_into_world_and_consumes_ingredients() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_slate_avatar(&world, &[(HeldRelic::TimberBlock, 2)]);

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)), "Confirming affordable PlankBlock must arm holo print");
    assert!(avatar.planned_mount(&world).is_some(), "Armed Multi-Tool blueprint must project a PlannedMount hologram");

    let mut preview_sink = VoidTarget;
    let mut preview_quads = CountedMeshTarget::new(&mut preview_sink);
    avatar.emit_placement_preview(&world, &mut preview_quads);
    assert!(preview_quads.count() > 0, "Armed Multi-Tool must emit luminous 3D placement hologram");

    assert!(avatar.print_armed_blueprint(&mut world), "Multi-Tool blueprint print must place armed blueprint into world");
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::TimberBlock.code()),
        1,
        "Holo-printing must consume exactly 1 TimberBlock from satchel"
    );
}

#[test]
fn test_direct_fabrication_crafts_eva_tool_into_satchel() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_slate_avatar(&world, &[(HeldRelic::CopperOre, 2), (HeldRelic::GoldOre, 1)]);

    let radios_before = avatar.snapshot_manifest().count_of(HeldRelic::SuitRadio.code());
    // Open Glass Slate (HullParts), press A -> EvaTools (SuitRadio floats ready-first)
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyA)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::SuitRadio.code()),
        radios_before + 1,
        "Direct fabrication of SuitRadio must add 1 transceiver to satchel"
    );
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::GoldOre.code()), 0);
}

#[test]
fn test_holo_tint_target_and_no_palm_block_rendering() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
    let mut palm_sink = VoidTarget;
    let mut palm_quads = CountedMeshTarget::new(&mut palm_sink);
    HeldRelic::TitaniumHull.figure(BlockMold::cube()).emit_in_palm(1.0, &frame, &mut palm_quads);
    assert_eq!(palm_quads.count(), 0, "Placeable hull blocks must never render balanced on the open glove palm");

    let mut tool_sink = VoidTarget;
    let mut tool_quads = CountedMeshTarget::new(&mut tool_sink);
    HeldRelic::RigWrench.figure(BlockMold::cube()).emit_in_palm(1.0, &frame, &mut tool_quads);
    assert!(tool_quads.count() > 0, "EVA Multi-Tool must still render gripped in the right hand");

    let mut showcase_sink = VoidTarget;
    let mut showcase_quads = CountedMeshTarget::new(&mut showcase_sink);
    HeldRelic::TitaniumHull.figure(BlockMold::cube()).emit_showcase(&frame, &mut showcase_quads);
    assert!(showcase_quads.count() > 0, "Showcase must project real-color 3D miniatures onto glass slate");
    assert_eq!(ActionBindings::seeded().label_for(ControlAction::GlassSlate), "C");
}

struct GlowBounds {
    max_z: f32,
    max_y: f32,
    holo_quads: usize,
    phantom_lights: usize,
}

impl GlowBounds {
    const fn empty() -> Self {
        Self { max_z: f32::NEG_INFINITY, max_y: f32::NEG_INFINITY, holo_quads: 0, phantom_lights: 0 }
    }
}

impl MeshTarget for GlowBounds {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        if (0.60..0.78).contains(&glow) {
            self.holo_quads += 1;
        }
        if (0.78..1.98).contains(&glow) {
            self.phantom_lights += 1;
        }
        quad.transfer(|v0, v1, v2, v3, _, _| {
            for v in [v0, v1, v2, v3] {
                self.max_z = self.max_z.max(v.z);
                self.max_y = self.max_y.max(v.y);
            }
        });
    }
}

#[test]
fn test_multi_tool_gun_silhouette_and_top_mounted_block_hologram() {
    let local_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut gun = GlowBounds::empty();
    HeldRelic::RigWrench.figure(BlockMold::cube()).emit_in_palm(1.0, &local_frame, &mut gun);
    assert!(gun.max_z > 0.25, "Multi-Tool gun barrel must project forward along +Z, got {}", gun.max_z);
    assert!(gun.max_y > 0.11, "Multi-Tool gun must include top holo-projector deck, got {}", gun.max_y);

    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_slate_avatar(&world, &[(HeldRelic::TimberBlock, 2)]);
    let mut unarmed = GlowBounds::empty();
    avatar.emit_figure(&mut unarmed);
    assert_eq!(unarmed.holo_quads, 0, "Unarmed Multi-Tool + SuitRadio must not project a block hologram yet");

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    let mut armed = GlowBounds::empty();
    avatar.emit_figure(&mut armed);
    assert!(
        armed.holo_quads > 16,
        "Armed Multi-Tool gun must project glowing 3D block hologram atop its emitter deck, got {}",
        armed.holo_quads
    );
    assert_eq!(
        armed.phantom_lights, unarmed.phantom_lights,
        "Gun-mounted block hologram must stay below 0.78 glow so it injects zero phantom point lights"
    );
}

#[test]
fn test_multi_tool_hand_excavates_in_ticks_even_with_armed_blueprint() {
    use crate::avatar::AvatarMotor as _;
    use crate::controls::KeyMotion;

    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_slate_avatar(&world, &[(HeldRelic::TimberBlock, 2)]);
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));

    let earth_before = avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code());
    assert!(!avatar.use_right_hand(&mut world));
    let mut cleaved = false;
    for _ in 0..143 {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        if avatar.step_digging(&mut world) {
            cleaved = true;
        }
    }
    assert!(cleaved, "Holding the Multi-Tool hand must excavate in 144 ticks even while blueprint is armed");
    let _ = avatar.release_hand(&mut world);
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()),
        earth_before + 1,
        "Multi-Tool tick excavation must harvest terrain into satchel"
    );
}

#[test]
fn test_inventory_selects_and_swaps_crafted_multi_tool_nozzle_attachments() {
    use crate::attire::{ToolCondition, ToolNozzle};

    let world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_slate_avatar(
        &world,
        &[(HeldRelic::CarbideBore, 1), (HeldRelic::PlasmaCutter, 1)],
    );
    assert_eq!(avatar.mounted_nozzle(), ToolNozzle::RegolithNozzle);

    // Open Inventory (Tab) -> navigate to stocked nozzle attachments and mount/swap/unmount cleanly.
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    let mut mounted_plasma = false;
    for _ in 0..8 {
        if avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)) {
            if avatar.mounted_nozzle() == ToolNozzle::PlasmaCutter {
                mounted_plasma = true;
                break;
            }
            assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
        }
        let _ = avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyD));
    }
    assert!(mounted_plasma || avatar.mounted_nozzle() == ToolNozzle::CarbideBore);

    // Each nozzle attachment sculpts distinct 3D muzzle geometry onto the Multi-Tool gun
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut counts = [0usize; 3];
    for (idx, nozzle) in [ToolNozzle::RegolithNozzle, ToolNozzle::CarbideBore, ToolNozzle::PlasmaCutter].iter().enumerate() {
        let mut sink = VoidTarget;
        let mut counter = CountedMeshTarget::new(&mut sink);
        HeldRelic::RigWrench.figure(nozzle.into_mold(ToolCondition::Pristine)).emit_in_palm(1.0, &frame, &mut counter);
        counts[idx] = counter.count();
    }
    assert!(counts[1] > counts[0] && counts[2] > counts[1], "Attachments must add distinct 3D muzzle geometry: {counts:?}");
}

#[test]
fn test_glass_slate_confirms_strictly_on_enter_ignoring_e_q_and_mouse_click() {
    use crate::avatar::AvatarMotor;
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = equipped_slate_avatar(&world, &[(HeldRelic::CopperOre, 2), (HeldRelic::GoldOre, 1)]);
    // Open Glass Slate (HullParts), step left once -> EvaTools (SuitRadio affordable at top via ReadyFirstCatalog)
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyA)));

    let before = avatar.snapshot_manifest().count_of(HeldRelic::SuitRadio.code());
    let _ = avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE));
    let _ = avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ));
    assert!(!avatar.act_hand(1.0, &mut world));
    assert!(!avatar.act_hand(-1.0, &mut world));
    assert_eq!(
        avatar.snapshot_manifest().count_of(HeldRelic::SuitRadio.code()),
        before,
        "E, Q, and mouse clicks must not select or craft highlighted Glass Slate entries"
    );

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::SuitRadio.code()), before + 1);
}
