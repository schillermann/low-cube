mod contract;
mod draft;
mod layout;
mod nostromo;
mod saved;

use winit::keyboard::KeyCode;
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::menu::clipboard::TextClipboard;
use crate::menu::nostromo_button::KeypadDigit;
use crate::menu::widget::ScreenPoint;
use crate::world_vault::{WallEpoch, WorldSlug, WorldSpec};
pub use self::contract::{WorldDirectiveSink, WorldPanel, WorldPanelDirective};
use self::draft::WorldDraft;
use self::layout::RosterChoice;
pub use self::layout::WorldLayout;
use self::nostromo::{CreateWorldNostromo, WorldRosterNostromo};
pub use self::saved::SavedWorldStudio;

/// Pure in-memory `MY WORLDS` roster and `CREATE WORLD` configurator studio (`4` fields, zero I/O).
pub struct WorldStudio {
    entries: Vec<WorldSpec>,
    active_slug: WorldSlug,
    selection: (usize, usize),
    draft: WorldDraft,
}

impl WorldStudio {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        entries: Vec<WorldSpec>,
        active_slug: WorldSlug,
        selection: (usize, usize),
        draft: WorldDraft,
    ) -> Self {
        Self { entries, active_slug, selection, draft }
    }

    pub fn seeded(entries: Vec<WorldSpec>) -> Self {
        let next_ordinal = entries.len() + 1;
        Self::new(
            entries,
            WorldSlug::absent(),
            (0, 0),
            WorldDraft::fresh(next_ordinal, WallEpoch::new().nanos()),
        )
    }

    #[cfg(test)]
    pub fn empty() -> Self {
        Self::seeded(Vec::new())
    }

    fn clamp_selection(&mut self) {
        if self.entries.is_empty() {
            self.selection = (0, 0);
        } else {
            let idx = self.selection.0.min(self.entries.len() - 1);
            let max_page = self.entries.len().div_ceil(WorldLayout::PAGE_SIZE).saturating_sub(1);
            self.selection = (idx, self.selection.1.min(max_page));
        }
    }

    fn commit_draft(&mut self, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective {
        let minted = self.draft.mint_spec(self.entries.len() + 1, WallEpoch::new().nanos());
        let saved = sink.create_and_enter(minted);
        self.active_slug = saved.slug().clone();
        self.entries.retain(|w| !w.same_slug(saved.slug()));
        self.entries.insert(0, saved);
        self.selection = (0, 0);
        WorldPanelDirective::CloseIntoWorld
    }

    fn select_page_slot(&mut self, slot: usize) {
        let total = self.entries.len();
        let page_count = total.max(1).div_ceil(WorldLayout::PAGE_SIZE);
        let safe_page = self.selection.1.min(page_count - 1);
        let idx = safe_page * WorldLayout::PAGE_SIZE + slot;
        if idx < total {
            self.selection = (idx, safe_page);
        }
    }

    fn step_selection(&mut self, delta: isize) {
        let total = self.entries.len();
        if total == 0 {
            return;
        }
        let next = (self.selection.0 as isize + delta).rem_euclid(total as isize) as usize;
        self.selection = (next, next / WorldLayout::PAGE_SIZE);
    }

    fn play_selected(&mut self, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective {
        if let Some(spec) = self.entries.get(self.selection.0).cloned() {
            self.active_slug = spec.slug().clone();
            sink.enter_existing(spec);
            WorldPanelDirective::CloseIntoWorld
        } else {
            WorldPanelDirective::Stay
        }
    }

    fn delete_selected(&mut self, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective {
        if let Some(spec) = self.entries.get(self.selection.0).cloned() {
            let slug = spec.slug().clone();
            let was_active = spec.same_slug(&self.active_slug);
            if was_active {
                self.active_slug = WorldSlug::absent();
            }
            self.entries.retain(|w| !w.same_slug(&slug));
            self.clamp_selection();
            sink.discard_world(slug, was_active);
            if self.entries.is_empty() {
                self.prepare_new_draft();
                return WorldPanelDirective::OpenCreation;
            }
        }
        WorldPanelDirective::Stay
    }
    fn activate_roster(
        &mut self,
        choice: RosterChoice,
        sink: &mut dyn WorldDirectiveSink,
    ) -> WorldPanelDirective {
        let total = self.entries.len();
        let page_count = total.max(1).div_ceil(WorldLayout::PAGE_SIZE);
        let safe_page = self.selection.1.min(page_count - 1);
        match choice {
            RosterChoice::Slot(slot) => {
                self.select_page_slot(slot);
                WorldPanelDirective::Stay
            }
            RosterChoice::PrevPage => {
                let next_p = if safe_page == 0 { page_count - 1 } else { safe_page - 1 };
                self.selection = ((next_p * WorldLayout::PAGE_SIZE).min(total.saturating_sub(1)), next_p);
                WorldPanelDirective::Stay
            }
            RosterChoice::NextPage => {
                let next_p = (safe_page + 1) % page_count;
                self.selection = ((next_p * WorldLayout::PAGE_SIZE).min(total.saturating_sub(1)), next_p);
                WorldPanelDirective::Stay
            }
            RosterChoice::Play => self.play_selected(sink),
            RosterChoice::NewWorld => {
                self.prepare_new_draft();
                WorldPanelDirective::OpenCreation
            }
            RosterChoice::Delete => self.delete_selected(sink),
            RosterChoice::Back => WorldPanelDirective::ReturnToMainMenu,
            RosterChoice::Unmatched => WorldPanelDirective::Stay,
        }
    }
}

impl WorldPanel for WorldStudio {
    fn empty_roster(&self) -> bool {
        self.entries.is_empty()
    }

    fn replace_roster(&mut self, entries: Vec<WorldSpec>) {
        self.entries = entries;
        self.clamp_selection();
    }

    fn prepare_new_draft(&mut self) {
        self.draft = WorldDraft::fresh(self.entries.len() + 1, WallEpoch::new().nanos());
    }

    fn clear_active_world(&mut self) {
        self.active_slug = WorldSlug::absent();
    }

    fn press_roster(&mut self, pointer: ScreenPoint, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective {
        let paged = self.entries.len().max(1).div_ceil(WorldLayout::PAGE_SIZE) > 1;
        let choice = WorldLayout::new().select_roster(pointer, paged);
        self.activate_roster(choice, sink)
    }

    fn handle_roster_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        sink: &mut dyn WorldDirectiveSink,
    ) -> WorldPanelDirective {
        if ctrl_held {
            return WorldPanelDirective::Stay;
        }
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                self.step_selection(-1);
                WorldPanelDirective::Stay
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                self.step_selection(1);
                WorldPanelDirective::Stay
            }
            KeyCode::Enter | KeyCode::NumpadEnter => self.play_selected(sink),
            other => KeypadDigit::from_key(other)
                .map(RosterChoice::from_digit)
                .map_or(WorldPanelDirective::Stay, |choice| self.activate_roster(choice, sink)),
        }
    }

    fn press_creation(&mut self, pointer: ScreenPoint, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective {
        let layout = WorldLayout::new();
        if layout.name_field().contains(pointer) {
            self.draft.focus_name();
            return WorldPanelDirective::Stay;
        }
        if layout.clear_name_button().contains(pointer) {
            self.draft.clear_name();
            return WorldPanelDirective::Stay;
        }
        if layout.size_prev_button().contains(pointer) {
            self.draft.prev_scale();
            return WorldPanelDirective::Stay;
        }
        if layout.size_next_button().contains(pointer) {
            self.draft.next_scale();
            return WorldPanelDirective::Stay;
        }
        if layout.seed_field().contains(pointer) {
            self.draft.focus_seed();
            return WorldPanelDirective::Stay;
        }
        if layout.random_seed_button().contains(pointer) {
            self.draft.reroll_seed(WallEpoch::new().nanos().wrapping_add(17));
            return WorldPanelDirective::Stay;
        }
        if layout.create_button().contains(pointer) {
            return self.commit_draft(sink);
        }
        if layout.create_back_button().contains(pointer) {
            return if self.entries.is_empty() {
                WorldPanelDirective::ReturnToMainMenu
            } else {
                WorldPanelDirective::OpenRoster
            };
        }
        WorldPanelDirective::Stay
    }

    fn handle_creation_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        clipboard: &dyn TextClipboard,
        sink: &mut dyn WorldDirectiveSink,
    ) -> WorldPanelDirective {
        if ctrl_held && code == KeyCode::KeyV {
            let pasted = clipboard.read_text();
            if !pasted.is_empty() {
                self.draft.append_text(&pasted);
            }
            return WorldPanelDirective::Stay;
        }
        match code {
            KeyCode::Backspace => {
                self.draft.backspace();
                WorldPanelDirective::Stay
            }
            KeyCode::Tab => {
                self.draft.toggle_focus();
                WorldPanelDirective::Stay
            }
            KeyCode::ArrowLeft => {
                self.draft.prev_scale();
                WorldPanelDirective::Stay
            }
            KeyCode::ArrowRight => {
                self.draft.next_scale();
                WorldPanelDirective::Stay
            }
            KeyCode::Enter | KeyCode::NumpadEnter => self.commit_draft(sink),
            _ => WorldPanelDirective::Stay,
        }
    }

    fn append_creation_text(&mut self, text: &str) {
        self.draft.append_text(text);
    }

    fn emit_roster(&self, pointer: ScreenPoint, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        WorldRosterNostromo::new(&self.entries, self.selection, &self.active_slug, pointer)
            .emit(frame, target);
    }

    fn emit_creation(&self, pointer: ScreenPoint, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        CreateWorldNostromo::new(&self.draft, pointer).emit(frame, target);
    }
}
