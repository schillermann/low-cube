use crate::menu::nostromo_button::KeypadDigit;
use crate::menu::widget::{ScreenBounds, ScreenPoint};

/// Selection resolved from a pointer click or keyboard digit on the `MY WORLDS` roster page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RosterChoice {
    Unmatched,
    Slot(usize),
    PrevPage,
    NextPage,
    Play,
    NewWorld,
    Delete,
    Back,
}

impl RosterChoice {
    /// Maps a keyboard digit (`1`–`8`) to the matching numbered `MY WORLDS` button.
    pub(super) const fn from_digit(digit: KeypadDigit) -> Self {
        match digit.ordinal() {
            slot @ 1..=4 => Self::Slot((slot - 1) as usize),
            5 => Self::Play,
            6 => Self::NewWorld,
            7 => Self::Delete,
            8 => Self::Back,
            _ => Self::Unmatched,
        }
    }
}

/// Normalized screen bounds for the `MY WORLDS` roster and `CREATE WORLD` configurator panels.
#[derive(Clone, Copy, Debug)]
pub struct WorldLayout;

impl WorldLayout {
    pub const PAGE_SIZE: usize = 4;

    /// Primary constructor initializing the zero-state layout bounds.
    pub const fn new() -> Self {
        Self
    }

    pub fn slot_row(&self, slot: usize) -> ScreenBounds {
        let top = 0.40 - (slot as f32) * 0.15;
        ScreenBounds::new(-0.60, top - 0.12, 0.60, top)
    }

    pub fn prev_page_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.60, -0.31, -0.32, -0.21)
    }

    pub fn next_page_button(&self) -> ScreenBounds {
        ScreenBounds::new(0.32, -0.31, 0.60, -0.21)
    }

    pub fn play_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.60, -0.48, -0.02, -0.35)
    }

    pub fn new_world_button(&self) -> ScreenBounds {
        ScreenBounds::new(0.02, -0.48, 0.60, -0.35)
    }

    pub fn delete_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.60, -0.64, -0.02, -0.52)
    }

    pub fn roster_back_button(&self) -> ScreenBounds {
        ScreenBounds::new(0.02, -0.64, 0.60, -0.52)
    }

    pub fn faction_button(&self, slot: usize) -> ScreenBounds {
        let step = 0.305;
        let left = -0.60 + (slot as f32) * step;
        ScreenBounds::new(left, 0.36, left + 0.285, 0.46)
    }

    pub fn showcase_panel(&self) -> ScreenBounds {
        ScreenBounds::new(-0.60, -0.26, 0.60, 0.32)
    }

    pub fn name_field(&self) -> ScreenBounds {
        ScreenBounds::new(-0.60, 0.24, 0.34, 0.35)
    }

    pub fn clear_name_button(&self) -> ScreenBounds {
        ScreenBounds::new(0.38, 0.24, 0.60, 0.35)
    }

    pub fn size_prev_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.60, 0.02, -0.42, 0.13)
    }

    pub fn size_readout(&self) -> ScreenBounds {
        ScreenBounds::new(-0.38, 0.02, 0.38, 0.13)
    }

    pub fn size_next_button(&self) -> ScreenBounds {
        ScreenBounds::new(0.42, 0.02, 0.60, 0.13)
    }

    pub fn seed_field(&self) -> ScreenBounds {
        ScreenBounds::new(-0.60, -0.20, 0.26, -0.09)
    }

    pub fn random_seed_button(&self) -> ScreenBounds {
        ScreenBounds::new(0.30, -0.20, 0.60, -0.09)
    }

    pub fn create_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.60, -0.46, 0.60, -0.33)
    }

    pub fn options_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.60, -0.63, -0.02, -0.51)
    }

    pub fn create_back_button(&self) -> ScreenBounds {
        ScreenBounds::new(0.02, -0.63, 0.60, -0.51)
    }

    pub(super) fn select_roster(&self, pointer: ScreenPoint, paged: bool) -> RosterChoice {
        for slot in 0..Self::PAGE_SIZE {
            if self.slot_row(slot).contains(pointer) {
                return RosterChoice::Slot(slot);
            }
        }
        if paged && self.prev_page_button().contains(pointer) {
            RosterChoice::PrevPage
        } else if paged && self.next_page_button().contains(pointer) {
            RosterChoice::NextPage
        } else if self.play_button().contains(pointer) {
            RosterChoice::Play
        } else if self.new_world_button().contains(pointer) {
            RosterChoice::NewWorld
        } else if self.delete_button().contains(pointer) {
            RosterChoice::Delete
        } else if self.roster_back_button().contains(pointer) {
            RosterChoice::Back
        } else {
            RosterChoice::Unmatched
        }
    }
}
