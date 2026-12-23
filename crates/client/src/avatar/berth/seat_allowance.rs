use glam::Vec3;
use world::{BlockMedium, PlanetaryWorld};

/// Focused contract deciding whether an aimed surface along a sight ray is admissible for perching.
pub trait SeatAllowance {
    fn admits(&self, eye: Vec3, view_dir: Vec3, world: &dyn PlanetaryWorld) -> bool;
}

/// Focused contract deciding whether a struck `BlockMedium` qualifies as an explicit click-seat.
pub trait MediumSeat {
    fn admits(&self, medium: BlockMedium) -> bool;
}

/// Leaf `SeatAllowance` admitting any terrain, block, or craft surface (`0` fields).
#[derive(Clone, Copy, Debug)]
pub struct AnySurfaceSeat;

impl AnySurfaceSeat {
    /// Primary constructor doing nothing except creating the leaf allowance.
    pub const fn new() -> Self {
        Self
    }
}

impl SeatAllowance for AnySurfaceSeat {
    fn admits(&self, _: Vec3, _: Vec3, _: &dyn PlanetaryWorld) -> bool {
        true
    }
}

/// Closed leaf `MediumSeat` rejecting all block mediums unless granted by an outer decorator (`0` fields).
#[derive(Clone, Copy, Debug)]
pub struct NoMediumSeat;

impl NoMediumSeat {
    /// Primary constructor doing nothing except creating the closed leaf.
    pub const fn new() -> Self {
        Self
    }
}

impl MediumSeat for NoMediumSeat {
    fn admits(&self, _: BlockMedium) -> bool {
        false
    }
}

/// `MediumSeat` decorator admitting a single dedicated seat `BlockMedium` and delegating otherwise (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct DedicatedMediumSeat<M> {
    origin: M,
    medium: BlockMedium,
}

impl<M> DedicatedMediumSeat<M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: M, medium: BlockMedium) -> Self {
        Self { origin, medium }
    }
}

impl<M: MediumSeat> MediumSeat for DedicatedMediumSeat<M> {
    fn admits(&self, medium: BlockMedium) -> bool {
        medium == self.medium || self.origin.admits(medium)
    }
}

/// `SeatAllowance` resolving the aimed `BlockMedium` once and delegating admission to a `MediumSeat` (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct AimedSeatAllowance<M> {
    seat: M,
}

impl<M> AimedSeatAllowance<M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(seat: M) -> Self {
        Self { seat }
    }
}

/// Domain envelope concealing click-admissible cabin seats (`CrashCouch` and `CrewBerth`, `1` field).
#[derive(Clone, Copy, Debug)]
pub struct CabinSeatAllowance {
    origin: AimedSeatAllowance<DedicatedMediumSeat<DedicatedMediumSeat<NoMediumSeat>>>,
}

impl CabinSeatAllowance {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        origin: AimedSeatAllowance<DedicatedMediumSeat<DedicatedMediumSeat<NoMediumSeat>>>,
    ) -> Self {
        Self { origin }
    }

    /// Secondary constructor assembling click-admissible cabin seats (`CrashCouch` and `CrewBerth`).
    pub const fn assembled() -> Self {
        let seats = DedicatedMediumSeat::new(
            DedicatedMediumSeat::new(NoMediumSeat::new(), BlockMedium::CrewBerth),
            BlockMedium::CrashCouch,
        );
        Self::new(AimedSeatAllowance::new(seats))
    }
}

impl SeatAllowance for CabinSeatAllowance {
    fn admits(&self, eye: Vec3, view_dir: Vec3, world: &dyn PlanetaryWorld) -> bool {
        self.origin.admits(eye, view_dir, world)
    }
}

impl<M: MediumSeat> SeatAllowance for AimedSeatAllowance<M> {
    fn admits(&self, eye: Vec3, view_dir: Vec3, world: &dyn PlanetaryWorld) -> bool {
        world.aimed_surface_medium(eye, view_dir).is_some_and(|m| self.seat.admits(m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cabin_seat_decorator_admits_crash_couch_and_crew_berth_only() {
        let seat = DedicatedMediumSeat::new(
            DedicatedMediumSeat::new(NoMediumSeat::new(), BlockMedium::CrewBerth),
            BlockMedium::CrashCouch,
        );
        assert!(seat.admits(BlockMedium::CrashCouch));
        assert!(seat.admits(BlockMedium::CrewBerth));
        assert!(!seat.admits(BlockMedium::TitaniumHull));
        assert!(!seat.admits(BlockMedium::TurfEarth));
        assert!(!seat.admits(BlockMedium::FlightConsole));
    }

    #[test]
    fn aimed_cabin_seats_reject_bare_terrain_and_admit_crash_couch() {
        use world::{BiomedCubeWorld, BlockMold, CardinalTurn, MoldArchetype, WorldEarthworks};
        let mut world = BiomedCubeWorld::barren(16);
        let spot = world.constrain_to_surface(Vec3::new(1.25, 10.0, 1.25), 1.0);
        let eye = spot + Vec3::Y * 1.62;
        assert!(AnySurfaceSeat::new().admits(eye, Vec3::NEG_Y, &world));
        assert!(!CabinSeatAllowance::assembled().admits(eye, Vec3::NEG_Y, &world));
        let couch = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CrashCouch);
        assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot + Vec3::X * 2.0, couch));
        assert!(CabinSeatAllowance::assembled().admits(eye, Vec3::NEG_Y, &world));
    }
}
