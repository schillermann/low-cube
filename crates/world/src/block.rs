mod aerospace_hull;
mod airlock_panel;
mod alloy_panel;
mod blueprint_block;
mod boarding_parts;
mod cargo_pod;
pub(crate) mod cell { pub use voxel_prism::GridCell; }
mod chroma_synth;
pub(crate) mod coat { pub use voxel_prism::{CoatBlend, CoatedMeshTarget, SurfaceCoat}; }
mod cockpit_bulkhead;
pub(crate) mod corner { pub use voxel_prism::CornerHeading; }
mod crash_couch;
mod cuboid;
mod diagonal_slope;
mod earth_clods;
mod field_camera;
mod fin_plate;
mod forensic_blocks;
mod gentle_ridge;
mod gentle_valley;
mod gentle_wedge;
mod hex_shield;
mod hull_frame;
mod hull_plate;
mod inverted_ridge;
mod inverted_wedge;
mod landing_leg;
mod martian_parts;
mod mineral_seam;
mod mold;
mod pedal_cluster;
mod pyramid;
mod ridge;
mod shape;
pub(crate) mod sod { pub use voxel_prism::TurfSod; }
mod space_parts;
mod spawn_plinth;
mod stair;
mod stair_corner;
mod steep_wedge;
mod suit_foundry;
mod timber_grain;
mod valley;
mod vehicle_parts;
mod vertical_chamfer;
mod wall_display;
mod wedge;

#[cfg(test)]
mod coat_tests;
#[cfg(test)]
mod tests;

pub use blueprint_block::BlueprintBlockMesh;
pub(crate) use boarding_parts::PlacedHatch;
pub use boarding_parts::{HatchForm, HatchPose};
pub(crate) use cargo_pod::SpanCargoPod;
pub(crate) use chroma_synth::SpanChromaSynth;
pub use cell::GridCell;
pub use coat::{CoatBlend, CoatedMeshTarget, SurfaceCoat};
pub use cockpit_bulkhead::{CabinLightMesh, WallConsoleMesh};
pub use wall_display::WallDisplayMesh;
pub use corner::CornerHeading;
pub use crash_couch::CrashCouchMesh;
pub use cuboid::CuboidShape;
pub use diagonal_slope::DiagonalSlope;
pub use earth_clods::EarthClods;
pub(crate) use earth_clods::LOAM_CROWN;
pub use field_camera::FieldCameraTripod;
pub use fin_plate::{FinPlate, FinWedge};
pub use forensic_blocks::{BlackBoxPodMesh, LaserBeaconMesh, VitrifiedBasaltMesh};
pub use gentle_ridge::GentleRidge;
pub use gentle_valley::GentleValley;
pub use gentle_wedge::GentleWedge;
pub use hull_frame::{DamagedHullTarget, HullFrameMesh, SpanFrameMesh};
pub use hull_plate::HullPlate;
pub use inverted_ridge::InvertedRidge;
pub use inverted_wedge::InvertedWedge;
pub use landing_leg::{GearFold, LandingLegMesh, StrutMount};
pub use mineral_seam::MineralSeam;
pub use mold::{BlockMold, CardinalTurn, MoldArchetype, PalmMolds};
pub use pedal_cluster::{FootwellPlinth, PedalClusterMesh, WalnutFloorPan};
pub use pyramid::PyramidPeak;
pub use ridge::RidgeCorner;
pub use shape::VoxelShape;
pub use sod::TurfSod;
pub use space_parts::{
    AttitudeNozzleMesh, BellFinish, ConsoleOrrery, FlightConsoleMesh, FlushCornerPod,
    FusionTorchMesh, NozzleAxis, NozzleCluster, RcsManifold, RcsMount, RcsSculpture,
    RocketNozzleMesh, SensorPodAxis, SideFlangePod,
};
pub use spawn_plinth::{OriginPlinthMesh, SpawnPlinthMesh};
pub use stair::StairFlight;
pub use stair_corner::StairCorner;
pub use steep_wedge::{SteepCornerWedge, SteepWedge};
pub use timber_grain::{BlockMedium, MediumShape, MiningEdge};
pub use valley::ValleyCorner;
pub use vehicle_parts::WheelProfile;
pub use vertical_chamfer::VerticalChamfer;
pub use wedge::{RampWedge, WedgeHeading};
