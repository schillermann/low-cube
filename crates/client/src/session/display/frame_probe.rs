use std::fs::{self, OpenOptions};
use std::io::Write;
use std::time::Instant;
use glam::Vec3;

const REPORT_PATH: &str = "reports/frame_profile.log";

/// Active per-second and spike frame-timing recorder writing to `reports/frame_profile.log` (`4` fields).
pub struct ActiveFrameProbe {
    window_start: Instant,
    frames: u32,
    totals_us: [u64; 5],
    peaks_us: [u64; 5],
}

impl ActiveFrameProbe {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(window_start: Instant, frames: u32, totals_us: [u64; 5], peaks_us: [u64; 5]) -> Self {
        Self { window_start, frames, totals_us, peaks_us }
    }

    fn open() -> Self {
        let _ = fs::create_dir_all("reports");
        let _ = fs::write(REPORT_PATH, "# Frame Profile (ms): slices | actors | radiance | render | total\n");
        Self::new(Instant::now(), 0, [0; 5], [0; 5])
    }

    fn record(&mut self, samples_us: [u64; 5], viewer: Vec3) {
        self.frames += 1;
        for i in 0..5 {
            self.totals_us[i] += samples_us[i];
            self.peaks_us[i] = self.peaks_us[i].max(samples_us[i]);
        }
        if samples_us[4] >= 22_000 {
            Self::append_line(&format!(
                "SPIKE total={:.2}ms | slices={:.2} actors={:.2} radiance={:.2} render={:.2} | pos=[{:.1},{:.1},{:.1}]\n",
                samples_us[4] as f64 * 1e-3,
                samples_us[0] as f64 * 1e-3,
                samples_us[1] as f64 * 1e-3,
                samples_us[2] as f64 * 1e-3,
                samples_us[3] as f64 * 1e-3,
                viewer.x,
                viewer.y,
                viewer.z,
            ));
        }
        if self.window_start.elapsed().as_secs_f32() >= 1.0 && self.frames > 0 {
            let n = f64::from(self.frames);
            Self::append_line(&format!(
                "1s fps={:3} | avg total={:.2}ms (max={:.2}ms) | avg slices={:.2} actors={:.2} radiance={:.2} render={:.2} | max slices={:.2} actors={:.2} radiance={:.2} render={:.2} | pos=[{:.1},{:.1},{:.1}]\n",
                self.frames,
                self.totals_us[4] as f64 / n * 1e-3,
                self.peaks_us[4] as f64 * 1e-3,
                self.totals_us[0] as f64 / n * 1e-3,
                self.totals_us[1] as f64 / n * 1e-3,
                self.totals_us[2] as f64 / n * 1e-3,
                self.totals_us[3] as f64 / n * 1e-3,
                self.peaks_us[0] as f64 * 1e-3,
                self.peaks_us[1] as f64 * 1e-3,
                self.peaks_us[2] as f64 * 1e-3,
                self.peaks_us[3] as f64 * 1e-3,
                viewer.x,
                viewer.y,
                viewer.z,
            ));
            self.window_start = Instant::now();
            self.frames = 0;
            self.totals_us = [0; 5];
            self.peaks_us = [0; 5];
        }
    }

    fn append_line(line: &str) {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(REPORT_PATH) {
            let _ = f.write_all(line.as_bytes());
        }
    }
}

/// Polymorphic CLI-gated frame profiler (`--profile`), zero overhead when dormant.
pub enum FrameProbe {
    Silent,
    Recording(ActiveFrameProbe),
}

impl FrameProbe {
    pub fn from_cli() -> Self {
        if std::env::args().any(|arg| arg == "--profile") {
            Self::Recording(ActiveFrameProbe::open())
        } else {
            Self::Silent
        }
    }

    pub fn record(&mut self, samples_us: [u64; 5], viewer: Vec3) {
        if let Self::Recording(active) = self {
            active.record(samples_us, viewer);
        }
    }
}
