use glam::Vec3;
use world::{BlockMold, MeshTarget};
use crate::holo_slate::GlassSlab;
use super::burden::SlotBurden;
use super::compartment::{
    CompartmentBackplate, DossierPlaque, ObsidianWellPlaque, ShowcasedCompartment, SlotPlaque,
    TalliedCompartment, TelemetryPlaque, WeightedCompartment,
};
use super::limb::LimbFrame;
use super::relic::{HeldRelic, ToolCondition, ToolNozzle};
use super::tray::SatchelTray;
use super::tray_lattice::TrayLattice;

/// `GlassSlab` layer painting the 5×3 satchel slot lattice and obsidian dossier plaque onto the handheld glass slab (`3` private fields).
pub(super) struct SatchelManifestSlab<'a, F> {
    tray: &'a SatchelTray,
    context: (Vec3, Vec3, ToolNozzle),
    condition_at: F,
}

impl<'a, F> SatchelManifestSlab<'a, F> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(tray: &'a SatchelTray, context: (Vec3, Vec3, ToolNozzle), condition_at: F) -> Self {
        Self { tray, context, condition_at }
    }
}

impl<F: Fn(HeldRelic, usize) -> ToolCondition> GlassSlab for SatchelManifestSlab<'_, F> {
    fn emit(&self, tablet: &LimbFrame, target: &mut dyn MeshTarget) {
        let (eye, accent, mounted) = self.context;
        let ((slots, _), mold, sel) = (
            self.tray.packed_slots(),
            BlockMold::cube(),
            self.tray.clamped_cursor(),
        );
        let lattice = TrayLattice::landscape();
        for (i, &item) in slots.iter().enumerate() {
            let selected = i == sel;
            let sz = if selected { -0.015 } else { 0.0 };
            let mounted_slot = ToolNozzle::from_attachment(item) == Some(mounted);
            let rim_col = if selected {
                Vec3::new(0.95, 0.78, 0.24)
            } else if mounted_slot || item.suit_slot().is_some() {
                Vec3::new(0.28, 0.96, 0.72)
            } else if item.gripped() {
                Vec3::new(0.42, 0.27, 0.16)
            } else {
                Vec3::new(0.28, 0.22, 0.17)
            };
            let rank = slots[..i].iter().filter(|&&r| r == item).count();
            let cond = (self.condition_at)(item, rank);
            let qty = if item.gripped() {
                if item.stackable_in_tray() { self.tray.count(item) } else { 1 }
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
            compartment.emit_slot(&lattice.slot_on(tablet, i, sz), target);
        }
        let chosen = slots[sel];
        let chosen_rank = slots[..sel].iter().filter(|&&r| r == chosen).count();
        let chosen_qty = if chosen.gripped() {
            if chosen.stackable_in_tray() { self.tray.count(chosen) } else { 1 }
        } else {
            0
        };
        DossierPlaque::new(
            TelemetryPlaque::new(
                ObsidianWellPlaque::new(accent),
                SlotBurden::new(chosen, chosen_qty),
                (self.condition_at)(chosen, chosen_rank),
            ),
            chosen.dossier(),
        )
        .emit_slot(&tablet.shifted(0.0, -0.105, 0.0), target);
    }
}
