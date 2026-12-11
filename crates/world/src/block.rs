mod aerospace_hull;
mod blueprint_block;
mod boarding_parts;
mod cabin_seat;
mod cell;
mod coat;
mod corner;
mod cuboid;
mod diagonal_slope;
mod earth_clods;
mod field_camera;
mod forensic_blocks;
mod gentle_ridge;
mod gentle_valley;
mod gentle_wedge;
mod hex_shield;
mod hull_plate;
mod inverted_ridge;
mod inverted_wedge;
mod martian_parts;
mod mineral_seam;
mod mold;
mod pedal_cluster;
mod pyramid;
mod ridge;
mod shape;
mod sod;
mod space_parts;
mod spawn_plinth;
mod stair;
mod stair_corner;
mod timber_grain;
mod valley;
mod vehicle_parts;
mod vertical_chamfer;
mod wedge;

#[cfg(test)]
mod coat_tests;
#[cfg(test)]
mod tests;

pub use aerospace_hull::AerospacePlating;
pub use blueprint_block::BlueprintBlockMesh;
pub use cabin_seat::CabinSeatMesh;
pub use cell::GridCell;
pub use coat::{CoatedMeshTarget, SurfaceCoat};
pub use corner::CornerHeading;
pub use cuboid::CuboidShape;
pub use diagonal_slope::DiagonalSlope;
pub use earth_clods::EarthClods;
pub(crate) use earth_clods::LOAM_CROWN;
pub use field_camera::FieldCameraTripod;
pub use forensic_blocks::{BlackBoxPodMesh, LaserBeaconMesh, VitrifiedBasaltMesh};
pub use gentle_ridge::GentleRidge;
pub use gentle_valley::GentleValley;
pub use gentle_wedge::GentleWedge;
pub use hull_plate::HullPlate;
pub use inverted_ridge::InvertedRidge;
pub use inverted_wedge::InvertedWedge;
pub use mineral_seam::MineralSeam;
pub use mold::{BlockMold, CardinalTurn, MoldArchetype, PalmMolds};
pub use pedal_cluster::{FootwellPlinth, PedalClusterMesh, WalnutFloorPan};
pub use pyramid::PyramidPeak;
pub use ridge::RidgeCorner;
pub use shape::VoxelShape;
pub use sod::TurfSod;
pub use space_parts::{
    AttitudeNozzleMesh, ConsoleOrrery, FlightConsoleMesh, FusionTorchMesh, NozzleAxis, RcsManifold,
    RocketNozzleMesh, SensorPodAxis,
};
pub use spawn_plinth::{OriginPlinthMesh, SpawnPlinthMesh};
pub use stair::StairFlight;
pub use stair_corner::StairCorner;
pub use timber_grain::{BlockMedium, MediumShape, MiningEdge};
pub use valley::ValleyCorner;
pub use vehicle_parts::WheelProfile;
pub use vertical_chamfer::VerticalChamfer;
pub use wedge::{RampWedge, WedgeHeading};
