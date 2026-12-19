use winit::window::Fullscreen;

/// Discrete user-selected UI & HUD scale preference persisted in `display.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiScale {
    Nominal,
    Large,
    ExtraLarge,
}

impl UiScale {
    pub const fn factor(self) -> f32 {
        match self {
            Self::Nominal => 1.0,
            Self::Large => 1.25,
            Self::ExtraLarge => 1.5,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Nominal => Self::Large,
            Self::Large => Self::ExtraLarge,
            Self::ExtraLarge => Self::Nominal,
        }
    }

    pub const fn token(self) -> &'static str {
        match self {
            Self::Nominal => "100",
            Self::Large => "125",
            Self::ExtraLarge => "150",
        }
    }

    pub const fn button_label(self) -> &'static str {
        match self {
            Self::Nominal => "UI SCALE: 100%",
            Self::Large => "UI SCALE: 125%",
            Self::ExtraLarge => "UI SCALE: 150%",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        match token.trim().trim_matches('"').trim_end_matches('%') {
            "100" | "1.0" | "1" => Some(Self::Nominal),
            "125" | "1.25" => Some(Self::Large),
            "150" | "1.5" | "1.50" => Some(Self::ExtraLarge),
            _ => None,
        }
    }
}

/// Polymorphic window presentation mode persisted in `display.toml` and toggled via `F11` / `Alt+Enter` / Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayMode {
    Windowed,
    Fullscreen,
}

impl DisplayMode {
    pub const fn fullscreen(self) -> bool {
        matches!(self, Self::Fullscreen)
    }

    pub const fn toggled(self) -> Self {
        match self {
            Self::Windowed => Self::Fullscreen,
            Self::Fullscreen => Self::Windowed,
        }
    }

    pub const fn token(self) -> &'static str {
        match self {
            Self::Windowed => "windowed",
            Self::Fullscreen => "fullscreen",
        }
    }

    pub const fn button_label(self) -> &'static str {
        match self {
            Self::Windowed => "DISPLAY: WINDOWED",
            Self::Fullscreen => "DISPLAY: FULLSCREEN",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        let trimmed = token.trim().trim_matches('"');
        if trimmed.eq_ignore_ascii_case("fullscreen") || trimmed.eq_ignore_ascii_case("true") {
            Some(Self::Fullscreen)
        } else if trimmed.eq_ignore_ascii_case("windowed") || trimmed.eq_ignore_ascii_case("false") {
            Some(Self::Windowed)
        } else {
            None
        }
    }

    pub fn winit_fullscreen(self) -> Option<Fullscreen> {
        match self {
            Self::Windowed => None,
            Self::Fullscreen => Some(Fullscreen::Borderless(None)),
        }
    }
}

/// Immutable user display preferences combining presentation mode and UI scale (`2` private fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayProfile {
    mode: DisplayMode,
    ui_scale: UiScale,
}

impl DisplayProfile {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(mode: DisplayMode, ui_scale: UiScale) -> Self {
        Self { mode, ui_scale }
    }

    pub const fn windowed() -> Self {
        Self::new(DisplayMode::Windowed, UiScale::Nominal)
    }

    pub const fn from_flags(fullscreen: bool, ui_scale: UiScale) -> Self {
        let mode = if fullscreen { DisplayMode::Fullscreen } else { DisplayMode::Windowed };
        Self::new(mode, ui_scale)
    }

    pub const fn fullscreen(self) -> bool {
        self.mode.fullscreen()
    }

    pub const fn ui_scale(self) -> UiScale {
        self.ui_scale
    }

    pub const fn with_mode(self, mode: DisplayMode) -> Self {
        Self::new(mode, self.ui_scale)
    }

    pub const fn with_scale(self, ui_scale: UiScale) -> Self {
        Self::new(self.mode, ui_scale)
    }

    pub const fn toggled_mode(self) -> Self {
        Self::new(self.mode.toggled(), self.ui_scale)
    }

    pub const fn cycled_scale(self) -> Self {
        Self::new(self.mode, self.ui_scale.next())
    }

    pub const fn display_button_label(self) -> &'static str {
        self.mode.button_label()
    }

    pub const fn scale_button_label(self) -> &'static str {
        self.ui_scale.button_label()
    }

    pub fn winit_fullscreen(self) -> Option<Fullscreen> {
        self.mode.winit_fullscreen()
    }

    pub fn format_toml(self) -> String {
        format!(
            "[display]\nmode = \"{}\"\nui_scale = \"{}\"\n",
            self.mode.token(),
            self.ui_scale.token()
        )
    }
}
