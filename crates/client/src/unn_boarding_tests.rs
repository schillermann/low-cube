use glam::Vec3;
use shipyard::{UnnAscentPodBlueprint, UnnVanguardBlueprint};
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, CraftBlueprint, CubePlanet,
    MoldArchetype, PlanetaryWorld, SignalCommand, WorldEarthworks,
};
use crate::attire::{CrewPhysique, EvaAttire};
use crate::avatar::{Avatar, AvatarMotor, AvatarPresence, PlanetaryAvatar};
use crate::black_box::PresenceSink;
use crate::controls::{InputTrigger, KeyMotion, KeyboardControls};
use crate::flight::SurfaceFlight;

/// Tell-Don't-Ask `PresenceSink` monitoring doorway clearance on every physics step (`4` fields).
struct DoorwayWatch {
    label: &'static str,
    hatch_z: f32,
    sill_y: f32,
    position: Vec3,
}

impl DoorwayWatch {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(label: &'static str, hatch_z: f32, sill_y: f32, position: Vec3) -> Self {
        Self { label, hatch_z, sill_y, position }
    }

    fn verify_entered(&self, physique: CrewPhysique) {
        assert!(
            self.position.z > self.hatch_z + 0.30 && (self.position.y - (self.sill_y + 1.0)).abs() < 0.30,
            "{} ({physique:?}) open hatch must let avatar enter cabin at deck height, got {:?} (sill_y={:.2})",
            self.label,
            self.position,
            self.sill_y
        );
    }
}

impl PresenceSink for DoorwayWatch {
    fn receive_presence(&mut self, presence: world::CompanionPresence) {
        self.position = presence.transfer(|_, kinematics, _, _| kinematics.transfer(|pos, _, _, _, _| pos));
        if self.position.z > self.hatch_z - 0.25 {
            assert!(
                self.position.y >= self.sill_y + 0.70,
                "{} avatar dropped through doorway into lower hull at {:?} (sill_y={:.2})",
                self.label,
                self.position,
                self.sill_y
            );
        }
    }
}

/// Immutable ladder-climb and open-hatch walkthrough verification for a UNN spacecraft (`3` fields).
struct BoardingTrial<'a> {
    label: &'static str,
    blueprint: &'a CraftBlueprint,
    physique: CrewPhysique,
}

impl<'a> BoardingTrial<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(label: &'static str, blueprint: &'a CraftBlueprint, physique: CrewPhysique) -> Self {
        Self { label, blueprint, physique }
    }

    fn mount_world(&self) -> (CubePlanet, Vec3) {
        let mut world = BiomedCubeWorld::barren(32);
        let spot = world.constrain_to_surface(Vec3::new(2.25, 28.0, 2.25), 0.0);
        let eye = spot + Vec3::Y * 1.62;
        let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
        assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot - Vec3::X * 2.0, rig_mold));
        assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, self.blueprint));
        (world, spot)
    }

    fn locate_hatch(&self, world: &dyn PlanetaryWorld, spot: Vec3) -> Vec3 {
        let mut hits = Vec::new();
        for y_step in 4..20 {
            for x_offset in -6..=6 {
                let probe = spot + Vec3::new((x_offset as f32) * 0.5, (y_step as f32) * 0.5, -3.0);
                if let Some(face) = world.aimed_surface_face(probe, Vec3::Z) {
                    if face.medium() == BlockMedium::CockpitHatch {
                        hits.push(face.transfer(|center, normal, _, _| center - normal * 0.25));
                    }
                }
            }
            if !hits.is_empty() {
                break;
            }
        }
        assert!(!hits.is_empty(), "{} must expose CockpitHatch", self.label);
        hits.iter().copied().sum::<Vec3>() / (hits.len() as f32)
    }

    fn verify(&self) {
        let (mut world, spot) = self.mount_world();
        let hatch_center = self.locate_hatch(&world, spot);
        let sill_y = hatch_center.y - 0.25;
        assert!(
            world.apply_signal_at(hatch_center + Vec3::X * 0.5, SignalCommand::HatchStage(8)).is_some(),
            "{} left control panel must open CockpitHatch",
            self.label
        );

        let mut forward = KeyMotion::idle();
        forward.register_trigger(InputTrigger::Key(KeyCode::KeyW), true);
        let start = Vec3::new(hatch_center.x, sill_y - 1.5, hatch_center.z - 0.95);
        let mut player = PlanetaryAvatar::with_attire(
            start,
            Box::new(SurfaceFlight::terrestrial(1.0)),
            EvaAttire::astronaut().with_physique(self.physique),
        );
        player.rotate_degrees(180.0, 0.0);

        let mut watch = DoorwayWatch::new(self.label, hatch_center.z, sill_y, start);
        for _ in 0..150 {
            player.step_motion(1.0 / 60.0, &forward, &world);
            player.report_presence(&mut watch);
        }
        watch.verify_entered(self.physique);
    }
}

#[test]
fn unn_vanguard_orbital_cadet_boards_through_open_doorway() {
    let blueprint = UnnVanguardBlueprint::new().craft();
    BoardingTrial::new(UnnVanguardBlueprint::TITLE, &blueprint, CrewPhysique::OrbitalCadet).verify();
}

#[test]
fn unn_vanguard_deck_vanguard_boards_through_open_doorway() {
    let blueprint = UnnVanguardBlueprint::new().craft();
    BoardingTrial::new(UnnVanguardBlueprint::TITLE, &blueprint, CrewPhysique::DeckVanguard).verify();
}

#[test]
fn unn_ascent_pod_orbital_cadet_boards_through_open_doorway() {
    let blueprint = UnnAscentPodBlueprint::new().craft();
    BoardingTrial::new(UnnAscentPodBlueprint::TITLE, &blueprint, CrewPhysique::OrbitalCadet).verify();
}

#[test]
fn unn_ascent_pod_deck_vanguard_boards_through_open_doorway() {
    let blueprint = UnnAscentPodBlueprint::new().craft();
    BoardingTrial::new(UnnAscentPodBlueprint::TITLE, &blueprint, CrewPhysique::DeckVanguard).verify();
}
