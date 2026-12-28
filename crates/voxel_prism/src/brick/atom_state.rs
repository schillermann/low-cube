use crate::{
    BlockMedium, CornerHeading, HullIntegrity, MoldArchetype, NaturalCrown, SurfaceCoat, TurfSod,
    WedgeHeading,
};

/// Granular settling behavior flag stored directly in `RawAtom` without heap indirection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GranularFlag {
    Rigid,
    Granular,
}

impl GranularFlag {
    pub const fn for_medium(medium: BlockMedium) -> Self {
        if medium.settles_under_gravity() {
            Self::Granular
        } else {
            Self::Rigid
        }
    }

    pub const fn granular(self) -> bool {
        matches!(self, Self::Granular)
    }
}

/// Unboxed 3D mold or natural crown orientation of a `0.5 m` `RawAtom`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AtomKind {
    Molded {
        archetype: MoldArchetype,
        heading: WedgeHeading,
        corner: CornerHeading,
    },
    Crown(NaturalCrown),
}

impl AtomKind {
    pub const fn molded(archetype: MoldArchetype, heading: WedgeHeading) -> Self {
        Self::Molded {
            archetype,
            heading,
            corner: heading.corner(),
        }
    }

    pub fn rotated_quarter(self) -> Self {
        match self {
            Self::Molded { archetype, heading, corner } => Self::Molded {
                archetype,
                heading: heading.rotated_ccw(),
                corner: corner.rotated_ccw(),
            },
            Self::Crown(crown) => Self::Crown(crown.rotated_quarter()),
        }
    }
}

/// Combined biological sod, painted surface coat, and hull integrity encapsulated in `RawAtom` (`3` fields, `Copy`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AtomFinish {
    sod: TurfSod,
    coat: SurfaceCoat,
    integrity: HullIntegrity,
}

impl AtomFinish {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_integrity(sod: TurfSod, coat: SurfaceCoat, integrity: HullIntegrity) -> Self {
        Self { sod, coat, integrity }
    }

    /// Secondary constructor for an intact block with sod and pigment coat.
    pub const fn new(sod: TurfSod, coat: SurfaceCoat) -> Self {
        Self::with_integrity(sod, coat, HullIntegrity::Intact)
    }

    pub const fn bare(sod: TurfSod) -> Self {
        Self::new(sod, SurfaceCoat::Bare)
    }

    pub const fn sod(self) -> TurfSod {
        self.sod
    }

    pub const fn coat(self) -> SurfaceCoat {
        self.coat
    }

    pub const fn integrity(self) -> HullIntegrity {
        self.integrity
    }

    pub const fn with_sod(self, sod: TurfSod) -> Self {
        Self::with_integrity(sod, self.coat, self.integrity)
    }

    pub const fn with_coat(self, coat: SurfaceCoat) -> Self {
        Self::with_integrity(self.sod, coat, self.integrity)
    }

    pub const fn with_hull_integrity(self, integrity: HullIntegrity) -> Self {
        Self::with_integrity(self.sod, self.coat, integrity)
    }

    pub const fn pack_heading(self, heading: WedgeHeading) -> u8 {
        self.integrity.pack_into(self.coat.pack_heading(heading))
    }

    pub const fn pack_crown(self) -> u8 {
        self.integrity.pack_into(self.coat.code() << 2)
    }
}
