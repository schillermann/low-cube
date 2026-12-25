use glam::Vec3;
use winit::keyboard::KeyCode;
use engine::QuadBatch;
use world::{
    BiomedCubeWorld, Callsign, CompanionPortal, CountedMeshTarget, CubePlanet, PlanetaryWorld,
    ProximityUtterance,
};
use crate::avatar::PlanetaryAvatar;
use crate::controls::InputTrigger;
use crate::menu::{
    CargoPodOverlay, EscapeMenu, InspectionModal, ModalDirective, ModalFrame, ModalGameplay,
    ModalKeyboard, ModalStage, OverlayDeck, PortalInvite, ProximityChatOverlay, SolarChartOverlay,
    SuitFoundryOverlay, SystemClipboard,
};
use super::FakeSurface;

struct LoopbackChatWorld {
    origin: CubePlanet,
    spoken: Vec<String>,
    inbox: Vec<ProximityUtterance>,
}

impl LoopbackChatWorld {
    fn new(inbox: Vec<ProximityUtterance>) -> Self {
        Self { origin: BiomedCubeWorld::of_size(16), spoken: Vec::new(), inbox }
    }
}

impl world::GravityField for LoopbackChatWorld {
    fn pull_direction_at(&self, p: Vec3) -> Vec3 { self.origin.pull_direction_at(p) }
    fn surface_up_at(&self, p: Vec3) -> Vec3 { self.origin.surface_up_at(p) }
}
impl world::WorldEarthworks for LoopbackChatWorld {}
impl world::TerrainMesh for LoopbackChatWorld {
    fn emit_surface(&self, t: &mut dyn world::MeshTarget) { self.origin.emit_surface(t); }
}
impl world::VesselPhysics for LoopbackChatWorld {}
impl world::VesselDeck for LoopbackChatWorld {}
impl CompanionPortal for LoopbackChatWorld {
    fn utter_nearby(&mut self, text: &str) {
        self.spoken.push(text.to_string());
    }
    fn drain_utterances(&mut self, out: &mut Vec<ProximityUtterance>) {
        out.append(&mut self.inbox);
    }
}
impl PlanetaryWorld for LoopbackChatWorld {
    fn constrain_to_surface(&self, p: Vec3, h: f32) -> Vec3 { self.origin.constrain_to_surface(p, h) }
}

#[test]
fn test_proximity_chat_modal_decorator_composes_submits_and_fades_feed() {
    let base = InspectionModal::new(EscapeMenu::with_clipboard(
        PortalInvite::empty(),
        SystemClipboard::new().detached(),
    ));
    let mut modal = OverlayDeck::new(
        Box::new(base),
        vec![
            Box::new(SuitFoundryOverlay::closed()),
            Box::new(CargoPodOverlay::at_path(std::env::temp_dir().join("lc_chat_deck_cargo.toml"))),
            Box::new(ProximityChatOverlay::idle()),
            Box::new(SolarChartOverlay::seeded()),
        ],
    );
    let surface = FakeSurface::active();
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
    let incoming = ProximityUtterance::named(4, Callsign::sanitized("Tom"), Vec3::ZERO, "Hi there")
        .expect("utterance");
    assert_eq!(incoming.formatted_line(), "Tom: Hi there");
    let mut world = LoopbackChatWorld::new(vec![incoming]);

    let mut base_batch = QuadBatch::empty();
    let mut base_counter = CountedMeshTarget::new(&mut base_batch);
    modal.emit_ui(&avatar, &mut base_counter);
    let reticle_quads = base_counter.count();

    assert!(!modal.open());
    assert!(modal.toggle_gameplay_trigger(InputTrigger::Key(KeyCode::KeyT), &surface, &mut avatar, &world));
    assert!(modal.open(), "Pressing KeyT must open ProximityChatModal");

    modal.handle_text("t");
    modal.handle_text("Glück auf!");
    assert_eq!(modal.handle_key(KeyCode::Enter, false, &surface, &mut avatar), ModalDirective::ContinueSession);
    assert!(!modal.open(), "Submitting with Enter must return to gameplay");

    modal.sync_world(&avatar, &mut world);
    assert_eq!(world.spoken, vec!["Glück auf!"]);

    let mut ui_batch = QuadBatch::empty();
    let mut ui_counter = CountedMeshTarget::new(&mut ui_batch);
    modal.emit_ui(&avatar, &mut ui_counter);
    assert!(ui_counter.count() > reticle_quads + 20, "Active proximity chat feed must emit HUD glyph quads");

    modal.step(13.0);
    let mut faded_batch = QuadBatch::empty();
    let mut faded_counter = CountedMeshTarget::new(&mut faded_batch);
    modal.emit_ui(&avatar, &mut faded_counter);
    assert_eq!(faded_counter.count(), reticle_quads, "Proximity chat lines must expire cleanly after TTL");
}

#[test]
fn test_proximity_chat_ignores_enter_while_glass_slate_or_satchel_is_open() {
    use crate::avatar::{Avatar, SatchelPort};
    let surface = FakeSurface::active();
    let base = InspectionModal::new(EscapeMenu::with_clipboard(
        PortalInvite::empty(),
        SystemClipboard::new().detached(),
    ));
    let mut modal = OverlayDeck::new(
        Box::new(base),
        vec![
            Box::new(SuitFoundryOverlay::closed()),
            Box::new(CargoPodOverlay::at_path(std::env::temp_dir().join("lc_chat_deck_cargo.toml"))),
            Box::new(ProximityChatOverlay::idle()),
            Box::new(SolarChartOverlay::seeded()),
        ],
    );
    let world = world::BiomedCubeWorld::barren(16);
    let bindings = crate::controls::ActionBindings::seeded();
    let attire = crate::attire::EvaAttire::astronaut()
        .with_relics(crate::attire::HeldRelic::RigWrench, crate::attire::HeldRelic::EmptyPalm);
    let inner = PlanetaryAvatar::with_attire_and_bindings(
        world.constrain_to_surface(Vec3::new(1.25, 22.0, 2.25), 1.0),
        Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
        attire,
        bindings,
    );
    let mut avatar = crate::holo_slate::HoloSlateAvatar::wrapping(Box::new(inner), bindings);

    assert!(avatar.dispatch_trigger(InputTrigger::Key(KeyCode::KeyC)));
    assert!(avatar.satchel_open(), "Glass Slate must report satchel_open while displayed");
    assert!(
        !modal.toggle_gameplay_trigger(InputTrigger::Key(KeyCode::Enter), &surface, &mut avatar, &world),
        "Enter must not open ProximityChatModal while Glass Slate is open"
    );
    assert!(!modal.open(), "ProximityChatModal must remain closed when confirming Glass Slate entries");
}
