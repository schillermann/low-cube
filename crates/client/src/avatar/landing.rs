use glam::Vec3;
use world::{CosmicFrame, PlanetaryWorld, SatchelManifest, SurvivorWelcome, VehicleAssembly};
use super::body::AvatarBody;
use super::gear::AvatarGear;
use super::sight::AvatarSight;
use super::span::BodySpan;

const PROBE_OFFSETS: [Vec3; 6] = [
    Vec3::Y,
    Vec3::NEG_Y,
    Vec3::X,
    Vec3::NEG_X,
    Vec3::Z,
    Vec3::NEG_Z,
];

/// Focused 1-method contract restoring an avatar's arrival locus, cosmic frame, manifest, and parked helm.
pub(super) trait WorldLanding {
    fn land(&self, state: &mut LandingState<'_>, world: &mut dyn PlanetaryWorld);
}

/// Narrow Tell-Don't-Ask state receiver collaborating with `WorldLanding` decorators (`3` fields).
pub(super) struct LandingState<'a> {
    body: &'a mut AvatarBody,
    sight: &'a mut AvatarSight,
    gear: &'a mut AvatarGear,
}

impl<'a> LandingState<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(
        body: &'a mut AvatarBody,
        sight: &'a mut AvatarSight,
        gear: &'a mut AvatarGear,
    ) -> Self {
        Self { body, sight, gear }
    }

    fn apply_manifest(&mut self, manifest: SatchelManifest) {
        self.gear.apply_survivor_manifest(manifest);
    }

    fn place_upright(&mut self, position: Vec3, surface_up: Vec3) {
        self.body.respawn_at(position);
        self.sight.reset_horizon();
        self.sight.reorient_surface(surface_up, 32.0);
        self.gear.calm_hands();
    }

    fn board_helm(&mut self, assembly: VehicleAssembly, world: &dyn PlanetaryWorld) {
        self.body.board_restored(assembly, self.sight, world);
    }
}

/// Origin `WorldLanding` placing a fresh survivor onto the planetary spawn plinth (`0` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SpawnPlinthLanding;

impl SpawnPlinthLanding {
    /// Primary constructor doing nothing except returning the origin value.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl WorldLanding for SpawnPlinthLanding {
    fn land(&self, state: &mut LandingState<'_>, world: &mut dyn PlanetaryWorld) {
        let landing = BodySpan::landed_on(world).current();
        state.place_upright(landing, world.surface_up_at(landing));
    }
}

/// `WorldLanding` decorator anchoring the saved `CosmicFrame` and restoring a survivor's 3D checkpoint (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct CheckpointLanding<L> {
    origin: L,
}

impl<L> CheckpointLanding<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: L) -> Self {
        Self { origin }
    }
}

impl<L: WorldLanding> WorldLanding for CheckpointLanding<L> {
    fn land(&self, state: &mut LandingState<'_>, world: &mut dyn PlanetaryWorld) {
        let Some(SurvivorWelcome::Restored(record)) = world.assigned_survivor() else {
            self.origin.land(state, world);
            return;
        };
        let pos = record.position();
        world.anchor_to_frame(record.frame(), pos);
        let raw_up = match record.frame() {
            CosmicFrame::DeepSpace(_) => Vec3::Y,
            CosmicFrame::Body(_) | CosmicFrame::BeltAsteroid { .. } => world.surface_up_at(pos),
        };
        let up = if raw_up.length_squared() > 0.25 { raw_up.normalize() } else { Vec3::Y };
        state.place_upright(pos, up);
    }
}

/// `WorldLanding` decorator applying the server-assigned `SatchelManifest` after arrival (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct ManifestLanding<L> {
    origin: L,
}

impl<L> ManifestLanding<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: L) -> Self {
        Self { origin }
    }
}

impl<L: WorldLanding> WorldLanding for ManifestLanding<L> {
    fn land(&self, state: &mut LandingState<'_>, world: &mut dyn PlanetaryWorld) {
        self.origin.land(state, world);
        if let Some(welcome) = world.assigned_survivor() {
            state.apply_manifest(welcome.manifest());
        }
    }
}

/// `WorldLanding` decorator re-seating a restored survivor into a parked spacecraft console at their checkpoint (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct HelmReboardLanding<L> {
    origin: L,
}

impl<L> HelmReboardLanding<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: L) -> Self {
        Self { origin }
    }

    fn probe_parked_helm(&self, pos: Vec3, world: &mut dyn PlanetaryWorld) -> Option<VehicleAssembly> {
        if let Some(deck) = world.sample_deck_frame(pos, 1.5) {
            let up = deck.pose().normal().normalize_or_zero();
            if up.length_squared() > 0.25 {
                for dist in [0.95_f32, 0.45, 1.45] {
                    if let Some(craft) = world.board_vehicle(pos + up * dist, -up, true) {
                        return Some(craft);
                    }
                }
            }
        }
        for axis in PROBE_OFFSETS {
            if let Some(craft) = world.board_vehicle(pos + axis * 0.90, -axis, true) {
                return Some(craft);
            }
        }
        None
    }
}

impl<L: WorldLanding> WorldLanding for HelmReboardLanding<L> {
    fn land(&self, state: &mut LandingState<'_>, world: &mut dyn PlanetaryWorld) {
        self.origin.land(state, world);
        let Some(SurvivorWelcome::Restored(record)) = world.assigned_survivor() else {
            return;
        };
        if let Some(craft) = self.probe_parked_helm(record.position(), world) {
            state.board_helm(craft, world);
        }
    }
}
