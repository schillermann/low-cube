use glam::Vec3;
use crate::MeshTarget;
use crate::block::{BlockMedium, GridCell, SurfaceCoat};
use crate::frame::SurfaceFrame;
use crate::relief::{MoldedStructure, SanctuaryPlinth, TurfScars, VehicleAssembly};
use super::{BodyMooring, GridBody};

impl GridBody {
    pub fn step_camera_turn(&mut self, u: i32, v: i32, delta: i32) -> Option<(i32, i32)> {
        let out = self.grid.step_camera_turn(u, v, delta)?;
        if matches!(self.mooring, BodyMooring::MagneticFlange(_)) {
            self.hull_mason().sync_blueprint();
        }
        Some(out)
    }

    pub fn revise_atom_at(
        &mut self,
        u: i32,
        v: i32,
        layer_elev: f32,
        edit: impl FnOnce(crate::RawAtom) -> Option<crate::RawAtom>,
    ) -> Option<(i32, i32, crate::RawAtom)> {
        let out = self.grid.revise_atom_at(u, v, layer_elev, edit)?;
        if !matches!(self.mooring, BodyMooring::CrustAnchored(_)) {
            self.hull_mason().sync_blueprint();
        }
        Some(out)
    }

    pub fn coat_at(&mut self, u: i32, v: i32, layer_elev: f32, coat: SurfaceCoat) -> Option<(i32, i32)> {
        self.revise_atom_at(u, v, layer_elev, |a| (a.paintable() && a.coat() != coat).then(|| a.with_coat(coat)))
            .map(|(cu, cv, _)| (cu, cv))
    }

    pub fn apply_signal_at(&mut self, u: i32, v: i32, layer_elev: f32, command: crate::SignalCommand) -> Option<bool> {
        let out = self.grid.apply_signal_at(u, v, layer_elev, command)?;
        if !matches!(self.mooring, BodyMooring::CrustAnchored(_)) {
            self.hull_mason().sync_blueprint();
        }
        Some(out)
    }
}

impl MoldedStructure for GridBody {
    fn vacant(&self) -> bool {
        matches!(self.sanctuary_plinth(), SanctuaryPlinth::Absent) && self.grid.vacant()
    }
    fn present_at(&self, u: i32, v: i32) -> bool {
        self.sanctuary_plinth().active_at(u, v) || self.grid.present_at(u, v)
    }
    fn top_steps_at(&self, u: i32, v: i32, floor_steps: i32) -> i32 {
        let floor = if self.sanctuary_plinth().active_at(u, v) { floor_steps.max(0) } else { floor_steps };
        self.grid.top_steps_at(u, v, floor)
    }
    fn constrain_support(&self, cell: GridCell, planar: (f32, f32), h: f32, span: (f32, f32)) -> f32 {
        let (u, v) = cell.feed_coordinates(|cu, cv| (cu, cv));
        let floor = if self.sanctuary_plinth().active_at(u, v) && span.0 >= -0.55 { h.max(0.0) } else { h };
        self.grid.constrain_support(cell, planar, floor, span)
    }
    fn layer_occupied_at(&self, u: i32, v: i32, layer_elev: f32) -> bool {
        self.sanctuary_plinth().in_layer(u, v, layer_elev) || self.grid.layer_occupied_at(u, v, layer_elev)
    }
    fn covers_ground_at(&self, u: i32, v: i32, ground_top: f32) -> bool {
        self.grid.covers_ground_at(u, v, ground_top)
    }
    fn locked_at(&self, _u: i32, _v: i32, _layer_elev: f32) -> bool { false }
    fn medium_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<BlockMedium> {
        self.grid.medium_at(u, v, layer_elev).or_else(|| self.sanctuary_plinth().medium_at(u, v, layer_elev))
    }
    fn surface_coat_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<SurfaceCoat> {
        self.grid.surface_coat_at(u, v, layer_elev)
    }
    fn hull_integrity_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<crate::HullIntegrity> {
        self.grid.hull_integrity_at(u, v, layer_elev)
    }
    fn hit_top_at(&self, cu: i32, cv: i32, u: f32, v: f32, ray_elev: f32) -> Option<f32> {
        self.grid.hit_top_at(cu, cv, u, v, ray_elev).or_else(|| self.sanctuary_plinth().hit_top(cu, cv, ray_elev))
    }
    fn perch_at(&self, u: i32, v: i32, layer_elev: f32, eu: f32, ev: f32, frame: &SurfaceFrame) -> Option<VehicleAssembly> {
        self.grid.perch_at(u, v, layer_elev, eu, ev, frame)
    }
    fn tripod_hub(&self, frame: &SurfaceFrame) -> Option<(Vec3, Vec3, Vec3)> {
        self.grid.tripod_hub(frame)
    }
    fn emit_at(&self, cell: GridCell, frame: &SurfaceFrame, colors: (Vec3, Vec3), scars: &TurfScars, target: &mut dyn MeshTarget) -> bool {
        let p = self.sanctuary_plinth().emit_at(cell, frame, target);
        let g = self.grid.emit_at(cell, frame, colors, scars, target);
        p || g
    }
}
