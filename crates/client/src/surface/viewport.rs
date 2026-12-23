use engine::ScissorMask;
use crate::menu::AspectCanvas;

/// Immutable physical viewport, OS DPI scale, and user UI-scale profile (`4` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayFrame {
    width_px: u32,
    height_px: u32,
    scale_factor: f32,
    ui_scale: f32,
}

impl DisplayFrame {
    const DIALOG_REFERENCE_LOGICAL_H: f32 = 720.0;
    const DIALOG_MIN_HEIGHT_SHARE: f32 = 0.48;

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(width_px: u32, height_px: u32, scale_factor: f32, ui_scale: f32) -> Self {
        Self { width_px, height_px, scale_factor, ui_scale }
    }

    pub const fn hd() -> Self {
        Self::new(1280, 720, 1.0, 1.0)
    }

    #[cfg(test)]
    pub fn with_ui_scale(self, ui_scale: f32) -> Self {
        Self::new(self.width_px, self.height_px, self.scale_factor, ui_scale.clamp(0.75, 2.0))
    }

    /// Reconciles `aspect` during mid-resize frames while preserving OS DPI `scale_factor` and `ui_scale`.
    #[cfg(test)]
    pub fn reconciled_aspect(self, aspect: f32) -> Self {
        if (self.aspect() - aspect).abs() <= 0.02 {
            return self;
        }
        let clamped = aspect.max(0.25);
        let h = self.height_px.max(240);
        let w = ((h as f32) * clamped).round().max(1.0) as u32;
        Self::new(w, h, self.scale_factor, self.ui_scale)
    }

    pub fn aspect(self) -> f32 {
        (self.width_px.max(1) as f32) / (self.height_px.max(1) as f32)
    }

    pub fn inv_aspect(self) -> f32 {
        (1.0 / self.aspect().max(0.5)).clamp(0.25, 1.5)
    }

    /// Returns the OS-DPI-normalized logical viewport height in device-independent pixels.
    pub fn logical_height(self) -> f32 {
        (self.height_px.max(240) as f32) / self.scale_factor.clamp(0.75, 3.0)
    }

    /// Computes logical viewport zoom in `[0.48, 1.0]` keeping floating dialogs and terminals at 720p reference size.
    pub fn dialog_zoom(self) -> f32 {
        let logical_h = self.logical_height();
        let desired_h = Self::DIALOG_REFERENCE_LOGICAL_H * self.ui_scale.clamp(0.75, 1.50);
        let clamped_h = desired_h.clamp(logical_h * Self::DIALOG_MIN_HEIGHT_SHARE, logical_h);
        (clamped_h / logical_h).clamp(Self::DIALOG_MIN_HEIGHT_SHARE, 1.0)
    }

    /// Aspect-preserving, logically capped 16:9 canvas for floating dialogs, handheld terminals, and edge chrome.
    pub fn dialog_canvas(self) -> AspectCanvas {
        AspectCanvas::scaled(self.aspect(), self.dialog_zoom())
    }

    /// Full-height aspect-preserving 16:9 canvas for full-frame studios (`CharacterWardrobe`, `ControlSettings`).
    pub fn studio_canvas(self) -> AspectCanvas {
        AspectCanvas::new(self.aspect())
    }

    /// Computes HUD glyph `cell_h` in NDC enforcing a legible minimum cap height (`min_cap_dp`) across 720p..4K & HiDPI.
    pub fn hud_cell_h(self, base_cell_h: f32, min_cap_dp: f32) -> f32 {
        let h_px = self.height_px.max(240) as f32;
        let scaled = base_cell_h * self.ui_scale.clamp(0.75, 1.50);
        let floor_h = (min_cap_dp * self.scale_factor.clamp(0.75, 3.0) * self.ui_scale.clamp(0.75, 1.50))
            / (h_px * 2.4);
        scaled.max(floor_h).min(base_cell_h * 1.60)
    }

    /// Computes HUD `cell_h` multiplier (`>= 1.0` on small 720p windows, `== ui_scale` on 1440p+).
    pub fn hud_text_gain(self, ref_cell_h: f32, min_cap_dp: f32) -> f32 {
        let safe_ref = ref_cell_h.max(0.001);
        (self.hud_cell_h(safe_ref, min_cap_dp) / safe_ref).clamp(0.85, 1.60)
    }

    /// Converts NDC bounds `[-1, 1]` into a polymorphic top-down physical pixel `ScissorMask` inside this viewport.
    pub fn scissor_from_ndc(self, min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> ScissorMask {
        let (w, h) = (self.width_px.max(1) as f32, self.height_px.max(1) as f32);
        let x0 = ((min_x * 0.5 + 0.5) * w).floor().clamp(0.0, w) as u32;
        let x1 = ((max_x * 0.5 + 0.5) * w).ceil().clamp(0.0, w) as u32;
        let y0 = ((1.0 - (max_y * 0.5 + 0.5)) * h).floor().clamp(0.0, h) as u32;
        let y1 = ((1.0 - (min_y * 0.5 + 0.5)) * h).ceil().clamp(0.0, h) as u32;
        if x1 > x0 && y1 > y0 {
            ScissorMask::Bounded([x0, y0, x1 - x0, y1 - y0])
        } else {
            ScissorMask::Unrestricted
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DisplayFrame;
    use crate::surface::display_choice::{ArgumentDisplay, DisplayChoice, FileDisplay, WindowedChoice};
    use crate::surface::display_mode::{DisplayMode, DisplayProfile, UiScale};

    #[test]
    fn display_frame_enforces_legible_floor_at_720p_and_scales_cleanly_at_1440p() {
        let hd = DisplayFrame::new(1280, 720, 1.0, 1.0);
        let uw = DisplayFrame::new(3440, 1440, 1.0, 1.0);
        let uw_large = uw.with_ui_scale(1.25);

        let h_720 = hd.hud_cell_h(0.0056, 12.0);
        let h_1440 = uw.hud_cell_h(0.0056, 12.0);
        let h_1440_large = uw_large.hud_cell_h(0.0056, 12.0);

        assert!(h_720 > 0.0068, "720p HUD text must lift to >= 12px cap height, got {h_720}");
        assert!((h_1440 - 0.0056).abs() < 1e-5, "1440p already exceeds floor and must keep nominal NDC scale");
        assert!((h_1440_large - 0.0070).abs() < 1e-5, "125% UI scale must enlarge 1440p HUD text proportionally");
    }

    #[test]
    fn display_frame_dialog_zoom_preserves_720p_physical_size_on_fullscreen_hidpi_and_ui_scale() {
        let hd = DisplayFrame::new(1280, 720, 1.0, 1.0);
        let fhd = DisplayFrame::new(1920, 1080, 1.0, 1.0);
        let qhd = DisplayFrame::new(2560, 1440, 1.0, 1.0);
        let uhd_hidpi = DisplayFrame::new(3840, 2160, 1.5, 1.0);
        let uhd_raw = DisplayFrame::new(3840, 2160, 1.0, 1.0);
        let compact = DisplayFrame::new(800, 600, 1.0, 1.0);

        assert!((hd.dialog_zoom() - 1.0).abs() < 1e-5);
        assert!((fhd.dialog_zoom() - (720.0 / 1080.0)).abs() < 1e-5);
        assert!((qhd.dialog_zoom() - 0.5).abs() < 1e-5);
        assert!((uhd_hidpi.dialog_zoom() - 0.5).abs() < 1e-5, "4K @ 150% DPI must match 1440p logical size");
        assert!((uhd_raw.dialog_zoom() - 0.48).abs() < 1e-5, "4K @ 100% DPI must hit legibility safety floor");
        assert!((compact.dialog_zoom() - 1.0).abs() < 1e-5, "Sub-720p windows must fit at full zoom");

        // Constant physical pixel height between 720p windowed and 1080p/1440p fullscreen
        let px_720 = 720.0 * hd.dialog_canvas().scale().1;
        let px_1080 = 1080.0 * fhd.dialog_canvas().scale().1;
        let px_1440 = 1440.0 * qhd.dialog_canvas().scale().1;
        assert!((px_720 - px_1080).abs() < 1e-3 && (px_720 - px_1440).abs() < 1e-3);

        // UI SCALE 125% & 150% enlarge dialogs on 1440p while never overflowing 720p
        assert!((qhd.with_ui_scale(1.25).dialog_zoom() - 0.625).abs() < 1e-5);
        assert!((qhd.with_ui_scale(1.50).dialog_zoom() - 0.75).abs() < 1e-5);
        assert!((hd.with_ui_scale(1.50).dialog_zoom() - 1.0).abs() < 1e-5);

        // Studio canvas keeps full viewport height while preserving 16:9 width on ultrawide
        let uw = DisplayFrame::new(3440, 1440, 1.0, 1.0);
        let (studio_sx, studio_sy) = uw.studio_canvas().scale();
        assert!((studio_sx - (16.0 / 9.0) / uw.aspect()).abs() < 1e-4 && (studio_sy - 1.0).abs() < 1e-4);
    }

    #[test]
    fn display_frame_reconciled_aspect_preserves_dpi_and_ui_scale() {
        let frame = DisplayFrame::new(1920, 1080, 2.0, 1.25);
        let reconciled = frame.reconciled_aspect(3440.0 / 1440.0);
        assert!((reconciled.aspect() - (3440.0 / 1440.0)).abs() < 0.01);
        assert!(
            (reconciled.hud_cell_h(0.0056, 12.0) - frame.hud_cell_h(0.0056, 12.0)).abs() < 1e-5,
            "Mid-resize aspect reconciliation must preserve DPI scale_factor and user ui_scale"
        );
    }

    #[test]
    fn display_profile_persists_mode_and_scale_while_cli_flags_override_only_mode() {
        let tmp = std::env::temp_dir().join("lowcube_display_mode_test.toml");
        let path = tmp.to_string_lossy().to_string();
        let _ = std::fs::remove_file(&tmp);

        let file = FileDisplay::new(path.clone(), WindowedChoice::new());
        assert_eq!(file.select_profile(), DisplayProfile::windowed());

        let saved = DisplayProfile::new(DisplayMode::Fullscreen, UiScale::Large);
        file.save_profile(saved);
        assert_eq!(file.select_profile(), saved);
        assert!(saved.winit_fullscreen().is_some());
        assert!(DisplayProfile::windowed().winit_fullscreen().is_none());

        let cli_windowed = ArgumentDisplay::new(
            vec!["client".to_string(), "--windowed".to_string()],
            FileDisplay::new(path.clone(), WindowedChoice::new()),
        );
        assert_eq!(
            cli_windowed.select_profile(),
            DisplayProfile::new(DisplayMode::Windowed, UiScale::Large),
            "--windowed flag must override display mode while preserving persisted UI scale"
        );

        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn display_frame_scissor_from_ndc_maps_centered_box_to_top_down_pixels() {
        let hd = DisplayFrame::new(1280, 720, 1.0, 1.0);
        assert_eq!(hd.scissor_from_ndc(-0.5, -0.5, 0.5, 0.5), engine::ScissorMask::Bounded([320, 180, 640, 360]));
        assert_eq!(hd.scissor_from_ndc(-1.5, -1.5, 1.5, 1.5), engine::ScissorMask::Bounded([0, 0, 1280, 720]));
        assert_eq!(hd.scissor_from_ndc(0.5, 0.0, 0.5, 0.5), engine::ScissorMask::Unrestricted);
    }
}
