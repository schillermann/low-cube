use glam::Vec3;
use crate::{MeshTarget, Quad};
use super::wedge::WedgeHeading;

/// Immutable pigment finish applied onto any solid voxel block (`0` fields, `Copy + Eq`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceCoat {
    Bare,
    Charcoal,
}

impl SurfaceCoat {
    /// Stable 6-bit wire code packed into the upper bits (`2..8`) of a block stamp's heading byte.
    pub const fn code(self) -> u8 {
        match self {
            Self::Bare => 0,
            Self::Charcoal => 1,
        }
    }

    /// Decodes a wire code back into its surface pigment coat.
    pub const fn from_code(code: u8) -> Self {
        match code {
            1 => Self::Charcoal,
            _ => Self::Bare,
        }
    }

    /// Packs this coat alongside a 2-bit `WedgeHeading` into a single backward-compatible stamp byte.
    pub const fn pack_heading(self, heading: WedgeHeading) -> u8 {
        (self.code() << 2) | (heading.code() & 0x03)
    }

    /// Extracts the `SurfaceCoat` from a packed heading byte (`0` bits yield `Bare`).
    pub const fn from_packed(packed: u8) -> Self {
        Self::from_code(packed >> 2)
    }

    /// True strictly when a pigment coat covers the underlying block material.
    pub const fn painted(self) -> bool {
        !matches!(self, Self::Bare)
    }

    /// Cycles to the next or previous pigment coat setting for the Multi-Tool coat nozzle.
    pub const fn cycled(self, delta: i32) -> Self {
        let idx = (self.code() as i32 + delta).rem_euclid(2) as u8;
        Self::from_code(idx)
    }

    /// Representative RGB swatch tone displayed on the Multi-Tool holo glass.
    pub const fn swatch_rgb(self) -> Vec3 {
        match self {
            Self::Bare => Vec3::new(0.84, 0.92, 0.98),
            Self::Charcoal => Vec3::new(0.06, 0.07, 0.09),
        }
    }

    /// Subtle beam and target-face tint projected by the Multi-Tool coat nozzle.
    pub const fn beam_tint(self) -> Vec3 {
        match self {
            Self::Bare => Vec3::new(0.88, 0.95, 1.00),
            Self::Charcoal => Vec3::new(0.32, 0.36, 0.44),
        }
    }

    /// Concise industrial caption identifying the active coat setting.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Bare => "STRIP COAT",
            Self::Charcoal => "MATTE BLACK",
        }
    }
}

/// Pure-OOP `MeshTarget` decorator applying a `SurfaceCoat` pigment finish to emitted block quads (`2` fields).
pub struct CoatedMeshTarget<'a> {
    origin: &'a mut dyn MeshTarget,
    coat: SurfaceCoat,
}

impl<'a> CoatedMeshTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: &'a mut dyn MeshTarget, coat: SurfaceCoat) -> Self {
        Self { origin, coat }
    }
}

impl MeshTarget for CoatedMeshTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        if !self.coat.painted() || quad.radiate(|g| g > 0.01) {
            self.origin.push_quad(quad);
            return;
        }
        let coated = quad.transfer(|v0, v1, v2, v3, n, col| {
            let luma = (col.x * 0.299 + col.y * 0.587 + col.z * 0.114).clamp(0.0, 1.0);
            let shaded = Vec3::new(0.075, 0.082, 0.096) + Vec3::new(0.115, 0.122, 0.136) * luma;
            Quad::new(v0, v1, v2, v3, n, shaded)
        });
        self.origin.push_quad(coated);
    }
}
