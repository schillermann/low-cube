pub(super) mod dock;
mod propulsion;
mod wire;

use glam::Vec3;
use crate::block::{
    BlockMedium, BlockMold, GridCell, MoldArchetype, NozzleAxis, SensorPodAxis, WedgeHeading,
};
use crate::brick_arena::RawAtom;
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::super::craft_cluster::CraftCluster;
use super::super::craft_entity::{ExhaustJet, WireframeCell, MAX_EXHAUST_JETS, MAX_WIRE_CELLS};
use super::impulse::{CockpitAxes, PilotOrder, RigidImpulse};
use self::propulsion::PartPropulsion;
use self::wire::PartWire;

pub(in crate::relief) const BLOCK_STEP: f32 = GridCell::SPAN;

/// Single block component inside a drivable vehicle assembly (`3` fields, `Copy`, `0` heap pointers).
#[derive(Clone, Copy, Debug)]
pub struct VehiclePart {
    offset: (i32, i32),
    floor_offset: f32,
    atom: RawAtom,
}

impl PartialEq for VehiclePart {
    fn eq(&self, other: &Self) -> bool {
        self.offset == other.offset
            && (self.floor_offset - other.floor_offset).abs() <= 1e-5
            && self.atom.stamp() == other.atom.stamp()
    }
}

impl VehiclePart {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(offset: (i32, i32), floor_offset: f32, atom: RawAtom) -> Self {
        Self { offset, floor_offset, atom }
    }

    fn wire(&self) -> PartWire {
        PartWire::new(self.offset, self.floor_offset, self.atom.stamp())
    }

    pub(in crate::relief) fn expand_span(
        &self,
        basis: (i32, i32, i32, i32),
        bounds: &mut (i32, i32, i32, i32),
    ) {
        let ((rxx, rxy, ryx, ryy), (ox, oy)) = (basis, self.offset);
        let (du, dv) = (ox * rxx + oy * ryx, ox * rxy + oy * ryy);
        bounds.0 = bounds.0.min(du);
        bounds.1 = bounds.1.max(du);
        bounds.2 = bounds.2.min(dv);
        bounds.3 = bounds.3.max(dv);
    }

    pub(in crate::relief) fn inscribe(&self, out: &mut Vec<u8>) { self.wire().inscribe(out); }
    pub(crate) fn canonical_key(&self) -> (i32, i32, i32, [u8; 3]) { self.wire().canonical_key() }
    pub(in crate::relief) fn digest_mix(&self, h: u64) -> u64 { self.wire().digest_mix(h) }

    pub(in crate::relief) fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        let (off, floor_offset, atom, used) = PartWire::decode(bytes)?;
        Some((Self::new(off, floor_offset, atom), used))
    }

    pub(in crate::relief) fn passenger_seat_slot(&self) -> Option<(i32, i32, f32)> {
        let seat = matches!(
            self.atom.medium(),
            BlockMedium::CrashCouch
                | BlockMedium::CrewBerth
                | BlockMedium::PlanedPlanks
                | BlockMedium::RawTimber
                | BlockMedium::PedalCluster
        );
        (self.offset != (0, 0) && seat).then_some((self.offset.0, self.offset.1, self.floor_offset))
    }

    pub const fn block_medium(&self) -> BlockMedium { self.atom.medium() }

    pub(in crate::relief) fn insert_rigid(&self, v_sign: i32, flip_v: bool, craft: &mut CraftCluster) {
        let mut atom = BlockMold::atom_from_stamp(self.atom.stamp());
        if flip_v && matches!(atom.heading(), WedgeHeading::North | WedgeHeading::South) {
            atom = atom.rotated_quarter().rotated_quarter();
        }
        let u = self.offset.0;
        let v = self.offset.1 * v_sign;
        if let Some(spec) = crate::ModuleSpec::from_medium_turn(atom.medium(), crate::CardinalTurn::from_code(atom.heading().code())) {
            let anchor = crate::CellCoord::from_floor(u, v, self.floor_offset, craft.structure().datum());
            if craft.place_module(anchor, spec) {
                return;
            }
        }
        craft.insert(u, v, self.floor_offset, atom);
    }

    pub(in crate::relief) fn kinematic_part(&self) -> bool {
        matches!(
            self.atom.medium(),
            BlockMedium::CarWheel
                | BlockMedium::SteeringWheel
                | BlockMedium::FlightConsole
                | BlockMedium::RocketNozzle
                | BlockMedium::FusionTorch
                | BlockMedium::LandingLeg
                | BlockMedium::CockpitHatch
                | BlockMedium::CrashCouch
                | BlockMedium::CabinLight
        )
    }

    pub(in crate::relief) fn seat_slot(&self) -> ((i32, i32), f32, WedgeHeading) {
        (self.offset, self.floor_offset, self.atom.heading())
    }

    pub(in crate::relief) fn tripod_hub_at(&self, lift: f32, frame: &SurfaceFrame) -> Option<(Vec3, Vec3, Vec3)> {
        let cell = GridCell::new(self.offset.0, self.offset.1);
        self.atom.at_floor(self.floor_offset + lift).camera_tripod_hub(cell, frame)
    }

    pub(in crate::relief) fn constrain_support_at(
        &self, cell: (i32, i32), local: (f32, f32), lift: f32, support_h: f32, span: (f32, f32),
    ) -> Option<f32> {
        if self.offset == cell {
            return Some(self.atom.at_floor(self.floor_offset + lift).constrain_support(local.0, local.1, support_h, span.0, span.1));
        }
        let (floor_h, ceil_h) = self.cell_top_at(cell.0, cell.1, lift)?;
        let passes = span.1 > 1e-4 && floor_h >= support_h + span.1 - 0.03 && span.0 + 0.08 <= floor_h;
        Some(if passes { support_h } else { support_h.max(ceil_h) })
    }

    pub(in crate::relief) fn cell_top_at(&self, cu: i32, cv: i32, lift: f32) -> Option<(f32, f32)> {
        if self.atom.passable_doorway() {
            return None;
        }
        if let Some(spec) = crate::ModuleSpec::from_medium_turn(
            self.atom.medium(),
            crate::CardinalTurn::from_code(self.atom.heading().code()),
        ) {
            let (du, dv, dh) = spec.span().dimensions();
            let in_u = cu >= self.offset.0 && cu < self.offset.0 + i32::from(du);
            let in_v = cv >= self.offset.1 && cv < self.offset.1 + i32::from(dv);
            return (in_u && in_v).then_some((
                self.floor_offset + lift,
                self.floor_offset + lift + (f32::from(dh)) * BLOCK_STEP,
            ));
        }
        (self.offset == (cu, cv)).then_some((self.floor_offset + lift, self.floor_offset + lift + BLOCK_STEP))
    }

    pub(in crate::relief) fn covers_hatch_cell(&self, cell: (i32, i32), elev: f32, lift: f32) -> bool {
        crate::block::PlacedHatch::from_atom(self.offset, self.floor_offset + lift, self.atom)
            .is_some_and(|hatch| hatch.covers_cell(cell, elev))
    }

    pub(in crate::relief) fn solid_at(&self, planar: (f32, f32), cell: (i32, i32), elev: f32, lift: f32) -> bool {
        if let Some(hatch) = crate::block::PlacedHatch::from_atom(self.offset, self.floor_offset + lift, self.atom) {
            return hatch.solid_at(cell, planar.0, planar.1, elev);
        }
        let Some((floor_h, ceil_h)) = self.cell_top_at(cell.0, cell.1, lift) else {
            return false;
        };
        elev >= floor_h - 0.002 && elev <= ceil_h + 0.002
    }

    pub(in crate::relief) fn hit_medium_at(
        &self, planar: (f32, f32), cell: (i32, i32), elev: f32, lift: f32,
    ) -> Option<BlockMedium> {
        if let Some(hatch) = crate::block::PlacedHatch::from_atom(self.offset, self.floor_offset + lift, self.atom) {
            return hatch.ray_layer_top(planar.0, planar.1, elev).map(|_| self.atom.medium());
        }
        let (floor_h, ceil_h) = self.cell_top_at(cell.0, cell.1, lift)?;
        (elev >= floor_h - 0.02 && elev <= ceil_h + 0.02).then(|| self.atom.medium())
    }

    pub(in crate::relief) fn any_ceiling(&self, lift: f32) -> Option<(f32, f32)> {
        Some((self.floor_offset + lift, self.floor_offset + lift + BLOCK_STEP))
    }

    pub(in crate::relief) fn camera_equipped(&self) -> bool { self.atom.medium() == BlockMedium::FieldCamera }
    pub(in crate::relief) fn rocket_camera(&self) -> bool { self.atom.medium() == BlockMedium::RocketCamera }

    pub(in crate::relief) fn rocket_pod_at(&self, lift: f32) -> Option<(SensorPodAxis, (i32, i32), f32)> {
        if !self.rocket_camera() { return None; }
        let axis = SensorPodAxis::from_mold(MoldArchetype::from_code(self.atom.stamp()[0]), self.atom.heading());
        Some((axis, self.offset, self.floor_offset + lift))
    }

    pub(in crate::relief) fn camera_lens_at(&self, lift: f32, frame: &SurfaceFrame) -> Option<(Vec3, Vec3, (i32, i32), f32)> {
        let cell = GridCell::new(self.offset.0, self.offset.1);
        let (hub, base_fwd, up) = self.atom.at_floor(self.floor_offset + lift).camera_tripod_hub(cell, frame)?;
        let yaw = MoldArchetype::from_code(self.atom.stamp()[0]).placed_camera_yaw();
        let right = base_fwd.cross(up).normalize_or_zero();
        let (s, c) = yaw.sin_cos();
        let lens_fwd = (base_fwd * c + right * s).normalize_or_zero();
        Some((hub, lens_fwd, self.offset, self.floor_offset + lift))
    }

    pub(in crate::relief) fn console_base_at(&self, lift: f32, frame: &SurfaceFrame) -> Option<Vec3> {
        if !self.flight_console() { return None; }
        let (uc, vc) = GridCell::new(self.offset.0, self.offset.1).center();
        Some(frame.point_at(uc, vc, self.floor_offset + lift))
    }

    pub fn attitude_pod(&self) -> bool {
        self.atom.medium() == BlockMedium::RocketNozzle
            && NozzleAxis::from_mold(MoldArchetype::from_code(self.atom.stamp()[0]), self.atom.heading()).attitude_pod()
    }

    pub(in crate::relief) fn origin_seat_floor(&self) -> Option<f32> { (self.offset == (0, 0)).then_some(self.floor_offset) }
    pub(in crate::relief) fn helm_floor(&self) -> Option<f32> {
        matches!(self.atom.medium(), BlockMedium::FlightConsole | BlockMedium::PhosphorConsole | BlockMedium::SteeringWheel).then_some(self.floor_offset)
    }

    pub(in crate::relief) fn wheel_floor_drop(&self) -> Option<f32> {
        self.atom.at_floor(0.0).with_shape(|s| s.wheel_tread_drop()).map(|drop| drop - self.floor_offset)
    }

    pub(in crate::relief) fn wheel_radius(&self) -> Option<f32> {
        (self.atom.medium() == BlockMedium::CarWheel).then(|| self.atom.at_floor(0.0).with_shape(|s| s.wheel_radius()))
    }

    pub fn flight_console(&self) -> bool { matches!(self.atom.medium(), BlockMedium::FlightConsole | BlockMedium::PhosphorConsole) }

    pub fn console_heading(&self, frame: &SurfaceFrame) -> Option<Vec3> {
        self.flight_console().then(|| self.atom.heading().forward_vector(frame))
    }

    pub fn steering_heading(&self, frame: &SurfaceFrame) -> Option<Vec3> {
        (self.atom.medium() == BlockMedium::SteeringWheel).then(|| self.atom.heading().forward_vector(frame))
    }

    pub(in crate::relief) fn world_sole_center(&self, lift: f32, frame: &SurfaceFrame) -> Vec3 {
        let (uc, vc) = GridCell::new(self.offset.0, self.offset.1).center();
        frame.point_at(uc, vc, self.floor_offset + lift)
    }

    pub(in crate::relief) fn world_mass_center(&self, lift: f32, frame: &SurfaceFrame) -> Vec3 {
        let (uc, vc) = GridCell::new(self.offset.0, self.offset.1).center();
        frame.point_at(uc, vc, self.floor_offset + lift + 0.25)
    }

    fn with_prop<R>(&self, lift: f32, f: impl FnOnce(PartPropulsion<'_>) -> R) -> R {
        let cell = GridCell::new(self.offset.0, self.offset.1);
        let floor = self.floor_offset + lift;
        self.atom.at_floor(floor).with_shape(|s| f(PartPropulsion::new(s, cell, floor)))
    }

    pub(in crate::relief) fn part_mass(&self) -> f32 { self.with_prop(0.0, |p| p.part_mass()) }
    pub fn fusion_torch(&self) -> bool { self.atom.medium() == BlockMedium::FusionTorch }
    pub(in crate::relief) fn main_bell(&self) -> bool {
        (self.atom.medium() == BlockMedium::RocketNozzle && !self.attitude_pod())
            || self.fusion_torch()
            || self.atom.medium() == BlockMedium::PropulsionBell
    }

    pub(in crate::relief) fn bell_cell(&self) -> Option<(i32, i32, i32)> {
        (self.atom.medium() == BlockMedium::PropulsionBell).then(|| {
            let w = (self.floor_offset / BLOCK_STEP).round() as i32;
            (self.offset.0, self.offset.1, w)
        })
    }

    pub(in crate::relief) fn bell_burn(&self, lift: f32, frame: &SurfaceFrame, com: Vec3, order: &PilotOrder, axes: CockpitAxes, imp: RigidImpulse) -> RigidImpulse {
        self.with_prop(lift, |p| p.bell_burn(frame, com, order, axes, imp))
    }
    pub(in crate::relief) fn fusion_burn(&self, lift: f32, frame: &SurfaceFrame, com: Vec3, order: &PilotOrder, axes: CockpitAxes, imp: RigidImpulse) -> RigidImpulse {
        self.with_prop(lift, |p| p.fusion_burn(frame, com, order, axes, imp))
    }
    pub(in crate::relief) fn attitude_burn(&self, lift: f32, frame: &SurfaceFrame, com: Vec3, lin: Vec3, torq: Vec3, imp: RigidImpulse) -> RigidImpulse {
        self.with_prop(lift, |p| p.attitude_burn(frame, com, lin, torq, imp))
    }
    pub(in crate::relief) fn structural_bounds(&self, lift: f32) -> Option<((f32, f32), (f32, f32), (f32, f32))> {
        self.with_prop(lift, |p| p.structural_bounds())
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::relief) fn collect_wireframe(
        &self, lift: f32, frame: &SurfaceFrame, axes: CockpitAxes, hull_metrics: (Vec3, Vec3, f32),
        command: (&PilotOrder, Vec3, Vec3),
        sinks: (&mut ([WireframeCell; MAX_WIRE_CELLS], usize), &mut ([ExhaustJet; MAX_EXHAUST_JETS], usize)),
    ) {
        self.with_prop(lift, |p| p.collect_wireframe(frame, axes, hull_metrics, command, sinks));
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::relief) fn emit_space_kinematic(
        &self, lift: f32, frame: &SurfaceFrame, com: Vec3, order: &PilotOrder, lin: Vec3, torq: Vec3, out: &mut dyn MeshTarget,
    ) -> bool {
        let mut coated = crate::block::CoatedMeshTarget::new(out, self.atom.coat());
        self.with_prop(lift, |p| p.emit_space_part(frame, com, order, lin, torq, &mut coated))
    }
    pub(in crate::relief) fn emit_driven(&self, lift: f32, spin: f32, turn: f32, frame: &SurfaceFrame, top: Vec3, wall: Vec3, out: &mut dyn MeshTarget) {
        let cell = GridCell::new(self.offset.0, self.offset.1);
        let floor = self.floor_offset + lift;
        let mut coated = crate::block::CoatedMeshTarget::new(out, self.atom.coat());
        self.atom.at_floor(floor).with_shape(|s| s.emit_driven_part(cell, floor, spin, turn, frame, top, wall, &mut coated));
    }
}
