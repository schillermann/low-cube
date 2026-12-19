use glam::Vec3;
use world::{MeshTarget, PlanetaryWorld};
use crate::controls::{InputTrigger, KeyboardControls};
use super::condition::{AvatarCondition, BlackoutStep};
use super::spawn_locus::{SanctuarySpawn, SpawnLocus, SurfaceGrounded};
use super::AvatarMotor;

/// Polymorphic post-blackout revival frame state avoiding boolean flags or nullable `Option` fields.
#[derive(Clone, Copy, Debug)]
enum RevivalLocus {
    Grounded,
    Earthbound,
}

impl RevivalLocus {
    fn reconcile<M: AvatarCondition, S: SpawnLocus>(
        self,
        avatar: &mut M,
        spawn: &S,
        world: &mut dyn PlanetaryWorld,
    ) -> (Self, bool) {
        match self {
            Self::Grounded => (Self::Grounded, avatar.reconcile_frame(world)),
            Self::Earthbound => {
                avatar.park_craft(world);
                world.anchor_to_frame(world::CosmicFrame::earth(), Vec3::ZERO);
                let arrival = spawn.locate(world);
                world.anchor_to_frame(world::CosmicFrame::earth(), arrival);
                avatar.revive_at(arrival, world.surface_up_at(arrival));
                (Self::Grounded, true)
            }
        }
    }
}

/// Focused `AvatarMotor` decorator gating motor actions during blackout and reviving perished avatars at `spawn` (`3` fields).
pub(super) struct MortalMotor<M, S = SanctuarySpawn> {
    origin: M,
    spawn: S,
    locus: RevivalLocus,
}

impl<M, S> MortalMotor<M, S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn with_locus(origin: M, spawn: S, locus: RevivalLocus) -> Self {
        Self { origin, spawn, locus }
    }

    pub(super) const fn with_spawn(origin: M, spawn: S) -> Self {
        Self::with_locus(origin, spawn, RevivalLocus::Grounded)
    }

    pub(super) const fn inner(&self) -> &M {
        &self.origin
    }

    pub(super) fn inner_mut(&mut self) -> &mut M {
        &mut self.origin
    }
}

impl<M> MortalMotor<M, SanctuarySpawn> {
    pub(super) const fn new(origin: M) -> Self {
        Self::with_spawn(origin, SurfaceGrounded::sanctuary())
    }
}

impl<M: AvatarCondition, S: SpawnLocus> MortalMotor<M, S> {
    fn incapacitated(&self, world: &dyn PlanetaryWorld) -> bool {
        self.origin.perished() || self.origin.lethal_contact(world)
    }

    fn advance_blackout(&mut self, dt: f32, world: &dyn PlanetaryWorld) {
        if self.origin.step_blackout(dt) == BlackoutStep::Revive {
            if world.cosmic_frame().earth_centered() && !self.origin.sheltered_berth() {
                let arrival = self.spawn.locate(world);
                self.origin.revive_at(arrival, world.surface_up_at(arrival));
            } else {
                self.locus = RevivalLocus::Earthbound;
            }
        }
    }

    pub(super) fn reconcile_cosmic_frame(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        let (next, handed_off) = self.locus.reconcile(&mut self.origin, &self.spawn, world);
        self.locus = next;
        handed_off
    }
}

impl<M: AvatarCondition, S> AvatarCondition for MortalMotor<M, S> {
    fn perished(&self) -> bool { self.origin.perished() }
    fn lethal_contact(&self, world: &dyn PlanetaryWorld) -> bool { self.origin.lethal_contact(world) }
    fn satchel_open(&self) -> bool { self.origin.satchel_open() }
    fn sheltered_berth(&self) -> bool { self.origin.sheltered_berth() }
    fn ear_locus(&self) -> Vec3 { self.origin.ear_locus() }
    fn abort_hands(&mut self, world: &mut dyn PlanetaryWorld) -> bool { self.origin.abort_hands(world) }
    fn step_satchel_idle(&mut self, dt: f32) { self.origin.step_satchel_idle(dt); }
    fn step_blackout(&mut self, dt: f32) -> BlackoutStep { self.origin.step_blackout(dt) }
    fn revive_at(&mut self, spawn: Vec3, surface_up: Vec3) { self.origin.revive_at(spawn, surface_up); }
    fn park_craft(&mut self, world: &mut dyn PlanetaryWorld) { self.origin.park_craft(world); }
    fn reconcile_frame(&mut self, world: &mut dyn PlanetaryWorld) -> bool { self.origin.reconcile_frame(world) }
}

impl<M: AvatarMotor + AvatarCondition, S: SpawnLocus> AvatarMotor for MortalMotor<M, S> {
    fn rotate_view(&mut self, dx: f32, dy: f32) {
        if !self.origin.perished() {
            self.origin.rotate_view(dx, dy);
        }
    }

    fn act_hand(&mut self, side: f32, world: &mut dyn PlanetaryWorld) -> bool {
        !self.incapacitated(world) && self.origin.act_hand(side, world)
    }

    fn release_hand(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        if self.incapacitated(world) {
            self.origin.abort_hands(world)
        } else {
            self.origin.release_hand(world)
        }
    }

    fn step_digging(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        if self.incapacitated(world) {
            self.origin.abort_hands(world)
        } else {
            self.origin.step_digging(world)
        }
    }

    fn adjust_aimed_rig(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        !self.incapacitated(world) && self.origin.adjust_aimed_rig(trigger, world)
    }

    fn cast_triggered_relic(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        !self.incapacitated(world) && self.origin.cast_triggered_relic(trigger, world)
    }

    fn step_motion(&mut self, dt: f32, controls: &dyn KeyboardControls, world: &dyn PlanetaryWorld) {
        if self.incapacitated(world) {
            self.advance_blackout(dt, world);
            return;
        }
        self.origin.step_motion(dt, controls, world);
        if self.incapacitated(world) {
            self.advance_blackout(dt, world);
        }
    }

    fn emit_reticle_for_frame(&self, frame: crate::surface::DisplayFrame, target: &mut dyn MeshTarget) {
        self.origin.emit_reticle_for_frame(frame, target);
    }
}
