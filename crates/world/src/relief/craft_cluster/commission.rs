use glam::Vec3;
use crate::block::{BlockMold, GridCell, WedgeHeading};
use crate::brick_arena::{BrickCell, BrickStructure, RawAtom};
use crate::frame::SurfaceFrame;
use super::super::craft_entity::{CraftBlueprint, CraftIdentity};
use super::super::sight_ray::SurfaceSightRay;
use super::super::vehicle_assembly::{VehicleAssembly, VehiclePart};

/// Collaborator extracting blueprint parts and surface-cleared launchpad origin from a crane `CraftCluster`.
pub(super) struct PadCommission<'a> {
    grid: &'a BrickStructure,
}

impl<'a> PadCommission<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(grid: &'a BrickStructure) -> Self {
        Self { grid }
    }

    pub(super) fn extract_parts(&self, anchor: (i32, i32), frame: &SurfaceFrame) -> Vec<VehiclePart> {
        let floor_min = self.min_floor();
        let datum = self.grid.datum();
        let flip_v = frame.tangent().cross(frame.bitangent()).dot(frame.normal()) > 0.0;
        let v_sign = if flip_v { -1 } else { 1 };
        let mut parts = Vec::new();
        self.grid.bricks().inner().visit_occupied_cells(|coord, cell| {
            let (cu, cv) = coord.planar();
            let floor_off = (coord.floor_elev(datum) - floor_min).max(0.0);
            match cell {
                BrickCell::RawAtom(b) => {
                    let mut atom = BlockMold::atom_from_stamp(b.stamp());
                    if flip_v && matches!(atom.heading(), WedgeHeading::North | WedgeHeading::South) {
                        atom = atom.rotated_quarter().rotated_quarter();
                    }
                    parts.push(VehiclePart::new((cu - anchor.0, (cv - anchor.1) * v_sign), floor_off, atom));
                }
                BrickCell::ModuleAnchor(spec) => {
                    if matches!(spec.module(), crate::SpaceModule::Machine(_)) {
                        let atom = RawAtom::molded(
                            spec.medium(),
                            crate::MoldArchetype::FullCube,
                            WedgeHeading::from_code(spec.turn().code()),
                        );
                        parts.push(VehiclePart::new((cu - anchor.0, (cv - anchor.1) * v_sign), floor_off, atom));
                    } else {
                        let (du, dv, dh) = spec.span().dimensions();
                        let atom = RawAtom::full_cube(spec.medium());
                        for hw in 0..dh {
                            for ov in 0..dv {
                                for ou in 0..du {
                                    parts.push(VehiclePart::new(
                                        (cu + i32::from(ou) - anchor.0, (cv + i32::from(ov) - anchor.1) * v_sign),
                                        floor_off + f32::from(hw) * GridCell::SPAN,
                                        atom,
                                    ));
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        });
        parts.sort_by_key(VehiclePart::canonical_key);
        parts
    }

    pub(super) fn assemble_vehicle(
        &self,
        identity: CraftIdentity,
        seat: (i32, i32),
        ground_fn: impl Fn(i32, i32) -> f32,
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
    ) -> VehicleAssembly {
        let flip_v = frame.tangent().cross(frame.bitangent()).dot(frame.normal()) > 0.0;
        let v_sign = if flip_v { -1.0 } else { 1.0 };
        let canonical_frame = SurfaceFrame::new(frame.tangent(), frame.bitangent() * v_sign, frame.normal(), 0.0);
        let parts = self.extract_parts(seat, frame);
        let spacefaring = parts.iter().any(VehiclePart::flight_console);
        let pad_top = self.cleared_pad_top(seat, spacefaring, ground_fn);
        let heading = parts
            .iter()
            .find_map(|p| p.console_heading(&canonical_frame))
            .or_else(|| parts.iter().find_map(|p| p.steering_heading(&canonical_frame)))
            .unwrap_or_else(|| ray.align_heading(frame));
        let (cx, cy) = GridCell::new(seat.0, seat.1).center();
        VehicleAssembly::with_identity(identity, frame.point_at(cx, cy, pad_top), frame.orientation(), heading, parts)
    }

    pub(super) fn assemble_clamped(
        &self,
        seat: (i32, i32),
        mast_world: Vec3,
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
    ) -> VehicleAssembly {
        let flip_v = frame.tangent().cross(frame.bitangent()).dot(frame.normal()) > 0.0;
        let v_sign = if flip_v { -1.0 } else { 1.0 };
        let canonical_frame = SurfaceFrame::new(frame.tangent(), frame.bitangent() * v_sign, frame.normal(), 0.0);
        let parts = self.extract_parts(seat, frame);
        let heading = parts
            .iter()
            .find_map(|p| p.console_heading(&canonical_frame))
            .or_else(|| parts.iter().find_map(|p| p.steering_heading(&canonical_frame)))
            .unwrap_or_else(|| ray.align_heading(frame));
        let (cx, cy) = GridCell::new(seat.0, seat.1).center();
        let min_z = self.min_floor();
        let bp = CraftBlueprint::commission(frame.point_at(cx, cy, min_z), parts);
        let elev = min_z - bp.wheel_ground_lift();
        VehicleAssembly::from_blueprint(
            bp,
            super::super::CraftPose::parked(frame.point_at(cx, cy, elev), frame.orientation(), heading),
        )
        .with_crane_clamp(mast_world)
    }

    pub(super) fn draft_blueprint(&self, anchor: (i32, i32), frame: &SurfaceFrame) -> Option<CraftBlueprint> {
        let parts = self.extract_parts(anchor, frame);
        (!parts.is_empty()).then(|| CraftBlueprint::commission(Vec3::ZERO, parts))
    }

    fn min_floor(&self) -> f32 {
        let mut floor_min = f32::MAX;
        let datum = self.grid.datum();
        self.grid.bricks().inner().visit_occupied_cells(|coord, _| {
            floor_min = floor_min.min(coord.floor_elev(datum));
        });
        floor_min
    }

    fn cleared_pad_top(&self, seat: (i32, i32), spacefaring: bool, ground_fn: impl Fn(i32, i32) -> f32) -> f32 {
        let mut pad_top = ground_fn(seat.0, seat.1);
        if !spacefaring {
            return pad_top;
        }
        let floor_min = self.min_floor();
        let datum = self.grid.datum();
        self.grid.bricks().inner().visit_occupied_cells(|coord, _| {
            let (cu, cv) = coord.planar();
            let ground = ground_fn(cu, cv);
            let floor_off = (coord.floor_elev(datum) - floor_min).max(0.0);
            pad_top = pad_top.max(ground - floor_off);
        });
        pad_top
    }
}
