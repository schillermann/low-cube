use std::f32::consts::TAU;
use glam::Vec3;
use crate::{MeshTarget, Quad};
use super::{RadioChannel, RadioPulse, SignalNode};

const WIRE_THICKNESS: f32 = 0.011;
const BADGE_RADIUS: f32 = 0.052;
const HOLO_GLOW: f32 = -1.92;

/// Focused polymorphic contract projecting Variant-4 wireless telemetry onto a 3D `MeshTarget`.
pub trait SignalProjection {
    fn project(&self, target: &mut dyn MeshTarget);
}

/// Compact glowing channel-colored glyph badge mounted directly on a linked block face (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct ChannelBadge {
    node: SignalNode,
    channel: RadioChannel,
    active: bool,
}

impl ChannelBadge {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(node: SignalNode, channel: RadioChannel, active: bool) -> Self {
        Self { node, channel, active }
    }
}

impl SignalProjection for ChannelBadge {
    fn project(&self, target: &mut dyn MeshTarget) {
        let normal = unit_normal(self.node.normal());
        let (ax, ay) = ortho_basis(normal);
        let base = self.node.center() + normal * (self.node.half_extent() + 0.022);
        let color = if self.active { self.channel.color() } else { self.channel.color() * 0.58 };
        emit_ring(base, ax, ay, normal, BADGE_RADIUS, 0.012, self.channel.glyph_sides(), color, HOLO_GLOW, target);
    }
}

/// Through-walls glowing 3D Holo-Wireframe box + floating channel glyph for `OverlayHud` (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct XrayBeacon {
    node: SignalNode,
    channel: RadioChannel,
    active: bool,
}

impl XrayBeacon {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(node: SignalNode, channel: RadioChannel, active: bool) -> Self {
        Self { node, channel, active }
    }
}

impl SignalProjection for XrayBeacon {
    fn project(&self, target: &mut dyn MeshTarget) {
        let color = if self.active { self.channel.color() } else { self.channel.color() * 0.72 };
        let half = self.node.half_extent() + 0.024;
        emit_wire_box(self.node.center(), half, color, target);
        let up = unit_normal(self.node.normal());
        let (ax, ay) = ortho_basis(up);
        let glyph_center = self.node.center() + up * (half + 0.14);
        emit_ring(glyph_center, ax, ay, up, 0.11, 0.018, self.channel.glyph_sides(), color, 0.96, target);
    }
}

/// Animated expanding wireless radio ping wave traveling from button to linked target (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct RadioWave {
    pulse: RadioPulse,
}

impl RadioWave {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(pulse: RadioPulse) -> Self {
        Self { pulse }
    }
}

impl SignalProjection for RadioWave {
    fn project(&self, target: &mut dyn MeshTarget) {
        let t = self.pulse.progress().clamp(0.0, 1.0);
        let color = self.pulse.channel().color();
        let delta = self.pulse.destination() - self.pulse.origin();
        let dist = delta.length();
        let axis = if dist > 1e-4 { delta / dist } else { Vec3::Y };
        let (ax, ay) = ortho_basis(axis);
        let fade = (1.0 - t).powf(0.65);

        let wave_radius = 0.08 + t * 0.62;
        emit_ring(
            self.pulse.origin() + axis * (0.04 + t * 0.12),
            ax, ay, axis, wave_radius, 0.016 * fade.max(0.25), 12,
            color * (0.55 + 0.45 * fade), HOLO_GLOW, target,
        );
        if dist > 0.15 {
            let travel_t = (t * 1.35).min(1.0);
            let travel_pos = self.pulse.origin().lerp(self.pulse.destination(), travel_t);
            let ping_radius = 0.09 + 0.07 * (travel_t * std::f32::consts::PI).sin();
            emit_ring(
                travel_pos, ax, ay, axis, ping_radius, 0.018,
                self.pulse.channel().glyph_sides().max(4), color, HOLO_GLOW, target,
            );
        }
        if t > 0.62 {
            let arrival = ((t - 0.62) / 0.38).clamp(0.0, 1.0);
            emit_ring(
                self.pulse.destination(), ax, ay, axis, 0.16 + arrival * 0.34,
                0.022 * (1.0 - arrival * 0.7), 8, color, HOLO_GLOW, target,
            );
        }
    }
}

fn emit_wire_box(center: Vec3, h: f32, color: Vec3, target: &mut dyn MeshTarget) {
    let corners = [
        center + Vec3::new(-h, -h, -h),
        center + Vec3::new(h, -h, -h),
        center + Vec3::new(h, -h, h),
        center + Vec3::new(-h, -h, h),
        center + Vec3::new(-h, h, -h),
        center + Vec3::new(h, h, -h),
        center + Vec3::new(h, h, h),
        center + Vec3::new(-h, h, h),
    ];
    const EDGES: [(usize, usize); 12] = [
        (0, 1), (1, 2), (2, 3), (3, 0),
        (4, 5), (5, 6), (6, 7), (7, 4),
        (0, 4), (1, 5), (2, 6), (3, 7),
    ];
    for (i0, i1) in EDGES {
        emit_edge_ribbon(corners[i0], corners[i1], WIRE_THICKNESS, color, target);
    }
}

fn emit_edge_ribbon(a: Vec3, b: Vec3, thickness: f32, color: Vec3, target: &mut dyn MeshTarget) {
    let dir = (b - a).normalize_or_zero();
    if dir.length_squared() < 1e-6 {
        return;
    }
    let (u, v) = ortho_basis(dir);
    let r = thickness;
    target.push_quad(Quad::glowing(a - u * r, b - u * r, b + u * r, a + u * r, v, color, 0.96));
    target.push_quad(Quad::glowing(a - v * r, b - v * r, b + v * r, a + v * r, u, color, 0.96));
}

#[allow(clippy::too_many_arguments)]
fn emit_ring(
    center: Vec3, ax: Vec3, ay: Vec3, normal: Vec3,
    radius: f32, width: f32, sides: usize, color: Vec3, glow: f32, target: &mut dyn MeshTarget,
) {
    let inner = (radius - width).max(0.005);
    let outer = radius + width;
    for i in 0..sides {
        let a0 = (i as f32 / sides as f32) * TAU;
        let a1 = ((i + 1) as f32 / sides as f32) * TAU;
        let d0 = ax * a0.cos() + ay * a0.sin();
        let d1 = ax * a1.cos() + ay * a1.sin();
        let (p0, p1, p2, p3) = (center + d0 * inner, center + d0 * outer, center + d1 * outer, center + d1 * inner);
        target.push_quad(Quad::glowing(p0, p1, p2, p3, normal, color, glow));
        target.push_quad(Quad::glowing(p0, p3, p2, p1, -normal, color, glow));
    }
}

fn unit_normal(n: Vec3) -> Vec3 {
    if n.length_squared() > 1e-4 { n.normalize() } else { Vec3::Y }
}

fn ortho_basis(axis: Vec3) -> (Vec3, Vec3) {
    let ref_v = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let u = axis.cross(ref_v).normalize_or_zero();
    let v = axis.cross(u).normalize_or_zero();
    (u, v)
}
