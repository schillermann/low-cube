use crate::attire::TabletPresentation;
use super::catalog::SlateCategory;
use super::state::SlateMode;

/// Immutable lift-transition state for the frameless glass slate remembering its last category/cursor while stowing (`3` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SlateLift {
    presentation: TabletPresentation,
    category: SlateCategory,
    cursor: usize,
}

impl SlateLift {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        presentation: TabletPresentation,
        category: SlateCategory,
        cursor: usize,
    ) -> Self {
        Self { presentation, category, cursor }
    }

    pub(super) const fn stowed() -> Self {
        Self::new(TabletPresentation::stowed(), SlateCategory::HullParts, 0)
    }

    pub(super) const fn presentation(self) -> TabletPresentation {
        self.presentation
    }

    pub(super) const fn synced(self, mode: SlateMode) -> Self {
        match mode {
            SlateMode::Open { category, cursor } => Self::new(self.presentation, category, cursor),
            SlateMode::Stowed => self,
        }
    }

    pub(super) fn step(self, mode: SlateMode, dt: f32) -> Self {
        match mode {
            SlateMode::Open { category, cursor } => {
                Self::new(self.presentation.step_toward(true, dt), category, cursor)
            }
            SlateMode::Stowed => {
                Self::new(self.presentation.step_toward(false, dt), self.category, self.cursor)
            }
        }
    }

    pub(super) const fn visible_slot(self, mode: SlateMode) -> Option<(SlateCategory, usize)> {
        match mode {
            SlateMode::Open { category, cursor } => Some((category, cursor)),
            SlateMode::Stowed if self.presentation.tablet_visible(false) => {
                Some((self.category, self.cursor))
            }
            SlateMode::Stowed => None,
        }
    }
}
