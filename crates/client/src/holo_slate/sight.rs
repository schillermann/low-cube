use glam::{Quat, Vec3};
use world::{BlockMold, CompanionPresence, PresenceAttire, PresenceKinematics};
use crate::attire::HeldRelic;
use crate::avatar::Avatar;
use crate::black_box::PresenceSink;

/// Stack-allocated `PresenceSink` capturing avatar eye ray, basis vectors, and held tool codes without getters.
pub(crate) struct SightCapture {
    captured: CompanionPresence,
}

impl SightCapture {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(captured: CompanionPresence) -> Self {
        Self { captured }
    }

    pub(crate) fn from_avatar(avatar: &dyn Avatar) -> Self {
        let mut sink = Self::new(CompanionPresence::new(
            0,
            PresenceKinematics::new(Vec3::ZERO, Quat::IDENTITY, Quat::IDENTITY, (0.8, 0.0)),
            (0.0, 0.0, 0.0, 0.0),
            PresenceAttire::astronaut(),
        ));
        avatar.report_presence(&mut sink);
        sink
    }

    pub(super) fn hand_codes(&self) -> (u8, u8) {
        self.captured.transfer(|_, _, _, attire| attire.held_codes())
    }

    pub(super) fn multi_tool_held(&self) -> bool {
        let (right, left) = self.hand_codes();
        right == HeldRelic::RigWrench.code() || left == HeldRelic::RigWrench.code()
    }

    pub(super) fn offhand_block_for_tool(&self) -> Option<(HeldRelic, BlockMold)> {
        self.captured.transfer(|_, _, _, attire| {
            let (right, left) = attire.held_codes();
            let (r_relic, l_relic) = (HeldRelic::from_code(right), HeldRelic::from_code(left));
            attire.transfer(|_, _, molds| {
                if r_relic == HeldRelic::RigWrench && l_relic.placeable_block() && !matches!(l_relic, HeldRelic::FieldCamera) {
                    Some((l_relic, molds.on_side(-1.0)))
                } else if l_relic == HeldRelic::RigWrench && r_relic.placeable_block() && !matches!(r_relic, HeldRelic::FieldCamera) {
                    Some((r_relic, molds.on_side(1.0)))
                } else {
                    None
                }
            })
        })
    }

    pub(crate) fn aim_ray(&self) -> (Vec3, Vec3, Vec3, Vec3, Vec3) {
        self.captured.transfer(|_, kin, _, _| {
            kin.transfer(|pos, surface_rot, view_rot, eye_h, _| {
                let surface_up = (surface_rot * Vec3::Y).normalize_or_zero();
                let forward = (view_rot * Vec3::NEG_Z).normalize_or_zero();
                let right = (view_rot * Vec3::X).normalize_or_zero();
                let cam_up = (view_rot * Vec3::Y).normalize_or_zero();
                let cranium = pos + surface_up * eye_h.clamp(0.36, 0.80);
                let eye = world::SurfaceSightRay::new(cranium, forward)
                    .brow_origin(surface_up, surface_up.cross(right));
                (eye, forward, pos, right, cam_up)
            })
        })
    }
}

impl PresenceSink for SightCapture {
    fn receive_presence(&mut self, presence: CompanionPresence) {
        self.captured = presence;
    }
}
