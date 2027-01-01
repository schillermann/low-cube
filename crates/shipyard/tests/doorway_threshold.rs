use glam::Vec3;
use shipyard::{
    EarthCapsuleBlueprint, McrnDartBlueprint, UnnAscentPodBlueprint, UnnOrbitalPodBlueprint,
    UnnVanguardBlueprint,
};
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, CraftBlueprint, CraftPose,
    MoldArchetype, PlanetaryWorld, VehicleAssembly, WorldEarthworks,
};

const WORLD_BLOCKS: u32 = 32;
const CELL_SPAN: f32 = 0.5;
const HALF_EXTENT: f32 = WORLD_BLOCKS as f32 * CELL_SPAN;
const EYE_HEIGHT: f32 = 1.62;
const FLOOR_TOLERANCE: f32 = 0.05;
const KEY_ELEVATION_SCALE: f32 = 16.0;
const SAMPLE_STEPS: [f32; 3] = [0.15, 0.50, 0.85];

/// Deployed spacecraft deck envelope verifying solid floor support across the doorway and all perimeter walls (`3` fields).
struct CockpitDeck {
    label: &'static str,
    origin_xz: (f32, f32),
    deck_y: f32,
}

impl CockpitDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(label: &'static str, origin_xz: (f32, f32), deck_y: f32) -> Self {
        Self { label, origin_xz, deck_y }
    }

    fn verify_solid(&self, world: &dyn PlanetaryWorld) {
        let expected_eye = self.deck_y + EYE_HEIGHT;
        for delta_u in -2_i32..=2 {
            for delta_v in -2_i32..=2 {
                if delta_u.abs() == 2 && delta_v.abs() == 2 {
                    continue;
                }
                for step_u in SAMPLE_STEPS {
                    for step_v in SAMPLE_STEPS {
                        let world_x = self.origin_xz.0 + (delta_u as f32 + step_u - 0.5) * CELL_SPAN;
                        let world_z = self.origin_xz.1 + (delta_v as f32 + step_v - 0.5) * CELL_SPAN;
                        let probe = Vec3::new(world_x, expected_eye + FLOOR_TOLERANCE, world_z);
                        let constrained = world.constrain_to_surface(probe, EYE_HEIGHT);
                        assert!(
                            constrained.y >= expected_eye - FLOOR_TOLERANCE,
                            "{} cockpit deck gap at rel=({delta_u},{delta_v}) local=({step_u:.2},{step_v:.2}): expected >= {expected_eye:.2}, fell to {:.2}",
                            self.label,
                            constrained.y
                        );
                    }
                }
            }
        }
    }
}

/// Focused 1-method contract for verifying cockpit deck integrity on a deployed spacecraft.
trait DeployedCraft {
    fn verify_deck(&self);
}

/// Crane-mounted spacecraft fixture verifying rig-based deck collision (`2` fields).
struct MountedCraft<'a> {
    label: &'static str,
    blueprint: &'a CraftBlueprint,
}

impl<'a> MountedCraft<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(label: &'static str, blueprint: &'a CraftBlueprint) -> Self {
        Self { label, blueprint }
    }
}

impl DeployedCraft for MountedCraft<'_> {
    fn verify_deck(&self) {
        let mut world = BiomedCubeWorld::barren(WORLD_BLOCKS);
        let spot = world.constrain_to_surface(Vec3::new(2.25, HALF_EXTENT + 12.0, 2.25), 0.0);
        let eye = spot + Vec3::Y * EYE_HEIGHT;
        let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
        assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot - Vec3::X * 2.0, rig_mold));
        assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, self.blueprint));

        let mut snapshots = Vec::new();
        world.collect_sector_snapshots(&mut snapshots);
        let deck = snapshots
            .iter()
            .flat_map(|snapshot| {
                let sector = snapshot.sector();
                snapshot.columns().rigs().iter().filter_map(move |rig| {
                    let &(rel_u, rel_v, floor_q, _) = rig
                        .craft_cells()
                        .iter()
                        .find(|(_, _, _, stamp)| BlockMedium::from_code(stamp[2]) == BlockMedium::CrashCouch)?;
                    let (mast_u, mast_v) = world::SectorSnapshot::unpack_uv(rig.local_uv(), sector.0, sector.1);
                    let couch_u = mast_u + i32::from(rel_u);
                    let couch_v = mast_v + i32::from(rel_v);
                    let deck_y = HALF_EXTENT + (f32::from(rig.arm().0) + f32::from(floor_q)) * 0.25;
                    let origin_xz = ((couch_u as f32 + 0.5) * CELL_SPAN, (couch_v as f32 + 0.5) * CELL_SPAN);
                    Some(CockpitDeck::new(self.label, origin_xz, deck_y))
                })
            })
            .next()
            .unwrap_or_else(|| panic!("{} must mount a CrashCouch on the crane rig", self.label));
        deck.verify_solid(&world);
    }
}

/// Free-standing parked spacecraft fixture verifying vehicle-assembly deck collision (`2` fields).
struct ParkedCraft<'a> {
    label: &'static str,
    blueprint: &'a CraftBlueprint,
}

impl<'a> ParkedCraft<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(label: &'static str, blueprint: &'a CraftBlueprint) -> Self {
        Self { label, blueprint }
    }
}

impl DeployedCraft for ParkedCraft<'_> {
    fn verify_deck(&self) {
        let mut world = BiomedCubeWorld::barren(WORLD_BLOCKS);
        let spot = world.constrain_to_surface(Vec3::new(3.25, HALF_EXTENT + 12.0, 0.25), 0.0);
        let lift = self.blueprint.wheel_ground_lift();
        let couch_floor = self
            .blueprint
            .parts()
            .iter()
            .find(|part| part.block_medium() == BlockMedium::CrashCouch)
            .map(|part| part.canonical_key().2 as f32 / KEY_ELEVATION_SCALE)
            .unwrap_or_else(|| panic!("{} must contain a CrashCouch", self.label));
        let pose = CraftPose::parked(spot, glam::Quat::IDENTITY, Vec3::X);
        world.park_vehicle(VehicleAssembly::from_blueprint(self.blueprint.clone(), pose));
        CockpitDeck::new(self.label, (spot.x, spot.z), spot.y + couch_floor + lift).verify_solid(&world);
    }
}

#[test]
fn unn_vanguard_mounted_cockpit_deck_is_solid() {
    let blueprint = UnnVanguardBlueprint::new().craft();
    MountedCraft::new(UnnVanguardBlueprint::TITLE, &blueprint).verify_deck();
}

#[test]
fn unn_vanguard_parked_cockpit_deck_is_solid() {
    let blueprint = UnnVanguardBlueprint::new().craft();
    ParkedCraft::new(UnnVanguardBlueprint::TITLE, &blueprint).verify_deck();
}

#[test]
fn unn_ascent_pod_mounted_cockpit_deck_is_solid() {
    let blueprint = UnnAscentPodBlueprint::new().craft();
    MountedCraft::new(UnnAscentPodBlueprint::TITLE, &blueprint).verify_deck();
}

#[test]
fn unn_ascent_pod_parked_cockpit_deck_is_solid() {
    let blueprint = UnnAscentPodBlueprint::new().craft();
    ParkedCraft::new(UnnAscentPodBlueprint::TITLE, &blueprint).verify_deck();
}

#[test]
fn mcrn_dart_mounted_cockpit_deck_is_solid() {
    let blueprint = McrnDartBlueprint::new().craft();
    MountedCraft::new(McrnDartBlueprint::TITLE, &blueprint).verify_deck();
}

#[test]
fn mcrn_dart_parked_cockpit_deck_is_solid() {
    let blueprint = McrnDartBlueprint::new().craft();
    ParkedCraft::new(McrnDartBlueprint::TITLE, &blueprint).verify_deck();
}

#[test]
fn earth_capsule_mounted_cockpit_deck_is_solid() {
    let blueprint = EarthCapsuleBlueprint::new().craft();
    MountedCraft::new(EarthCapsuleBlueprint::TITLE, &blueprint).verify_deck();
}

#[test]
fn earth_capsule_parked_cockpit_deck_is_solid() {
    let blueprint = EarthCapsuleBlueprint::new().craft();
    ParkedCraft::new(EarthCapsuleBlueprint::TITLE, &blueprint).verify_deck();
}

#[test]
fn unn_orbital_pod_mounted_cockpit_deck_is_solid() {
    let blueprint = UnnOrbitalPodBlueprint::new().craft();
    MountedCraft::new(UnnOrbitalPodBlueprint::TITLE, &blueprint).verify_deck();
}

#[test]
fn unn_orbital_pod_parked_cockpit_deck_is_solid() {
    let blueprint = UnnOrbitalPodBlueprint::new().craft();
    ParkedCraft::new(UnnOrbitalPodBlueprint::TITLE, &blueprint).verify_deck();
}
