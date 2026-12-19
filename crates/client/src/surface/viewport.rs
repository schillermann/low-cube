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

    pub fn aspect_canvas(self) -> AspectCanvas {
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
}
