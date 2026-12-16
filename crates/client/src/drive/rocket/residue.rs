use glam::Vec3;
use world::{BlockMedium, BlockMold, PlanetaryWorld};
use super::vitrification::{BlastFootprint, InPlaceVitrification, RefractoryPadGuard, SurfaceScorch};

/// Polymorphic pending planetary surface site (`Silent` vs. `Marked`) avoiding boolean-flag tuples.
#[derive(Clone, Copy, Debug)]
enum PendingSite {
    Silent,
    Marked { ground: Vec3, up: Vec3 },
}

impl PendingSite {
    const fn marked(self) -> bool {
        matches!(self, Self::Marked { .. })
    }

    fn take(&mut self) -> Option<(Vec3, Vec3)> {
        match std::mem::replace(self, Self::Silent) {
            Self::Silent => None,
            Self::Marked { ground, up } => Some((ground, up)),
        }
    }
}

/// Encapsulated local forensic trace buffer for `FusionTorch` pad vitrification and crash `BlackBoxPod` deposition (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct FlightResidue {
    last_planar_cell: (i32, i32),
    pending_scorch: PendingSite,
    pending_crash: PendingSite,
}

impl FlightResidue {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        last_planar_cell: (i32, i32),
        pending_scorch: PendingSite,
        pending_crash: PendingSite,
    ) -> Self {
        Self { last_planar_cell, pending_scorch, pending_crash }
    }

    pub(super) const fn clean() -> Self {
        Self::new((i32::MIN, i32::MIN), PendingSite::Silent, PendingSite::Silent)
    }

    fn tangent_for(&self, up: Vec3) -> Vec3 {
        let axis = if up.x.abs() < 0.85 { Vec3::X } else { Vec3::Z };
        axis.cross(up).normalize_or_zero()
    }

    fn planar_cell(&self, ground: Vec3, up: Vec3) -> (i32, i32) {
        let tangent = self.tangent_for(up);
        let bitangent = up.cross(tangent).normalize_or_zero();
        ((ground.dot(tangent) * 2.0).round() as i32, (ground.dot(bitangent) * 2.0).round() as i32)
    }

    pub(super) fn note_fusion_exhaust(&mut self, fusion_lit: bool, origin: Vec3, world: &dyn PlanetaryWorld) {
        if !fusion_lit {
            return;
        }
        world.surface_contact(origin, 0.0).resolve_crust((), |ground, up| {
            let alt = (origin - ground).dot(up);
            if !(0.45..=3.5).contains(&alt) {
                return;
            }
            let cell = self.planar_cell(ground, up);
            if cell == self.last_planar_cell && self.pending_scorch.marked() {
                return;
            }
            self.last_planar_cell = cell;
            self.pending_scorch = PendingSite::Marked { ground, up };
        });
    }

    pub(super) fn note_touchdown(
        &mut self,
        origin: Vec3,
        pre_vel: Vec3,
        post_vel: Vec3,
        world: &dyn PlanetaryWorld,
    ) {
        world.surface_contact(origin, 0.0).resolve_crust((), |ground, up| {
            let impact_v = pre_vel.dot(up);
            let settled_v = post_vel.dot(up);
            if impact_v < -26.0 && settled_v > -8.0 {
                self.pending_crash = PendingSite::Marked { ground, up };
            }
        });
    }

    pub(super) fn drain_into(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        let mut altered = false;
        if let Some((ground, up)) = self.pending_scorch.take() {
            let tangent = self.tangent_for(up);
            let scorch = BlastFootprint::new(RefractoryPadGuard::new(InPlaceVitrification::new()));
            altered |= scorch.scorch(ground, up, tangent, world);
        }
        let Some((ground, up)) = self.pending_crash.take() else {
            return altered;
        };
        let tangent = self.tangent_for(up);
        let bitan = up.cross(tangent).normalize_or_zero();
        let pod_mold = BlockMold::cube().in_medium(BlockMedium::BlackBoxPod);
        for off in [tangent * 1.0, -tangent * 1.0, Vec3::ZERO] {
            let probe = ground + off;
            if world.place_molded_surface_block(probe + up * 0.95, -up, probe + bitan * 2.5, pod_mold) {
                return true;
            }
        }
        altered
    }
}
