mod intake;
mod palms;
mod temper;
mod transfer;

use glam::Vec3;
use world::{BlockMold, MeshTarget, ModuleSpec, PalmMolds, PlanetaryWorld};
use super::burden::{CarryLoad, JoinedLoad, SatchelBurden};
use super::pose::{BodyPose, TabletPresentation};
use super::relic::{HeldRelic, ToolNozzle};
#[cfg(test)]
use super::relic::ToolCondition;
use super::sight::{CameraMount, TripodMount};
use super::tray::{SatchelTray, TrayState};
use super::EvaAttire;
use self::intake::SatchelIntake;
use self::palms::PalmStack;
use self::temper::SatchelTemper;
use self::transfer::SatchelTransfer;

/// Shared EVA satchel inventory with stowed storage, WASD inspection grid, palm molds, and tool state (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeltSatchel {
    palms: PalmStack,
    tray: SatchelTray,
    tripod: TripodMount,
    temper: SatchelTemper,
}

impl BeltSatchel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(palms: PalmStack, tray: SatchelTray, tripod: TripodMount, temper: SatchelTemper) -> Self {
        Self { palms, tray, tripod, temper }
    }

    pub const fn empty() -> Self {
        Self::new(
            PalmStack::new(0, 0, PalmMolds::cubes()),
            SatchelTray::new([0; HeldRelic::COUNT], 1.0, 0, TrayState::stowed()),
            TripodMount::Unmounted,
            SatchelTemper::empty(),
        )
    }

    pub fn with_stowed_relic(self, relic: HeldRelic, count: u32) -> Self {
        if count == 0 {
            return self;
        }
        Self::new(self.palms, self.tray.stowed_with(relic, count), self.tripod, self.temper)
    }

    pub fn apply_manifest(self, manifest: world::SatchelManifest, attire: EvaAttire) -> (Self, EvaAttire) {
        let (p, t, tm, next_attire) = SatchelIntake::new(self.palms, self.tray, self.temper)
            .apply_manifest(manifest, attire);
        (Self::new(p, t, self.tripod, tm), next_attire)
    }

    pub const fn mounted_nozzle(&self) -> ToolNozzle { self.temper.mounted_nozzle() }
    pub const fn with_nozzle(self, nozzle: ToolNozzle) -> Self {
        Self::new(self.palms, self.tray, self.tripod, self.temper.with_nozzle(nozzle))
    }
    pub const fn nozzle_spin(&self) -> f32 { self.temper.nozzle_spin() }
    pub const fn with_nozzle_spin(self, spin: f32) -> Self {
        Self::new(self.palms, self.tray, self.tripod, self.temper.with_nozzle_spin(spin))
    }
    pub fn survivor_manifest(&self, attire: EvaAttire) -> world::SatchelManifest {
        SatchelIntake::new(self.palms, self.tray, self.temper).to_manifest(attire)
    }

    pub const fn open(&self) -> bool { self.tray.open() }
    pub const fn suit_rig(&self) -> world::SuitRig { self.tray.suit_rig() }
    pub const fn handle_tab_key(self, code: winit::keyboard::KeyCode) -> Option<Self> {
        match self.tray.with_tab_key(code) {
            Some(next) => Some(Self::new(self.palms, next, self.tripod, self.temper)),
            None => None,
        }
    }
    pub const fn tablet_visible(&self) -> bool { self.tray.tablet_visible() }
    pub const fn arm_presentation(&self) -> TabletPresentation { self.tray.arm_presentation() }
    pub fn step_tablet(self, dt: f32) -> Self { Self::new(self.palms, self.tray.step_tablet(dt), self.tripod, self.temper) }
    pub const fn with_external_tablet(self, tablet: TabletPresentation) -> Self {
        Self::new(self.palms, self.tray.with_external_tablet(tablet), self.tripod, self.temper)
    }
    pub const fn with_open(self, open: bool) -> Self { Self::new(self.palms, self.tray.with_open(open), self.tripod, self.temper) }
    pub const fn mold_on_side(&self, side: f32) -> BlockMold { self.palms.mold_on(side) }
    #[cfg(test)]
    pub const fn palm_molds(&self) -> PalmMolds { self.palms.palm_molds() }
    pub fn wardrobe_molds(&self, attire: EvaAttire) -> PalmMolds {
        self.temper.wardrobe_molds(self.palms.palm_molds(), attire)
    }
    #[cfg(test)]
    pub const fn hand_condition(&self, side: f32, attire: EvaAttire) -> ToolCondition {
        self.temper.palm_condition(side, attire.hand_pair(side).0)
    }

    pub fn selected_construct_block(&self, attire: EvaAttire) -> Option<(HeldRelic, BlockMold)> {
        SatchelTransfer::new(self.palms, self.tray, self.temper).selected_construct_block(attire)
    }

    pub fn selected_holo_relic(&self, attire: EvaAttire) -> Option<(HeldRelic, BlockMold)> {
        SatchelTransfer::new(self.palms, self.tray, self.temper).selected_holo_relic(attire)
    }

    pub fn active_preview_mold(&self, attire: EvaAttire, pending_side: f32) -> Option<(f32, BlockMold)> {
        if self.tray.open() {
            return None;
        }
        if pending_side != 0.0 {
            let (hand, _) = attire.hand_pair(pending_side);
            if hand.placeable_block() {
                return Some((pending_side, self.palms.mold_on(pending_side).in_medium(hand.block_medium())));
            }
        }
        let (right, left) = attire.held_pair();
        if right.placeable_block() || left.placeable_block() || right == HeldRelic::RigWrench || left == HeldRelic::RigWrench {
            let side = if right.placeable_block() || right == HeldRelic::RigWrench { 1.0 } else { -1.0 };
            return self.selected_construct_block(attire).map(|(_, mold)| (side, mold));
        }
        None
    }

    pub const fn camera_mount(&self, attire: EvaAttire) -> CameraMount {
        let mount = self.palms.camera_mount(attire);
        if matches!(mount, CameraMount::Handheld(_)) {
            mount
        } else if let Some(sight) = self.tripod.placed_sight() {
            CameraMount::Placed(sight)
        } else {
            mount
        }
    }

    pub fn placed_camera_lens(&self, attire: EvaAttire) -> Option<(Vec3, Vec3, Vec3)> {
        let (r, l) = attire.held_pair();
        if r.field_camera() || l.field_camera() { None } else { self.tripod.lens_ray() }
    }

    pub fn resource_tally(&self, relic: HeldRelic, attire: EvaAttire) -> u32 {
        let (r, l) = attire.held_pair();
        u32::from(r == relic) + u32::from(l == relic) + self.tray.count(relic)
    }

    pub fn carried_burden(&self, attire: EvaAttire) -> SatchelBurden {
        let (r, l) = attire.held_pair();
        JoinedLoad::new(JoinedLoad::new(r, l), self.tray).fold_burden(SatchelBurden::weightless())
    }

    pub fn map_mold(mut self, attire: EvaAttire, op: fn(BlockMold) -> BlockMold) -> Self {
        let (r, l) = attire.held_pair();
        let (mr, ml) = if r.field_camera() || l.field_camera() {
            (r.field_camera(), l.field_camera())
        } else if r.rotatable_in_palm() || l.rotatable_in_palm() {
            (
                r.rotatable_in_palm() || r == HeldRelic::RigWrench,
                l.rotatable_in_palm() || l == HeldRelic::RigWrench,
            )
        } else if self.tripod.placed_sight().is_some() {
            self.tripod = self.tripod.map_mold(op);
            (false, false)
        } else if r == HeldRelic::RigWrench || l == HeldRelic::RigWrench {
            (r == HeldRelic::RigWrench, l == HeldRelic::RigWrench)
        } else if self.palms.empty_hands() && !self.tray.any_stowed_blocks() {
            (true, true)
        } else {
            self.tray.focused_sides()
        };
        self.palms.map_sides(attire, mr, ml, op);
        self
    }

    pub fn turnable_for_attire(&self, attire: EvaAttire) -> bool {
        SatchelTransfer::new(self.palms, self.tray, self.temper).turnable_for(attire)
    }

    pub fn turn_mold(self, attire: EvaAttire) -> Self {
        let palms = SatchelTransfer::new(self.palms, self.tray, self.temper).turn_mold(attire);
        Self::new(palms, self.tray, self.tripod, self.temper)
    }

    pub fn sync_tripod(self, world: &dyn PlanetaryWorld) -> Self {
        let (palms, tripod) = SatchelTransfer::new(self.palms, self.tray, self.temper).sync_tripod(world);
        Self::new(palms, self.tray, tripod, self.temper)
    }

    pub fn reconcile_attire(mut self, attire: EvaAttire) -> Self {
        self.palms.reconcile_attire(attire);
        self.temper.reconcile_attire(attire);
        self
    }

    pub fn transition_attire(mut self, prev: EvaAttire, next: EvaAttire) -> Self {
        let ((pr, pl), (nr, nl)) = (prev.held_pair(), next.held_pair());
        if nr != pr && nr.independent_palm_mold() { self.palms.reset_mold(1.0); }
        if nl != pl && nl.independent_palm_mold() { self.palms.reset_mold(-1.0); }
        self.temper.transition_attire(prev, next);
        self.reconcile_attire(next)
    }

    pub fn toggle_or_confirm(self, confirm: bool, attire: EvaAttire) -> (Self, EvaAttire, bool) {
        if confirm && self.tray.open() {
            let (p, t, tm, na, ok) = SatchelTransfer::new(self.palms, self.tray, self.temper).confirm_open(attire);
            return (Self::new(p, t, self.tripod, tm), na, ok);
        }
        (Self::new(self.palms, self.tray.toggled_open(), self.tripod, self.temper), attire, true)
    }

    pub fn navigate(self, dx: i32, dy: i32) -> (Self, bool) {
        let (next_tray, ok) = self.tray.navigated(dx, dy);
        (Self::new(self.palms, next_tray, self.tripod, self.temper), ok)
    }

    pub fn transfer_hand(self, side: f32, attire: EvaAttire) -> (Self, EvaAttire, bool) {
        let (p, t, tm, na, ok) = SatchelTransfer::new(self.palms, self.tray, self.temper).transfer_hand(side, attire);
        (Self::new(p, t, self.tripod, tm), na, ok)
    }

    pub fn place_from_hand(
        self, side: f32, attire: EvaAttire, eye: Vec3, view_dir: Vec3, avatar_pos: Vec3, world: &mut dyn PlanetaryWorld,
    ) -> (Self, EvaAttire, bool) {
        let (p, t, tr, tm, na, ok) = SatchelTransfer::new(self.palms, self.tray, self.temper)
            .place_from_hand(side, attire, eye, view_dir, avatar_pos, self.tripod, world);
        (Self::new(p, t, tr, tm), na, ok)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn place_scaled_from_hand(
        self, side: f32, attire: EvaAttire, eye: Vec3, view_dir: Vec3, avatar_pos: Vec3, spec: ModuleSpec, world: &mut dyn PlanetaryWorld,
    ) -> (Self, EvaAttire, bool) {
        let (p, t, tm, na, ok) = SatchelTransfer::new(self.palms, self.tray, self.temper)
            .place_scaled(side, attire, eye, view_dir, avatar_pos, spec, world);
        (Self::new(p, t, self.tripod, tm), na, ok)
    }

    pub fn strain_hand(
        mut self, side: f32, strain: u16, attire: EvaAttire, world: &mut dyn PlanetaryWorld,
    ) -> (Self, EvaAttire) {
        let (hand, _) = attire.hand_pair(side);
        if self.temper.strain_palm(side, hand, strain) {
            world.note_consumed_provision(hand.code());
            self.palms.assign_blocks(side, 0);
            (self, attire.with_hand_relic(side, HeldRelic::EmptyPalm))
        } else {
            (self, attire)
        }
    }

    pub fn collect_excavated_block(mut self, side: f32, relic: HeldRelic, attire: EvaAttire) -> (Self, EvaAttire) {
        if relic == HeldRelic::FieldCamera { self.tripod = TripodMount::Unmounted; }
        let (p, t, tm, na) = SatchelIntake::new(self.palms, self.tray, self.temper).excavated_block(side, relic, attire);
        (Self::new(p, t, self.tripod, tm), na)
    }

    pub fn collect_foraged(mut self, side: f32, relic: HeldRelic, attire: EvaAttire) -> (Self, EvaAttire) {
        if relic == HeldRelic::FieldCamera { self.tripod = TripodMount::Unmounted; }
        let (p, t, tm, na) = SatchelIntake::new(self.palms, self.tray, self.temper).foraged(side, relic, attire);
        (Self::new(p, t, self.tripod, tm), na)
    }

    pub fn take_cast_relic(mut self, relic: HeldRelic) -> (Self, bool) {
        if !relic.gripped() { return (self, false); }
        let (next_tray, ok) = self.tray.taken_stowed(relic);
        if ok { let _ = self.temper.take_stowed_wear(relic, 0); }
        (Self::new(self.palms, next_tray, self.tripod, self.temper), ok)
    }

    pub fn collect_felled_timber(self, side: f32, attire: EvaAttire) -> (Self, EvaAttire) {
        let (p, t, tm, na) = SatchelIntake::new(self.palms, self.tray, self.temper).felled_timber(side, attire);
        (Self::new(p, t, self.tripod, tm), na)
    }

    #[cfg(test)]
    pub fn consume_and_equip(
        self, ingredients: [(HeldRelic, u32); 2], product: HeldRelic, batch_yield: u32, side: f32, attire: EvaAttire,
    ) -> (Self, EvaAttire) {
        let (p, t, tm, na) = SatchelIntake::new(self.palms, self.tray, self.temper).crafted_batch(ingredients, product, batch_yield, side, attire);
        (Self::new(p, t, self.tripod, tm), na)
    }

    pub fn consume_manifest(self, manifest: &[(HeldRelic, u32)], attire: EvaAttire) -> Option<(Self, EvaAttire)> {
        let state = self.reconcile_attire(attire);
        let (p, t, tm, na) = SatchelIntake::new(state.palms, state.tray, state.temper).consume_manifest(manifest, attire)?;
        Some((Self::new(p, t, state.tripod, tm), na))
    }

    pub fn emit_for_attire(&self, pose: &BodyPose, attire: EvaAttire, canvas: crate::menu::AspectCanvas, target: &mut dyn MeshTarget) {
        let (scaled, temper) = (attire.scaled_pose(pose), self.temper);
        self.tray.emit_with_burden(
            &scaled,
            attire,
            canvas,
            temper.mounted_nozzle(),
            |item, rank| temper.stowed_condition(item, rank),
            target,
        );
    }
}
