mod contract;
mod draft;
mod faction_stage;
mod focus;
mod layout;
mod nostromo;
mod saved;

use winit::keyboard::KeyCode;
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::menu::clipboard::TextClipboard;
use crate::menu::nostromo_button::KeypadDigit;
use crate::menu::pause_panel::MenuPosture;
use crate::menu::terminal_dossier::MissionBrief;
use crate::menu::widget::ScreenPoint;
use crate::world_vault::{WallEpoch, WorldSlug, WorldSpec};
pub use self::contract::{
    WorldCatalog, WorldControls, WorldDirectiveSink, WorldPanel, WorldPanelDirective,
    WorldSessionLink, WorldStageView,
};
use self::draft::{DraftOutcome, WorldDraft};
use self::focus::RosterFocus;
use self::layout::RosterChoice;
pub use self::layout::WorldLayout;
use self::nostromo::{CreateWorldNostromo, WorldRosterNostromo};
pub use self::saved::SavedWorldStudio;

/// Pure in-memory `MY WORLDS` roster and `CREATE WORLD` configurator studio (`4` fields, zero I/O).
pub struct WorldStudio {
    entries: Vec<WorldSpec>,
    active_slug: WorldSlug,
    focus: RosterFocus,
    draft: WorldDraft,
}

impl WorldStudio {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        entries: Vec<WorldSpec>,
        active_slug: WorldSlug,
        focus: RosterFocus,
        draft: WorldDraft,
    ) -> Self {
        Self { entries, active_slug, focus, draft }
    }

    pub fn seeded(entries: Vec<WorldSpec>) -> Self {
        let next_ordinal = entries.len() + 1;
        Self::new(
            entries,
            WorldSlug::absent(),
            RosterFocus::origin(),
            WorldDraft::fresh(next_ordinal, WallEpoch::new().nanos()),
        )
    }

    #[cfg(test)]
    pub fn empty() -> Self {
        Self::seeded(Vec::new())
    }

    fn commit_draft(&mut self, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective {
        let minted = self.draft.mint_spec(self.entries.len() + 1, WallEpoch::new().nanos());
        let saved = sink.create_and_enter(minted);
        self.active_slug = saved.slug().clone();
        self.entries.retain(|w| !w.same_slug(saved.slug()));
        self.entries.insert(0, saved);
        self.focus = RosterFocus::origin();
        WorldPanelDirective::CloseIntoWorld
    }

    fn enter_at(&mut self, idx: usize, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective {
        if idx >= self.entries.len() {
            return WorldPanelDirective::Stay;
        }
        let spec = self.entries.remove(idx);
        self.active_slug = spec.slug().clone();
        self.entries.insert(0, spec.clone());
        self.focus = RosterFocus::origin();
        sink.enter_existing(spec);
        WorldPanelDirective::CloseIntoWorld
    }

    fn play_selected(&mut self, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective {
        let Some((idx, _)) = self.focus.selected_in(&self.entries) else {
            return WorldPanelDirective::Stay;
        };
        self.enter_at(idx, sink)
    }

    fn delete_selected(&mut self, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective {
        let (next_focus, confirmed) = self.focus.arm_or_confirm_delete(self.entries.len());
        self.focus = next_focus;
        if !confirmed {
            return WorldPanelDirective::Stay;
        }
        if let Some((_, spec)) = self.focus.selected_in(&self.entries).map(|(i, s)| (i, s.clone())) {
            let slug = spec.slug().clone();
            let was_active = spec.same_slug(&self.active_slug);
            if was_active {
                self.active_slug = WorldSlug::absent();
            }
            self.entries.retain(|w| !w.same_slug(&slug));
            self.focus = self.focus.clamped(self.entries.len());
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
        match choice {
            RosterChoice::Slot(slot) => {
                self.focus = self.focus.select_slot(slot, total);
                WorldPanelDirective::Stay
            }
            RosterChoice::PrevPage => {
                self.focus = self.focus.prev_page(total);
                WorldPanelDirective::Stay
            }
            RosterChoice::NextPage => {
                self.focus = self.focus.next_page(total);
                WorldPanelDirective::Stay
            }
            RosterChoice::Play => self.play_selected(sink),
            RosterChoice::NewWorld => {
                self.focus = self.focus.disarmed();
                self.prepare_new_draft();
                WorldPanelDirective::OpenCreation
            }
            RosterChoice::Delete => self.delete_selected(sink),
            RosterChoice::Back => {
                self.focus = self.focus.disarmed();
                WorldPanelDirective::ReturnToMainMenu
            }
            RosterChoice::Unmatched => {
                self.focus = self.focus.disarmed();
                WorldPanelDirective::Stay
            }
        }
    }
    fn settle_draft(
        &mut self,
        outcome: DraftOutcome,
        sink: &mut dyn WorldDirectiveSink,
    ) -> WorldPanelDirective {
        match outcome {
            DraftOutcome::Stay => WorldPanelDirective::Stay,
            DraftOutcome::Commit => self.commit_draft(sink),
            DraftOutcome::Back if self.entries.is_empty() => WorldPanelDirective::ReturnToMainMenu,
            DraftOutcome::Back => WorldPanelDirective::OpenRoster,
        }
    }
}

impl WorldCatalog for WorldStudio {
    fn empty_roster(&self) -> bool {
        self.entries.is_empty()
    }

    fn title_posture(&self) -> MenuPosture {
        match self.entries.first() {
            Some(recent) => MenuPosture::ReturningTitle(recent.continue_badge()),
            None => MenuPosture::FreshArrival,
        }
    }

    fn replace_roster(&mut self, entries: Vec<WorldSpec>) {
        self.entries = entries;
        self.focus = self.focus.clamped(self.entries.len());
    }

    fn prepare_new_draft(&mut self) {
        self.draft = WorldDraft::fresh(self.entries.len() + 1, WallEpoch::new().nanos());
    }
}

impl WorldSessionLink for WorldStudio {
    fn mark_active_world(&mut self, slug: WorldSlug) {
        self.active_slug = slug;
    }

    fn clear_active_world(&mut self) {
        self.active_slug = WorldSlug::absent();
    }

    fn disarm_delete(&mut self) -> bool {
        let (next, was_armed) = self.focus.disarm(self.entries.len());
        self.focus = next;
        was_armed
    }

    fn enter_recent(&mut self, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective {
        self.enter_at(0, sink)
    }
}

impl WorldControls for WorldStudio {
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
        let total = self.entries.len();
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                self.focus = self.focus.stepped(-1, total);
                WorldPanelDirective::Stay
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                self.focus = self.focus.stepped(1, total);
                WorldPanelDirective::Stay
            }
            KeyCode::Delete => self.delete_selected(sink),
            KeyCode::Enter | KeyCode::NumpadEnter => self.activate_roster(self.focus.enter_choice(total), sink),
            other => KeypadDigit::from_key(other)
                .map(RosterChoice::from_digit)
                .map_or(WorldPanelDirective::Stay, |choice| self.activate_roster(choice, sink)),
        }
    }

    fn press_creation(&mut self, pointer: ScreenPoint, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective {
        let outcome = self.draft.press_pointer(pointer);
        self.settle_draft(outcome, sink)
    }

    fn handle_creation_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        clipboard: &dyn TextClipboard,
        sink: &mut dyn WorldDirectiveSink,
    ) -> WorldPanelDirective {
        let outcome = self.draft.handle_key(code, ctrl_held, clipboard);
        self.settle_draft(outcome, sink)
    }

    fn append_creation_text(&mut self, text: &str) {
        self.draft.append_text(text);
    }
}

impl WorldStageView for WorldStudio {
    fn emit_roster(&self, pointer: ScreenPoint, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        WorldRosterNostromo::new(&self.entries, self.focus, &self.active_slug, pointer)
            .emit(frame, target);
    }

    fn emit_creation(&self, pointer: ScreenPoint, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        CreateWorldNostromo::new(&self.draft, pointer).emit(frame, target);
    }

    fn mission_brief(&self) -> MissionBrief {
        let chosen = self
            .entries
            .iter()
            .find(|w| w.same_slug(&self.active_slug))
            .or_else(|| self.entries.first());
        match chosen {
            Some(spec) => {
                let (sector, terrain) = spec.dossier_summary();
                MissionBrief::new(sector, terrain, self.entries.len(), "SOLITARY LINK".to_string())
            }
            None => MissionBrief::new(
                "UNASSIGNED".to_string(),
                "READY TO GENERATE".to_string(),
                0,
                "SOLITARY LINK".to_string(),
            ),
        }
    }
}
