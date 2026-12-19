use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::attire::{CameraMount, LimbFrame, PhotoShutter, SightMode};
use crate::menu::PixelStamp;
use super::log_sheet::IncidentSheet;
use super::{MOSAIC_COLS, MOSAIC_ROWS};

const POLAROID_DURATION_SEC: f32 = 2.8;

struct SquareScreenTarget<'a> {
    x_scale: f32,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> SquareScreenTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(x_scale: f32, origin: &'a mut dyn MeshTarget) -> Self {
        Self { x_scale, origin }
    }
}

impl<'a> MeshTarget for SquareScreenTarget<'a> {
    fn push_quad(&mut self, quad: Quad) {
        let sx = self.x_scale;
        self.origin.push_quad(quad.map_vertices(|v| Vec3::new(v.x * sx, v.y, v.z)));
    }
}

/// Subject printed onto the tilted center-screen overlay card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrintSubject {
    Photo(SightMode),
    LogSheet(IncidentSheet),
}

/// Instant Polaroid photo or tilted Log-Report sheet displayed at the center of the screen.
#[derive(Clone, Debug, PartialEq)]
pub struct PolaroidPrint {
    subject: PrintSubject,
    remaining_sec: f32,
    tilt_step: u8,
    mosaic: Vec<Vec3>,
}

impl PolaroidPrint {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(subject: PrintSubject, remaining_sec: f32, tilt_step: u8, mosaic: Vec<Vec3>) -> Self {
        Self { subject, remaining_sec, tilt_step, mosaic }
    }

    pub const fn hidden() -> Self {
        Self::new(PrintSubject::Photo(SightMode::FirstPersonSight), 0.0, 0, Vec::new())
    }

    pub fn snapped(sight: SightMode, tilt_step: u8) -> Self {
        let mut preview = Vec::with_capacity(MOSAIC_COLS * MOSAIC_ROWS);
        for r in 0..MOSAIC_ROWS {
            for c in 0..MOSAIC_COLS {
                let portrait = !matches!(sight, SightMode::FirstPersonSight) && (7..13).contains(&c) && (2..12).contains(&r);
                let col = if portrait {
                    Vec3::new(0.78, 0.64, 0.48)
                } else if r < MOSAIC_ROWS / 2 {
                    Vec3::new(0.32, 0.56, 0.34)
                } else {
                    Vec3::new(0.42, 0.68, 0.92)
                };
                preview.push(col);
            }
        }
        Self::new(PrintSubject::Photo(sight), POLAROID_DURATION_SEC, tilt_step, preview)
    }

    pub const fn log_reported(ticks: u16, anomalies: u8, tilt_step: u8) -> Self {
        Self::new(
            PrintSubject::LogSheet(IncidentSheet::new(ticks, anomalies)),
            POLAROID_DURATION_SEC + 0.6,
            tilt_step,
            Vec::new(),
        )
    }

    pub const fn visible(&self) -> bool {
        self.remaining_sec > 0.0
    }

    pub const fn tilt_radians(&self) -> f32 {
        match self.tilt_step % 6 {
            0 => 0.11,
            1 => -0.09,
            2 => 0.16,
            3 => -0.14,
            4 => 0.07,
            _ => -0.12,
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.remaining_sec = (self.remaining_sec - dt).max(0.0);
    }

    pub fn apply_mosaic(&mut self, mosaic: Vec<Vec3>) {
        if mosaic.len() == MOSAIC_COLS * MOSAIC_ROWS {
            self.mosaic = mosaic;
        }
    }

    fn emit_rect(frame: &LimbFrame, min_x: f32, min_y: f32, max_x: f32, max_y: f32, color: Vec3, target: &mut dyn MeshTarget) {
        target.push_quad(Quad::new(
            frame.point(min_x, min_y, 0.0),
            frame.point(max_x, min_y, 0.0),
            frame.point(max_x, max_y, 0.0),
            frame.point(min_x, max_y, 0.0),
            Vec3::Z,
            color,
        ));
    }

    pub fn emit_centered(&self, aspect: f32, target: &mut dyn MeshTarget) {
        if !self.visible() {
            return;
        }
        let ux = (1.0 / aspect.max(0.5)).clamp(0.25, 1.5);
        let (s, c) = self.tilt_radians().sin_cos();
        let frame = LimbFrame::new(Vec3::new(0.0, 0.02, 0.0), Vec3::new(c, s, 0.0), Vec3::new(-s, c, 0.0), Vec3::NEG_Z);
        let mut screen = SquareScreenTarget::new(ux, target);

        let sight = match self.subject {
            PrintSubject::LogSheet(sheet) => {
                sheet.emit(&frame, &mut screen);
                return;
            }
            PrintSubject::Photo(sight) => sight,
        };

        Self::emit_rect(&frame, -0.34, -0.45, 0.38, 0.39, Vec3::new(0.04, 0.05, 0.08), &mut screen);
        Self::emit_rect(&frame, -0.365, -0.435, 0.365, 0.405, Vec3::new(0.75, 0.73, 0.68), &mut screen);
        Self::emit_rect(&frame, -0.356, -0.426, 0.356, 0.396, Vec3::new(0.96, 0.95, 0.91), &mut screen);
        Self::emit_rect(&frame, -0.312, -0.172, 0.312, 0.356, Vec3::new(0.12, 0.14, 0.18), &mut screen);

        let (x0, y0, cell_w, cell_h) = (-0.304, -0.164, 0.608 / (MOSAIC_COLS as f32), 0.512 / (MOSAIC_ROWS as f32));
        for r in 0..MOSAIC_ROWS {
            for c_idx in 0..MOSAIC_COLS {
                let idx = r * MOSAIC_COLS + c_idx;
                let col = self.mosaic.get(idx).copied().unwrap_or(Vec3::new(0.38, 0.58, 0.78));
                let (mx0, my0) = (x0 + (c_idx as f32) * cell_w, y0 + (r as f32) * cell_h);
                Self::emit_rect(&frame, mx0, my0, mx0 + cell_w, my0 + cell_h, col, &mut screen);
            }
        }

        let file_line = format!("SAVED: SCREENSHOT {}.PNG", sight.photo_label().to_ascii_uppercase());
        PixelStamp::new(0.0052, 0.0074, Vec3::new(0.12, 0.15, 0.22))
            .emit_on_frame(&file_line, 0.0, -0.260, 0.0, &frame, &mut screen);
        PixelStamp::new(0.0044, 0.0062, Vec3::new(0.28, 0.32, 0.40))
            .emit_on_frame("FOLDER: SCREENSHOTS/ ON DISK", 0.0, -0.348, 0.0, &frame, &mut screen);
    }
}

/// Encapsulated camera shutter state, 6-second self-timer countdown, and center-screen overlay card.
#[derive(Clone, Debug, PartialEq)]
pub struct CameraExposure {
    shutter: PhotoShutter,
    polaroid: PolaroidPrint,
    shot_counter: u8,
    countdown: (SightMode, f32),
}

impl CameraExposure {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(shutter: PhotoShutter, polaroid: PolaroidPrint, shot_counter: u8, countdown: (SightMode, f32)) -> Self {
        Self { shutter, polaroid, shot_counter, countdown }
    }

    pub const fn idle() -> Self {
        Self::new(PhotoShutter::Idle, PolaroidPrint::hidden(), 0, (SightMode::FirstPersonSight, 0.0))
    }

    pub fn press_shutter(&mut self, mount: CameraMount) -> bool {
        match mount {
            CameraMount::Unmounted => false,
            CameraMount::Handheld(sight) => {
                self.trigger(sight);
                use acoustics::{AcousticWave, ShutterClick};
                ShutterClick::mechanical().thump();
                true
            }
            CameraMount::Placed(sight) => {
                self.start_countdown(sight);
                true
            }
        }
    }

    pub fn reconcile_mount(&mut self, mount: CameraMount) {
        match mount {
            CameraMount::Unmounted | CameraMount::Handheld(_) => self.cancel_countdown(),
            CameraMount::Placed(sight) => self.sync_countdown(sight),
        }
    }

    pub fn start_countdown(&mut self, sight: SightMode) {
        self.countdown = (sight, 6.0);
    }

    pub fn cancel_countdown(&mut self) {
        self.countdown.1 = 0.0;
    }

    pub fn sync_countdown(&mut self, sight: SightMode) {
        if self.countdown.1 > 0.0 {
            self.countdown.0 = sight;
        }
    }

    pub fn trigger(&mut self, sight: SightMode) {
        self.countdown.1 = 0.0;
        let next_step = self.shot_counter;
        self.shot_counter = self.shot_counter.wrapping_add(1);
        self.shutter = PhotoShutter::Triggered(sight);
        self.polaroid = PolaroidPrint::snapped(sight, next_step);
    }

    pub fn trigger_log_sheet(&mut self, ticks: u16, anomalies: u8) {
        self.countdown.1 = 0.0;
        let next_step = self.shot_counter;
        self.shot_counter = self.shot_counter.wrapping_add(1);
        self.shutter = PhotoShutter::Idle;
        self.polaroid = PolaroidPrint::log_reported(ticks, anomalies, next_step);
    }

    pub fn take_shutter(&mut self) -> PhotoShutter {
        let pending = self.shutter;
        self.shutter = PhotoShutter::Idle;
        pending
    }

    pub fn apply_mosaic(&mut self, mosaic: Vec<Vec3>) {
        self.polaroid.apply_mosaic(mosaic);
    }

    pub fn step(&mut self, dt: f32) -> bool {
        self.polaroid.step(dt);
        if self.countdown.1 > 0.0 {
            self.countdown.1 = (self.countdown.1 - dt).max(0.0);
            if self.countdown.1 == 0.0 {
                self.trigger(self.countdown.0);
                return true;
            }
        }
        false
    }

    #[cfg(test)]
    pub const fn polaroid_tilt(&self) -> f32 {
        self.polaroid.tilt_radians()
    }

    pub fn emit_polaroid(&self, aspect: f32, target: &mut dyn MeshTarget) {
        self.polaroid.emit_centered(aspect, target);
        if self.countdown.1 > 0.0 {
            let ux = (1.0 / aspect.max(0.5)).clamp(0.25, 1.5);
            let digit = (self.countdown.1.ceil() as u8).clamp(1, 6);
            let phase = (self.countdown.1 - f32::from(digit - 1)).clamp(0.0, 1.0);
            let cell_h = 0.016 + 0.044 * phase;
            let cell_w = cell_h * (7.4 / 6.51) * ux;
            let label = [b'0' + digit];
            let text = std::str::from_utf8(&label).unwrap_or("6");
            PixelStamp::new(cell_w, cell_h, Vec3::new(0.06, 0.08, 0.14)).emit_centered(text, 0.014 * ux, -0.010, target);
            PixelStamp::new(cell_w, cell_h, Vec3::ONE).emit_centered(text, 0.0, 0.0, target);
        }
    }
}
