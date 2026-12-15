use glam::{Quat, Vec3};
use world::{CompanionPresence, PresenceAttire, PresenceKinematics};
use super::PresenceSink;

/// Stack-allocated `PresenceSink` capturing an avatar's exact 3D foot position and orientation without getters.
#[derive(Clone, Copy, Debug)]
pub struct PresenceProbe {
    captured: CompanionPresence,
}

impl PresenceProbe {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(captured: CompanionPresence) -> Self {
        Self { captured }
    }

    pub const fn at_origin() -> Self {
        let kin = PresenceKinematics::new(Vec3::ZERO, Quat::IDENTITY, Quat::IDENTITY, (0.8, 0.0));
        Self::new(CompanionPresence::new(0, kin, (0.0, 0.0, 0.0, 0.0), PresenceAttire::astronaut()))
    }

    pub fn position(&self) -> Vec3 {
        self.captured.transfer(|_, kin, _, _| kin.transfer(|pos, _, _, _, _| pos))
    }

    pub fn view_direction(&self) -> Vec3 {
        self.captured.transfer(|_, kin, _, _| {
            kin.transfer(|_, _, view_rot, _, _| (view_rot * Vec3::NEG_Z).normalize_or_zero())
        })
    }

    #[cfg(test)]
    pub const fn presence(&self) -> CompanionPresence {
        self.captured
    }
}

impl PresenceSink for PresenceProbe {
    fn receive_presence(&mut self, presence: CompanionPresence) {
        self.captured = presence;
    }
}
