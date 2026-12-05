mod avatar;
mod catalog;
mod glass;
mod ports;
mod sight;
mod state;
#[cfg(test)]
mod tests;

pub use self::avatar::HoloSlateAvatar;
pub(crate) use self::sight::SightCapture;
#[cfg(test)]
pub use self::catalog::{ReadyFirstCatalog, SlateCatalog, SlateCategory, SpaceAgeCatalog};
#[cfg(test)]
pub use self::glass::HoloTintTarget;
