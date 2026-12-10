use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BiomedCubeWorld, MeshTarget, PlanetaryWorld, Quad};
use crate::attire::{EvaAttire, HeldRelic, LimbFrame, ToolHologram};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar};
use crate::controls::{ActionBindings, InputTrigger, KeyMotion};
use crate::holo_slate::HoloSlateAvatar;
use super::MultiToolAvatar;

struct DeckQuadCapture {
    vertices: Vec<Vec3>,
    colors: Vec<Vec3>,
}

impl DeckQuadCapture {
    const fn empty() -> Self {
        Self { vertices: Vec::new(), colors: Vec::new() }
    }

    fn quad_count(&self) -> usize {
        self.colors.len()
    }
}

impl MeshTarget for DeckQuadCapture {
    fn push_quad(&mut self, quad: Quad) {
        if !quad.radiate(|g| (g - ToolHologram::DECK_GLOW).abs() < 0.01) {
            return;
        }
        quad.transfer(|v0, v1, v2, v3, _, col| {
            self.vertices.extend_from_slice(&[v0, v1, v2, v3]);
            self.colors.push(col);
        });
    }
}

fn fresh_excavate_avatar(world: &dyn PlanetaryWorld) -> MultiToolAvatar {
    let bindings = ActionBindings::seeded();
    let attire = EvaAttire::astronaut().with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
    let inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
    MultiToolAvatar::wrapping(Box::new(slated), bindings)
}

#[test]
fn test_excavate_placard_projects_amber_warning_sign_and_hides_when_holstered() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = fresh_excavate_avatar(&world);

    let mut excavate = DeckQuadCapture::empty();
    avatar.emit_figure(&mut excavate);
    assert_eq!(excavate.quad_count(), 36, "Excavate mode must emit 4 filaments + double-sided pickaxe");
    assert!(
        excavate.colors.iter().all(|c| c.x > c.z * 3.0),
        "Excavate placard must glow in industrial warning amber rather than Construct cyan"
    );

    // Holstering into HandsFree must extinguish the emitter deck completely
    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyE)));
    let mut holstered = DeckQuadCapture::empty();
    avatar.emit_figure(&mut holstered);
    assert_eq!(holstered.quad_count(), 0, "Holstered HandsFree stance must keep the emitter deck dark");
}

#[test]
fn test_excavate_placard_sways_gently_over_time_without_spinning_like_item() {
    let world = BiomedCubeWorld::barren(16);
    let mut avatar = fresh_excavate_avatar(&world);

    let mut initial = DeckQuadCapture::empty();
    avatar.emit_figure(&mut initial);
    for _ in 0..60 {
        avatar.step_motion(1.0 / 60.0, &KeyMotion::idle(), &world);
    }
    let mut swayed = DeckQuadCapture::empty();
    avatar.emit_figure(&mut swayed);

    assert_eq!(initial.vertices.len(), swayed.vertices.len());
    let max_shift = initial
        .vertices
        .iter()
        .zip(swayed.vertices.iter())
        .map(|(a, b)| (*a - *b).length())
        .fold(0.0_f32, f32::max);
    assert!(
        max_shift > 0.001 && max_shift < 0.020,
        "2D pickaxe sign must sway gently back and forth (expected 1..20 mm shift, got {max_shift:.4} m)"
    );
}

#[test]
fn test_excavate_placard_geometry_stays_flat_2d_and_distinct_from_construct_block() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut placard = DeckQuadCapture::empty();
    ToolHologram::excavate_placard(0.0).emit_atop_gun(1.0, &frame, &mut placard);

    // Placard pickaxe emblem quads follow the 24 prong-filament quads (96 vertices)
    let sign_vertices = &placard.vertices[96..];
    assert_eq!(sign_vertices.len(), 48, "Double-sided 6-stroke pickaxe must emit 12 quads");
    let min_z = sign_vertices.iter().map(|v| v.z).fold(f32::INFINITY, f32::min);
    let max_z = sign_vertices.iter().map(|v| v.z).fold(f32::NEG_INFINITY, f32::max);
    assert!(
        (max_z - min_z) < 0.001,
        "2D pickaxe sign must remain flat at rest, got depth={:.4} m",
        max_z - min_z
    );
}

#[test]
fn test_excavate_placard_turns_horizontally_back_and_forth_without_tilting_upward() {
    let frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
    let mut rest = DeckQuadCapture::empty();
    let mut turned = DeckQuadCapture::empty();
    ToolHologram::excavate_placard(0.0).emit_atop_gun(1.0, &frame, &mut rest);
    ToolHologram::excavate_placard(std::f32::consts::FRAC_PI_4).emit_atop_gun(1.0, &frame, &mut turned);

    let rest_sign = &rest.vertices[96..];
    let turned_sign = &turned.vertices[96..];
    let max_dy = rest_sign
        .iter()
        .zip(turned_sign.iter())
        .map(|(a, b)| (a.y - b.y).abs())
        .fold(0.0_f32, f32::max);
    let max_dz = rest_sign
        .iter()
        .zip(turned_sign.iter())
        .map(|(a, b)| (a.z - b.z).abs())
        .fold(0.0_f32, f32::max);
    assert!(max_dy < 1e-5, "Placard must not tilt or rotate upward (max_dy={max_dy:.6})");
    assert!(max_dz > 0.002, "Placard must turn gently back and forth around vertical axis (max_dz={max_dz:.6})");
}
