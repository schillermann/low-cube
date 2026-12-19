use std::cell::Cell;
use std::fs;
use crate::toml_document::TomlDocument;
use super::display_mode::{DisplayMode, DisplayProfile, UiScale};

/// Focused contract resolving the startup `DisplayProfile` (`DisplayMode` + `UiScale`).
pub trait DisplayChoice {
    fn select_profile(&self) -> DisplayProfile;
}

/// Baseline choice launching in a nominal-scale desktop window (`0` fields).
#[derive(Clone, Copy, Debug)]
pub struct WindowedChoice;

impl WindowedChoice {
    /// Primary constructor initializing the windowed fallback choice.
    pub const fn new() -> Self {
        Self
    }
}

impl DisplayChoice for WindowedChoice {
    fn select_profile(&self) -> DisplayProfile {
        DisplayProfile::windowed()
    }
}

/// Persistent TOML decorator reading and storing `[display] mode` and `ui_scale` (`2` private fields).
pub struct FileDisplay<C> {
    path: String,
    origin: C,
}

impl<C> FileDisplay<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(path: String, origin: C) -> Self {
        Self { path, origin }
    }

    pub fn save_profile(&self, profile: DisplayProfile) {
        let _ = fs::write(&self.path, profile.format_toml());
    }
}

impl FileDisplay<WindowedChoice> {
    pub fn profile() -> Self {
        Self::new("display.toml".to_string(), WindowedChoice::new())
    }
}

impl<C: DisplayChoice> DisplayChoice for FileDisplay<C> {
    fn select_profile(&self) -> DisplayProfile {
        let mut resolved = self.origin.select_profile();
        if let Some(doc) = TomlDocument::from_file(&self.path) {
            if let Some(mode) = doc
                .section_property("display", "mode", true)
                .and_then(|val| DisplayMode::from_token(&val))
            {
                resolved = resolved.with_mode(mode);
            }
            if let Some(scale) = doc
                .section_property("display", "ui_scale", true)
                .and_then(|val| UiScale::from_token(&val))
            {
                resolved = resolved.with_scale(scale);
            }
        }
        resolved
    }
}

/// CLI flag decorator overriding display mode via `--fullscreen` or `--windowed` (`2` private fields).
pub struct ArgumentDisplay<C> {
    args: Vec<String>,
    origin: C,
}

impl<C> ArgumentDisplay<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(args: Vec<String>, origin: C) -> Self {
        Self { args, origin }
    }

    pub fn from_process(origin: C) -> Self {
        Self::new(std::env::args().collect(), origin)
    }
}

impl<C: DisplayChoice> DisplayChoice for ArgumentDisplay<C> {
    fn select_profile(&self) -> DisplayProfile {
        let base = self.origin.select_profile();
        for arg in &self.args {
            if arg == "--fullscreen" {
                return base.with_mode(DisplayMode::Fullscreen);
            }
            if arg == "--windowed" {
                return base.with_mode(DisplayMode::Windowed);
            }
        }
        base
    }
}

/// Assembled display-profile decorator chain (`CLI -> display.toml -> Windowed`, `1` field).
pub struct ServerDisplay {
    chain: ArgumentDisplay<FileDisplay<WindowedChoice>>,
}

impl ServerDisplay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(chain: ArgumentDisplay<FileDisplay<WindowedChoice>>) -> Self {
        Self { chain }
    }

    pub fn assembled() -> Self {
        Self::new(ArgumentDisplay::from_process(FileDisplay::profile()))
    }
}

impl DisplayChoice for ServerDisplay {
    fn select_profile(&self) -> DisplayProfile {
        self.chain.select_profile()
    }
}

/// Encapsulated runtime display preferences + disk persistence (`2` private fields, I/O-free constructor).
pub(super) struct DisplayDeck {
    store: FileDisplay<WindowedChoice>,
    active: Cell<DisplayProfile>,
}

impl DisplayDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(store: FileDisplay<WindowedChoice>, initial: DisplayProfile) -> Self {
        Self { store, active: Cell::new(initial) }
    }

    pub(super) fn ui_scale(&self) -> UiScale {
        self.active.get().ui_scale()
    }

    pub(super) fn toggle_mode(&self, currently_fullscreen: bool) -> DisplayProfile {
        let next = DisplayProfile::from_flags(currently_fullscreen, self.active.get().ui_scale()).toggled_mode();
        self.active.set(next);
        self.store.save_profile(next);
        next
    }

    pub(super) fn cycle_scale(&self, currently_fullscreen: bool) -> DisplayProfile {
        let next = DisplayProfile::from_flags(currently_fullscreen, self.active.get().ui_scale()).cycled_scale();
        self.active.set(next);
        self.store.save_profile(next);
        next
    }
}
