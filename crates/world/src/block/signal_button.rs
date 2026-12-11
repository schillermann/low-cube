use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::mold::MoldArchetype;
use super::timber_grain::BlockMedium;
use super::wedge::WedgeHeading;

const HOUSING_DARK: Vec3 = Vec3::new(0.14, 0.16, 0.20);
const PLATE_TITANIUM: Vec3 = Vec3::new(0.46, 0.51, 0.58);
const SHROUD_BRASS: Vec3 = Vec3::new(0.86, 0.68, 0.24);
const CAP_STANDBY: Vec3 = Vec3::new(0.76, 0.34, 0.14);
const CAP_ACTIVE: Vec3 = Vec3::new(0.16, 0.94, 0.72);
const LED_STANDBY: Vec3 = Vec3::new(0.95, 0.56, 0.14);
const LED_ACTIVE: Vec3 = Vec3::new(0.24, 1.00, 0.82);

/// Surface mount orientation for a block-attached `SignalButton`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonMount {
    Wall,
    Floor,
    Ceiling,
}

impl ButtonMount {
    pub const fn from_archetype(archetype: MoldArchetype) -> Self {
        match (archetype.code() / 2) % 3 {
            1 => Self::Floor,
            2 => Self::Ceiling,
            _ => Self::Wall,
        }
    }
}

/// Tactile Space-Age block-mounted wireless signal button with LED status indicator (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct SignalButtonMesh {
    heading: WedgeHeading,
    mount: ButtonMount,
    active: bool,
}

impl SignalButtonMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading, mount: ButtonMount, active: bool) -> Self {
        Self { heading, mount, active }
    }

    /// Secondary constructor decoding mount orientation and active toggle state from `MoldArchetype`.
    pub const fn from_archetype(heading: WedgeHeading, archetype: MoldArchetype) -> Self {
        Self::new(
            heading,
            ButtonMount::from_archetype(archetype),
            archetype.code() % 2 == 1,
        )
    }

    pub fn emit(&self, cell: GridCell, floor_elevation: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        match self.mount {
            ButtonMount::Wall => self.emit_wall(cell, floor_elevation, frame, target),
            ButtonMount::Floor => self.emit_horizontal(cell, floor_elevation, false, frame, target),
            ButtonMount::Ceiling => self.emit_horizontal(cell, floor_elevation + GridCell::SPAN, true, frame, target),
        }
    }

    fn emit_horizontal(
        &self,
        cell: GridCell,
        plane_z: f32,
        inverted: bool,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let (cu, cv) = cell.center();
        let dir = if inverted { -1.0 } else { 1.0 };
        let (p0, p1) = ordered_span(plane_z, plane_z + dir * 0.036);
        let (h0, h1) = ordered_span(plane_z + dir * 0.036, plane_z + dir * 0.088);
        let cap_reach = if self.active { 0.112 } else { 0.146 };
        let (c0, c1) = ordered_span(plane_z + dir * 0.088, plane_z + dir * cap_reach);
        let (cap_col, led_col, glow) = self.status_palette();
        BlockMedium::emit_box(
            cu - 0.19, cu + 0.19, cv - 0.19, cv + 0.19, p0, p1,
            frame, PLATE_TITANIUM, PLATE_TITANIUM, true, target,
        );
        BlockMedium::emit_box(
            cu - 0.145, cu + 0.145, cv - 0.145, cv + 0.145, h0, h1,
            frame, HOUSING_DARK, SHROUD_BRASS, true, target,
        );
        BlockMedium::emit_box(
            cu - 0.085, cu + 0.085, cv - 0.085, cv + 0.085, c0, c1,
            frame, cap_col, cap_col, true, target,
        );
        let face_z = if inverted { c0 - 0.004 } else { c1 + 0.004 };
        let normal = if inverted { -frame.normal() } else { frame.normal() };
        emit_glow_badge(frame, cu, cv, face_z, 0.068, normal, led_col, glow, target);
    }

    fn emit_wall(
        &self,
        cell: GridCell,
        floor_elevation: f32,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        let (cu, cv) = cell.center();
        let cz = floor_elevation + GridCell::SPAN * 0.5;
        let cap_depth = if self.active { 0.098 } else { 0.132 };
        let (cap_col, led_col, glow) = self.status_palette();
        match self.heading {
            WedgeHeading::East => {
                BlockMedium::emit_box(u1 - 0.036, u1, cv - 0.18, cv + 0.18, cz - 0.18, cz + 0.18, frame, PLATE_TITANIUM, PLATE_TITANIUM, true, target);
                BlockMedium::emit_box(u1 - 0.078, u1 - 0.036, cv - 0.135, cv + 0.135, cz - 0.135, cz + 0.135, frame, HOUSING_DARK, SHROUD_BRASS, true, target);
                BlockMedium::emit_box(u1 - cap_depth, u1 - 0.078, cv - 0.075, cv + 0.075, cz - 0.075, cz + 0.075, frame, cap_col, cap_col, true, target);
                emit_wall_led_u(frame, u1 - cap_depth - 0.004, cv, cz, -frame.tangent(), led_col, glow, target);
            }
            WedgeHeading::West => {
                BlockMedium::emit_box(u0, u0 + 0.036, cv - 0.18, cv + 0.18, cz - 0.18, cz + 0.18, frame, PLATE_TITANIUM, PLATE_TITANIUM, true, target);
                BlockMedium::emit_box(u0 + 0.036, u0 + 0.078, cv - 0.135, cv + 0.135, cz - 0.135, cz + 0.135, frame, HOUSING_DARK, SHROUD_BRASS, true, target);
                BlockMedium::emit_box(u0 + 0.078, u0 + cap_depth, cv - 0.075, cv + 0.075, cz - 0.075, cz + 0.075, frame, cap_col, cap_col, true, target);
                emit_wall_led_u(frame, u0 + cap_depth + 0.004, cv, cz, frame.tangent(), led_col, glow, target);
            }
            WedgeHeading::North => {
                BlockMedium::emit_box(cu - 0.18, cu + 0.18, v1 - 0.036, v1, cz - 0.18, cz + 0.18, frame, PLATE_TITANIUM, PLATE_TITANIUM, true, target);
                BlockMedium::emit_box(cu - 0.135, cu + 0.135, v1 - 0.078, v1 - 0.036, cz - 0.135, cz + 0.135, frame, HOUSING_DARK, SHROUD_BRASS, true, target);
                BlockMedium::emit_box(cu - 0.075, cu + 0.075, v1 - cap_depth, v1 - 0.078, cz - 0.075, cz + 0.075, frame, cap_col, cap_col, true, target);
                emit_wall_led_v(frame, cu, v1 - cap_depth - 0.004, cz, -frame.bitangent(), led_col, glow, target);
            }
            WedgeHeading::South => {
                BlockMedium::emit_box(cu - 0.18, cu + 0.18, v0, v0 + 0.036, cz - 0.18, cz + 0.18, frame, PLATE_TITANIUM, PLATE_TITANIUM, true, target);
                BlockMedium::emit_box(cu - 0.135, cu + 0.135, v0 + 0.036, v0 + 0.078, cz - 0.135, cz + 0.135, frame, HOUSING_DARK, SHROUD_BRASS, true, target);
                BlockMedium::emit_box(cu - 0.075, cu + 0.075, v0 + 0.078, v0 + cap_depth, cz - 0.075, cz + 0.075, frame, cap_col, cap_col, true, target);
                emit_wall_led_v(frame, cu, v0 + cap_depth + 0.004, cz, frame.bitangent(), led_col, glow, target);
            }
        }
    }

    const fn status_palette(&self) -> (Vec3, Vec3, f32) {
        if self.active {
            (CAP_ACTIVE, LED_ACTIVE, 0.96)
        } else {
            (CAP_STANDBY, LED_STANDBY, 0.42)
        }
    }
}

const fn ordered_span(a: f32, b: f32) -> (f32, f32) {
    if a <= b { (a, b) } else { (b, a) }
}

#[allow(clippy::too_many_arguments)]
fn emit_glow_badge(
    frame: &SurfaceFrame,
    cu: f32,
    cv: f32,
    z: f32,
    half: f32,
    normal: Vec3,
    color: Vec3,
    glow: f32,
    target: &mut dyn MeshTarget,
) {
    let p0 = frame.point_at(cu - half, cv - half, z);
    let p1 = frame.point_at(cu + half, cv - half, z);
    let p2 = frame.point_at(cu + half, cv + half, z);
    let p3 = frame.point_at(cu - half, cv + half, z);
    if (p1 - p0).cross(p3 - p0).dot(normal) >= 0.0 {
        target.push_quad(Quad::glowing(p0, p1, p2, p3, normal, color, glow));
    } else {
        target.push_quad(Quad::glowing(p0, p3, p2, p1, normal, color, glow));
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_wall_led_u(
    frame: &SurfaceFrame,
    u: f32,
    cv: f32,
    cz: f32,
    normal: Vec3,
    color: Vec3,
    glow: f32,
    target: &mut dyn MeshTarget,
) {
    let half = 0.058;
    let p0 = frame.point_at(u, cv - half, cz - half);
    let p1 = frame.point_at(u, cv + half, cz - half);
    let p2 = frame.point_at(u, cv + half, cz + half);
    let p3 = frame.point_at(u, cv - half, cz + half);
    if (p1 - p0).cross(p3 - p0).dot(normal) >= 0.0 {
        target.push_quad(Quad::glowing(p0, p1, p2, p3, normal, color, glow));
    } else {
        target.push_quad(Quad::glowing(p0, p3, p2, p1, normal, color, glow));
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_wall_led_v(
    frame: &SurfaceFrame,
    cu: f32,
    v: f32,
    cz: f32,
    normal: Vec3,
    color: Vec3,
    glow: f32,
    target: &mut dyn MeshTarget,
) {
    let half = 0.058;
    let p0 = frame.point_at(cu - half, v, cz - half);
    let p1 = frame.point_at(cu + half, v, cz - half);
    let p2 = frame.point_at(cu + half, v, cz + half);
    let p3 = frame.point_at(cu - half, v, cz + half);
    if (p1 - p0).cross(p3 - p0).dot(normal) >= 0.0 {
        target.push_quad(Quad::glowing(p0, p1, p2, p3, normal, color, glow));
    } else {
        target.push_quad(Quad::glowing(p0, p3, p2, p1, normal, color, glow));
    }
}
