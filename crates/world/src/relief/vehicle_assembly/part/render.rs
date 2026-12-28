use glam::Vec3;
use crate::block::{CoatedMeshTarget, DamagedHullTarget, GridCell, HullFrameMesh};
use crate::{AtomKind, AtomMolding as _, HullIntegrity, MeshTarget, SurfaceCoat, SurfaceFrame};
use super::super::impulse::PilotOrder;
use super::VehiclePart;

impl VehiclePart {
    pub const fn hull_integrity(&self) -> HullIntegrity { self.atom.integrity() }
    pub const fn surface_coat(&self) -> SurfaceCoat { self.atom.coat() }
    pub const fn floor_offset(&self) -> f32 { self.floor_offset }
    pub const fn cell_offset(&self) -> (i32, i32) { self.offset }

    /// Returns this part as an open unwelded structural skeleton (`HullIntegrity::Frame`) if weld-assembled.
    pub const fn as_frame(self) -> Self {
        let atom = if self.atom.medium().weld_assembled() {
            self.atom.with_integrity(HullIntegrity::Frame)
        } else {
            self.atom
        };
        Self::new(self.offset, self.floor_offset, atom)
    }

    /// Degrades this part one structural step (`Intact -> Damaged -> Frame`), preserving archetype and heading.
    pub fn degrade_integrity(&mut self) -> Option<HullIntegrity> {
        if self.atom.integrity().frame() || self.atom.medium().indestructible() {
            return None;
        }
        self.atom = self.atom.damaged();
        Some(self.atom.integrity())
    }

    fn emit_frame_if_stripped(&self, cell: GridCell, floor: f32, frame: &SurfaceFrame, out: &mut dyn MeshTarget) -> bool {
        if !self.atom.integrity().frame() {
            return false;
        }
        if let AtomKind::Molded { archetype, heading, .. } = self.atom.kind() {
            HullFrameMesh::new(archetype, heading).emit(cell, floor, frame, out);
        }
        true
    }

    fn emit_damaged_skeleton(&self, cell: GridCell, floor: f32, frame: &SurfaceFrame, out: &mut dyn MeshTarget) -> Option<Vec3> {
        if !self.atom.integrity().damaged() {
            return None;
        }
        if let AtomKind::Molded { archetype, heading, .. } = self.atom.kind() {
            HullFrameMesh::new(archetype, heading).emit(cell, floor, frame, out);
        }
        let (uc, vc) = cell.center();
        Some(frame.point_at(uc, vc, floor + GridCell::SPAN * 0.5))
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::relief) fn emit_space_kinematic(
        &self, lift: f32, frame: &SurfaceFrame, com: Vec3, order: &PilotOrder, lin: Vec3, torq: Vec3, out: &mut dyn MeshTarget,
    ) -> bool {
        let cell = GridCell::new(self.offset.0, self.offset.1);
        let floor = self.floor_offset + lift;
        if self.emit_frame_if_stripped(cell, floor, frame, out) {
            return true;
        }
        if let Some(pivot) = self.emit_damaged_skeleton(cell, floor, frame, out) {
            let mut coated = CoatedMeshTarget::new(out, self.atom.coat());
            let mut damaged = DamagedHullTarget::new(&mut coated, pivot);
            return self.with_prop(lift, |p| p.emit_space_part(frame, com, order, lin, torq, &mut damaged));
        }
        let mut coated = CoatedMeshTarget::new(out, self.atom.coat());
        self.with_prop(lift, |p| p.emit_space_part(frame, com, order, lin, torq, &mut coated))
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::relief) fn emit_driven(
        &self, lift: f32, spin: f32, turn: f32, frame: &SurfaceFrame, top: Vec3, wall: Vec3, out: &mut dyn MeshTarget,
    ) {
        let cell = GridCell::new(self.offset.0, self.offset.1);
        let floor = self.floor_offset + lift;
        if self.emit_frame_if_stripped(cell, floor, frame, out) {
            return;
        }
        if let Some(pivot) = self.emit_damaged_skeleton(cell, floor, frame, out) {
            let mut coated = CoatedMeshTarget::new(out, self.atom.coat());
            let mut damaged = DamagedHullTarget::new(&mut coated, pivot);
            self.atom.at_floor(floor).with_shape(|s| s.emit_driven_part(cell, floor, spin, turn, frame, top, wall, &mut damaged));
            return;
        }
        let mut coated = CoatedMeshTarget::new(out, self.atom.coat());
        self.atom.at_floor(floor).with_shape(|s| s.emit_driven_part(cell, floor, spin, turn, frame, top, wall, &mut coated));
    }
}
