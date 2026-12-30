mod aimed_face;
mod cantilever_rig;
mod clipmap;
mod column_clearance;
pub(crate) mod corner { pub use voxel_prism::{NaturalCrown, ReliefCorner}; }
mod craft_cluster;
mod craft_entity;
mod crane_dock;
mod crust_vault;
mod elevation;
mod face;
mod facet;
mod helm_probe;
mod mineral_vein;
mod molded_structure;
mod natural_strata;
mod overhang_molds;
mod palette;
mod perch;
mod planned_mount;
mod shaft_excavation;
mod sight_ray;
mod strata;
mod terraced;
mod turf_habitat;
mod turf_scars;
mod vehicle_assembly;
mod vessel_roster;
mod wall;
mod zoned;

#[cfg(test)]
mod cantilever_rig_tests;
#[cfg(test)]
mod corner_seam_tests;
#[cfg(test)]
mod mineral_vein_tests;
#[cfg(test)]
mod shaft_story_tests;
#[cfg(test)]
mod soil_clod_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod watertight_tests;
#[cfg(test)]
mod wedge_seam_tests;

pub(crate) use cantilever_rig::{BlueprintHoist, ClampLamp, RigArm};
pub use cantilever_rig::{
    DeskControlCue, RigJoystick, MAX_CRANE_DOCK_ALTITUDE, MAX_CRANE_DOCK_RADIUS, RigClampOutcome,
};
pub use cantilever_rig::TurntableSpin;
pub use crane_dock::{CraneDockOrder, CraneDockQueryOrder, CraneDockQueryReply, CraneDockResult};
pub(crate) use corner::NaturalCrown;
pub(crate) use craft_cluster::{CockpitSeatPerch, CraftCluster};
pub(crate) use craft_entity::PosedHull;
pub(crate) use vehicle_assembly::PartFootprint;
pub(crate) use molded_structure::{MoldedStructure, SanctuaryPlinth, SectorCanvas, SectorVault};
pub(crate) use perch::{
    DoorwayGuardedSurfacePerch, FleetInterceptPerch, HelmOrientedPerch, PerchSite, SurfacePerch,
    SurfaceTerrainPerch,
};
pub(crate) use natural_strata::NaturalStrata;
pub(crate) use shaft_excavation::ShaftExcavation;
pub(crate) use turf_habitat::{CanopyHabitat, NaturalHabitat, TurfHabitat};
pub(crate) use turf_scars::TurfScars;
pub(crate) use vessel_roster::{AlteredDomain, DomainAlteration, FleetVessels, RiggedVessels, VesselRoster};
pub use craft_entity::{
    BlueprintCatalog, BlueprintScreen, CellRole, CockpitScreen, CraftBlueprint, CraftIdentity,
    CraftPose, DeckFrame, HelmLocks, HullOptic, HullVolume, HullWireframe, JetTone, LaunchReadiness,
    LaunchTriptych, OpticMount, SeatOccupancy, VesselSink, MAX_EXHAUST_JETS, MAX_WIRE_EDGES,
};
pub use crust_vault::CrustVault;
pub use clipmap::{ClipmapLod, PlanetHeightClipmap};
pub use elevation::ReliefElevation;
pub use face::{FacetedReliefFace, MeadowRing, MeadowStamp, MEADOW_RING_SLOTS};
pub use facet::ReliefFacet;
pub use mineral_vein::{ExposedStratum, HollowVeins, LivingVeins, SubterraneanVeins};
pub use palette::ReliefPalette;
pub use aimed_face::AimedFace;
pub use planned_mount::{MountBearing, MountDomain, MountSite, PlannedMount};
pub use sight_ray::SurfaceSightRay;
pub use terraced::TerracedRelief;
pub use vehicle_assembly::{
    AttitudeGuidance, CockpitAxes, HullBreachState, HullStress, PerchedOptic, PilotOrder,
    RigidImpulse, VehicleAssembly, VehiclePart,
};
#[cfg(test)]
pub use elevation::ZonedRelief;
#[cfg(test)]
pub use strata::ReliefStrata;
