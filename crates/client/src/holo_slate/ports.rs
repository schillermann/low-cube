use glam::Vec3;
use world::{MeshTarget, PlanetaryWorld};
use crate::attire::ToolNozzle;
use crate::avatar::{AvatarMotor, BlackBoxDeck, PhotoPort, SatchelPort};
use crate::black_box::IncidentMedium;
use crate::controls::{InputTrigger, KeyboardControls};
use super::HoloSlateAvatar;

impl AvatarMotor for HoloSlateAvatar {
    fn rotate_view(&mut self, dx: f32, dy: f32) {
        if !self.console.open() {
            self.origin.rotate_view(dx, dy);
        }
    }

    fn act_hand(&mut self, side: f32, world: &mut dyn PlanetaryWorld) -> bool {
        !self.console.open() && self.origin.act_hand(side, world)
    }

    fn release_hand(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        !self.console.open() && self.origin.release_hand(world)
    }

    fn step_digging(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        !self.console.open() && self.origin.step_digging(world)
    }

    fn adjust_aimed_rig(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        !self.console.open() && self.origin.adjust_aimed_rig(trigger, world)
    }

    fn cast_triggered_relic(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        !self.console.open() && self.origin.cast_triggered_relic(trigger, world)
    }

    fn step_motion(&mut self, dt: f32, controls: &dyn KeyboardControls, world: &dyn PlanetaryWorld) {
        self.console = self.console.advance_spin(dt);
        self.lift = self.lift.step(self.console.mode(), dt);
        self.origin.present_tablet(self.lift.presentation());
        if !self.console.open() {
            self.origin.step_motion(dt, controls, world);
        }
    }

    fn emit_reticle_for_frame(&self, frame: crate::surface::DisplayFrame, target: &mut dyn MeshTarget) {
        if !self.console.open() {
            self.origin.emit_reticle_for_frame(frame, target);
        }
    }
}

impl PhotoPort for HoloSlateAvatar {
    fn take_photo_shutter(&mut self) -> crate::attire::PhotoShutter { self.origin.take_photo_shutter() }
    fn apply_polaroid_mosaic(&mut self, mosaic: Vec<Vec3>) { self.origin.apply_polaroid_mosaic(mosaic); }
    fn trigger_log_sheet(&mut self, ticks: u16, anomalies: u8) { self.origin.trigger_log_sheet(ticks, anomalies); }
    #[cfg(test)]
    fn polaroid_tilt(&self) -> f32 { self.origin.polaroid_tilt() }
}

impl BlackBoxDeck for HoloSlateAvatar {
    fn black_box_active(&self) -> bool { self.origin.black_box_active() }
    fn black_box_populated(&self) -> bool { self.origin.black_box_populated() }
    fn black_box_summary(&self) -> (usize, u8) { self.origin.black_box_summary() }
    fn toggle_black_box(&mut self) -> bool { self.origin.toggle_black_box() }
    fn export_incident_dossier(&mut self, medium: &mut dyn IncidentMedium) -> Option<u8> {
        self.origin.export_incident_dossier(medium)
    }
}

impl SatchelPort for HoloSlateAvatar {
    fn satchel_open(&self) -> bool { self.console.open() || self.origin.satchel_open() }
    fn snapshot_manifest(&self) -> world::SatchelManifest { self.origin.snapshot_manifest() }
    fn commit_manifest(&mut self, manifest: world::SatchelManifest) { self.origin.commit_manifest(manifest); }
    fn mounted_nozzle(&self) -> ToolNozzle { self.origin.mounted_nozzle() }
    fn mount_nozzle(&mut self, nozzle: ToolNozzle) { self.origin.mount_nozzle(nozzle); }
    fn turn_nozzle(&mut self, radians: f32) { self.origin.turn_nozzle(radians); }
    fn present_tablet(&mut self, tablet: crate::attire::TabletPresentation) { self.origin.present_tablet(tablet); }
    fn selected_satchel_block(&self) -> Option<(crate::attire::HeldRelic, world::BlockMold)> {
        self.origin.selected_satchel_block()
    }
    fn print_armed_blueprint(&mut self, world: &mut dyn world::PlanetaryWorld) -> bool {
        self.try_holo_print(world)
    }
    fn sync_placed_tripod(&mut self, world: &dyn PlanetaryWorld) {
        self.origin.sync_placed_tripod(world);
    }
}
