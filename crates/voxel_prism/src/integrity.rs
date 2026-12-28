/// Polymorphic structural assembly & damage state of a `0.5 m` voxel atom (`0` fields, `Copy + Eq`).
///
/// Packed into bits `6..=7` of `RawAtom::stamp()[1]` (`00 = Intact`, `01 = Frame`, `10 = Damaged`)
/// for 100% backward compatibility with existing `chronicle.wal` files and spacecraft blueprints.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HullIntegrity {
    Intact,
    Frame,
    Damaged,
}

impl HullIntegrity {
    /// Stable 2-bit wire code stored in bits `6..=7` of a block stamp's heading/coat byte.
    pub const fn code(self) -> u8 {
        match self {
            Self::Intact => 0,
            Self::Frame => 1,
            Self::Damaged => 2,
        }
    }

    /// Decodes a 2-bit wire code back into its structural integrity state.
    pub const fn from_code(code: u8) -> Self {
        match code & 0x03 {
            1 => Self::Frame,
            2 => Self::Damaged,
            _ => Self::Intact,
        }
    }

    /// Extracts `HullIntegrity` from bits `6..=7` of a packed heading/coat byte (`00` yields `Intact`).
    pub const fn from_packed(packed: u8) -> Self {
        Self::from_code((packed >> 6) & 0x03)
    }

    /// Packs this integrity state into bits `6..=7` while preserving lower heading (`0..=1`) and coat (`2..=5`) bits.
    pub const fn pack_into(self, packed: u8) -> u8 {
        (packed & 0x3F) | ((self.code() & 0x03) << 6)
    }

    /// True strictly when the block is completely welded and seals pressurized interiors against vacuum.
    pub const fn airtight(self) -> bool {
        matches!(self, Self::Intact)
    }

    /// True when the block is an open, unwelded (or stripped) structural metal girder skeleton.
    pub const fn frame(self) -> bool {
        matches!(self, Self::Frame)
    }

    /// True when the block has dented/scorched plating exposing ribs underneath.
    pub const fn damaged(self) -> bool {
        matches!(self, Self::Damaged)
    }

    /// True when the block is intact and undamaged.
    pub const fn intact(self) -> bool {
        matches!(self, Self::Intact)
    }

    /// True when a handheld Expanse `WeldTorch` can weld or repair this block to `Intact`.
    pub const fn weldable(self) -> bool {
        matches!(self, Self::Frame | Self::Damaged)
    }

    /// Next structural degradation stage under impact or reentry thermal damage.
    pub const fn degraded(self) -> Self {
        match self {
            Self::Intact => Self::Damaged,
            Self::Damaged | Self::Frame => Self::Frame,
        }
    }

    /// Structural mass multiplier relative to an intact plated block.
    pub const fn mass_fraction(self) -> f64 {
        match self {
            Self::Intact => 1.0,
            Self::Damaged => 0.65,
            Self::Frame => 0.20,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{BlockMedium, MoldArchetype, RawAtom, SurfaceCoat, WedgeHeading};
    use super::HullIntegrity;

    #[test]
    fn hull_integrity_packs_into_top_two_bits_without_colliding_with_coat_or_heading() {
        for integrity in [HullIntegrity::Intact, HullIntegrity::Frame, HullIntegrity::Damaged] {
            for coat in [SurfaceCoat::Bare, SurfaceCoat::Charcoal, SurfaceCoat::SignalRed, SurfaceCoat::SandCream] {
                for heading in [WedgeHeading::North, WedgeHeading::East, WedgeHeading::South, WedgeHeading::West] {
                    let atom = RawAtom::molded(BlockMedium::AlloyHull, MoldArchetype::RampWedge, heading)
                        .with_coat(coat)
                        .with_integrity(integrity);
                    let stamp = atom.stamp();
                    let decoded = RawAtom::from_stamp(stamp, false);
                    assert_eq!(decoded.integrity(), integrity);
                    assert_eq!(decoded.coat(), coat);
                    assert_eq!(decoded.heading(), heading);
                    assert_eq!(decoded.medium(), BlockMedium::AlloyHull);
                }
            }
        }
        // Legacy stamp with zeroed bits 6..7 decodes as Intact (100% backward compatible)
        let legacy = [MoldArchetype::FullCube.code(), SurfaceCoat::HullBlue.pack_heading(WedgeHeading::East), BlockMedium::TitaniumHull.code()];
        let decoded = RawAtom::from_stamp(legacy, false);
        assert_eq!(decoded.integrity(), HullIntegrity::Intact);
        assert_eq!(decoded.coat(), SurfaceCoat::HullBlue);
        assert_eq!(decoded.heading(), WedgeHeading::East);
    }

    #[test]
    fn welded_damaged_hull_restores_intact_in_bare_rocinante_patch_metal() {
        let painted = RawAtom::full_cube(BlockMedium::TitaniumHull).with_coat(SurfaceCoat::MarsCrimson);
        let damaged = painted.damaged();
        assert_eq!(damaged.integrity(), HullIntegrity::Damaged);
        assert!(!damaged.airtight());
        let stripped = damaged.damaged();
        assert_eq!(stripped.integrity(), HullIntegrity::Frame);
        assert!(stripped.mass_kg() < painted.mass_kg() * 0.25);

        let repaired = stripped.welded();
        assert_eq!(repaired.integrity(), HullIntegrity::Intact);
        assert_eq!(repaired.coat(), SurfaceCoat::Bare);
        assert!(repaired.airtight());
    }
}
