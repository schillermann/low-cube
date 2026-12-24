use glam::{Quat, Vec3};
use world::{MeshTarget, PalmMolds, Quad, SuitRig, SuitSlot};
use crate::holo_slate::{DaylightInk, GlassSlab, SlabContour, SlabInk, TabletInk};
use super::inventory_slab::GlassTile;
use super::limb::{FacetedSolid, LimbFrame, TaperedPrism};
use super::pose::BodyPose;
use super::relic::HeldRelic;
use super::rhythm::StrideRhythm;
use super::sight::SightMode;
use super::tray_state::RigView;
use super::wardrobe::{MoldedWardrobe, Wardrobe};
use super::EvaAttire;

const SLOT_FOCUS_GLOW: f32 = -8.36;
const SLOT_BASE_GLOW: f32 = -8.48;
const STATUS_WELL_GLOW: f32 = -8.52;
const CYAN: Vec3 = Vec3::new(0.26, 0.90, 1.00);
const ICE: Vec3 = Vec3::new(0.92, 0.98, 1.00);
const AMBER: Vec3 = Vec3::new(1.00, 0.68, 0.22);
const EMERALD: Vec3 = Vec3::new(0.26, 0.96, 0.62);

/// `MeshTarget` decorator projecting a miniature 3D EVA avatar directly onto the glass tablet plane (`4` fields).
struct TabletAvatarTarget<'a> {
    tablet: &'a LimbFrame,
    origin: Vec3,
    scale: f32,
    inner: &'a mut dyn MeshTarget,
}

impl<'a> TabletAvatarTarget<'a> {
    const fn new(tablet: &'a LimbFrame, origin: Vec3, scale: f32, inner: &'a mut dyn MeshTarget) -> Self {
        Self { tablet, origin, scale, inner }
    }

    fn map_point(&self, p: Vec3) -> Vec3 {
        self.tablet.point(
            self.origin.x + p.x * self.scale,
            self.origin.y + p.y * self.scale,
            self.origin.z + p.z * self.scale,
        )
    }
}

impl MeshTarget for TabletAvatarTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let light = Vec3::new(0.35, 0.65, -0.70).normalize();
        let zenith = (self.tablet.point(0.0, 0.0, -1.0) - self.tablet.point(0.0, 0.0, 0.0)).normalize_or_zero();
        let projected = quad.transfer(|v0, v1, v2, v3, n, col| {
            let shade = 1.18 + 0.42 * n.dot(light).max(0.0);
            Quad::new(
                self.map_point(v0),
                self.map_point(v1),
                self.map_point(v2),
                self.map_point(v3),
                zenith,
                col * shade + Vec3::splat(0.05),
            )
        });
        self.inner.push_quad(projected);
    }
}

/// `GlassSlab` layer rendering the `EVA SUIT` tab: live rotating 3D avatar (left) and 4 hardpoint slots (right) (`4` fields).
pub(super) struct SuitRigSlab {
    contour: SlabContour,
    attire: EvaAttire,
    view: RigView,
    stowed_gear: (u32, u32, u32),
}

impl SuitRigSlab {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        contour: SlabContour,
        attire: EvaAttire,
        view: RigView,
        stowed_gear: (u32, u32, u32),
    ) -> Self {
        Self { contour, attire, view, stowed_gear }
    }

    fn available_for(&self, slot: SuitSlot) -> Option<(HeldRelic, u32)> {
        match slot {
            SuitSlot::Boots if self.stowed_gear.0 > 0 => Some((HeldRelic::MagBoots, self.stowed_gear.0)),
            SuitSlot::Back if self.stowed_gear.1 > 0 => Some((HeldRelic::EvaJetpack, self.stowed_gear.1)),
            SuitSlot::Torso if self.stowed_gear.2 > 0 => Some((HeldRelic::GCompressionVest, self.stowed_gear.2)),
            _ => None,
        }
    }

    fn emit_avatar_stage(&self, frame: &LimbFrame, normal: Vec3, target: &mut dyn MeshTarget) {
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        // Dark obsidian left viewport backing behind the 3D astronaut turntable
        GlassTile::new((-rx + 0.020, -ry + 0.044, -0.022, ry - 0.054), 0.0148, Vec3::new(0.02, 0.06, 0.11), STATUS_WELL_GLOW)
            .emit(frame, normal, target);

        let cx = (-rx + 0.020 - 0.022) * 0.5;
        let base_y = -ry + 0.064;
        // Luminous cyan circular pedestal beneath the avatar's boots
        let pedestal = frame.shifted(cx, base_y - 0.004, -0.052);
        TaperedPrism::new(12, Vec3::new(0.0, -0.005, 0.0), Vec3::new(0.0, 0.003, 0.0), 0.064, 0.064, 0.058, 0.058, CYAN)
            .emit(&pedestal, true, target);

        // Live rotating 3D EVA astronaut visually reflecting every worn item in SuitRig
        let worn_attire = self.attire.with_suit_rig(self.view.rig()).with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm);
        let rot = Quat::from_rotation_y(core::f32::consts::PI + self.view.avatar_yaw());
        let raw_pose = BodyPose::new(
            Vec3::ZERO,
            rot,
            Quat::IDENTITY,
            1.0,
            StrideRhythm::idle(),
            super::CrewPhysique::OrbitalCadet,
        );
        let pose = worn_attire.scaled_pose(&raw_pose);
        let mut stage = TabletAvatarTarget::new(frame, Vec3::new(cx, base_y, -0.052), 0.122, target);
        MoldedWardrobe::closed(worn_attire, PalmMolds::cubes()).emit(&pose, SightMode::LookingGlassSight, &mut stage);
    }

    fn emit_hardpoint_slots(&self, frame: &LimbFrame, normal: Vec3, target: &mut dyn MeshTarget) {
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let (x0, x1) = (-0.006, rx - 0.020);
        let rig: SuitRig = self.view.rig();
        for (idx, slot) in SuitSlot::ALL.into_iter().enumerate() {
            let focused = idx == self.view.slot_cursor();
            let y1 = ry - 0.058 - (idx as f32) * 0.052;
            let y0 = y1 - 0.044;
            let code = rig.code_in(slot);
            let worn = code > 0;
            let bg = if focused {
                Vec3::new(0.16, 0.44, 0.72)
            } else if worn {
                Vec3::new(0.06, 0.24, 0.26)
            } else {
                Vec3::new(0.04, 0.12, 0.20)
            };
            let glow = if focused { SLOT_FOCUS_GLOW } else { SLOT_BASE_GLOW };
            GlassTile::new((x0, y0, x1, y1), 0.0142, bg, glow).emit(frame, normal, target);

            let top_y = y1 - 0.014;
            let bot_y = y0 + 0.013;
            let slot_ink = if focused { AMBER } else { CYAN };
            DaylightInk::new(SlabInk::meta(slot_ink)).left(slot.label(), x0 + 0.010, top_y, frame, target);
            if worn {
                let relic = HeldRelic::from_code(code);
                DaylightInk::new(SlabInk::meta(EMERALD)).right("EQUIPPED", x1 - 0.010, top_y, frame, target);
                DaylightInk::new(SlabInk::row(ICE)).left(relic.title(), x0 + 0.010, bot_y, frame, target);
            } else if let Some((avail, qty)) = self.available_for(slot) {
                let badge = format!("IN BAG X{qty}");
                DaylightInk::new(SlabInk::meta(AMBER)).right(&badge, x1 - 0.010, top_y, frame, target);
                DaylightInk::new(SlabInk::row(ICE)).left(avail.title(), x0 + 0.010, bot_y, frame, target);
            } else {
                DaylightInk::new(SlabInk::meta(Vec3::new(0.46, 0.66, 0.80)))
                    .right("BASELINE", x1 - 0.010, top_y, frame, target);
                DaylightInk::new(SlabInk::meta(Vec3::new(0.62, 0.78, 0.90)))
                    .left(slot.baseline_caption(), x0 + 0.010, bot_y, frame, target);
            }
        }
        // Bottom capability status bar under the 4 hardpoint slots
        let (sy0, sy1) = (-ry + 0.044, -ry + 0.072);
        GlassTile::new((x0, sy0, x1, sy1), 0.0146, Vec3::new(0.02, 0.06, 0.11), STATUS_WELL_GLOW)
            .emit(frame, normal, target);
        let boots_txt = if rig.mag_boots_equipped() { "BOOTS: ON" } else { "BOOTS: OFF" };
        let vest_txt = if rig.g_vest_equipped() { "G-VEST: ON" } else { "G-VEST: OFF" };
        let pack_txt = if rig.jetpack_equipped() { "JET: ON" } else { "JET: OFF" };
        let mid_y = (sy0 + sy1) * 0.5;
        let dim = Vec3::new(0.48, 0.66, 0.78);
        DaylightInk::new(SlabInk::meta(if rig.mag_boots_equipped() { EMERALD } else { dim }))
            .left(boots_txt, x0 + 0.008, mid_y, frame, target);
        DaylightInk::new(SlabInk::meta(if rig.g_vest_equipped() { AMBER } else { dim }))
            .center(vest_txt, (x0 + x1) * 0.5, mid_y, frame, target);
        DaylightInk::new(SlabInk::meta(if rig.jetpack_equipped() { CYAN } else { dim }))
            .right(pack_txt, x1 - 0.008, mid_y, frame, target);
    }
}

impl GlassSlab for SuitRigSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let normal = self.contour.normal_on(frame);
        self.emit_avatar_stage(frame, normal, target);
        self.emit_hardpoint_slots(frame, normal, target);
    }
}

/// Pure immutable EVA hardpoint equip/unequip transition over stowed counts and `RigView` (`0` fields).
pub(super) struct SuitRigOps;

impl SuitRigOps {
    pub(super) fn equip_relic(
        mut stowed: [u32; HeldRelic::COUNT],
        view: RigView,
        relic: HeldRelic,
    ) -> ([u32; HeldRelic::COUNT], RigView, bool) {
        let Some(slot) = relic.suit_slot() else {
            return (stowed, view, false);
        };
        let code = relic.code();
        if stowed[code as usize] == 0 {
            return (stowed, view, false);
        }
        let previous = view.rig().code_in(slot);
        if previous == code {
            return (stowed, view, false);
        }
        stowed[code as usize] -= 1;
        if previous > 0 {
            stowed[previous as usize] = stowed[previous as usize].saturating_add(1);
        }
        let next_view = RigView::new(
            super::tray_state::InventoryTab::EvaSuit,
            view.rig().with_slot(slot, code),
            slot.index(),
            view.avatar_yaw(),
        );
        (stowed, next_view, true)
    }

    pub(super) fn toggle_selected_slot(
        mut stowed: [u32; HeldRelic::COUNT],
        view: RigView,
    ) -> ([u32; HeldRelic::COUNT], RigView, bool) {
        let slot = view.selected_slot();
        let current = view.rig().code_in(slot);
        if current > 0 {
            stowed[current as usize] = stowed[current as usize].saturating_add(1);
            let next_view = view.with_rig(view.rig().with_slot(slot, 0));
            return (stowed, next_view, true);
        }
        let candidate = match slot {
            SuitSlot::Boots if stowed[HeldRelic::MagBoots.code() as usize] > 0 => Some(HeldRelic::MagBoots),
            SuitSlot::Back if stowed[HeldRelic::EvaJetpack.code() as usize] > 0 => Some(HeldRelic::EvaJetpack),
            SuitSlot::Torso if stowed[HeldRelic::GCompressionVest.code() as usize] > 0 => Some(HeldRelic::GCompressionVest),
            _ => None,
        };
        match candidate {
            Some(relic) => Self::equip_relic(stowed, view, relic),
            None => (stowed, view, false),
        }
    }
}
