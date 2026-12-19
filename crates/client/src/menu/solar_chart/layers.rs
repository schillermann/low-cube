use std::f64::consts::TAU;
use glam::{DVec3, Vec3};
use world::{
    AsteroidBelt, BodyId, BodySnapshot, CelestialAtlas, MeshTarget, OrbitElements, OrbitalLocus,
    SolarCatalog,
};
use crate::drive::{ARC_NODES, CourseMode, NavigationCourse, TransferArc};
use crate::menu::glyph::PixelStamp;
use crate::menu::widget::{ScreenBounds, ScreenPoint};
use super::beacon::{ChartLayer, ChartPen};
use super::viewport::{ChartSelection, ChartViewport};

/// Origin `ChartLayer` painting the holographic bezel, canvas well, title, controls hint, and buttons (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ChartFrameLayer {
    mode: CourseMode,
    cursor: ScreenPoint,
}

impl ChartFrameLayer {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(mode: CourseMode, cursor: ScreenPoint) -> Self {
        Self { mode, cursor }
    }
}

impl ChartLayer for ChartFrameLayer {
    fn paint(&self, pen: ChartPen, target: &mut dyn MeshTarget) {
        let ux = pen.inv_aspect();
        let (bg, rim, btn, gold) = (
            Vec3::new(0.03, 0.06, 0.11),
            Vec3::new(0.26, 0.72, 0.92),
            Vec3::new(0.11, 0.18, 0.28),
            Vec3::new(0.98, 0.84, 0.32),
        );
        ScreenBounds::new(-0.95, -0.94, 0.95, 0.94).emit_framed(bg, rim, 0.006, target);
        ChartViewport::canvas_bounds().emit_framed(Vec3::new(0.015, 0.03, 0.06), Vec3::new(0.16, 0.36, 0.52), 0.003, target);
        PixelStamp::new(0.0132 * ux, 0.0124, gold).emit_centered("3D SOLAR SYSTEM HOLOGRAM CHART", 0.0, 0.85, target);
        let hint = "DRAG: 3D ORBIT  |  WASD: PAN  |  Q/E: TURN  |  SCROLL: ZOOM  |  CLICK BODY: PLOT";
        PixelStamp::new(0.0038 * ux, 0.0056, Vec3::new(0.64, 0.82, 0.94)).emit_centered(hint, 0.0, 0.78, target);
        ChartViewport::mode_button().emit_button(self.mode.label(), self.cursor, btn, self.mode == CourseMode::Brachistochrone, target);
        ChartViewport::zoom_in_button().emit_button("ZOOM +", self.cursor, btn, false, target);
        ChartViewport::zoom_out_button().emit_button("ZOOM -", self.cursor, btn, false, target);
        ChartViewport::ship_button().emit_button("CENTER SHIP", self.cursor, btn, false, target);
        ChartViewport::close_button().emit_button("CLOSE [M]", self.cursor, btn, false, target);
    }
}

/// `ChartLayer` decorator projecting a 3D concentric polar reference grid on the ecliptic plane (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct EclipticGridLayer<L> {
    origin: L,
    ecliptic_y: f64,
}

impl<L> EclipticGridLayer<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: L, ecliptic_y: f64) -> Self {
        Self { origin, ecliptic_y }
    }
}

impl<L: ChartLayer> ChartLayer for EclipticGridLayer<L> {
    fn paint(&self, pen: ChartPen, target: &mut dyn MeshTarget) {
        self.origin.paint(pen, target);
        pen.transfer_frame(|focus, span| {
            let center = DVec3::new(focus.x, self.ecliptic_y, focus.z);
            let max_span = span.max(16.0);
            let ring_col = Vec3::new(0.11, 0.28, 0.42);
            let axis_col = Vec3::new(0.14, 0.34, 0.50);
            for frac in [0.35_f64, 0.70, 1.05] {
                let r = max_span * frac;
                for step in 0..36usize {
                    let a0 = (step as f64) * TAU / 36.0;
                    let a1 = ((step + 1) as f64) * TAU / 36.0;
                    let p0 = center + DVec3::new(a0.cos() * r, 0.0, a0.sin() * r);
                    let p1 = center + DVec3::new(a1.cos() * r, 0.0, a1.sin() * r);
                    pen.line_3d(p0, p1, 0.0011, ring_col, -0.58, target);
                }
            }
            let max_r = max_span * 1.05;
            for spoke in 0..4usize {
                let ang = (spoke as f64) * TAU / 8.0;
                let dir = DVec3::new(ang.cos() * max_r, 0.0, ang.sin() * max_r);
                pen.line_3d(center - dir, center + dir, 0.0011, axis_col, -0.56, target);
            }
        });
    }
}

/// `ChartLayer` decorator projecting planetary orbits, asteroid belt, and true 3D body cubes (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct CelestialBodiesLayer<L> {
    origin: L,
    atlas: CelestialAtlas,
    selection: ChartSelection,
    ecliptic_y: f64,
}

impl<L> CelestialBodiesLayer<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        origin: L,
        atlas: CelestialAtlas,
        selection: ChartSelection,
        ecliptic_y: f64,
    ) -> Self {
        Self { origin, atlas, selection, ecliptic_y }
    }

    fn emit_orbit(&self, pen: ChartPen, orbit: &dyn OrbitalLocus, focus: DVec3, semi_major: f64, col: Vec3, target: &mut dyn MeshTarget) {
        let min_span = pen.transfer_frame(|_, s| s * 0.025);
        if semi_major <= 1.0 || semi_major < min_span {
            return;
        }
        orbit.trace_ellipse(focus, semi_major, 48, &mut |pt_a, pt_b| {
            pen.line_3d(pt_a, pt_b, 0.0014, col, -0.35, target);
        });
    }

    fn cube_radius(&self, pen: ChartPen, s: &BodySnapshot, earth_half: f32) -> f32 {
        let span = pen.transfer_frame(|_, hs| hs.max(1.0));
        let metric_r = ((s.half_size() / span) as f32) * 0.72;
        let ref_earth = f64::from(earth_half.max(4.0));
        let schematic = if s.id() == BodyId::SOL {
            let sun_rel = (s.half_size() / (ref_earth * 109.2)).max(0.01) as f32;
            (0.024 * sun_rel.sqrt()).clamp(0.006, 0.060)
        } else {
            let body_rel = (s.half_size() / ref_earth).max(0.01) as f32;
            (0.011 * body_rel.powf(0.32)).clamp(0.004, 0.048)
        };
        metric_r.max(schematic).min(0.45)
    }

    fn emit_belt(&self, pen: ChartPen, sun: DVec3, au: f64, target: &mut dyn MeshTarget) {
        let (r_in, r_out) = AsteroidBelt::inner_outer_au();
        if r_out * au < pen.transfer_frame(|_, s| s * 0.04) {
            return;
        }
        let ux = pen.inv_aspect();
        let col = Vec3::new(0.52, 0.48, 0.44);
        for idx in 0..72usize {
            let h = (idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let frac = (((h >> 12) & 0xFF) as f64) / 255.0;
            let r = (r_in + (r_out - r_in) * frac) * au;
            let ang = (idx as f64) * TAU / 72.0 + frac * 0.08;
            let (sx, sy) = pen.project(sun + DVec3::new(r * ang.cos(), 0.0, r * ang.sin()));
            if pen.inside_canvas(sx, sy) {
                ScreenBounds::new(sx - 0.003 * ux, sy - 0.003, sx + 0.003 * ux, sy + 0.003).emit_fill(col, target);
            }
        }
    }
}

impl<L: ChartLayer> ChartLayer for CelestialBodiesLayer<L> {
    fn paint(&self, pen: ChartPen, target: &mut dyn MeshTarget) {
        self.origin.paint(pen, target);
        let ux = pen.inv_aspect();
        let half_span = pen.transfer_frame(|_, s| s);
        if let Some(eph) = self.atlas.ephemeris() {
            let snaps = eph.snapshot_all(0.0);
            let props = eph.proportions();
            let au = props.astronomical_unit();
            let sun_c = snaps[0].center();
            self.emit_belt(pen, sun_c, au, target);
            let entries = SolarCatalog::new().entries();
            for (idx, s) in snaps.iter().enumerate().skip(1) {
                let parent_c = snaps.iter().find(|p| p.id() == s.parent_id()).map_or(sun_c, |p| p.center());
                let ring_col = if s.parent_id() == BodyId::SOL { Vec3::new(0.18, 0.44, 0.62) } else { Vec3::new(0.24, 0.36, 0.52) };
                let orbit = entries[idx].orbit();
                self.emit_orbit(pen, &orbit, parent_c, s.orbit_radius(), ring_col, target);
            }
            for s in &snaps {
                if s.parent_id() != BodyId::SOL && s.id() != BodyId::SOL && s.orbit_radius() < half_span * 0.035 {
                    continue;
                }
                let (bx, by) = pen.project(s.center());
                if !pen.inside_canvas(bx, by) {
                    continue;
                }
                let (col, _) = s.palette();
                let rad = self.cube_radius(pen, s, props.earth_half());
                pen.altitude_stem(s.center(), self.ecliptic_y, col, target);
                pen.cube_3d(s.center(), rad, col, s.nature().ringed_giant(), target);
                if self.selection == ChartSelection::Locked(s.id()) {
                    let b = rad * 1.65;
                    ScreenBounds::new(bx - b * ux, by - b, bx + b * ux, by + b)
                        .emit_outline(Vec3::new(0.42, 1.00, 0.88), 0.0032 * ux, 0.0032, target);
                }
                if s.parent_id() == BodyId::SOL || half_span < au * 0.35 {
                    PixelStamp::new(0.0040 * ux, 0.0058, col * 0.85 + Vec3::splat(0.25))
                        .emit_centered(s.name(), bx, by - rad - 0.020, target);
                }
            }
        } else {
            self.atlas.transfer(|home_h, moon_c, moon_h| {
                let span = half_span.max(1.0) as f32;
                let er = ((home_h / span) * 0.72).clamp(0.012, 0.35);
                let (ex, ey) = pen.project(DVec3::ZERO);
                pen.cube_3d(DVec3::ZERO, er, Vec3::new(0.22, 0.82, 0.64), false, target);
                PixelStamp::new(0.0042 * ux, 0.0060, Vec3::new(0.62, 0.96, 0.84)).emit_centered("EARTH", ex, ey - er - 0.018, target);
                if moon_h > 0.0 {
                    let mr = ((moon_h / span) * 0.72).clamp(0.007, 0.25);
                    let pocket_orbit = OrbitElements::keplerian(BodyId::EARTH, 1.0, 0.0, (0.0, 0.0, 0.0));
                    self.emit_orbit(pen, &pocket_orbit, DVec3::ZERO, moon_c.as_dvec3().length(), Vec3::new(0.24, 0.44, 0.64), target);
                    pen.altitude_stem(moon_c.as_dvec3(), self.ecliptic_y, Vec3::new(0.80, 0.86, 0.96), target);
                    let (mx, my) = pen.project(moon_c.as_dvec3());
                    pen.cube_3d(moon_c.as_dvec3(), mr, Vec3::new(0.80, 0.86, 0.96), false, target);
                    PixelStamp::new(0.0042 * ux, 0.0060, Vec3::new(0.84, 0.90, 0.98)).emit_centered("LUNA", mx, my - mr - 0.016, target);
                }
            });
        }
    }
}

/// `ChartLayer` decorator projecting 3D coasting drift, plotted intercept course, stems, and 50% flip marker (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct TrajectoriesLayer<L> {
    origin: L,
    atlas: CelestialAtlas,
    ship_vel: (Vec3, Vec3),
    course_y: (NavigationCourse, f64),
}

impl<L> TrajectoriesLayer<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        origin: L,
        atlas: CelestialAtlas,
        ship_vel: (Vec3, Vec3),
        course_y: (NavigationCourse, f64),
    ) -> Self {
        Self { origin, atlas, ship_vel, course_y }
    }
}

impl<L: ChartLayer> ChartLayer for TrajectoriesLayer<L> {
    fn paint(&self, pen: ChartPen, target: &mut dyn MeshTarget) {
        self.origin.paint(pen, target);
        let ux = pen.inv_aspect();
        let (ship_pos, vel) = self.ship_vel;
        let (course, ecliptic_y) = self.course_y;
        let coast_col = Vec3::new(0.32, 0.92, 0.56);
        let course_col = Vec3::new(0.30, 0.94, 1.00);
        let horizon = (pen.transfer_frame(|_, s| s) / f64::from(vel.length().max(28.0))).clamp(8.0, 3_600.0);
        let coast = TransferArc::coasting_preview(ship_pos, vel, horizon, self.atlas);
        for i in 0..(ARC_NODES - 1) {
            let a = coast[i].as_dvec3();
            let b = coast[i + 1].as_dvec3();
            pen.line_3d(a, b, 0.0020, coast_col, 0.90, target);
            if i > 0 && i % 6 == 0 {
                pen.altitude_stem(a, ecliptic_y, coast_col, target);
            }
        }
        pen.direction_chevron(coast[ARC_NODES / 2 - 1].as_dvec3(), coast[ARC_NODES / 2].as_dvec3(), coast_col, target);

        if let NavigationCourse::Charted(ref arc) = course {
            arc.feed_nodes(|nodes, _| {
                for i in 0..(ARC_NODES - 1) {
                    let a = nodes[i].as_dvec3();
                    let b = nodes[i + 1].as_dvec3();
                    pen.line_3d(a, b, 0.0028, course_col, 0.98, target);
                    if i > 0 && i % 6 == 0 {
                        pen.altitude_stem(a, ecliptic_y, course_col, target);
                    }
                }
                pen.direction_chevron(nodes[ARC_NODES / 3].as_dvec3(), nodes[ARC_NODES / 3 + 1].as_dvec3(), course_col, target);
                let target_3d = nodes[ARC_NODES - 1].as_dvec3();
                pen.altitude_stem(target_3d, ecliptic_y, course_col, target);
                let (tx, ty) = pen.project(target_3d);
                if pen.inside_canvas(tx, ty) {
                    ScreenBounds::new(tx - 0.018 * ux, ty - 0.018, tx + 0.018 * ux, ty + 0.018)
                        .emit_outline(Vec3::new(0.45, 1.00, 0.86), 0.003 * ux, 0.003, target);
                }
            });
            if let Some(flip_pt) = arc.flip_marker() {
                let flip_3d = flip_pt.as_dvec3();
                let flip_col = Vec3::new(1.00, 0.86, 0.24);
                pen.altitude_stem(flip_3d, ecliptic_y, flip_col, target);
                let (fx, fy) = pen.project(flip_3d);
                if pen.inside_canvas(fx, fy) {
                    let d = 0.020;
                    let dia = [(fx, fy + d), (fx + d * ux, fy), (fx, fy - d), (fx - d * ux, fy)];
                    for i in 0..4 {
                        pen.line_2d(dia[i], dia[(i + 1) % 4], 0.0026, flip_col, 0.98, target);
                    }
                    PixelStamp::new(0.0040 * ux, 0.0058, Vec3::new(1.00, 0.90, 0.36))
                        .emit_centered("50% FLIP", fx, fy + 0.032, target);
                }
            }
        }
    }
}
