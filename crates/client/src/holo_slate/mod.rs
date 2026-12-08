mod avatar;
mod catalog;
mod glass;
mod ports;
mod sight;
mod slab;
#[cfg(test)]
mod slab_tests;
mod state;
#[cfg(test)]
mod tests;

pub use self::avatar::HoloSlateAvatar;
pub(crate) use self::sight::SightCapture;
#[cfg(test)]
pub use self::catalog::{ReadyFirstCatalog, SlateCatalog, SlateCategory, SpaceAgeCatalog};
#[cfg(test)]
pub use self::glass::{HoloTintTarget, LuminousInkTarget};
#[cfg(test)]
pub use self::slab::{BeveledEdgeSlab, CrystalPlate, EdgeDiodeSlab, GlassSlab, SlabContour, SmokyWellSlab};
