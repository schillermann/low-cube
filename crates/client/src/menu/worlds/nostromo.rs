use world::{FactionOrigin, MeshTarget};
use crate::attire::LimbFrame;
use crate::holo_slate::{DaylightInk, SlabInk, TabletInk};
use crate::menu::nostromo_button::{
    point_to_tablet, NostromoButton, NostromoField, NostromoStyle, AMBER, COBALT, HAZARD_RED,
    ICE_BLUE, MUTED_BLUE,
};
use crate::menu::widget::ScreenPoint;
use crate::world_vault::{WorldSlug, WorldSpec};
use super::draft::WorldDraft;
use super::faction_stage::FactionShowcase;
use super::focus::RosterFocus;
use super::layout::WorldLayout;

/// Native 3D 1979 Nostromo MU-TH-UR renderer for the `MY WORLDS` roster page (`4` fields).
pub(super) struct WorldRosterNostromo<'a> {
    entries: &'a [WorldSpec],
    focus: RosterFocus,
    active_slug: &'a WorldSlug,
    pointer: ScreenPoint,
}

impl<'a> WorldRosterNostromo<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        entries: &'a [WorldSpec],
        focus: RosterFocus,
        active_slug: &'a WorldSlug,
        pointer: ScreenPoint,
    ) -> Self {
        Self { entries, focus, active_slug, pointer }
    }

    pub(super) fn emit(self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let layout = WorldLayout::new();
        let total = self.entries.len();
        let (selected_idx, page, delete_armed) = self.focus.transfer(total, |s, p, a| (s, p, a));
        let page_count = total.max(1).div_ceil(WorldLayout::PAGE_SIZE);
        let safe_page = page.min(page_count - 1);
        let start = safe_page * WorldLayout::PAGE_SIZE;

        if total == 0 {
            let (_, y_empty) = point_to_tablet(0.0, 0.16);
            DaylightInk::new(SlabInk::meta(MUTED_BLUE))
                .center("NO SAVED WORLDS YET // CLICK NEW WORLD BELOW", 0.0, y_empty, frame, target);
        } else {
            const CODES: [&str; 4] = ["01", "02", "03", "04"];
            for slot in 0..WorldLayout::PAGE_SIZE {
                let idx = start + slot;
                let Some(spec) = self.entries.get(idx) else {
                    break;
                };
                let chosen = idx == selected_idx;
                let live = spec.same_slug(self.active_slug);
                let bounds = layout.slot_row(slot);
                let style = if chosen { NostromoStyle::Hero } else { NostromoStyle::Command };
                let accent = if live && !chosen { AMBER } else { COBALT };
                let label = spec.roster_button_label(live);
                let btn = NostromoButton::new(CODES[slot], &label, bounds, accent, style);
                let btn = if live { btn.with_badge("LIVE") } else { btn };
                btn.emit(frame, bounds.contains(self.pointer), chosen || live, target);
            }
            if page_count > 1 {
                let prev_b = layout.prev_page_button();
                NostromoButton::new("", "< PREV", prev_b, COBALT, NostromoStyle::Command)
                    .emit(frame, prev_b.contains(self.pointer), false, target);
                let (_, y_page) = point_to_tablet(0.0, -0.26);
                DaylightInk::new(SlabInk::meta(AMBER))
                    .center(&format!("PAGE {} / {}", safe_page + 1, page_count), 0.0, y_page, frame, target);
                let next_b = layout.next_page_button();
                NostromoButton::new("", "NEXT >", next_b, COBALT, NostromoStyle::Command)
                    .emit(frame, next_b.contains(self.pointer), false, target);
            }
        }

        let play_ready = total > 0 && selected_idx < total && !delete_armed;
        let play_b = layout.play_button();
        let play_style = if play_ready { NostromoStyle::Hero } else { NostromoStyle::Command };
        NostromoButton::new("05", "PLAY WORLD", play_b, COBALT, play_style)
            .emit(frame, play_b.contains(self.pointer), play_ready, target);

        let new_b = layout.new_world_button();
        NostromoButton::new("06", "NEW WORLD", new_b, COBALT, NostromoStyle::Command)
            .emit(frame, new_b.contains(self.pointer), false, target);

        let del_b = layout.delete_button();
        let del_label = if delete_armed { "CONFIRM DELETE?" } else { "DELETE WORLD" };
        NostromoButton::new("07", del_label, del_b, HAZARD_RED, NostromoStyle::Hazard)
            .emit(frame, del_b.contains(self.pointer) || delete_armed, delete_armed, target);

        let back_b = layout.roster_back_button();
        NostromoButton::new("08", "BACK", back_b, COBALT, NostromoStyle::Command)
            .emit(frame, back_b.contains(self.pointer), false, target);
    }
}

/// Native 3D Nostromo renderer for the `CREATE WORLD` configurator page (`2` fields).
pub(super) struct CreateWorldNostromo<'a> {
    draft: &'a WorldDraft,
    pointer: ScreenPoint,
}

impl<'a> CreateWorldNostromo<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(draft: &'a WorldDraft, pointer: ScreenPoint) -> Self {
        Self { draft, pointer }
    }

    pub(super) fn emit(self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let layout = WorldLayout::new();
        if self.draft.options_open() {
            self.emit_world_options(layout, frame, target);
        } else {
            self.emit_faction_showcase(layout, frame, target);
        }

        let create_b = layout.create_button();
        NostromoButton::new("", "CREATE WORLD", create_b, COBALT, NostromoStyle::Hero)
            .emit(frame, create_b.contains(self.pointer), true, target);

        let opt_b = layout.options_button();
        let opt_label = if self.draft.options_open() { "FACTION VIEW" } else { "WORLD OPTIONS" };
        let opt_accent = if self.draft.options_open() { AMBER } else { COBALT };
        NostromoButton::new("", opt_label, opt_b, opt_accent, NostromoStyle::Command)
            .emit(frame, opt_b.contains(self.pointer), self.draft.options_open(), target);

        let back_b = layout.create_back_button();
        NostromoButton::new("", "BACK", back_b, COBALT, NostromoStyle::Command)
            .emit(frame, back_b.contains(self.pointer), false, target);
    }

    fn emit_faction_showcase(
        &self,
        layout: WorldLayout,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        let selected = self.draft.faction();
        for (slot, faction) in FactionOrigin::all().into_iter().enumerate() {
            let bounds = layout.faction_button(slot);
            let active = faction == selected;
            let style = if active { NostromoStyle::Hero } else { NostromoStyle::Command };
            let accent = if active { AMBER } else { COBALT };
            NostromoButton::new("", faction.tag(), bounds, accent, style)
                .emit(frame, bounds.contains(self.pointer), active, target);
        }
        let summary = self.draft.options_summary();
        FactionShowcase::new(selected, layout.showcase_panel(), &summary).emit(frame, target);
    }

    fn emit_world_options(
        &self,
        layout: WorldLayout,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        let selected = self.draft.faction();
        let (_, fy) = point_to_tablet(0.0, 0.44);
        let header = format!("WORLD OPTIONS // {} ({})", selected.tag(), selected.spawn_caption());
        DaylightInk::new(SlabInk::meta(AMBER)).center(&header, 0.0, fy, frame, target);

        let (nx, ny) = point_to_tablet(-0.13, 0.38);
        DaylightInk::new(SlabInk::meta(MUTED_BLUE)).center("WORLD NAME", nx, ny, frame, target);
        NostromoField::new(layout.name_field(), &self.draft.name_caption(), self.draft.name_focused())
            .emit(COBALT, ICE_BLUE, frame, target);
        let clear_b = layout.clear_name_button();
        NostromoButton::new("", "CLEAR", clear_b, HAZARD_RED, NostromoStyle::Hazard)
            .emit(frame, clear_b.contains(self.pointer), false, target);

        let (_, sy) = point_to_tablet(0.0, 0.16);
        DaylightInk::new(SlabInk::meta(MUTED_BLUE)).center("WORLD SIZE", 0.0, sy, frame, target);
        let prev_b = layout.size_prev_button();
        NostromoButton::new("", "<", prev_b, COBALT, NostromoStyle::Command)
            .emit(frame, prev_b.contains(self.pointer), false, target);
        let size_b = layout.size_readout();
        NostromoButton::new("", &self.draft.size_banner(), size_b, COBALT, NostromoStyle::Hero)
            .emit(frame, size_b.contains(self.pointer), true, target);
        let next_b = layout.size_next_button();
        NostromoButton::new("", ">", next_b, COBALT, NostromoStyle::Command)
            .emit(frame, next_b.contains(self.pointer), false, target);

        let (sx, sdy) = point_to_tablet(-0.17, -0.06);
        DaylightInk::new(SlabInk::meta(MUTED_BLUE)).center("WORLD SEED", sx, sdy, frame, target);
        NostromoField::new(layout.seed_field(), &self.draft.seed_caption(), self.draft.seed_focused())
            .emit(COBALT, ICE_BLUE, frame, target);
        let rand_b = layout.random_seed_button();
        NostromoButton::new("", "RANDOM", rand_b, AMBER, NostromoStyle::Command)
            .emit(frame, rand_b.contains(self.pointer), false, target);
    }
}
