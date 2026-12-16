use glam::Vec3;
use world::{BlockMedium, PlanetaryWorld, VehicleAssembly};

/// Focused contract deciding whether a resolved `VehicleAssembly` perch is admissible.
pub trait SeatAllowance {
    fn admit(&self, assembly: &VehicleAssembly, eye: Vec3, view_dir: Vec3, world: &dyn PlanetaryWorld) -> bool;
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
    fn admit(&self, _: &VehicleAssembly, _: Vec3, _: Vec3, _: &dyn PlanetaryWorld) -> bool {
        true
    }
}

/// `SeatAllowance` decorator restricting clicks to explicit `CrashCouch` or `CrewBerth` seats (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct ExplicitSeatAllowance<A> {
    origin: A,
}

impl<A> ExplicitSeatAllowance<A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: A) -> Self {
        Self { origin }
    }
}

impl<A: SeatAllowance> SeatAllowance for ExplicitSeatAllowance<A> {
    fn admit(&self, assembly: &VehicleAssembly, eye: Vec3, view_dir: Vec3, world: &dyn PlanetaryWorld) -> bool {
        self.origin.admit(assembly, eye, view_dir, world)
            && (assembly.crash_couch_equipped()
                || matches!(world.aimed_surface_medium(eye, view_dir), Some(BlockMedium::CrewBerth)))
    }
}
