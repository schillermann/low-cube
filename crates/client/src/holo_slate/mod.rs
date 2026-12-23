mod avatar;
mod catalog;
mod cube_logo;
mod glass;
mod handheld;
mod lift;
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
pub(crate) use self::cube_logo::CubeLogoSlab;
pub(crate) use self::handheld::{
    BandedGlassSlab, DaylightInk, HandheldGlassSlab, NostromoGlassSlab, PresentedSlab, SlabInk,
    SlabLayers, TabletInk,
};
pub(crate) use self::sight::SightCapture;
pub(crate) use self::slab::{GlassSlab, SlabContour};
#[cfg(test)]
pub(crate) use self::slab::{CrystalPlate, SmokyWellSlab};
#[cfg(test)]
pub(crate) use self::slab_bands::{FooterBandSlab, HeaderBandSlab};
#[cfg(test)]
pub use self::catalog::{ReadyFirstCatalog, SlateCatalog, SlateCategory, SpaceAgeCatalog};
