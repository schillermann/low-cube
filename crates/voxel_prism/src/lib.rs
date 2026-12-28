mod archetype;
mod brick;
mod cell;
mod coat;
mod crown;
mod frame;
mod hatch_pose;
mod heading;
mod integrity;
mod medium;
mod mining_edge;
mod quad;
mod sod;

#[cfg(test)]
mod tests;

pub const NATURAL_OVERHANG_STAMP: u8 = 0xF0;

pub use self::archetype::{CardinalTurn, MoldArchetype};
pub use self::brick::{
    AnchorOffset, AtomFinish, AtomKind, Brick8, BrickArena, BrickCell, BrickCoord, BrickVolume,
    CellCoord, DismantledSpan, GranularFlag, InertialBricks, LocalSlot, MachineKind, ModuleSpan,
    ModuleSpec, RawAtom, ScalableKind, SpaceModule, SteinerMass, SymmetricInertia,
    MAX_MODULE_AXIS_CELLS,
};
pub use self::cell::GridCell;
pub use self::coat::{CoatBlend, CoatedMeshTarget, SurfaceCoat};
pub use self::crown::{NaturalCrown, ReliefCorner};
pub use self::frame::SurfaceFrame;
pub use self::hatch_pose::{HatchForm, HatchPose};
pub use self::heading::{CornerHeading, WedgeHeading};
pub use self::integrity::HullIntegrity;
pub use self::medium::BlockMedium;
pub use self::mining_edge::MiningEdge;
pub use self::quad::{HologramProjection, MeshTarget, Quad};
pub use self::sod::TurfSod;
