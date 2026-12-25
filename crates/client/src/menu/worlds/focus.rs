use crate::world_vault::WorldSpec;
use super::layout::{RosterChoice, WorldLayout};

/// Polymorphic two-step confirmation guard preventing accidental single-click world erasure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeleteGate {
    Idle,
    Armed(usize),
}

/// Encapsulated `MY WORLDS` roster row focus, page index, and two-step delete guard (`3` private fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RosterFocus {
    selected: usize,
    page: usize,
    delete_gate: DeleteGate,
}

impl RosterFocus {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(selected: usize, page: usize, delete_gate: DeleteGate) -> Self {
        Self { selected, page, delete_gate }
    }

    pub(super) const fn origin() -> Self {
        Self::new(0, 0, DeleteGate::Idle)
    }

    pub(super) const fn disarmed(self) -> Self {
        Self::new(self.selected, self.page, DeleteGate::Idle)
    }

    pub(super) fn clamped(self, total: usize) -> Self {
        if total == 0 {
            return Self::origin();
        }
        let idx = self.selected.min(total - 1);
        let gate = match self.delete_gate {
            DeleteGate::Armed(armed) if armed == idx => DeleteGate::Armed(armed),
            _ => DeleteGate::Idle,
        };
        Self::new(idx, idx / WorldLayout::PAGE_SIZE, gate)
    }

    pub(super) fn select_slot(self, slot: usize, total: usize) -> Self {
        let page_count = total.max(1).div_ceil(WorldLayout::PAGE_SIZE);
        let safe_page = self.page.min(page_count - 1);
        let idx = safe_page * WorldLayout::PAGE_SIZE + slot;
        if idx < total {
            Self::new(idx, safe_page, DeleteGate::Idle)
        } else {
            self.disarmed()
        }
    }

    pub(super) fn stepped(self, delta: isize, total: usize) -> Self {
        if total == 0 {
            return Self::origin();
        }
        let next = (self.selected as isize + delta).rem_euclid(total as isize) as usize;
        Self::new(next, next / WorldLayout::PAGE_SIZE, DeleteGate::Idle)
    }

    pub(super) fn prev_page(self, total: usize) -> Self {
        let page_count = total.max(1).div_ceil(WorldLayout::PAGE_SIZE);
        let safe_page = self.page.min(page_count - 1);
        let next_p = if safe_page == 0 { page_count - 1 } else { safe_page - 1 };
        let next_idx = (next_p * WorldLayout::PAGE_SIZE).min(total.saturating_sub(1));
        Self::new(next_idx, next_p, DeleteGate::Idle)
    }

    pub(super) fn next_page(self, total: usize) -> Self {
        let page_count = total.max(1).div_ceil(WorldLayout::PAGE_SIZE);
        let safe_page = self.page.min(page_count - 1);
        let next_p = (safe_page + 1) % page_count;
        let next_idx = (next_p * WorldLayout::PAGE_SIZE).min(total.saturating_sub(1));
        Self::new(next_idx, next_p, DeleteGate::Idle)
    }

    pub(super) fn arm_or_confirm_delete(self, total: usize) -> (Self, bool) {
        if total == 0 || self.selected >= total {
            return (self.disarmed(), false);
        }
        match self.delete_gate {
            DeleteGate::Armed(armed) if armed == self.selected => (self.disarmed(), true),
            _ => (Self::new(self.selected, self.page, DeleteGate::Armed(self.selected)), false),
        }
    }

    pub(super) fn selected_in<'a>(self, entries: &'a [WorldSpec]) -> Option<(usize, &'a WorldSpec)> {
        entries.get(self.selected).map(|spec| (self.selected, spec))
    }

    pub(super) fn disarm(self, total: usize) -> (Self, bool) {
        let was_armed = self.delete_armed(total);
        (self.disarmed(), was_armed)
    }

    pub(super) fn enter_choice(self, total: usize) -> RosterChoice {
        if self.delete_armed(total) {
            RosterChoice::Delete
        } else {
            RosterChoice::Play
        }
    }

    pub(super) fn delete_armed(self, total: usize) -> bool {
        total > 0 && matches!(self.delete_gate, DeleteGate::Armed(armed) if armed == self.selected)
    }

    pub(super) fn transfer<R>(self, total: usize, f: impl FnOnce(usize, usize, bool) -> R) -> R {
        f(self.selected, self.page, self.delete_armed(total))
    }
}
