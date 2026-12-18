use glam::Vec3;
use world::PlanetaryWorld;
use crate::attire::{HeldRelic, PhotoShutter, TabletPresentation, ToolNozzle};
use super::super::condition::{AvatarCondition, BlackoutStep};
use super::super::{BlackBoxDeck, PhotoPort, SatchelPort};
use super::EmbodiedAvatar;

impl AvatarCondition for EmbodiedAvatar {
    fn perished(&self) -> bool { self.body.perished() }
    fn lethal_contact(&self, world: &dyn PlanetaryWorld) -> bool { world.lethal_at(self.body.position()) }
    fn satchel_open(&self) -> bool { self.gear.satchel_open() || self.body.controls_tablet_open() }
    fn sheltered_berth(&self) -> bool { !self.body.standing() }
    fn ear_locus(&self) -> Vec3 { self.body.position() }

    fn abort_hands(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.gear.abort_hands(self.surface_reach(), world)
    }

    fn step_satchel_idle(&mut self, dt: f32) {
        self.tick_ambient(dt);
        self.body.settle_span();
        self.bearing.calm();
    }

    fn step_blackout(&mut self, dt: f32) -> BlackoutStep {
        self.tick_ambient(dt);
        self.body.settle_span();
        self.advance_blackout(dt)
    }

    fn revive_at(&mut self, spawn: Vec3, surface_up: Vec3) {
        self.body.respawn_at(spawn);
        self.sight_line.reset_horizon();
        self.sight_line.reorient_surface(surface_up, 32.0);
        self.bearing.reset();
        self.gear.calm_hands();
    }

    fn park_craft(&mut self, world: &mut dyn PlanetaryWorld) {
        self.body.cutoff_engine();
        self.body.park_helmed_craft(world);
    }

    fn reconcile_frame(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.body.reconcile_cosmic_frame(world)
    }
}

impl PhotoPort for EmbodiedAvatar {
    fn take_photo_shutter(&mut self) -> PhotoShutter {
        self.bearing.take_shutter()
    }

    fn apply_polaroid_mosaic(&mut self, mosaic: Vec<Vec3>) {
        self.bearing.apply_polaroid_mosaic(mosaic);
    }

    fn trigger_log_sheet(&mut self, ticks: u16, anomalies: u8) {
        self.bearing.trigger_log_sheet(ticks, anomalies);
    }

    #[cfg(test)]
    fn polaroid_tilt(&self) -> f32 {
        self.bearing.polaroid_tilt()
    }
}

impl BlackBoxDeck for EmbodiedAvatar {}

impl SatchelPort for EmbodiedAvatar {
    fn satchel_open(&self) -> bool {
        self.gear.satchel_open() || self.body.controls_tablet_open()
    }

    fn snapshot_manifest(&self) -> world::SatchelManifest {
        self.gear.survivor_manifest()
    }

    fn commit_manifest(&mut self, manifest: world::SatchelManifest) {
        self.gear.apply_survivor_manifest(manifest);
    }

    fn mounted_nozzle(&self) -> ToolNozzle {
        self.gear.mounted_nozzle()
    }

    fn mount_nozzle(&mut self, nozzle: ToolNozzle) {
        self.gear.mount_nozzle(nozzle);
    }

    fn turn_nozzle(&mut self, radians: f32) {
        self.gear.turn_nozzle(radians);
    }

    fn present_tablet(&mut self, tablet: TabletPresentation) {
        if tablet.active() {
            self.body.snap_stowed_controls_tablet();
        }
        self.gear.present_tablet(tablet);
    }

    fn selected_satchel_block(&self) -> Option<(HeldRelic, world::BlockMold)> {
        self.gear.selected_construct_block()
    }
    fn sync_placed_tripod(&mut self, world: &dyn world::PlanetaryWorld) {
        self.gear.sync_placed_tripod(world);
    }
}
