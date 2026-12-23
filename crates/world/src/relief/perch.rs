use glam::Vec3;
use crate::block::GridCell;
use crate::brick_arena::BrickStructure;
use crate::frame::SurfaceFrame;
use super::craft_cluster::ClusterHelm;
use super::molded_structure::MoldedStructure;
use super::natural_strata::NaturalStrata;
use super::shaft_excavation::ShaftExcavation;
use super::vehicle_assembly::{VehicleAssembly, VehicleAxes};

/// Polymorphic surface seating contract resolving a perched `VehicleAssembly` on blocks, craft, or terrain.
pub(crate) trait SurfacePerch {
    fn resolve(&self, u: i32, v: i32, layer_elev: f32, eye_uv: (f32, f32)) -> Option<VehicleAssembly>;
}

/// Immutable seated anchor on a single `SurfaceFrame` cell (`3` fields).
pub(crate) struct PerchSite<'a> {
    cell: (i32, i32),
    floor: f32,
    frame: &'a SurfaceFrame,
}

impl<'a> PerchSite<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(cell: (i32, i32), floor: f32, frame: &'a SurfaceFrame) -> Self {
        Self { cell, floor, frame }
    }

    pub(crate) fn facing_eye(&self, eye_uv: (f32, f32)) -> VehicleAssembly {
        let (cx, cy) = GridCell::new(self.cell.0, self.cell.1).center();
        let toward = self.frame.tangent() * (eye_uv.0 - cx) + self.frame.bitangent() * (eye_uv.1 - cy);
        let heading = if toward.length_squared() > 1e-4 {
            toward.normalize()
        } else {
            self.frame.tangent()
        };
        self.facing_direction(heading)
    }

    pub(crate) fn facing_direction(&self, heading: Vec3) -> VehicleAssembly {
        let axes = VehicleAxes::new(self.frame.tangent(), self.frame.bitangent(), self.frame.normal());
        let (cx, cy) = GridCell::new(self.cell.0, self.cell.1).center();
        VehicleAssembly::new(self.frame.point_at(cx, cy, self.floor), axes, heading, Vec::new())
    }
}

/// Core `SurfacePerch` seating an avatar directly on natural planetary terrain (`3` fields).
pub(crate) struct TerrainPerch<'a> {
    strata: &'a NaturalStrata,
    shafts: &'a ShaftExcavation,
    frame: &'a SurfaceFrame,
}

impl<'a> TerrainPerch<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(
        strata: &'a NaturalStrata,
        shafts: &'a ShaftExcavation,
        frame: &'a SurfaceFrame,
    ) -> Self {
        Self { strata, shafts, frame }
    }
}

impl SurfacePerch for TerrainPerch<'_> {
    fn resolve(&self, u: i32, v: i32, _layer_elev: f32, eye_uv: (f32, f32)) -> Option<VehicleAssembly> {
        let ground_top = (self.shafts.elevation_at(self.strata, u, v) as f32) * GridCell::SPAN;
        Some(PerchSite::new((u, v), ground_top - GridCell::SPAN, self.frame).facing_eye(eye_uv))
    }
}

/// `SurfacePerch` decorator rejecting perches whose seated headroom is blocked by overhead molded cells (`3` fields).
pub(crate) struct ClearancePerch<'a, P> {
    origin: P,
    molds: &'a dyn MoldedStructure,
    frame: &'a SurfaceFrame,
}

impl<'a, P> ClearancePerch<'a, P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: P, molds: &'a dyn MoldedStructure, frame: &'a SurfaceFrame) -> Self {
        Self { origin, molds, frame }
    }
}

impl<P: SurfacePerch> SurfacePerch for ClearancePerch<'_, P> {
    fn resolve(&self, u: i32, v: i32, layer_elev: f32, eye_uv: (f32, f32)) -> Option<VehicleAssembly> {
        let assembly = self.origin.resolve(u, v, layer_elev, eye_uv)?;
        let seat_floor = self.frame.elevation_of(assembly.origin());
        let top = seat_floor + GridCell::SPAN;
        if self.molds.layer_occupied_at(u, v, top + 0.05)
            || self.molds.layer_occupied_at(u, v, top + GridCell::SPAN + 0.05)
        {
            return None;
        }
        Some(assembly)
    }
}

/// `SurfacePerch` decorator intercepting occupied molded, fleet, and crane layers before delegating to terrain (`3` fields).
pub(crate) struct MoldedPerch<'a, P> {
    origin: P,
    molds: &'a dyn MoldedStructure,
    frame: &'a SurfaceFrame,
}

impl<'a, P> MoldedPerch<'a, P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: P, molds: &'a dyn MoldedStructure, frame: &'a SurfaceFrame) -> Self {
        Self { origin, molds, frame }
    }
}

impl<P: SurfacePerch> SurfacePerch for MoldedPerch<'_, P> {
    fn resolve(&self, u: i32, v: i32, layer_elev: f32, eye_uv: (f32, f32)) -> Option<VehicleAssembly> {
        if self.molds.layer_occupied_at(u, v, layer_elev) {
            return self.molds.perch_at(u, v, layer_elev, eye_uv.0, eye_uv.1, self.frame);
        }
        self.origin.resolve(u, v, layer_elev, eye_uv)
    }
}

/// `SurfacePerch` decorator orienting any craft perch toward its cockpit helm when present (`2` fields).
pub(crate) struct HelmOrientedPerch<'a> {
    grid: &'a BrickStructure,
    frame: &'a SurfaceFrame,
}

impl<'a> HelmOrientedPerch<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(grid: &'a BrickStructure, frame: &'a SurfaceFrame) -> Self {
        Self { grid, frame }
    }
}

impl SurfacePerch for HelmOrientedPerch<'_> {
    fn resolve(&self, u: i32, v: i32, layer_elev: f32, eye_uv: (f32, f32)) -> Option<VehicleAssembly> {
        let base = self.grid.perch_at(u, v, layer_elev, eye_uv.0, eye_uv.1, self.frame)?;
        let Some((eng_u, eng_v, _, eng_h)) = ClusterHelm::new(self.grid).unit() else {
            return Some(base);
        };
        let heading = if (eng_u, eng_v) != (u, v) {
            (self.frame.tangent() * ((eng_u - u) as f32) + self.frame.bitangent() * ((eng_v - v) as f32))
                .normalize_or_zero()
        } else {
            eng_h.forward_vector(self.frame)
        };
        let floor = self.frame.elevation_of(base.origin());
        Some(PerchSite::new((u, v), floor, self.frame).facing_direction(heading))
    }
}

/// `SurfacePerch` decorator refusing to seat onto any bulkhead doorway cell (`2` fields).
pub(crate) struct DoorwayGuardedSurfacePerch<'a, P> {
    origin: P,
    molds: &'a dyn MoldedStructure,
}

impl<'a, P> DoorwayGuardedSurfacePerch<'a, P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: P, molds: &'a dyn MoldedStructure) -> Self {
        Self { origin, molds }
    }
}

struct GroundedPerch<'a> {
    origin: MoldedPerch<'a, ClearancePerch<'a, TerrainPerch<'a>>>,
}

impl<'a> GroundedPerch<'a> {
    const fn new(origin: MoldedPerch<'a, ClearancePerch<'a, TerrainPerch<'a>>>) -> Self {
        Self { origin }
    }

    const fn over_terrain(
        strata: &'a NaturalStrata,
        shafts: &'a ShaftExcavation,
        molds: &'a dyn MoldedStructure,
        frame: &'a SurfaceFrame,
    ) -> Self {
        let clearance = ClearancePerch::new(TerrainPerch::new(strata, shafts, frame), molds, frame);
        Self::new(MoldedPerch::new(clearance, molds, frame))
    }
}

impl SurfacePerch for GroundedPerch<'_> {
    fn resolve(&self, u: i32, v: i32, layer_elev: f32, eye_uv: (f32, f32)) -> Option<VehicleAssembly> {
        self.origin.resolve(u, v, layer_elev, eye_uv)
    }
}

/// Domain envelope concealing the doorway-guarded molded terrain perch chain (`1` field).
pub(crate) struct SurfaceTerrainPerch<'a> {
    origin: DoorwayGuardedSurfacePerch<'a, GroundedPerch<'a>>,
}

impl<'a> SurfaceTerrainPerch<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: DoorwayGuardedSurfacePerch<'a, GroundedPerch<'a>>) -> Self {
        Self { origin }
    }

    /// Secondary constructor assembling the doorway-guarded surface terrain perch.
    pub(crate) const fn over_terrain(
        strata: &'a NaturalStrata,
        shafts: &'a ShaftExcavation,
        molds: &'a dyn MoldedStructure,
        frame: &'a SurfaceFrame,
    ) -> Self {
        let grounded = GroundedPerch::over_terrain(strata, shafts, molds, frame);
        Self::new(DoorwayGuardedSurfacePerch::new(grounded, molds))
    }
}

impl SurfacePerch for SurfaceTerrainPerch<'_> {
    fn resolve(&self, u: i32, v: i32, layer_elev: f32, eye_uv: (f32, f32)) -> Option<VehicleAssembly> {
        self.origin.resolve(u, v, layer_elev, eye_uv)
    }
}

impl<P: SurfacePerch> SurfacePerch for DoorwayGuardedSurfacePerch<'_, P> {
    fn resolve(&self, u: i32, v: i32, layer_elev: f32, eye_uv: (f32, f32)) -> Option<VehicleAssembly> {
        if self.molds.medium_at(u, v, layer_elev).is_some_and(crate::block::BlockMedium::boarding_access) {
            return None;
        }
        self.origin.resolve(u, v, layer_elev, eye_uv)
    }
}

/// `SurfacePerch` decorator intercepting rays that strike a settled `GridBody` before delegating to surface terrain (`3` fields).
pub(crate) struct FleetInterceptPerch<'a, P> {
    origin: P,
    fleet: &'a crate::grid_body::GridFleet,
    ray: super::SurfaceSightRay,
}

impl<'a, P> FleetInterceptPerch<'a, P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(
        origin: P,
        fleet: &'a crate::grid_body::GridFleet,
        ray: super::SurfaceSightRay,
    ) -> Self {
        Self { origin, fleet, ray }
    }
}

impl<P: SurfacePerch> SurfacePerch for FleetInterceptPerch<'_, P> {
    fn resolve(&self, u: i32, v: i32, layer_elev: f32, eye_uv: (f32, f32)) -> Option<VehicleAssembly> {
        crate::grid_body::FleetSight::new(self.fleet.bodies()).perch_or_else(self.ray, 4.5, || {
            self.origin.resolve(u, v, layer_elev, eye_uv)
        })
    }
}
