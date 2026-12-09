use glam::Vec3;
use world::{BlockMold, MeshTarget};
use crate::holo_slate::{
    BeveledEdgeSlab, CrystalPlate, EdgeDiodeSlab, GlassSlab, SlabContour,
    SteadyInkTarget, SteadyPaneTarget, SteadyRadianceTarget,
};
use super::burden::{CarryLoad, SatchelBurden, SlotBurden};
use super::compartment::{
    CompartmentBackplate, DossierPlaque, ObsidianWellPlaque, ShowcasedCompartment, SlotPlaque,
    TalliedCompartment, TelemetryPlaque, WeightedCompartment,
};
use super::inventory_slab::{InventoryEmblemSlab, InventoryFooterSlab, InventoryHeaderSlab};
use super::pose::{BodyPose, LiftedTabletFrame, ReadingTabletFrame, TabletFrame, TabletPresentation};
use super::relic::{HeldRelic, ToolCondition};
use super::tray_lattice::TrayLattice;
pub use super::tray_state::TrayState;

const TRAY_SLOTS: usize = TrayLattice::landscape().capacity();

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
        self.state.open()
    }

    pub const fn tablet_visible(&self) -> bool {
        self.state.tablet_visible()
    }

    pub const fn arm_presentation(&self) -> TabletPresentation {
        self.state.arm_presentation()
    }

    pub fn step_tablet(self, dt: f32) -> Self {
        Self::new(self.stowed, self.active_side, self.cursor, self.state.step(dt))
    }

    pub const fn with_external_tablet(self, external: TabletPresentation) -> Self {
        Self::new(self.stowed, self.active_side, self.cursor, self.state.with_external(external))
    }

    pub const fn focused_sides(&self) -> (bool, bool) {
        (self.active_side > 0.0, self.active_side < 0.0)
    }

    pub const fn with_open(self, open: bool) -> Self {
        Self::new(self.stowed, self.active_side, self.cursor, self.state.with_open(open))
    }

    pub const fn closed(self) -> Self {
        self.with_open(false)
    }

    pub const fn cleared_closed(self) -> Self {
        Self::new([0; HeldRelic::COUNT], self.active_side, 0, TrayState::stowed())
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
        let opened = Self::new(self.stowed, self.active_side, next_cursor, self.state.with_open(true)).focused_on(side);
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
        Self::new(self.stowed, self.active_side, next_cursor, self.state.with_open(true))
    }

    pub const fn navigated(self, dx: i32, dy: i32) -> (Self, bool) {
        if !self.open() {
            return (self, false);
        }
        let next_cursor = TrayLattice::landscape().stepped(self.cursor, dx, dy);
        (Self::new(self.stowed, self.active_side, next_cursor, self.state), true)
    }

    pub fn emit_with_burden(
        &self,
        pose: &BodyPose,
        _burden: SatchelBurden,
        condition_at: impl Fn(HeldRelic, usize) -> ToolCondition,
        target: &mut dyn MeshTarget,
    ) {
        if !self.state.tablet_visible() {
            return;
        }
        let mut glass = SteadyInkTarget::new(SteadyPaneTarget::new(
            SteadyRadianceTarget::new(target),
        ));
        let target: &mut dyn MeshTarget = &mut glass;
        let tablet = LiftedTabletFrame::new(
            ReadingTabletFrame::new(pose.view_frame(), Vec3::new(0.0, 0.008, 0.72)),
            self.state.satchel_presentation(),
        )
        .frame();
        let ((slots, _), eye, mold, sel) = (
            self.packed_slots(),
            pose.eye_origin(),
            BlockMold::cube(),
            self.cursor.min(TRAY_SLOTS - 1),
        );
        let contour = SlabContour::expanse(0.270, 0.248);
        let accent = Vec3::new(0.28, 0.88, 1.0);
        InventoryFooterSlab::new(
            InventoryEmblemSlab::new(
                InventoryHeaderSlab::new(
                    EdgeDiodeSlab::new(
                        BeveledEdgeSlab::new(
                            CrystalPlate::expanse(contour),
                            contour,
                            Vec3::new(0.82, 0.95, 1.0),
                        ),
                        contour,
                        accent,
                    ),
                    contour,
                    accent,
                ),
                contour,
                accent,
            ),
            contour,
        )
        .emit(&tablet, target);
        let lattice = TrayLattice::landscape();
        for (i, &item) in slots.iter().enumerate() {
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
            compartment.emit_slot(&lattice.slot_on(&tablet, i, sz), target);
        }
        let chosen = slots[sel];
        let chosen_rank = slots[..sel].iter().filter(|&&r| r == chosen).count();
        let chosen_qty = if chosen.gripped() {
            if chosen.stackable_in_tray() { self.count(chosen) } else { 1 }
        } else {
            0
        };
        DossierPlaque::new(
            TelemetryPlaque::new(
                ObsidianWellPlaque::new(accent),
                SlotBurden::new(chosen, chosen_qty),
                condition_at(chosen, chosen_rank),
            ),
            chosen.dossier(),
        )
        .emit_slot(&tablet.shifted(0.0, -0.156, 0.0), target);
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
