mod atom_shape;
mod atom_signal;
mod colonize;
mod hatch_motion;
mod module_mesh;
mod niche;
mod structure;
mod structure_molded;
mod sweep;

#[cfg(test)]
mod tests;

pub(crate) mod arena { pub use voxel_prism::BrickArena; }
pub(crate) mod atom { pub use voxel_prism::{AtomKind, RawAtom}; }
pub(crate) mod brick { pub use voxel_prism::BrickCell; }
pub(crate) mod coord { pub use voxel_prism::CellCoord; }
pub(crate) mod inertia { pub use voxel_prism::{BrickVolume, DismantledSpan, InertialBricks}; }
pub(crate) mod module { pub use voxel_prism::{MachineKind, ScalableKind, SpaceModule}; }
pub(crate) mod module_spec { pub use voxel_prism::ModuleSpec; }

pub use self::atom_shape::{AtomMolding, AtomSurface};
pub use self::module_mesh::{ModuleSculpture, SpanHologram};
pub use self::niche::{NicheConfinement, NICHE_CONTACT_TOLERANCE};
pub use self::structure::BrickStructure;
pub use voxel_prism::{
    AnchorOffset, AtomKind, Brick8, BrickArena, BrickCell, BrickCoord, BrickVolume, CellCoord,
    DismantledSpan, GranularFlag, InertialBricks, LocalSlot, MachineKind, ModuleSpan, ModuleSpec,
    RawAtom, ScalableKind, SpaceModule, SteinerMass, SymmetricInertia, MAX_MODULE_AXIS_CELLS,
};
