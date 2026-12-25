mod archetype;
mod palms;

use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::boarding_parts::{HatchForm, HatchPose};
use super::cell::GridCell;
use super::corner::CornerHeading;
use super::cuboid::CuboidShape;
use super::diagonal_slope::DiagonalSlope;
use super::gentle_ridge::GentleRidge;
use super::gentle_valley::GentleValley;
use super::gentle_wedge::GentleWedge;
use super::fin_plate::{FinPlate, FinWedge};
use super::hull_plate::HullPlate;
use super::steep_wedge::{SteepCornerWedge, SteepWedge};
use super::inverted_ridge::InvertedRidge;
use super::inverted_wedge::InvertedWedge;
use super::pyramid::PyramidPeak;
use super::ridge::RidgeCorner;
use super::shape::VoxelShape;
use super::stair::StairFlight;
use super::stair_corner::StairCorner;
use super::timber_grain::{BlockMedium, MediumShape};
use super::valley::ValleyCorner;
use super::vertical_chamfer::VerticalChamfer;
use super::wedge::{RampWedge, WedgeHeading};

pub use self::archetype::{CardinalTurn, MoldArchetype};
pub use self::palms::PalmMolds;

/// Immutable palm-molded block specification pairing form archetype, 4-way directional turn, and material medium.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockMold {
    archetype: MoldArchetype,
    turn: CardinalTurn,
    medium: BlockMedium,
}

impl BlockMold {
    /// Primary constructor assigning archetype, turn, and medium.
    pub const fn with_medium(archetype: MoldArchetype, turn: CardinalTurn, medium: BlockMedium) -> Self {
        Self { archetype, turn, medium }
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
        [self.archetype.code(), self.turn.code(), self.medium.code()]
    }
    pub const fn from_chronicle_bytes(bytes: [u8; 3]) -> Self {
        Self::with_medium(
            MoldArchetype::from_code(bytes[0]),
            CardinalTurn::from_code(bytes[1]),
            BlockMedium::from_code(bytes[2]),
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

    pub(crate) const fn corner_for(wedge: WedgeHeading) -> CornerHeading {
        match wedge {
            WedgeHeading::North => CornerHeading::NorthEast,
            WedgeHeading::East => CornerHeading::SouthEast,
            WedgeHeading::South => CornerHeading::SouthWest,
            WedgeHeading::West => CornerHeading::NorthWest,
        }
    }

    fn resolve_orientation(self, direction: Vec3, frame: &SurfaceFrame) -> (MoldArchetype, WedgeHeading, CornerHeading) {
        let (du, dv) = frame.decompose_vector(self.turn.orient_vector(direction, frame.normal()));
        let wedge = if dv.abs() >= du.abs() {
            if dv >= 0.0 { WedgeHeading::North } else { WedgeHeading::South }
        } else if du >= 0.0 { WedgeHeading::East } else { WedgeHeading::West };
        (self.archetype, wedge, Self::corner_for(wedge))
    }

    pub(crate) fn resolve_atom_orientation(self, direction: Vec3, frame: &SurfaceFrame) -> (MoldArchetype, WedgeHeading, CornerHeading) {
        self.resolve_orientation(direction, frame)
    }

    /// Reconstructs an unboxed `RawAtom` from its 3-byte `[archetype, wedge, medium]` stamp.
    pub const fn atom_from_stamp(stamp: [u8; 3]) -> crate::RawAtom {
        crate::RawAtom::from_stamp(stamp, false)
    }

    /// Resolves an unboxed `RawAtom` oriented along the placement direction and current turn.
    pub fn atom_for(self, direction: Vec3, frame: &SurfaceFrame) -> crate::RawAtom {
        crate::RawAtom::from_mold(self, direction, frame)
    }

    /// Emits a miniature 3D preview of this molded block oriented inside a hand basis without heap allocations.
    #[allow(clippy::too_many_arguments)]
    pub fn emit_miniature(
        self, origin: Vec3, right: Vec3, up: Vec3, forward: Vec3,
        scale: f32, side_color: Vec3, _top_color: Vec3, target: &mut dyn MeshTarget,
    ) {
        struct MiniatureBasis { origin: Vec3, right: Vec3, up: Vec3, back: Vec3 }
        struct MiniatureTarget<'a> { basis: MiniatureBasis, center_xz: (f32, f32), scale: f32, out: &'a mut dyn MeshTarget }
        impl MeshTarget for MiniatureTarget<'_> {
            fn push_quad(&mut self, quad: Quad) {
                let (b, (cx, cz), s) = (&self.basis, self.center_xz, self.scale);
                let map_pt = |p: Vec3| b.origin + b.right * ((p.x - cx) * s) + b.up * (p.y * s) + b.back * ((p.z - cz) * s);
                let map_n = |n: Vec3| (b.right * n.x + b.up * n.y + b.back * n.z).normalize_or_zero();
                let glow = quad.radiate(|g| g);
                let mapped = quad.transfer(|v0, v1, v2, v3, n, col| {
                    Quad::glowing(map_pt(v0), map_pt(v1), map_pt(v2), map_pt(v3), map_n(n), col, glow)
                });
                self.out.push_quad(mapped);
            }
        }
        let unit_frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
        if let Some(spec) = crate::ModuleSpec::from_mold(self) {
            let (du, dv, dw) = spec.span().dimensions();
            let fit = scale / (du.max(dv).max(dw).max(1) as f32);
            let mut mini = MiniatureTarget {
                basis: MiniatureBasis { origin, right, up, back: -forward },
                center_xz: ((du as f32) * 0.25, (dv as f32) * 0.25),
                scale: fit,
                out: target,
            };
            crate::ModuleSculpture::new(crate::CellCoord::new(0, 0, 0), spec, 0.0).emit(&unit_frame, &mut mini);
            return;
        }
        let (arch, wedge, corner) = self.resolve_orientation(Vec3::NEG_Z, &unit_frame);
        let mut mini = MiniatureTarget {
            basis: MiniatureBasis { origin, right, up, back: -forward },
            center_xz: (0.25, 0.25),
            scale,
            out: target,
        };
        let mut emit = |raw: &dyn VoxelShape| {
            struct RefShape<'a>(&'a dyn VoxelShape);
            impl VoxelShape for RefShape<'_> {
                fn elevation_at(&self, u: f32, v: f32) -> f32 { self.0.elevation_at(u, v) }
                fn shape_color(&self) -> Vec3 { self.0.shape_color() }
                fn flat_base_envelope(&self) -> bool { self.0.flat_base_envelope() }
                fn emit_shape(&self, c: GridCell, b: f32, f: &SurfaceFrame, col: Vec3, t: &mut dyn MeshTarget) {
                    self.0.emit_shape(c, b, f, col, t);
                }
            }
            MediumShape::with_archetype(RefShape(raw), self.medium, arch, wedge)
                .emit_shape(GridCell::new(0, 0), 0.0, &unit_frame, side_color, &mut mini);
        };
        match arch {
            MoldArchetype::FullCube => emit(&CuboidShape::full_cube()),
            MoldArchetype::HalfSlab => emit(&CuboidShape::half_slab()),
            MoldArchetype::RampWedge => emit(&RampWedge::new(wedge)),
            MoldArchetype::SteppedStair => emit(&StairFlight::new(wedge)),
            MoldArchetype::PyramidApex => emit(&PyramidPeak::slope_aligned()),
            MoldArchetype::ConvexRidge => emit(&RidgeCorner::new(corner)),
            MoldArchetype::ConcaveValley => emit(&ValleyCorner::new(corner)),
            MoldArchetype::DiagonalRamp => emit(&DiagonalSlope::new(corner)),
            MoldArchetype::GentleLowerWedge => emit(&GentleWedge::lower(wedge)),
            MoldArchetype::GentleUpperWedge => emit(&GentleWedge::upper(wedge)),
            MoldArchetype::GentleLowerRidge => emit(&GentleRidge::lower(corner)),
            MoldArchetype::GentleUpperRidge => emit(&GentleRidge::upper(corner)),
            MoldArchetype::GentleLowerValley => emit(&GentleValley::lower(corner)),
            MoldArchetype::GentleUpperValley => emit(&GentleValley::upper(corner)),
            MoldArchetype::ConvexStairCorner => emit(&StairCorner::convex(corner)),
            MoldArchetype::ConcaveStairCorner => emit(&StairCorner::concave(corner)),
            MoldArchetype::InvertedWedge => emit(&InvertedWedge::new(wedge)),
            MoldArchetype::InvertedRidge => emit(&InvertedRidge::new(corner)),
            MoldArchetype::VerticalChamfer => emit(&VerticalChamfer::new(corner)),
            MoldArchetype::HullPlate => emit(&HullPlate::new(wedge)),
            MoldArchetype::SteepLowerWedge => emit(&SteepWedge::lower(wedge)),
            MoldArchetype::SteepUpperWedge => emit(&SteepWedge::upper(wedge)),
            MoldArchetype::FinPlate => emit(&FinPlate::new(wedge)),
            MoldArchetype::FinWedge => emit(&FinWedge::leading(wedge)),
            MoldArchetype::InvertedFinWedge => emit(&FinWedge::trailing(wedge)),
            MoldArchetype::SteepCornerWedge => emit(&SteepCornerWedge::new(corner)),
        }
    }
}
