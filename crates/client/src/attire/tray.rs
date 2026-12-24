use glam::Vec3;
use world::MeshTarget;
use crate::holo_slate::{CubeLogoSlab, GlassSlab, HandheldGlassSlab, PresentedSlab, SlabContour, SlabLayers};
use super::burden::{CarryLoad, SatchelBurden, SlotBurden};
use super::inventory_slab::{InventoryFooterSlab, InventoryHeaderSlab};
use super::pose::{BodyPose, TabletPresentation};
use super::relic::{HeldRelic, ToolCondition, ToolNozzle};
use super::suit_rig_slab::{SuitRigOps, SuitRigSlab};
use super::tray_lattice::TrayLattice;
use super::tray_manifest::SatchelManifestSlab;
use super::EvaAttire;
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

    pub const fn suit_rig(&self) -> world::SuitRig {
        self.state.rig_view().rig()
    }

    pub const fn eva_suit_tab(&self) -> bool {
        self.state.rig_view().tab().eva_suit()
    }

    pub const fn with_suit_rig(self, rig: world::SuitRig) -> Self {
        let next = self.state.with_rig_view(self.state.rig_view().with_rig(rig));
        Self::new(self.stowed, self.active_side, self.cursor, next)
    }

    pub const fn with_tab_key(self, code: winit::keyboard::KeyCode) -> Option<Self> {
        use winit::keyboard::KeyCode;
        let next_view = match code {
            KeyCode::Tab => self.state.rig_view().toggled_tab(),
            KeyCode::Digit1 | KeyCode::Numpad1 => self.state.rig_view().with_tab(super::tray_state::InventoryTab::Cargo),
            KeyCode::Digit2 | KeyCode::Numpad2 => self.state.rig_view().with_tab(super::tray_state::InventoryTab::EvaSuit),
            _ => return None,
        };
        Some(Self::new(self.stowed, self.active_side, self.cursor, self.state.with_rig_view(next_view)))
    }

    pub fn equip_suit_relic(self, relic: HeldRelic) -> (Self, bool) {
        let (stowed, view, ok) = SuitRigOps::equip_relic(self.stowed, self.state.rig_view(), relic);
        (Self::new(stowed, self.active_side, self.cursor, self.state.with_rig_view(view)), ok)
    }

    pub fn toggle_selected_suit_slot(self) -> (Self, bool) {
        let (stowed, view, ok) = SuitRigOps::toggle_selected_slot(self.stowed, self.state.rig_view());
        (Self::new(stowed, self.active_side, self.cursor, self.state.with_rig_view(view)), ok)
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

    pub(super) const fn clamped_cursor(&self) -> usize {
        if self.cursor < TRAY_SLOTS { self.cursor } else { TRAY_SLOTS - 1 }
    }

    pub(super) fn packed_slots(&self) -> ([HeldRelic; TRAY_SLOTS], usize) {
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

    pub fn navigated(self, dx: i32, dy: i32) -> (Self, bool) {
        if !self.open() {
            return (self, false);
        }
        if self.eva_suit_tab() {
            let mut view = self.state.rig_view();
            if dy != 0 {
                view = view.stepped_slot(dy);
            }
            if dx != 0 {
                view = view.turned_avatar(dx);
            }
            return (Self::new(self.stowed, self.active_side, self.cursor, self.state.with_rig_view(view)), true);
        }
        let next_cursor = TrayLattice::landscape().stepped(self.cursor, dx, dy);
        (Self::new(self.stowed, self.active_side, next_cursor, self.state), true)
    }

    pub fn emit_with_burden(
        &self,
        pose: &BodyPose,
        attire: EvaAttire,
        canvas: crate::menu::AspectCanvas,
        mounted: ToolNozzle,
        condition_at: impl Fn(HeldRelic, usize) -> ToolCondition,
        target: &mut dyn MeshTarget,
    ) {
        if !self.state.tablet_visible() {
            return;
        }
        let contour = SlabContour::handheld();
        let accent = Vec3::new(0.28, 0.88, 1.0);
        let view = self.state.rig_view();
        let tab = view.tab();
        let glass = HandheldGlassSlab::expanse(accent);
        let header = InventoryHeaderSlab::with_tab(contour, accent, tab);
        let logo = CubeLogoSlab::top_right(contour);
        let footer = InventoryFooterSlab::with_tab(contour, tab);
        if tab.eva_suit() {
            let stowed_gear = (
                self.count(HeldRelic::MagBoots),
                self.count(HeldRelic::EvaJetpack),
                self.count(HeldRelic::GCompressionVest),
            );
            let rig_slab = SuitRigSlab::new(contour, attire, view, stowed_gear);
            let layers: [&dyn GlassSlab; 5] = [&glass, &header, &logo, &footer, &rig_slab];
            let slab = SlabLayers::new(&layers);
            PresentedSlab::new(&slab, self.state.satchel_presentation())
                .present_for(&pose.view_frame(), canvas, target);
        } else {
            let manifest = SatchelManifestSlab::new(self, (pose.eye_origin(), accent, mounted), condition_at);
            let layers: [&dyn GlassSlab; 5] = [&glass, &header, &logo, &footer, &manifest];
            let slab = SlabLayers::new(&layers);
            PresentedSlab::new(&slab, self.state.satchel_presentation())
                .present_for(&pose.view_frame(), canvas, target);
        }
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
