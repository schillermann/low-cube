use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, MeshTarget, PlanetaryWorld, Quad, SurfaceCoat,
    WorldEarthworks,
};
use crate::attire::{EvaAttire, HeldRelic, LimbFrame, ToolHologram, ToolNozzle};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar, SatchelPort};
use crate::controls::{ActionBindings, InputTrigger};
use crate::holo_slate::{HoloSlateAvatar, SightCapture};
use super::MultiToolAvatar;

struct CoatDeckProbe {
    colors: Vec<Vec3>,
}

impl CoatDeckProbe {
    const fn empty() -> Self {
        Self { colors: Vec::new() }
    }

    fn matte_black_swatch(&self) -> bool {
        self.colors.iter().any(|c| c.x < 0.12 && c.y < 0.12 && c.z < 0.14)
    }

    fn signal_red_swatch(&self) -> bool {
        self.colors.iter().any(|c| c.x > 0.70 && c.y < 0.22 && c.z < 0.22)
    }

    fn strip_slash(&self) -> bool {
        self.colors.iter().any(|c| c.x > 0.85 && c.y < 0.50 && c.z < 0.35)
    }
}

impl MeshTarget for CoatDeckProbe {
    fn push_quad(&mut self, quad: Quad) {
        if quad.radiate(|g| (g - ToolHologram::DECK_GLOW).abs() < 0.01) {
            quad.transfer(|_, _, _, _, _, col| self.colors.push(col));
        }
    }
}

fn coat_nozzle_avatar(world: &mut dyn PlanetaryWorld) -> MultiToolAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
    let inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let slate = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    let mut avatar = MultiToolAvatar::wrapping(Box::new(slate), bindings);
    avatar.land_on_world(world);
    let mut manifest = avatar.snapshot_manifest();
    manifest.credit_code(HeldRelic::PigmentNozzle.code(), 1);
    manifest.credit_code(HeldRelic::BlackPigment.code(), 4);
    manifest.credit_code(HeldRelic::RedPigment.code(), 4);
    avatar.commit_manifest(manifest);
    avatar.mount_nozzle(ToolNozzle::PigmentNozzle);
    avatar
}

#[test]
fn coat_placard_renders_black_swatch_and_strip_slash_on_holo_glass() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut black = CoatDeckProbe::empty();
    ToolHologram::coat_placard(SurfaceCoat::Charcoal, 0.0).emit_atop_gun(1.0, &frame, &mut black);
    assert!(black.matte_black_swatch(), "Charcoal coat must project a matte-black swatch");
    assert!(!black.strip_slash(), "Charcoal coat must not project the strip-coat slash");

    let mut strip = CoatDeckProbe::empty();
    ToolHologram::coat_placard(SurfaceCoat::Bare, 0.0).emit_atop_gun(1.0, &frame, &mut strip);
    assert!(strip.strip_slash(), "Bare coat must project the strip-coat slash on holo glass");
    assert!(!strip.matte_black_swatch(), "Bare coat must not project a black swatch");
}

#[test]
fn mmb_toggles_apply_and_strip_while_wheel_cycles_owned_pigments_and_q_stays_free() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = coat_nozzle_avatar(&mut world);
    let mut initial = CoatDeckProbe::empty();
    avatar.emit_figure(&mut initial);
    assert!(initial.matte_black_swatch(), "PigmentNozzle must default to owned matte black");

    // Q stays free on foot for the future off-hand shield
    assert!(!avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyQ)));

    // MMB toggles from Apply to Strip without ever entering Construct mode
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    assert!(avatar.stance().excavating_mode(), "COAT NOZZLE must stay locked out of Construct mode");
    let mut stripped = CoatDeckProbe::empty();
    avatar.emit_figure(&mut stripped);
    assert!(stripped.strip_slash(), "Pressing MMB must switch COAT NOZZLE to strip-coat mode");

    // MMB again returns to Apply matte black
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    let mut back = CoatDeckProbe::empty();
    avatar.emit_figure(&mut back);
    assert!(back.matte_black_swatch(), "Pressing MMB again must return to apply mode");

    // Mouse wheel cycles directly to next owned pigment canister (Signal Red)
    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    let mut red = CoatDeckProbe::empty();
    avatar.emit_figure(&mut red);
    assert!(red.signal_red_swatch(), "WheelDown must cycle to the next owned pigment canister");
}

#[test]
fn coat_nozzle_consumes_pigment_on_paint_strips_free_and_pipettes_with_mmb() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = coat_nozzle_avatar(&mut world);
    avatar.rotate_view(0.0, 48.0_f32.to_radians() / 0.0025);
    let (eye, dir, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    let titanium = BlockMold::cube().in_medium(BlockMedium::TitaniumHull);
    assert!(world.place_molded_surface_block(eye, dir, foot, titanium));

    // Select Signal Red via wheel and paint block -> consumes 2 ml RedPigment dose
    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    assert!(avatar.act_hand(1.0, &mut world));
    assert_eq!(world.aimed_surface_coat(eye, dir), Some(SurfaceCoat::SignalRed));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::RedPigment.code()), 2);

    // Switch back to Black via wheel, then pipette the Red block with middle mouse button
    assert!(avatar.dispatch_trigger(InputTrigger::WheelUp));
    assert!(avatar.adjust_aimed_rig(InputTrigger::WheelClick, &mut world));
    let mut picked = CoatDeckProbe::empty();
    avatar.emit_figure(&mut picked);
    assert!(picked.signal_red_swatch(), "MMB pipette must adopt the aimed block's Signal Red coat");

    // Press MMB (mode toggle) to strip paint -> removes coat without consuming any canister
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    assert!(avatar.act_hand(1.0, &mut world));
    assert_eq!(world.aimed_surface_coat(eye, dir), Some(SurfaceCoat::Bare));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::RedPigment.code()), 2);
}

#[test]
fn nozzle_cycle_key_cycles_only_owned_multi_tool_attachments() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = coat_nozzle_avatar(&mut world);
    avatar.mount_nozzle(ToolNozzle::RegolithNozzle);
    let mut manifest = avatar.snapshot_manifest();
    manifest.credit_code(HeldRelic::CarbideBore.code(), 1);
    avatar.commit_manifest(manifest);

    // Owned: Regolith -> Carbide -> Pigment -> Regolith (skips unowned PlasmaCutter)
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyN)));
    assert_eq!(avatar.mounted_nozzle(), ToolNozzle::CarbideBore);
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyN)));
    assert_eq!(avatar.mounted_nozzle(), ToolNozzle::PigmentNozzle);
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyN)));
    assert_eq!(avatar.mounted_nozzle(), ToolNozzle::RegolithNozzle);
}

#[test]
fn selecting_attachment_in_inventory_mounts_nozzle_and_enters_tool_mode() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = coat_nozzle_avatar(&mut world);
    avatar.mount_nozzle(ToolNozzle::RegolithNozzle);
    assert!(avatar.dispatch_trigger(InputTrigger::WheelClick));
    assert!(avatar.stance().constructing_mode());

    // Open inventory (Tab), move cursor from RedPigment (slot 2) to PigmentNozzle (slot 0), and confirm
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Tab)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyA)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyA)));
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter)));
    assert!(!avatar.satchel_open());
    assert_eq!(avatar.mounted_nozzle(), ToolNozzle::PigmentNozzle);
    assert!(
        avatar.stance().excavating_mode(),
        "Mounting a nozzle attachment from inventory must enter active tool mode, not construct mode"
    );
}

#[test]
fn coat_nozzle_self_mixes_secondary_colors_directly_from_base_pigment_vials() {
    let mut world = BiomedCubeWorld::barren(16);
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
    let inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let slate = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    let mut avatar = MultiToolAvatar::wrapping(Box::new(slate), bindings);
    avatar.land_on_world(&mut world);
    let mut manifest = avatar.snapshot_manifest();
    manifest.credit_code(HeldRelic::PigmentNozzle.code(), 1);
    manifest.credit_code(HeldRelic::RedPigment.code(), 2);
    manifest.credit_code(HeldRelic::YellowPigment.code(), 2);
    avatar.commit_manifest(manifest);
    avatar.mount_nozzle(ToolNozzle::PigmentNozzle);

    avatar.rotate_view(0.0, 48.0_f32.to_radians() / 0.0025);
    let (eye, dir, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    let titanium = BlockMold::cube().in_medium(BlockMedium::TitaniumHull);
    assert!(world.place_molded_surface_block(eye, dir, foot, titanium));

    // Only Red + Yellow owned -> wheel unlocks SignalRed -> SafetyOrange -> HazardYellow
    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    assert!(avatar.act_hand(1.0, &mut world));
    assert_eq!(world.aimed_surface_coat(eye, dir), Some(SurfaceCoat::SafetyOrange));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::RedPigment.code()), 1);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::YellowPigment.code()), 1);

    // Cycle away to HazardYellow, then pipette SafetyOrange back via MMB using remaining Red + Yellow
    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    assert!(avatar.adjust_aimed_rig(InputTrigger::WheelClick, &mut world));
    assert!(world.coat_surface(eye, dir, SurfaceCoat::Bare));
    assert!(avatar.act_hand(1.0, &mut world));
    assert_eq!(world.aimed_surface_coat(eye, dir), Some(SurfaceCoat::SafetyOrange));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::RedPigment.code()), 0);
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::YellowPigment.code()), 0);
}
