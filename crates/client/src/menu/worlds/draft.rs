use winit::keyboard::KeyCode;
use world::FactionOrigin;
use crate::menu::clipboard::TextClipboard;
use crate::menu::widget::ScreenPoint;
use crate::world_vault::{ScaleTier, SeedPhrase, WallEpoch, WorldSpec, WorldTitle};
use super::layout::WorldLayout;

/// Polymorphic interaction outcome returned by `WorldDraft` form handling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DraftOutcome {
    Stay,
    Commit,
    Back,
}

/// Active view and keyboard focus on the `CREATE WORLD` configurator screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreationFocus {
    FactionShowcase,
    NameField,
    SeedField,
}

/// Immutable cosmos draft parameters grouped to keep `WorldDraft` within 4 fields (`3` fields).
#[derive(Clone, Debug)]
struct DraftCosmos {
    tier: ScaleTier,
    phrase: SeedPhrase,
    faction: FactionOrigin,
}

impl DraftCosmos {
    const fn new(tier: ScaleTier, phrase: SeedPhrase, faction: FactionOrigin) -> Self {
        Self { tier, phrase, faction }
    }
}

/// Pure domain form state for configuring a new player world (`3` fields).
#[derive(Clone, Debug)]
pub struct WorldDraft {
    title: WorldTitle,
    cosmos: DraftCosmos,
    focus: CreationFocus,
}

impl WorldDraft {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        title: WorldTitle,
        tier: ScaleTier,
        phrase: SeedPhrase,
        focus: CreationFocus,
    ) -> Self {
        Self { title, cosmos: DraftCosmos::new(tier, phrase, FactionOrigin::Utn), focus }
    }

    pub fn fresh(ordinal: usize, entropy: u64) -> Self {
        Self::new(
            WorldTitle::numbered(ordinal),
            ScaleTier::moonlet(),
            SeedPhrase::rolled(entropy),
            CreationFocus::FactionShowcase,
        )
    }

    pub const fn faction(&self) -> FactionOrigin {
        self.cosmos.faction
    }

    pub const fn options_open(&self) -> bool {
        !matches!(self.focus, CreationFocus::FactionShowcase)
    }

    pub fn select_faction(&mut self, faction: FactionOrigin) {
        self.cosmos.faction = faction;
    }

    pub fn toggle_options(&mut self) {
        self.focus = if self.options_open() {
            CreationFocus::FactionShowcase
        } else {
            CreationFocus::NameField
        };
    }

    pub fn close_options(&mut self) {
        self.focus = CreationFocus::FactionShowcase;
    }

    pub fn focus_name(&mut self) {
        self.focus = CreationFocus::NameField;
    }

    pub fn focus_seed(&mut self) {
        self.focus = CreationFocus::SeedField;
    }

    pub fn toggle_focus(&mut self) {
        self.focus = match self.focus {
            CreationFocus::FactionShowcase | CreationFocus::SeedField => CreationFocus::NameField,
            CreationFocus::NameField => CreationFocus::SeedField,
        };
    }

    pub const fn name_focused(&self) -> bool {
        matches!(self.focus, CreationFocus::NameField)
    }

    pub const fn seed_focused(&self) -> bool {
        matches!(self.focus, CreationFocus::SeedField)
    }

    pub fn clear_name(&mut self) {
        self.title = WorldTitle::new(String::new());
        self.focus = CreationFocus::NameField;
    }

    pub fn reroll_seed(&mut self, entropy: u64) {
        self.cosmos.phrase = SeedPhrase::rolled(entropy);
        self.focus = CreationFocus::SeedField;
    }

    pub fn prev_scale(&mut self) {
        self.cosmos.tier = self.cosmos.tier.prev();
    }

    pub fn next_scale(&mut self) {
        self.cosmos.tier = self.cosmos.tier.next();
    }

    pub fn size_banner(&self) -> String {
        self.cosmos.tier.banner()
    }

    pub fn name_caption(&self) -> String {
        self.title.field_caption(self.name_focused())
    }

    pub fn seed_caption(&self) -> String {
        self.cosmos.phrase.field_caption(self.seed_focused())
    }

    pub fn options_summary(&self) -> String {
        format!(
            "WORLD: {} // {} // SEED: {}",
            self.title.field_caption(false),
            self.cosmos.tier.banner(),
            self.cosmos.phrase.field_caption(false),
        )
    }

    pub fn backspace(&mut self) {
        match self.focus {
            CreationFocus::FactionShowcase => {}
            CreationFocus::NameField => self.title = self.title.popped(),
            CreationFocus::SeedField => self.cosmos.phrase = self.cosmos.phrase.popped(),
        }
    }

    pub fn append_text(&mut self, raw: &str) {
        match self.focus {
            CreationFocus::FactionShowcase => {}
            CreationFocus::NameField => self.title = self.title.appended(raw),
            CreationFocus::SeedField => self.cosmos.phrase = self.cosmos.phrase.appended(raw),
        }
    }

    pub(super) fn press_pointer(&mut self, pointer: ScreenPoint) -> DraftOutcome {
        let layout = WorldLayout::new();
        if layout.create_button().contains(pointer) {
            return DraftOutcome::Commit;
        }
        if layout.options_button().contains(pointer) {
            self.toggle_options();
            return DraftOutcome::Stay;
        }
        if layout.create_back_button().contains(pointer) {
            if self.options_open() {
                self.close_options();
                return DraftOutcome::Stay;
            }
            return DraftOutcome::Back;
        }
        if !self.options_open() {
            for (slot, faction) in FactionOrigin::all().into_iter().enumerate() {
                if layout.faction_button(slot).contains(pointer) {
                    self.select_faction(faction);
                    return DraftOutcome::Stay;
                }
            }
            return DraftOutcome::Stay;
        }
        if layout.name_field().contains(pointer) {
            self.focus_name();
        } else if layout.clear_name_button().contains(pointer) {
            self.clear_name();
        } else if layout.size_prev_button().contains(pointer) {
            self.prev_scale();
        } else if layout.size_next_button().contains(pointer) {
            self.next_scale();
        } else if layout.seed_field().contains(pointer) {
            self.focus_seed();
        } else if layout.random_seed_button().contains(pointer) {
            self.reroll_seed(WallEpoch::new().nanos().wrapping_add(17));
        }
        DraftOutcome::Stay
    }

    pub(super) fn handle_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        clipboard: &dyn TextClipboard,
    ) -> DraftOutcome {
        if !self.options_open() {
            match code {
                KeyCode::ArrowLeft | KeyCode::ArrowUp => self.cosmos.faction = self.cosmos.faction.prev(),
                KeyCode::ArrowRight | KeyCode::ArrowDown => self.cosmos.faction = self.cosmos.faction.next(),
                KeyCode::Tab => self.toggle_options(),
                KeyCode::Enter | KeyCode::NumpadEnter => return DraftOutcome::Commit,
                _ => {}
            }
            return DraftOutcome::Stay;
        }
        if ctrl_held && code == KeyCode::KeyV {
            let pasted = clipboard.read_text();
            if !pasted.is_empty() {
                self.append_text(&pasted);
            }
            return DraftOutcome::Stay;
        }
        match code {
            KeyCode::Backspace => self.backspace(),
            KeyCode::Tab => self.toggle_focus(),
            KeyCode::ArrowUp => self.cosmos.faction = self.cosmos.faction.prev(),
            KeyCode::ArrowDown => self.cosmos.faction = self.cosmos.faction.next(),
            KeyCode::ArrowLeft => self.prev_scale(),
            KeyCode::ArrowRight => self.next_scale(),
            KeyCode::Enter | KeyCode::NumpadEnter => return DraftOutcome::Commit,
            _ => {}
        }
        DraftOutcome::Stay
    }

    pub fn mint_spec(&self, fallback_ordinal: usize, fallback_entropy: u64) -> WorldSpec {
        let title = self.title.resolved(fallback_ordinal);
        let slug = title.derive_slug();
        let phrase = self.cosmos.phrase.resolved(fallback_entropy);
        WorldSpec::with_faction(slug, title, self.cosmos.tier, phrase, self.cosmos.faction)
    }
}
