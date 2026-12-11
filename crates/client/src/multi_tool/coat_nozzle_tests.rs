use glam::Vec3;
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

fn coat_nozzle_avatar(world: &dyn PlanetaryWorld) -> MultiToolAvatar {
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
fn wheel_scroll_toggles_holo_glass_between_black_and_strip_when_coat_nozzle_mounted() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = coat_nozzle_avatar(&world);
    let mut initial = CoatDeckProbe::empty();
    avatar.emit_figure(&mut initial);
    assert!(initial.matte_black_swatch(), "PigmentNozzle must default to matte black on holo glass");

    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    let mut after_scroll = CoatDeckProbe::empty();
    avatar.emit_figure(&mut after_scroll);
    assert!(after_scroll.strip_slash(), "Scrolling wheel must switch holo glass to strip-coat mode");

    assert!(avatar.dispatch_trigger(InputTrigger::WheelUp));
    let mut back_to_black = CoatDeckProbe::empty();
    avatar.emit_figure(&mut back_to_black);
    assert!(back_to_black.matte_black_swatch(), "Scrolling back must return holo glass to matte black");
}

#[test]
fn coat_nozzle_paints_and_strips_titanium_block_without_excavating_it() {
    let mut world = BiomedCubeWorld::barren(16);
    let mut avatar = coat_nozzle_avatar(&world);
    // Pitch down so the avatar aims directly at a nearby surface block in front of it
    avatar.rotate_view(0.0, 48.0_f32.to_radians() / 0.0025);
    let (eye, dir, foot, _, _) = SightCapture::from_avatar(&avatar).aim_ray();
    let titanium = BlockMold::cube().in_medium(BlockMedium::TitaniumHull);
    assert!(world.place_molded_surface_block(eye, dir, foot, titanium));

    // Clicking with PigmentNozzle paints the Titanium block black without breaking it
    assert!(avatar.act_hand(1.0, &mut world));
    assert_eq!(world.aimed_surface_medium(eye, dir), Some(BlockMedium::TitaniumHull));

    // Scrolling switches to Bare (strip paint) and clicking removes the black coat
    assert!(avatar.dispatch_trigger(InputTrigger::WheelDown));
    assert!(avatar.act_hand(1.0, &mut world));
    assert_eq!(world.aimed_surface_medium(eye, dir), Some(BlockMedium::TitaniumHull));
}
