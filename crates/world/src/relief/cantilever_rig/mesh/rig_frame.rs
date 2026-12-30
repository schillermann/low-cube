use glam::Vec3;
use crate::{MeshTarget, Quad};
use crate::block::{BlockMedium, GridCell};
use crate::frame::SurfaceFrame;

/// Focused 1-method contract for composable 3D structural parts of a crane assembly.
pub(super) trait RigPart {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget);
}

pub(super) const PLINTH_STEEL: Vec3 = Vec3::new(0.20, 0.23, 0.28);
pub(super) const TRUSS_DARK: Vec3 = Vec3::new(0.26, 0.30, 0.36);
pub(super) const TRUSS_ALLOY: Vec3 = Vec3::new(0.50, 0.56, 0.64);
pub(super) const TRUSS_BRIGHT: Vec3 = Vec3::new(0.70, 0.76, 0.84);
pub(super) const HAZARD_AMBER: Vec3 = Vec3::new(0.94, 0.58, 0.12);
pub(super) const HAZARD_SHADE: Vec3 = Vec3::new(0.74, 0.42, 0.08);
pub(super) const CYAN_GLOW: Vec3 = Vec3::new(0.22, 0.90, 1.00);
pub(super) const AMBER_GLOW: Vec3 = Vec3::new(0.98, 0.70, 0.16);
pub(super) const EMERALD_GRIP: Vec3 = Vec3::new(0.16, 0.72, 0.44);
pub(super) const EMERALD_GLOW: Vec3 = Vec3::new(0.24, 0.96, 0.62);

/// Local right-handed coordinate frame anchored on a crane mast (`4` fields).
pub(super) struct RigFrame<'a> {
    mast_uv: (f32, f32),
    dir_uv: (f32, f32),
    perp_uv: (f32, f32),
    surface: &'a SurfaceFrame,
}

impl<'a> RigFrame<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        mast_uv: (f32, f32),
        dir_uv: (f32, f32),
        perp_uv: (f32, f32),
        surface: &'a SurfaceFrame,
    ) -> Self {
        Self { mast_uv, dir_uv, perp_uv, surface }
    }

    pub(super) fn anchored(cell: GridCell, turn: u8, surface: &'a SurfaceFrame) -> Self {
        let (cx, cy) = cell.center();
        let (dir_u, dir_v) = match turn & 3 {
            0 => (1.0_f32, 0.0_f32),
            1 => (0.0_f32, 1.0_f32),
            2 => (-1.0_f32, 0.0_f32),
            _ => (0.0_f32, -1.0_f32),
        };
        let (perp_u, perp_v) = (-dir_v, dir_u);
        Self::new((cx, cy), (dir_u, dir_v), (perp_u, perp_v), surface)
    }

    pub(super) fn anchored_at_angle(cell: GridCell, angle_rad: f32, surface: &'a SurfaceFrame) -> Self {
        let (cx, cy) = cell.center();
        let (sin_a, cos_a) = angle_rad.sin_cos();
        Self::new((cx, cy), (cos_a, sin_a), (-sin_a, cos_a), surface)
    }

    pub(super) fn emit_cell_pad(
        &self,
        cell: GridCell,
        elev: (f32, f32),
        tone: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        BlockMedium::emit_box(u0, u1, v0, v1, elev.0, elev.1, self.surface, tone, tone, true, target);
    }

    pub(super) fn point(&self, fwd: f32, lat: f32, elev: f32) -> Vec3 {
        let u = self.mast_uv.0 + self.dir_uv.0 * fwd + self.perp_uv.0 * lat;
        let v = self.mast_uv.1 + self.dir_uv.1 * fwd + self.perp_uv.1 * lat;
        self.surface.point_at(u, v, elev)
    }

    pub(super) fn axes(&self) -> (Vec3, Vec3, Vec3) {
        let fwd = (self.surface.tangent() * self.dir_uv.0 + self.surface.bitangent() * self.dir_uv.1)
            .normalize_or_zero();
        let lat = (self.surface.tangent() * self.perp_uv.0 + self.surface.bitangent() * self.perp_uv.1)
            .normalize_or_zero();
        (fwd, lat, self.surface.normal())
    }

    pub(super) fn to_local_ray(&self, eye: Vec3, dir: Vec3) -> ((f32, f32, f32), (f32, f32, f32)) {
        let (u, v) = self.surface.decompose(eye);
        let (du, dv) = (u - self.mast_uv.0, v - self.mast_uv.1);
        let origin = (
            du * self.dir_uv.0 + dv * self.dir_uv.1,
            du * self.perp_uv.0 + dv * self.perp_uv.1,
            self.surface.elevation_of(eye),
        );
        let (f_dir, l_dir, up) = self.axes();
        (origin, (dir.dot(f_dir), dir.dot(l_dir), dir.dot(up)))
    }

    pub(super) fn emit_prism(
        &self,
        fwd: (f32, f32),
        lat: (f32, f32),
        elev: (f32, f32),
        top_col: Vec3,
        wall_col: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let (f_dir, l_dir, up) = self.axes();
        let [b0, b1, b2, b3] = [
            self.point(fwd.0, lat.0, elev.0),
            self.point(fwd.1, lat.0, elev.0),
            self.point(fwd.1, lat.1, elev.0),
            self.point(fwd.0, lat.1, elev.0),
        ];
        let [t0, t1, t2, t3] = [
            self.point(fwd.0, lat.0, elev.1),
            self.point(fwd.1, lat.0, elev.1),
            self.point(fwd.1, lat.1, elev.1),
            self.point(fwd.0, lat.1, elev.1),
        ];
        target.push_quad(Quad::new(t0, t1, t2, t3, up, top_col));
        target.push_quad(Quad::new(b0, b3, b2, b1, -up, wall_col));
        target.push_quad(Quad::new(b0, b1, t1, t0, -l_dir, wall_col));
        target.push_quad(Quad::new(t3, t2, b2, b3, l_dir, wall_col));
        target.push_quad(Quad::new(b3, b0, t0, t3, -f_dir, wall_col));
        target.push_quad(Quad::new(b1, b2, t2, t1, f_dir, wall_col));
    }

    pub(super) fn emit_octagonal_drum(
        &self,
        radius: f32,
        elev: (f32, f32),
        top_col: Vec3,
        wall_col: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let (f_dir, l_dir, up) = self.axes();
        let mut bot = [Vec3::ZERO; 8];
        let mut top = [Vec3::ZERO; 8];
        let mut dir = [(0.0_f32, 0.0_f32); 8];
        for i in 0..8 {
            let angle = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_4;
            let (s, c) = angle.sin_cos();
            dir[i] = (c, s);
            bot[i] = self.point(c * radius, s * radius, elev.0);
            top[i] = self.point(c * radius, s * radius, elev.1);
        }
        for i in 0..8 {
            let next = (i + 1) & 7;
            let (nf, nl) = (dir[i].0 + dir[next].0, dir[i].1 + dir[next].1);
            let normal = (f_dir * nf + l_dir * nl).normalize_or_zero();
            target.push_quad(Quad::new(bot[i], bot[next], top[next], top[i], normal, wall_col));
        }
        for [a, b, c, d] in [[0, 1, 2, 3], [0, 3, 4, 7], [4, 5, 6, 7]] {
            target.push_quad(Quad::new(top[a], top[b], top[c], top[d], up, top_col));
            target.push_quad(Quad::new(bot[d], bot[c], bot[b], bot[a], -up, wall_col));
        }
    }

    pub(super) fn emit_glow_cube(
        &self,
        fwd: (f32, f32),
        lat: (f32, f32),
        elev: (f32, f32),
        tone: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let (f_dir, l_dir, up) = self.axes();
        let [b0, b1, b2, b3] = [
            self.point(fwd.0, lat.0, elev.0),
            self.point(fwd.1, lat.0, elev.0),
            self.point(fwd.1, lat.1, elev.0),
            self.point(fwd.0, lat.1, elev.0),
        ];
        let [t0, t1, t2, t3] = [
            self.point(fwd.0, lat.0, elev.1),
            self.point(fwd.1, lat.0, elev.1),
            self.point(fwd.1, lat.1, elev.1),
            self.point(fwd.0, lat.1, elev.1),
        ];
        target.push_quad(Quad::glowing(t0, t1, t2, t3, up, tone, glow));
        target.push_quad(Quad::glowing(b0, b1, t1, t0, -l_dir, tone, glow));
        target.push_quad(Quad::glowing(t3, t2, b2, b3, l_dir, tone, glow));
        target.push_quad(Quad::glowing(b3, b0, t0, t3, -f_dir, tone, glow));
        target.push_quad(Quad::glowing(b1, b2, t2, t1, f_dir, tone, glow));
    }

    pub(super) fn emit_strut(
        &self,
        start: (f32, f32, f32),
        end: (f32, f32, f32),
        half_w: f32,
        tones: (Vec3, Vec3),
        target: &mut dyn MeshTarget,
    ) {
        let (f_dir, _, up) = self.axes();
        let p0 = self.point(start.0, start.1, start.2);
        let p1 = self.point(end.0, end.1, end.2);
        let axis = (p1 - p0).normalize_or_zero();
        if axis.length_squared() < 1e-6 {
            return;
        }
        let ref_axis = if axis.dot(up).abs() < 0.9 { up } else { f_dir };
        let side = axis.cross(ref_axis).normalize_or_zero();
        let ortho = side.cross(axis).normalize_or_zero();
        let (w, h) = (side * half_w, ortho * half_w);
        let [b0, b1, b2, b3] = [p0 - w - h, p0 + w - h, p0 + w + h, p0 - w + h];
        let [t0, t1, t2, t3] = [p1 - w - h, p1 + w - h, p1 + w + h, p1 - w + h];
        target.push_quad(Quad::new(b3, b2, t2, t3, ortho, tones.0));
        target.push_quad(Quad::new(b0, t0, t1, b1, -ortho, tones.1));
        target.push_quad(Quad::new(b1, t1, t2, b2, side, tones.1));
        target.push_quad(Quad::new(b3, t3, t0, b0, -side, tones.1));
    }
}
