mod avatar;
mod catalog;
mod glass;
mod ports;
mod sight;
mod slab;
mod slab_bands;
#[cfg(test)]
mod slab_tests;
mod state;
#[cfg(test)]
mod tests;

pub use self::avatar::HoloSlateAvatar;
pub(crate) use self::sight::SightCapture;
pub(crate) use self::slab::{BeveledEdgeSlab, CrystalPlate, EdgeDiodeSlab, GlassSlab, SlabContour};
pub(crate) use self::slab_bands::HeaderBandSlab;
#[cfg(test)]
pub use self::slab_bands::FooterBandSlab;
#[cfg(test)]
pub use self::catalog::{ReadyFirstCatalog, SlateCatalog, SlateCategory, SpaceAgeCatalog};
#[cfg(test)]
pub use self::glass::HoloTintTarget;
#[cfg(test)]
pub use self::slab::SmokyWellSlab;
