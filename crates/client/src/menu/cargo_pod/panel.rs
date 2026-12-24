use glam::Vec3;
use world::{MeshTarget, SatchelManifest};
use crate::attire::{
    BeltSatchel, EvaAttire, HeldRelic, LiftedTabletFrame, LimbFrame, ReadingTabletFrame,
    TabletFrame, TabletPresentation,
};
use crate::holo_slate::{BandedGlassSlab, CubeLogoSlab, GlassSlab, SlabContour, SlabLayers};
use crate::menu::widget::{AspectCanvas, ScreenPoint};
use super::bay::StorageKind;
use super::slabs::{CargoActionBarSlab, CargoColumnSlab, CargoHeaderSlab, SlabRect};
use super::transfer::{CargoTransferAction, TabletFocus};

const ACTION_PLANE_Z: f32 = 0.0142;
const MAX_VISIBLE_ROWS: usize = 8;

/// Expanse handheld crystal glass tablet for `CargoPod` and `CabinCabinet` inventory transfers (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct CargoPodPanel {
    satchel: SatchelManifest,
    pod: SatchelManifest,
    kind_focus: (StorageKind, TabletFocus),
    pointer_canvas: (ScreenPoint, AspectCanvas),
}

impl CargoPodPanel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        satchel: SatchelManifest,
        pod: SatchelManifest,
        kind_focus: (StorageKind, TabletFocus),
        pointer_canvas: (ScreenPoint, AspectCanvas),
    ) -> Self {
        Self { satchel, pod, kind_focus, pointer_canvas }
    }

    fn tablet_pointer(&self) -> (f32, f32) {
        let (cursor, canvas) = self.pointer_canvas;
        let (half_w, half_h) = ReadingTabletFrame::reference_half_extents();
        canvas.unproject(cursor).transfer(|x, y| (x * half_w, y * half_h))
    }

    fn listed_items(&self, pod_col: bool) -> Vec<(HeldRelic, u32)> {
        let manifest = if pod_col { &self.pod } else { &self.satchel };
        let limit = if pod_col { self.kind_focus.0.slot_limit() } else { MAX_VISIBLE_ROWS };
        HeldRelic::TRAY_ORDER
            .iter()
            .filter_map(|&relic| {
                let qty = manifest.count_of(relic.code());
                (qty > 0).then_some((relic, qty))
            })
            .take(limit)
            .collect()
    }

    fn satchel_tonnage(&self) -> f32 {
        let (satchel, attire) = BeltSatchel::empty().apply_manifest(self.satchel, EvaAttire::astronaut());
        satchel.carried_burden(attire).ballast_tonnage()
    }

    pub(super) fn active_column_len(&self) -> usize {
        self.listed_items(self.kind_focus.1.on_column(true)).len()
    }

    pub(super) fn confirm_selected(&self) -> CargoTransferAction {
        let left = self.listed_items(false);
        let right = self.listed_items(true);
        self.kind_focus.1.select_action(&left, &right)
    }

    pub(super) fn resolve_click(&self) -> CargoTransferAction {
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        for (idx, (relic, _)) in self.listed_items(false).into_iter().enumerate() {
            if SlabRect::row(contour, false, idx).contains(pt) {
                return CargoTransferAction::DepositStack(relic.code());
            }
        }
        for (idx, (relic, _)) in self.listed_items(true).into_iter().enumerate() {
            if SlabRect::row(contour, true, idx).contains(pt) {
                return CargoTransferAction::WithdrawStack(relic.code());
            }
        }
        for (slot, action) in [
            (0, CargoTransferAction::StowCargo),
            (1, CargoTransferAction::StowAll),
            (2, CargoTransferAction::TakeAll),
            (3, CargoTransferAction::Close),
        ] {
            if SlabRect::button(contour, slot).contains(pt) {
                return action;
            }
        }
        CargoTransferAction::Idle
    }

    pub(super) fn emit(&self, presentation: TabletPresentation, target: &mut dyn MeshTarget) {
        let (_, canvas) = self.pointer_canvas;
        let (kind, focus) = self.kind_focus;
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        let sat_items = self.listed_items(false);
        let pod_items = self.listed_items(true);
        let used = StorageKind::occupied_slots(&self.pod);
        let glass = BandedGlassSlab::expanse(kind.accent());
        let logo = CubeLogoSlab::in_header_band(contour);
        let header = CargoHeaderSlab::new(contour, kind, (self.satchel_tonnage(), used));
        let left = CargoColumnSlab::new(contour, &sat_items, None, ("EVA SATCHEL", false, focus, pt));
        let right = CargoColumnSlab::new(contour, &pod_items, Some(kind.slot_limit()), (kind.column_title(), true, focus, pt));
        let actions = CargoActionBarSlab::new(contour, pt);
        let layers: [&dyn GlassSlab; 6] = [&glass, &logo, &header, &left, &right, &actions];
        let view_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let resting = ReadingTabletFrame::centered_for(view_frame, canvas, ACTION_PLANE_Z);
        let slate = LiftedTabletFrame::new(resting, presentation).frame();
        SlabLayers::new(&layers).emit(&slate, target);
    }
}
