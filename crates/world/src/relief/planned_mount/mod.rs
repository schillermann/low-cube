mod hologram;

use glam::Vec3;
use crate::block::{BlockMold, GridCell};
use crate::frame::SurfaceFrame;
use crate::MeshTarget;

pub(super) const BLOCK_STEP: f32 = GridCell::SPAN;

/// Construction target domain distinguishing vehicle/crane assembly, static World-Cube earthworks, and blocked spans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MountDomain {
    WorldCube,
    CraftRig,
    Obstructed,
}

impl MountDomain {
    pub const fn obstructed(self) -> bool {
        matches!(self, Self::Obstructed)
    }

    pub const fn tint_color(self) -> Vec3 {
        match self {
            Self::CraftRig => Vec3::new(0.16, 0.88, 1.00),
            Self::WorldCube => Vec3::new(0.38, 0.94, 0.56),
            Self::Obstructed => Vec3::new(0.98, 0.28, 0.24),
        }
    }

    pub const fn bracket_color(self) -> Vec3 {
        match self {
            Self::CraftRig => Vec3::new(0.45, 0.96, 1.00),
            Self::WorldCube => Vec3::new(0.68, 1.00, 0.72),
            Self::Obstructed => Vec3::new(1.00, 0.36, 0.28),
        }
    }

    pub const fn glow_strength(self) -> f32 {
        match self {
            Self::CraftRig => 0.80,
            Self::WorldCube => 0.72,
            Self::Obstructed => 0.86,
        }
    }
}

/// Spatial cell coordinate and elevation datum for a planned block placement (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub struct MountSite {
    frame: SurfaceFrame,
    cell: GridCell,
    floor_elev: f32,
    shift: Vec3,
}

impl MountSite {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_shift(frame: SurfaceFrame, cell: GridCell, floor_elev: f32, shift: Vec3) -> Self {
        Self { frame, cell, floor_elev, shift }
    }

    pub const fn new(frame: SurfaceFrame, cell: GridCell, floor_elev: f32) -> Self {
        Self::with_shift(frame, cell, floor_elev, Vec3::ZERO)
    }

    pub fn translated(self, delta: Vec3) -> Self {
        Self::with_shift(self.frame, self.cell, self.floor_elev, self.shift + delta)
    }

    pub fn cell_coordinates(self) -> (i32, i32, f32) {
        self.cell.feed_coordinates(|u, v| (u, v, self.floor_elev))
    }

    pub(super) fn floor_plane(self) -> (Vec3, Vec3) {
        let (uc, vc) = self.cell.center();
        let origin = self.frame.point_at(uc, vc, self.floor_elev) + self.shift;
        (origin, self.frame.normal())
    }

    pub(super) fn anchor_ray(self, anchor: crate::CellCoord) -> (Vec3, Vec3) {
        let (au, av, _) = anchor.components();
        let az = anchor.floor_elev(0.0);
        let (uc, vc) = GridCell::new(au, av).center();
        (self.frame.point_at(uc, vc, az + 0.45) + self.shift, -self.frame.normal())
    }

    pub(super) fn emit_module_hologram(
        self,
        spec: crate::ModuleSpec,
        domain: MountDomain,
        target: &mut dyn MeshTarget,
    ) {
        let (u, v, z) = self.cell_coordinates();
        let anchor = crate::CellCoord::from_floor(u, v, z, 0.0);
        let (du, dv, dw) = spec.span().dimensions();
        let center = self.frame.point_at(
            ((u as f32) + (du as f32) * 0.5) * BLOCK_STEP,
            ((v as f32) + (dv as f32) * 0.5) * BLOCK_STEP,
            z + (dw as f32) * BLOCK_STEP * 0.5,
        );
        hologram::SiteCanvas::new(&self.frame, self.shift, domain)
            .emit_module(anchor, spec, center, target);
    }

    pub(super) fn emit_drag_span(
        self,
        anchor: crate::CellCoord,
        spec: crate::ModuleSpec,
        domain: MountDomain,
        target: &mut dyn MeshTarget,
    ) {
        hologram::SiteCanvas::new(&self.frame, self.shift, domain)
            .emit_span_brackets(anchor, spec, target);
    }

    pub(super) fn emit_alignment_brackets(
        self,
        spec: Option<crate::ModuleSpec>,
        domain: MountDomain,
        target: &mut dyn MeshTarget,
    ) {
        hologram::SiteCanvas::new(&self.frame, self.shift, domain)
            .emit_alignment_only(self.cell, self.floor_elev, spec, target);
    }

    pub(super) fn emit_atom_hologram(
        self,
        mold: BlockMold,
        direction: Vec3,
        domain: MountDomain,
        target: &mut dyn MeshTarget,
    ) {
        let (uc, vc) = self.cell.center();
        let center = self.frame.point_at(uc, vc, self.floor_elev + BLOCK_STEP * 0.5);
        let atom = mold.atom_for(direction, &self.frame);
        hologram::SiteCanvas::new(&self.frame, self.shift, domain)
            .emit_atom(atom, self.cell, self.floor_elev, center, target);
    }
}

/// Encapsulated sight ray and stance datum that produced a `PlannedMount` marker (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct MountBearing {
    eye: Vec3,
    direction: Vec3,
    stance_origin: Vec3,
}

impl MountBearing {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(eye: Vec3, direction: Vec3, stance_origin: Vec3) -> Self {
        Self { eye, direction, stance_origin }
    }

    pub const fn direction(self) -> Vec3 {
        self.direction
    }

    pub fn translated(self, delta: Vec3) -> Self {
        Self::new(self.eye + delta, self.direction, self.stance_origin + delta)
    }

    pub fn commit_mold(self, mold: BlockMold, world: &mut dyn crate::WorldEarthworks) -> bool {
        world.place_molded_surface_block(self.eye, self.direction, self.stance_origin, mold)
    }
}

/// Verified 3D block mount uniting target cell, mold orientation, sight bearing, and construction domain (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub struct PlannedMount {
    site: MountSite,
    mold: BlockMold,
    bearing: MountBearing,
    domain: MountDomain,
}

impl PlannedMount {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        site: MountSite,
        mold: BlockMold,
        bearing: MountBearing,
        domain: MountDomain,
    ) -> Self {
        Self { site, mold, bearing, domain }
    }

    pub const fn domain(self) -> MountDomain {
        self.domain
    }

    pub const fn obstructed(self) -> bool {
        self.domain.obstructed()
    }

    pub fn cell_coordinates(self) -> (i32, i32, f32) {
        self.site.cell_coordinates()
    }

    /// World-space floor plane origin and outward surface normal for vertical bottom-to-top projection.
    pub fn floor_plane(self) -> (Vec3, Vec3) {
        self.site.floor_plane()
    }

    /// Metric vertical height (`m`) of this planned block or multi-block machine.
    pub const fn build_height(self) -> f32 {
        match self.mold.module_spec() {
            Some(spec) => (spec.span().dimensions().2 as f32) * BLOCK_STEP,
            None => BLOCK_STEP,
        }
    }

    pub fn transfer_mold<R>(&self, f: impl FnOnce(BlockMold) -> R) -> R {
        f(self.mold)
    }

    pub fn translated(self, delta: Vec3) -> Self {
        Self::new(self.site.translated(delta), self.mold, self.bearing.translated(delta), self.domain)
    }

    pub const fn as_frame(self) -> Self {
        Self::new(self.site, self.mold.as_frame(), self.bearing, self.domain)
    }

    /// Commits this planned marker directly into `world` using its exact resolved mold and bearing.
    pub fn mount_into(&self, world: &mut dyn crate::WorldEarthworks) -> bool {
        if self.domain.obstructed() {
            return false;
        }
        self.bearing.commit_mold(self.mold, world)
    }

    /// Emits austere amber/red corner edge alignment lines without any glowing blue sci-fi hologram fill.
    pub fn emit_alignment_lines(&self, target: &mut dyn MeshTarget) {
        self.site.emit_alignment_brackets(self.mold.module_spec(), self.domain, target);
    }

    /// Emits the shape-faithful luminous hologram preview and 3D corner docking brackets.
    pub fn emit_hologram(&self, target: &mut dyn MeshTarget) {
        if let Some(spec) = self.mold.module_spec() {
            self.site.emit_module_hologram(spec, self.domain, target);
        } else {
            self.site.emit_atom_hologram(self.mold, self.bearing.direction(), self.domain, target);
        }
    }

    fn dragged_spec(&self, end_mount: Self, extra_height_steps: i32) -> Option<(crate::CellCoord, crate::ModuleSpec)> {
        let kind = crate::SpaceModule::from_medium(self.mold.medium())?;
        let (u0, v0, z0) = self.site.cell_coordinates();
        let (u1, v1, z1) = end_mount.site.cell_coordinates();
        if u0 == u1 && v0 == v1 && extra_height_steps == 0 {
            return Some((crate::CellCoord::from_floor(u0, v0, z0, 0.0), self.mold.module_spec()?));
        }
        let (anchor, span) = crate::ModuleSpan::dragged_between(
            crate::CellCoord::from_floor(u0, v0, z0, 0.0),
            crate::CellCoord::from_floor(u1, v1, z1, 0.0),
            extra_height_steps,
        );
        let turn = crate::CardinalTurn::from_code(self.mold.chronicle_bytes()[1]);
        Some((anchor, crate::ModuleSpec::new(kind, span, turn)))
    }

    /// Emits a stretched `B × T × H` drag-hologram preview between `self` and `end_mount`.
    pub fn emit_drag_hologram(&self, end_mount: Self, extra_height_steps: i32, target: &mut dyn MeshTarget) {
        let Some((anchor, spec)) = self.dragged_spec(end_mount, extra_height_steps) else {
            self.emit_hologram(target);
            return;
        };
        let (u0, v0, _) = self.site.cell_coordinates();
        let (u1, v1, _) = end_mount.site.cell_coordinates();
        if u0 == u1 && v0 == v1 && extra_height_steps == 0 {
            self.emit_hologram(target);
            return;
        }
        self.site.emit_drag_span(anchor, spec, self.domain, target);
    }

    /// Resolves `(anchor_eye, anchor_dir, ModuleSpec)` for a dragged `B × T × H` scalable module between `self` and `end_mount`.
    pub fn resolve_dragged_module(
        &self,
        end_mount: Self,
        extra_height_steps: i32,
    ) -> Option<(Vec3, Vec3, crate::ModuleSpec)> {
        let crate::SpaceModule::Scalable(_) = crate::SpaceModule::from_medium(self.mold.medium())? else {
            return None;
        };
        let (anchor, spec) = self.dragged_spec(end_mount, extra_height_steps)?;
        let (eye, dir) = self.site.anchor_ray(anchor);
        Some((eye, dir, spec))
    }
}
