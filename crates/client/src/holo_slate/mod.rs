mod avatar;
mod catalog;
mod glass;
mod handheld;
mod lift;
mod ports;
mod sight;
mod slab;
mod slab_bands;
#[cfg(test)]
mod slab_tests;
mod solid_glass;
#[cfg(test)]
mod solid_glass_tests;
mod state;
#[cfg(test)]
mod tests;

pub use self::avatar::HoloSlateAvatar;
pub(crate) use self::handheld::{DaylightInk, HandheldGlassSlab, PresentedSlab, SlabInk, TabletInk};
pub(crate) use self::sight::SightCapture;
pub(crate) use self::slab::{GlassSlab, SlabContour};
#[cfg(test)]
pub(crate) use self::slab::{BeveledEdgeSlab, CrystalPlate, EdgeDiodeSlab};
#[cfg(test)]
pub(crate) use self::solid_glass::{SteadyInkTarget, SteadyPaneTarget, SteadyRadianceTarget};
#[cfg(test)]
pub use self::slab_bands::{FooterBandSlab, HeaderBandSlab};
#[cfg(test)]
pub use self::catalog::{ReadyFirstCatalog, SlateCatalog, SlateCategory, SpaceAgeCatalog};
#[cfg(test)]
pub use self::slab::SmokyWellSlab;
