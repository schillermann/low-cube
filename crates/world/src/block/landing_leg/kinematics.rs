use std::f32::consts::FRAC_1_SQRT_2;
use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::cell::GridCell;
use super::super::mold::MoldArchetype;
use super::super::wedge::WedgeHeading;

/// Downward ground clearance of a deployed MCRN telescopic hydraulic landing strut in meters.
pub const LANDING_LEG_DROP: f32 = 0.88;

/// Cardinal or 45-degree diagonal mounting geometry of a landing strut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrutMount {
    Cardinal(WedgeHeading),
    Diagonal(WedgeHeading),
}

impl StrutMount {
    /// Resolves a cardinal flank strut (`FullCube`) or 45-degree corner strut (`VerticalChamfer`).
    pub const fn from_mold(archetype: MoldArchetype, heading: WedgeHeading) -> Self {
        match archetype {
            MoldArchetype::VerticalChamfer => Self::Diagonal(heading),
            _ => Self::Cardinal(heading),
        }
    }

    /// Returns true when mounted along a 45-degree corner bevel axis.
    pub const fn diagonal(self) -> bool {
        matches!(self, Self::Diagonal(_))
    }

    /// Unit outward `(du, dv)` vector in the hull planar basis matching `CornerHeading::outward_diagonal`.
    pub const fn planar_axis(self) -> (f32, f32) {
        match self {
            Self::Cardinal(WedgeHeading::East) => (1.0, 0.0),
            Self::Cardinal(WedgeHeading::West) => (-1.0, 0.0),
            Self::Cardinal(WedgeHeading::North) => (0.0, 1.0),
            Self::Cardinal(WedgeHeading::South) => (0.0, -1.0),
            Self::Diagonal(WedgeHeading::North) => (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
            Self::Diagonal(WedgeHeading::West) => (FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
            Self::Diagonal(WedgeHeading::South) => (FRAC_1_SQRT_2, FRAC_1_SQRT_2),
            Self::Diagonal(WedgeHeading::East) => (-FRAC_1_SQRT_2, FRAC_1_SQRT_2),
        }
    }

    /// Unit lateral `(lu, lv)` vector orthogonal to `planar_axis` in the hull planar basis.
    pub const fn lateral_axis(self) -> (f32, f32) {
        let (du, dv) = self.planar_axis();
        (-dv, du)
    }

    pub(super) fn emit_oriented_box(
        self,
        center: (f32, f32),
        half_extents: (f32, f32),
        z_bounds: (f32, f32),
        tones: (Vec3, Vec3),
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let ((cu, cv), (ho, hl), (z0, z1), (top_col, wall_col)) = (center, half_extents, z_bounds, tones);
        let ((du, dv), (lu, lv)) = (self.planar_axis(), self.lateral_axis());
        let out_n = (frame.tangent() * du + frame.bitangent() * dv).normalize_or_zero();
        let lat_n = (frame.tangent() * lu + frame.bitangent() * lv).normalize_or_zero();
        let up_n = frame.normal().normalize_or_zero();
        let pt = |so: f32, sl: f32, z: f32| {
            frame.point_at(cu + du * so + lu * sl, cv + dv * so + lv * sl, z)
        };
        let b = [pt(-ho, -hl, z0), pt(ho, -hl, z0), pt(ho, hl, z0), pt(-ho, hl, z0)];
        let t = [pt(-ho, -hl, z1), pt(ho, -hl, z1), pt(ho, hl, z1), pt(-ho, hl, z1)];
        target.push_quad(Quad::new(t[0], t[1], t[2], t[3], up_n, top_col));
        target.push_quad(Quad::new(b[3], b[2], b[1], b[0], -up_n, wall_col));
        target.push_quad(Quad::new(b[1], b[2], t[2], t[1], out_n, wall_col));
        target.push_quad(Quad::new(b[3], b[0], t[0], t[3], -out_n, wall_col));
        target.push_quad(Quad::new(b[2], b[3], t[3], t[2], lat_n, wall_col));
        target.push_quad(Quad::new(b[0], b[1], t[1], t[0], -lat_n, wall_col));
    }
}

/// Immutable hydraulic landing-gear retraction progress `[0.0 = deployed .. 1.0 = stowed]` (`1` field).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GearFold {
    progress: f32,
}

impl GearFold {
    /// Quantized hydraulic positions encoded bit-exactly into `CraftPose::steer_turn` bits `21..=23`.
    pub const STEPS: u32 = 6;

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(progress: f32) -> Self {
        Self { progress }
    }

    pub const fn deployed() -> Self {
        Self::new(0.0)
    }

    pub const fn stowed() -> Self {
        Self::new(1.0)
    }

    /// Decodes smooth hydraulic fold progress from the spacecraft `steer_turn` motion channel.
    pub fn from_steer_channel(steer_angle: f32) -> Self {
        if steer_angle < 3.5 {
            return Self::deployed();
        }
        let step = ((((steer_angle - 4.0).round().max(0.0) as u32) >> 21) & 0x7).min(Self::STEPS);
        Self::new((step as f32) / (Self::STEPS as f32))
    }

    /// Quantizes hydraulic progress to `0..=6` so `4.0 + (packed as f32)` stays strictly below `2^24`.
    pub fn pack_step(self) -> u32 {
        ((self.progress.clamp(0.0, 1.0) * (Self::STEPS as f32)).round() as u32).min(Self::STEPS)
    }

    /// Smoothstep-eased articulation factor in `[0.0..=1.0]`.
    pub fn eased(self) -> f32 {
        let t = self.progress.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Returns true once the landing strut has reached its fully stowed flight position.
    pub fn stowed_flush(self) -> bool {
        self.progress >= 0.99
    }
}

/// Shared smooth articulation joint coordinates for all `StrutAssembly` decorators (`2` fields).
#[derive(Clone, Copy)]
pub(super) struct StrutKinematics {
    mount: StrutMount,
    fold: GearFold,
}

impl StrutKinematics {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(mount: StrutMount, fold: GearFold) -> Self {
        Self { mount, fold }
    }

    pub(super) const fn mount(self) -> StrutMount {
        self.mount
    }

    pub(super) const fn fold(self) -> GearFold {
        self.fold
    }

    pub(super) fn joints(self, cell: GridCell, floor_elev: f32) -> ((f32, f32, f32), (f32, f32, f32)) {
        let ((uc, vc), top) = (cell.center(), floor_elev + GridCell::SPAN);
        let (du, dv) = self.mount.planar_axis();
        let t = self.fold.eased();
        let reach = 0.78 * (1.0 - t) + 0.08 * t;
        let pad_y = (floor_elev - LANDING_LEG_DROP) * (1.0 - t) + floor_elev * t;
        let hub = (uc - du * 0.04, vc - dv * 0.04, top + 0.28);
        let foot = (uc + du * reach, vc + dv * reach, pad_y);
        (hub, foot)
    }

    /// Emits the twin telescoping A-frame hydraulic struts anchored inside the lower `StrutHousing` clevis.
    pub(super) fn emit_truss_braces(
        self,
        cell: GridCell,
        floor_elev: f32,
        frame: &SurfaceFrame,
        barrel_color: Vec3,
        steel_color: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let t = self.fold.eased();
        if t > 0.92 {
            return;
        }
        let (uc, vc) = cell.center();
        let ((du, dv), (lu, lv)) = (self.mount.planar_axis(), self.mount.lateral_axis());
        let (_, foot) = self.joints(cell, floor_elev);
        let (clevis_u, clevis_v, clevis_y) = (uc - du * 0.08, vc - dv * 0.08, floor_elev + 0.20);
        let spread = 1.0 - t * 0.55;
        for sign in [1.0_f32, -1.0_f32] {
            let anchor = frame.point_at(
                clevis_u + lu * (0.095 * sign * spread),
                clevis_v + lv * (0.095 * sign * spread),
                clevis_y,
            );
            let tip = frame.point_at(
                foot.0 + lu * (0.06 * sign * spread),
                foot.1 + lv * (0.06 * sign * spread),
                foot.2 + 0.12,
            );
            TelescopingPiston::around(
                StrutRod::barrel(anchor, tip, 0.56, 0.040, barrel_color),
                (anchor, tip),
                (0.024, 0.56),
                steel_color,
            )
            .emit_prism(frame, target);
        }
    }
}

/// Focused 1-method contract for composable hydraulic strut prism decorators.
pub(super) trait StrutPrism {
    fn emit_prism(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget);
}

/// Pure-OOP `MeshTarget` decorator marking emitted quads as bare unpainted steel (`1` field).
struct BareSteelTarget<'a> {
    origin: &'a mut dyn MeshTarget,
}

impl<'a> BareSteelTarget<'a> {
    const fn new(origin: &'a mut dyn MeshTarget) -> Self {
        Self { origin }
    }
}

impl MeshTarget for BareSteelTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        self.origin.push_quad(quad.as_uncoated());
    }
}

/// `StrutPrism` decorator telescoping a thinner bare-steel lower piston out of an upper `barrel` (`4` fields).
pub(super) struct TelescopingPiston<B> {
    barrel: B,
    span: (Vec3, Vec3),
    clearance: (f32, f32),
    steel_color: Vec3,
}

impl<B> TelescopingPiston<B> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn around(barrel: B, span: (Vec3, Vec3), clearance: (f32, f32), steel_color: Vec3) -> Self {
        Self { barrel, span, clearance, steel_color }
    }
}

impl<B: StrutPrism> StrutPrism for TelescopingPiston<B> {
    fn emit_prism(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.barrel.emit_prism(frame, target);
        let (anchor, tip) = self.span;
        let (piston_radius, barrel_len) = self.clearance;
        if (tip - anchor).length() > barrel_len + 0.01 {
            let mut bare_steel = BareSteelTarget::new(target);
            StrutRod::new(anchor, tip, piston_radius, self.steel_color).emit_prism(frame, &mut bare_steel);
        }
    }
}

/// Origin `StrutPrism` emitting a single four-sided strut rod (`4` fields).
pub(super) struct StrutRod {
    a: Vec3,
    b: Vec3,
    radius: f32,
    color: Vec3,
}

impl StrutRod {
    pub(super) const fn new(a: Vec3, b: Vec3, radius: f32, color: Vec3) -> Self {
        Self { a, b, radius, color }
    }

    /// Secondary constructor clamping an upper cylinder barrel to `barrel_len` along `anchor -> tip`.
    pub(super) fn barrel(anchor: Vec3, tip: Vec3, barrel_len: f32, radius: f32, color: Vec3) -> Self {
        let span = tip - anchor;
        let len = span.length();
        let end = if len < 1e-4 { anchor } else { anchor + (span / len) * barrel_len.min(len) };
        Self::new(anchor, end, radius, color)
    }
}

impl StrutPrism for StrutRod {
    fn emit_prism(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        if (self.b - self.a).length_squared() < 1e-8 {
            return;
        }
        let axis = (self.b - self.a).normalize_or_zero();
        let ref_up = if axis.dot(frame.tangent()).abs() < 0.85 { frame.tangent() } else { frame.bitangent() };
        let side_a = axis.cross(ref_up).normalize_or_zero() * self.radius;
        let side_b = axis.cross(side_a).normalize_or_zero() * self.radius;
        let ring = [side_a + side_b, -side_a + side_b, -side_a - side_b, side_a - side_b];
        for i in 0..4 {
            let j = (i + 1) % 4;
            let (p0, p1, p2, p3) = (self.a + ring[i], self.a + ring[j], self.b + ring[j], self.b + ring[i]);
            let norm = (p1 - p0).cross(p3 - p0).normalize_or_zero();
            target.push_quad(Quad::new(p0, p1, p2, p3, norm, self.color));
        }
    }
}
