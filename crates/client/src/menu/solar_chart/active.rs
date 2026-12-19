use winit::keyboard::KeyCode;
#[cfg(test)]
use world::BodyId;
use world::MeshTarget;
use crate::avatar::Avatar;
use crate::drive::{CourseMode, NavigationCourse, OrrerySnapshot, TransferArc};
use crate::menu::widget::ScreenPoint;
use crate::surface::PlatformSurface;
use super::hologram::ChartHologram;
use super::viewport::{ChartSelection, ChartViewport};

/// Live interactive session state of an open `SolarChartModal` (`4` strictly private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ActiveChart {
    snapshot: OrrerySnapshot,
    viewport: ChartViewport,
    selection: ChartSelection,
    mode_and_accel: (CourseMode, f32),
}

impl ActiveChart {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        snapshot: OrrerySnapshot,
        viewport: ChartViewport,
        selection: ChartSelection,
        mode_and_accel: (CourseMode, f32),
    ) -> Self {
        Self { snapshot, viewport, selection, mode_and_accel }
    }

    pub(super) const fn cursor_point(&self) -> ScreenPoint {
        self.viewport.cursor_point()
    }

    pub(super) fn sync_snapshot(&mut self, snapshot: OrrerySnapshot, accel: f32) {
        self.snapshot = snapshot;
        if accel > 1.0 {
            self.mode_and_accel.1 = accel;
        }
    }

    pub(super) fn step(&mut self, dt: f32) {
        self.viewport.step(dt);
    }

    pub(super) fn move_cursor(&mut self, point: ScreenPoint, inv_aspect: f32) {
        self.viewport.move_cursor(point, inv_aspect);
    }

    pub(super) fn end_drag(&mut self) {
        self.viewport.end_drag();
    }

    pub(super) fn zoom_by(&mut self, factor: f64) {
        let max_s = self.max_span();
        self.viewport.zoom(factor, max_s);
    }

    pub(super) fn emit(&self, inv_aspect: f32, target: &mut dyn MeshTarget) {
        ChartHologram::new(self.snapshot, self.viewport, self.selection, (self.mode_and_accel.0, inv_aspect))
            .emit(target);
    }

    #[cfg(test)]
    pub(super) fn body_screen_point(&self, body: BodyId, inv_aspect: f32) -> Option<ScreenPoint> {
        let atlas = self.snapshot.transfer(|a, _, _, _| a);
        self.viewport.body_screen_point(body, atlas, inv_aspect)
    }

    fn max_span(&self) -> f64 {
        self.snapshot.transfer(|atlas, _, _, _| {
            atlas.ephemeris().map_or(4_000.0, |e| e.proportions().astronomical_unit() * 36.0)
        })
    }

    fn replot_selected(&mut self, avatar: &mut dyn Avatar) {
        let ChartSelection::Locked(body) = self.selection else {
            return;
        };
        let (mode, burn_accel) = self.mode_and_accel;
        let next_course = self.snapshot.transfer(|atlas, ship_pos, (_, vel), prev| {
            if let Some(arc) = TransferArc::intercept_body(ship_pos, vel, body, mode, burn_accel, atlas) {
                NavigationCourse::Charted(arc)
            } else {
                prev
            }
        });
        self.snapshot = self.snapshot.transfer(|atlas, pos, motion, _| {
            OrrerySnapshot::new(atlas, pos, motion, next_course)
        });
        avatar.install_navigation_course(next_course);
    }

    fn recenter_ship(&mut self) {
        let ship = self.snapshot.transfer(|_, p, _, _| p.as_dvec3());
        self.viewport.recenter_on(ship);
    }

    pub(super) fn handle_navigation_key(&mut self, code: KeyCode, avatar: &mut dyn Avatar) {
        match code {
            KeyCode::Tab => {
                self.mode_and_accel.0 = self.mode_and_accel.0.toggled();
                self.replot_selected(avatar);
            }
            KeyCode::KeyW | KeyCode::ArrowUp => self.viewport.pan_plane(0.0, 1.0),
            KeyCode::KeyS | KeyCode::ArrowDown => self.viewport.pan_plane(0.0, -1.0),
            KeyCode::KeyA | KeyCode::ArrowLeft => self.viewport.pan_plane(-1.0, 0.0),
            KeyCode::KeyD | KeyCode::ArrowRight => self.viewport.pan_plane(1.0, 0.0),
            KeyCode::KeyQ => self.viewport.orbit_by(-0.22, 0.0),
            KeyCode::KeyE => self.viewport.orbit_by(0.22, 0.0),
            KeyCode::Space => self.viewport.pan_vertical(1.0),
            KeyCode::ControlLeft | KeyCode::ControlRight => self.viewport.pan_vertical(-1.0),
            KeyCode::KeyC => self.recenter_ship(),
            KeyCode::KeyR => self.viewport.reset_angles(),
            _ => {}
        }
    }

    /// Processes a mouse press inside the open chart; returns `true` when the chart requested closing.
    pub(super) fn press_pointer(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> bool {
        let pt = self.viewport.cursor_point();
        let ux = (1.0 / surface.viewport_aspect().max(0.5)).clamp(0.25, 1.5);
        if ChartViewport::close_button().contains(pt) {
            surface.capture_cursor();
            return true;
        }
        if ChartViewport::mode_button().contains(pt) {
            self.mode_and_accel.0 = self.mode_and_accel.0.toggled();
            self.replot_selected(avatar);
            return false;
        }
        if ChartViewport::zoom_in_button().contains(pt) {
            self.zoom_by(0.62);
            return false;
        }
        if ChartViewport::zoom_out_button().contains(pt) {
            self.zoom_by(1.60);
            return false;
        }
        if ChartViewport::ship_button().contains(pt) {
            self.recenter_ship();
            return false;
        }
        let atlas = self.snapshot.transfer(|a, _, _, _| a);
        if let Some(body) = self.viewport.pick_body(atlas, ux) {
            self.selection = ChartSelection::Locked(body);
            self.replot_selected(avatar);
        } else if ChartViewport::canvas_bounds().contains(pt) {
            self.viewport.begin_drag();
        }
        false
    }
}
