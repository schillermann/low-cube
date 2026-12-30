use crate::{
    BlockMedium, GridCell, HatchPose, HullIntegrity, MoldArchetype, NaturalCrown, SurfaceCoat,
    TurfSod, WedgeHeading, NATURAL_OVERHANG_STAMP,
};
use super::atom_state::{AtomFinish, AtomKind, GranularFlag};

/// Unboxed `0.5 m` voxel atom (`4` private fields, `Copy`, `0` heap pointers).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RawAtom {
    medium: BlockMedium,
    kind: AtomKind,
    granular: GranularFlag,
    finish: AtomFinish,
}

impl RawAtom {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_finish(
        medium: BlockMedium,
        kind: AtomKind,
        granular: GranularFlag,
        finish: AtomFinish,
    ) -> Self {
        Self { medium, kind, granular, finish }
    }

    /// Secondary constructor for an unpainted atom with the given `TurfSod`.
    pub const fn new(
        medium: BlockMedium,
        kind: AtomKind,
        granular: GranularFlag,
        sod: TurfSod,
    ) -> Self {
        Self::with_finish(medium, kind, granular, AtomFinish::bare(sod))
    }

    pub const fn full_cube(medium: BlockMedium) -> Self {
        Self::molded(medium, MoldArchetype::FullCube, WedgeHeading::South)
    }

    pub const fn cube_of(medium: BlockMedium) -> Self {
        Self::full_cube(medium)
    }

    pub const fn turf_cube() -> Self {
        Self::full_cube(BlockMedium::TurfEarth)
    }

    pub const fn molded(medium: BlockMedium, archetype: MoldArchetype, heading: WedgeHeading) -> Self {
        Self::new(
            medium,
            AtomKind::molded(archetype, heading),
            GranularFlag::for_medium(medium),
            TurfSod::bare(),
        )
    }

    pub const fn from_stamp(stamp: [u8; 3], verdant: bool) -> Self {
        let medium = BlockMedium::from_code(stamp[2]);
        let arch = MoldArchetype::from_code(stamp[0]);
        let heading = WedgeHeading::from_code(stamp[1]);
        let coat = SurfaceCoat::from_packed(stamp[1]);
        let integrity = HullIntegrity::from_packed(stamp[1]);
        let sod = if verdant && matches!(medium, BlockMedium::TurfEarth) {
            TurfSod::verdant()
        } else {
            TurfSod::bare()
        };
        Self::with_finish(
            medium,
            AtomKind::molded(arch, heading),
            GranularFlag::for_medium(medium),
            AtomFinish::with_integrity(sod, coat, integrity),
        )
    }

    pub const fn natural_crown(crown: NaturalCrown, verdant: bool) -> Self {
        let sod = if verdant { TurfSod::verdant() } else { TurfSod::bare() };
        Self::new(BlockMedium::TurfEarth, AtomKind::Crown(crown), GranularFlag::Rigid, sod)
    }

    pub const fn medium(self) -> BlockMedium { self.medium }
    pub const fn granular(self) -> GranularFlag { self.granular }
    pub const fn kind(self) -> AtomKind { self.kind }
    pub const fn coat(self) -> SurfaceCoat { self.finish.coat() }
    pub const fn integrity(self) -> HullIntegrity { self.finish.integrity() }
    pub const fn airtight(self) -> bool { self.finish.integrity().airtight() }
    pub const fn with_coat(mut self, coat: SurfaceCoat) -> Self {
        self.finish = self.finish.with_coat(coat);
        self
    }
    pub const fn with_integrity(mut self, integrity: HullIntegrity) -> Self {
        self.finish = self.finish.with_hull_integrity(integrity);
        self
    }
    /// Completes an unwelded `Frame` or repairs a `Damaged` hull plate back to `Intact` in fresh bare metal (`SurfaceCoat::Bare`).
    pub const fn welded(mut self) -> Self {
        self.finish = AtomFinish::with_integrity(self.finish.sod(), SurfaceCoat::Bare, HullIntegrity::Intact);
        self
    }
    /// Degrades hull integrity one stage (`Intact -> Damaged -> Frame`) while preserving exact archetype and heading.
    pub const fn damaged(mut self) -> Self {
        self.finish = self.finish.with_hull_integrity(self.finish.integrity().degraded());
        self
    }
    pub const fn paintable(self) -> bool {
        self.finish.integrity().intact() && !self.settles_under_gravity() && !self.medium.indestructible()
    }
    pub const fn settles_under_gravity(self) -> bool { self.granular.granular() }

    pub const fn heading(self) -> WedgeHeading {
        match self.kind {
            AtomKind::Molded { heading, .. } => heading,
            AtomKind::Crown(_) => WedgeHeading::South,
        }
    }

    pub const fn stamp(self) -> [u8; 3] {
        match self.kind {
            AtomKind::Molded { archetype, heading, .. } => {
                [archetype.code(), self.finish.pack_heading(heading), self.medium.code()]
            }
            AtomKind::Crown(_) => [
                NATURAL_OVERHANG_STAMP,
                self.finish.pack_crown(),
                self.medium.code(),
            ],
        }
    }

    pub const fn fertile_soil(self) -> bool {
        matches!(self.medium, BlockMedium::TurfEarth)
    }

    pub const fn verdant_turf(self) -> bool {
        self.fertile_soil() && self.finish.sod().verdant_coat()
    }

    pub const fn bare_turf(self) -> bool {
        self.fertile_soil() && !self.finish.sod().verdant_coat()
    }

    pub const fn bare_surface(self, ground_bare: bool) -> bool {
        if self.fertile_soil() { !self.finish.sod().verdant_coat() } else { ground_bare }
    }

    pub const fn smothered(mut self) -> Self {
        if self.fertile_soil() {
            self.finish = self.finish.with_sod(TurfSod::bare());
        }
        self
    }

    pub fn colonized(mut self, cell: GridCell, dt: f32, grass_neighbors: u32) -> (Self, bool) {
        if !self.fertile_soil() {
            return (self, false);
        }
        let (next, grown) = self.finish.sod().colonized(cell, dt, grass_neighbors);
        self.finish = self.finish.with_sod(next);
        (self, grown)
    }

    pub fn rotated_quarter(mut self) -> Self {
        self.kind = self.kind.rotated_quarter();
        self
    }

    pub fn passable_doorway(self) -> bool {
        self.medium.boarding_access() && HatchPose::from_code(self.stamp()[0]).passable()
    }

    pub fn step_camera_turn(&mut self, delta: i32) -> bool {
        let AtomKind::Molded { archetype, heading, corner } = self.kind else { return false };
        let next_arch = match self.medium {
            BlockMedium::FieldCamera => MoldArchetype::from_code((archetype.code() as i32 + delta).rem_euclid(8) as u8),
            BlockMedium::LaserBeacon => MoldArchetype::from_code((archetype.code() as i32 + delta).rem_euclid(2) as u8),
            med if med.boarding_access() => HatchPose::step_toggle(archetype, delta),
            _ => return false,
        };
        self.kind = AtomKind::Molded { archetype: next_arch, heading, corner };
        true
    }

    pub fn map_molded_archetype(
        &mut self,
        f: impl FnOnce(BlockMedium, MoldArchetype) -> Option<MoldArchetype>,
    ) -> bool {
        let AtomKind::Molded { archetype, heading, corner } = self.kind else { return false };
        let Some(next) = f(self.medium, archetype) else { return false };
        self.kind = AtomKind::Molded { archetype: next, heading, corner };
        true
    }

    /// Physical mass in kilograms of this `0.5 m × 0.5 m × 0.5 m` (`0.125 m³`) atom.
    pub const fn mass_kg(self) -> f64 {
        let base = match self.medium {
            BlockMedium::GoldOre => 420.0,
            BlockMedium::IronOre | BlockMedium::TitaniumHull => 260.0,
            BlockMedium::CopperOre | BlockMedium::VitrifiedBasalt => 220.0,
            BlockMedium::CrustRock | BlockMedium::QuarriedStone | BlockMedium::OriginStone | BlockMedium::SpawnStone => 190.0,
            BlockMedium::AlloyHull => 150.0,
            BlockMedium::CarbonSilicate => 135.0,
            BlockMedium::ArmoredViewport
            | BlockMedium::CockpitHatch
            | BlockMedium::UnnHatch
            | BlockMedium::BelterHatch
            | BlockMedium::CommercialHatch => 160.0,
            BlockMedium::LandingLeg => 115.0,
            BlockMedium::BoardingLadder => 75.0,
            BlockMedium::TurfEarth | BlockMedium::Sand => 145.0,
            BlockMedium::FusionTorch => 310.0,
            BlockMedium::RocketNozzle | BlockMedium::AircraftEngine => 170.0,
            _ => 85.0,
        };
        let shaped = match self.kind {
            AtomKind::Molded { archetype: MoldArchetype::HalfSlab, .. } => base * 0.5,
            AtomKind::Molded { archetype, .. } if !archetype.full_height_flat() => base * 0.65,
            _ => base,
        };
        shaped * self.finish.integrity().mass_fraction()
    }
}
