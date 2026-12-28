mod miniature;
mod palms;

use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::boarding_parts::{HatchForm, HatchPose};
use super::corner::CornerHeading;
use super::timber_grain::BlockMedium;
use super::wedge::WedgeHeading;

pub use voxel_prism::{CardinalTurn, HullIntegrity, MoldArchetype};
pub use self::palms::PalmMolds;

/// Immutable palm-molded block specification pairing form archetype, 4-way directional turn, material medium, and integrity (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockMold {
    archetype: MoldArchetype,
    turn: CardinalTurn,
    medium: BlockMedium,
    integrity: HullIntegrity,
}

impl BlockMold {
    /// Primary constructor assigning archetype, turn, medium, and structural integrity.
    pub const fn with_integrity(
        archetype: MoldArchetype,
        turn: CardinalTurn,
        medium: BlockMedium,
        integrity: HullIntegrity,
    ) -> Self {
        Self { archetype, turn, medium, integrity }
    }

    /// Secondary constructor assigning archetype, turn, and medium with intact hull integrity.
    pub const fn with_medium(archetype: MoldArchetype, turn: CardinalTurn, medium: BlockMedium) -> Self {
        Self::with_integrity(archetype, turn, medium, HullIntegrity::Intact)
    }

    /// Secondary constructor returning this mold configured as an open unwelded structural skeleton (`HullIntegrity::Frame`).
    pub const fn as_frame(self) -> Self {
        Self::with_integrity(self.archetype, self.turn, self.medium, HullIntegrity::Frame)
    }

    pub const fn integrity(self) -> HullIntegrity {
        self.integrity
    }

    /// Secondary constructor initializing a turf-earth mold with archetype and turn.
    pub const fn new(archetype: MoldArchetype, turn: CardinalTurn) -> Self {
        Self::with_medium(archetype, turn, BlockMedium::TurfEarth)
    }

    /// Secondary constructor initializing a forward-facing full cube mold.
    pub const fn cube() -> Self { Self::new(MoldArchetype::FullCube, CardinalTurn::Forward) }

    const fn directional_part(medium: BlockMedium) -> bool {
        matches!(
            medium,
            BlockMedium::BoardingLadder
                | BlockMedium::CrashCouch
                | BlockMedium::SteeringWheel
                | BlockMedium::FlightConsole
                | BlockMedium::AircraftEngine
                | BlockMedium::FusionTorch
                | BlockMedium::PedalCluster
                | BlockMedium::ArmoredViewport
                | BlockMedium::CabinLight
                | BlockMedium::CabinPanel
                | BlockMedium::CargoPod
                | BlockMedium::CabinCabinet
                | BlockMedium::SuitFoundry
                | BlockMedium::ChromaSynth
        )
    }

    pub const fn in_medium(self, medium: BlockMedium) -> Self {
        let archetype = if matches!(medium, BlockMedium::FieldCamera) {
            MoldArchetype::from_code(self.archetype.code() % 8)
        } else if matches!(medium, BlockMedium::RocketNozzle) {
            match self.archetype {
                MoldArchetype::FullCube | MoldArchetype::HalfSlab | MoldArchetype::VerticalChamfer => self.archetype,
                _ => match self.archetype.code() % 3 {
                    1 => MoldArchetype::HalfSlab,
                    2 => MoldArchetype::VerticalChamfer,
                    _ => MoldArchetype::FullCube,
                },
            }
        } else if matches!(medium, BlockMedium::CockpitHatch) {
            HatchPose::from_code(self.archetype.code()).form().sealed_archetype()
        } else if matches!(medium, BlockMedium::LandingLeg) {
            match self.archetype {
                MoldArchetype::VerticalChamfer => MoldArchetype::VerticalChamfer,
                _ => MoldArchetype::FullCube,
            }
        } else if Self::directional_part(medium) {
            MoldArchetype::FullCube
        } else if matches!(medium, BlockMedium::RocketCamera) {
            MoldArchetype::from_code(self.archetype.code() % 6)
        } else {
            self.archetype
        };
        Self::with_medium(archetype, self.turn, medium)
    }

    pub const fn next_form(self) -> Self {
        if Self::directional_part(self.medium) {
            return Self::with_medium(MoldArchetype::FullCube, self.turn.turn_clockwise(), self.medium);
        }
        let next = if matches!(self.medium, BlockMedium::FieldCamera) {
            self.archetype.next_camera_turn()
        } else if matches!(self.medium, BlockMedium::RocketNozzle) {
            self.archetype.next_nozzle_axis()
        } else if matches!(self.medium, BlockMedium::CockpitHatch) {
            HatchForm::from_code(self.archetype.code()).next().sealed_archetype()
        } else if matches!(self.medium, BlockMedium::LandingLeg) {
            self.archetype.next_strut_mount()
        } else if matches!(self.medium, BlockMedium::RocketCamera) {
            self.archetype.next_pod_axis()
        } else {
            self.archetype.next()
        };
        Self::with_medium(next, self.turn, self.medium)
    }

    pub const fn prev_form(self) -> Self {
        if Self::directional_part(self.medium) {
            return Self::with_medium(MoldArchetype::FullCube, self.turn.turn_counter_clockwise(), self.medium);
        }
        let prev = if matches!(self.medium, BlockMedium::FieldCamera) {
            self.archetype.prev_camera_turn()
        } else if matches!(self.medium, BlockMedium::RocketNozzle) {
            self.archetype.prev_nozzle_axis()
        } else if matches!(self.medium, BlockMedium::CockpitHatch) {
            HatchForm::from_code(self.archetype.code()).prev().sealed_archetype()
        } else if matches!(self.medium, BlockMedium::LandingLeg) {
            self.archetype.next_strut_mount()
        } else if matches!(self.medium, BlockMedium::RocketCamera) {
            self.archetype.prev_pod_axis()
        } else {
            self.archetype.prev()
        };
        Self::with_medium(prev, self.turn, self.medium)
    }

    pub const fn turn_clockwise(self) -> Self { Self::with_medium(self.archetype, self.turn.turn_clockwise(), self.medium) }
    pub const fn turn_counter_clockwise(self) -> Self { Self::with_medium(self.archetype, self.turn.turn_counter_clockwise(), self.medium) }
    pub const fn full_height_flat(self) -> bool { self.archetype.full_height_flat() }
    pub const fn medium(self) -> BlockMedium { self.medium }
    pub const fn attitude_thruster(self) -> bool {
        matches!(self.medium, BlockMedium::RocketNozzle)
            && matches!(self.archetype, MoldArchetype::HalfSlab | MoldArchetype::VerticalChamfer)
    }
    pub const fn wall_mounted_pod(self) -> bool {
        (matches!(self.medium, BlockMedium::RocketNozzle) && matches!(self.archetype, MoldArchetype::HalfSlab))
            || (matches!(self.medium, BlockMedium::RocketCamera) && (self.archetype.code() % 3 == 2))
    }
    pub const fn mounted_on_underside(self) -> Self {
        if matches!(self.medium, BlockMedium::RocketCamera) && (self.archetype.code() % 3 == 0) {
            Self::with_medium(MoldArchetype::from_code(self.archetype.code() + 1), self.turn, self.medium)
        } else {
            self
        }
    }
    pub const fn chronicle_bytes(self) -> [u8; 3] {
        [
            self.archetype.code(),
            self.integrity.pack_into(self.turn.code()),
            self.medium.code(),
        ]
    }
    pub const fn from_chronicle_bytes(bytes: [u8; 3]) -> Self {
        Self::with_integrity(
            MoldArchetype::from_code(bytes[0]),
            CardinalTurn::from_code(bytes[1] & 0x03),
            BlockMedium::from_code(bytes[2]),
            HullIntegrity::from_packed(bytes[1]),
        )
    }
    pub const fn camera_turn(self) -> u8 { self.archetype.code() % 8 }

    pub const fn quarter_turns(self) -> u8 {
        let turn_step = match self.turn {
            CardinalTurn::Forward => 0,
            CardinalTurn::Right => 1,
            CardinalTurn::Backward => 2,
            CardinalTurn::Left => 3,
        };
        self.archetype.code().wrapping_add(turn_step) % 4
    }

    pub(super) fn resolve_orientation(self, direction: Vec3, frame: &SurfaceFrame) -> (MoldArchetype, WedgeHeading, CornerHeading) {
        let (du, dv) = frame.decompose_vector(self.turn.orient_vector(direction, frame.normal()));
        let wedge = if dv.abs() >= du.abs() {
            if dv >= 0.0 { WedgeHeading::North } else { WedgeHeading::South }
        } else if du >= 0.0 { WedgeHeading::East } else { WedgeHeading::West };
        (self.archetype, wedge, wedge.corner())
    }

    /// Reconstructs an unboxed `RawAtom` from its 3-byte `[archetype, wedge, medium]` stamp.
    pub const fn atom_from_stamp(stamp: [u8; 3]) -> crate::RawAtom {
        crate::RawAtom::from_stamp(stamp, false)
    }

    /// Resolves an unboxed `RawAtom` oriented along the placement direction, current turn, and integrity.
    pub fn atom_for(self, direction: Vec3, frame: &SurfaceFrame) -> crate::RawAtom {
        let (arch, wedge, corner) = self.resolve_orientation(direction, frame);
        let medium = self.medium();
        crate::RawAtom::new(
            medium,
            crate::AtomKind::Molded { archetype: arch, heading: wedge, corner },
            crate::GranularFlag::for_medium(medium),
            super::sod::TurfSod::bare(),
        )
        .with_integrity(self.integrity)
    }

    /// Resolves the multi-block `ModuleSpec` if this mold targets a Space-Age machine or scalable module.
    pub const fn module_spec(self) -> Option<crate::ModuleSpec> {
        crate::ModuleSpec::from_chronicle_stamp(self.chronicle_bytes())
    }

    /// Emits a miniature 3D preview of this molded block oriented inside a hand basis without heap allocations.
    #[allow(clippy::too_many_arguments)]
    pub fn emit_miniature(
        self, origin: Vec3, right: Vec3, up: Vec3, forward: Vec3,
        scale: f32, side_color: Vec3, _top_color: Vec3, target: &mut dyn MeshTarget,
    ) {
        self::miniature::MoldMiniature::new(self, side_color).emit(origin, right, up, forward, scale, target);
    }
}
