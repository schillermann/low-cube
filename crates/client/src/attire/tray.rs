use glam::Vec3;
use world::{BlockMold, MeshTarget};
use crate::holo_slate::{
    BeveledEdgeSlab, CrystalPlate, EdgeDiodeSlab, GlassSlab, HeaderBandSlab, SlabContour,
};
use crate::menu::{HaloInkTarget, PixelStamp};
use super::burden::{CarryLoad, SatchelBurden, SlotBurden};
use super::compartment::{
    CompartmentBackplate, LegendCompartment, ShowcasedCompartment, SlotPlaque, TalliedCompartment,
    WeightedCompartment,
};
use super::pose::BodyPose;
use super::relic::{HeldRelic, ToolCondition};

const TRAY_SLOTS: usize = 15;

/// Visibility state of the waist satchel inspection tray.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayState {
    Closed,
    Open,
}

/// Immutable waist satchel tray encapsulating stowed items, WASD inspection cursor, and waist-grid rendering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SatchelTray {
    stowed: [u32; HeldRelic::COUNT],
    active_side: f32,
    cursor: usize,
    state: TrayState,
}

impl SatchelTray {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(stowed: [u32; HeldRelic::COUNT], active_side: f32, cursor: usize, state: TrayState) -> Self {
        Self { stowed, active_side, cursor, state }
    }

    pub const fn open(&self) -> bool {
        matches!(self.state, TrayState::Open)
    }

    pub const fn focused_sides(&self) -> (bool, bool) {
        (self.active_side > 0.0, self.active_side < 0.0)
    }

    pub const fn with_open(self, open: bool) -> Self {
        let next_state = if open { TrayState::Open } else { TrayState::Closed };
        Self::new(self.stowed, self.active_side, self.cursor, next_state)
    }

    pub const fn closed(self) -> Self {
        self.with_open(false)
    }

    pub fn focused_on(self, side: f32) -> Self {
        let next_side = if side > 0.0 { 1.0 } else { -1.0 };
        Self::new(self.stowed, next_side, self.cursor, self.state)
    }

    pub fn opened_if_populated(self, side: f32) -> (Self, bool) {
        let (slots, len) = self.packed_slots();
        if len == 0 {
            return (self, false);
        }
        let clamped = self.cursor.min(TRAY_SLOTS - 1);
        let next_cursor = if slots[clamped].free_palm() { 0 } else { clamped };
        let opened = Self::new(self.stowed, self.active_side, next_cursor, TrayState::Open).focused_on(side);
        (opened, true)
    }

    pub fn selected_slot(&self) -> (HeldRelic, usize) {
        let (slots, _) = self.packed_slots();
        let sel = self.cursor.min(TRAY_SLOTS - 1);
        let chosen = slots[sel];
        let rank = slots[..sel].iter().filter(|&&r| r == chosen).count();
        (chosen, rank)
    }

    pub fn selecting_relic(self, relic: HeldRelic) -> Self {
        if !relic.gripped() {
            return self;
        }
        let (slots, len) = self.packed_slots();
        match slots[..len].iter().position(|&r| r == relic) {
            Some(idx) => Self::new(self.stowed, self.active_side, idx, self.state),
            None => self,
        }
    }

    pub const fn count(&self, relic: HeldRelic) -> u32 {
        self.stowed[relic.code() as usize]
    }

    pub fn any_stowed_blocks(&self) -> bool {
        HeldRelic::TRAY_ORDER.iter().any(|&relic| relic.stowed_block() && self.count(relic) > 0)
    }

    fn packed_slots(&self) -> ([HeldRelic; TRAY_SLOTS], usize) {
        let (mut slots, mut len) = ([HeldRelic::EmptyPalm; TRAY_SLOTS], 0usize);
        for relic in HeldRelic::TRAY_ORDER {
            let qty = self.count(relic);
            if qty == 0 {
                continue;
            }
            let copies = if relic.stackable_in_tray() { 1 } else { qty };
            for _ in 0..copies {
                if len < TRAY_SLOTS {
                    slots[len] = relic;
                    len += 1;
                }
            }
        }
        (slots, len)
    }

    pub fn stowed_with(mut self, relic: HeldRelic, count: u32) -> Self {
        if !relic.gripped() {
            return self;
        }
        let idx_code = relic.code() as usize;
        self.stowed[idx_code] = self.stowed[idx_code].saturating_add(count.max(1));
        let (slots, len) = self.packed_slots();
        let next_cursor = slots[..len].iter().position(|&r| r == relic).unwrap_or(self.cursor);
        Self::new(self.stowed, self.active_side, next_cursor, self.state)
    }

    pub const fn taken_stowed(mut self, relic: HeldRelic) -> (Self, bool) {
        let idx = relic.code() as usize;
        if self.stowed[idx] > 0 {
            self.stowed[idx] -= 1;
            (self, true)
        } else {
            (self, false)
        }
    }

    pub fn toggled_open(self) -> Self {
        if self.open() {
            return self.closed();
        }
        let (slots, len) = self.packed_slots();
        let clamped = self.cursor.min(TRAY_SLOTS - 1);
        let next_cursor = if slots[clamped].free_palm() && len > 0 { 0 } else { clamped };
        Self::new(self.stowed, self.active_side, next_cursor, TrayState::Open)
    }

    pub const fn navigated(self, dx: i32, dy: i32) -> (Self, bool) {
        if !self.open() {
            return (self, false);
        }
        let cur = if self.cursor < TRAY_SLOTS { self.cursor } else { TRAY_SLOTS - 1 };
        let (col, row) = (cur % 3, cur / 3);
        let next_cursor = if dy > 0 {
            ((row + 1) % 5) * 3 + col
        } else if dy < 0 {
            ((row + 4) % 5) * 3 + col
        } else if dx > 0 {
            (cur + 1) % TRAY_SLOTS
        } else if dx < 0 {
            (cur + TRAY_SLOTS - 1) % TRAY_SLOTS
        } else {
            cur
        };
        (Self::new(self.stowed, self.active_side, next_cursor, self.state), true)
    }

    pub fn emit_with_burden(
        &self,
        pose: &BodyPose,
        _burden: SatchelBurden,
        condition_at: impl Fn(HeldRelic, usize) -> ToolCondition,
        target: &mut dyn MeshTarget,
    ) {
        if !self.open() {
            return;
        }
        let ((slots, _), eye, tray, mold, sel) = (
            self.packed_slots(),
            pose.eye_origin(),
            pose.view_frame().shifted(0.0, 0.034, 0.60),
            BlockMold::cube(),
            self.cursor.min(TRAY_SLOTS - 1),
        );
        let tablet = tray.shifted(0.0, -0.024, 0.0);
        let contour = SlabContour::expanse(0.215, 0.312);
        HeaderBandSlab::new(
            EdgeDiodeSlab::new(
                BeveledEdgeSlab::new(
                    CrystalPlate::expanse(contour),
                    contour,
                    Vec3::new(0.82, 0.95, 1.0),
                ),
                contour,
                Vec3::new(0.28, 0.88, 1.0),
            ),
            contour,
        )
        .emit(&tablet, target);
        let mut header_ink = HaloInkTarget::daylight(target);
        PixelStamp::new(0.0024, 0.0024, Vec3::new(0.46, 0.96, 1.0))
            .emit_on_frame("INVENTORY", 0.0, 0.288, 0.014, &tablet, &mut header_ink);
        for (i, &item) in slots.iter().enumerate() {
            let (col, row) = (i % 3, i / 3);
            let sx = ((col as f32) - 1.0) * 0.104;
            let sy = (2.0 - (row as f32)) * 0.098;
            let selected = i == sel;
            let sz = if selected { -0.022 } else { 0.0 };
            let rim_col = if selected {
                Vec3::new(0.95, 0.78, 0.24)
            } else if item.gripped() {
                Vec3::new(0.42, 0.27, 0.16)
            } else {
                Vec3::new(0.28, 0.22, 0.17)
            };
            let rank = slots[..i].iter().filter(|&&r| r == item).count();
            let cond = condition_at(item, rank);
            let qty = if item.gripped() {
                if item.stackable_in_tray() { self.count(item) } else { 1 }
            } else {
                0
            };
            let compartment = TalliedCompartment::new(
                ShowcasedCompartment::new(
                    WeightedCompartment::new(
                        CompartmentBackplate::new(selected, item.gripped(), rim_col),
                        SlotBurden::new(item, qty),
                    ),
                    item.worn_figure(mold, cond),
                ),
                eye,
                rim_col,
                qty,
            );
            compartment.emit_slot(&tray.shifted(sx, sy, sz), target);
        }
        let chosen = slots[sel];
        let chosen_rank = slots[..sel].iter().filter(|&&r| r == chosen).count();
        let chosen_qty = if chosen.gripped() {
            if chosen.stackable_in_tray() { self.count(chosen) } else { 1 }
        } else {
            0
        };
        LegendCompartment::with_condition(
            SlotBurden::new(chosen, chosen_qty),
            condition_at(chosen, chosen_rank),
        )
        .emit_slot(&tray.shifted(0.0, -0.284, 0.0), target);
    }
}

impl CarryLoad for SatchelTray {
    fn fold_burden(&self, mut acc: SatchelBurden) -> SatchelBurden {
        for relic in HeldRelic::TRAY_ORDER {
            let qty = self.count(relic);
            if qty > 0 {
                acc = SlotBurden::new(relic, qty).fold_burden(acc);
            }
        }
        acc
    }
}
