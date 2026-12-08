use glam::Vec3;
use crate::attire::ToolNozzle;
use crate::avatar::{BlackBoxDeck, PhotoPort, SatchelPort};
use crate::black_box::IncidentMedium;
use super::HoloSlateAvatar;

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
    fn selected_satchel_block(&self) -> Option<(crate::attire::HeldRelic, world::BlockMold)> {
        self.origin.selected_satchel_block()
    }
    fn print_armed_blueprint(&mut self, world: &mut dyn world::PlanetaryWorld) -> bool {
        self.try_holo_print(world)
    }
}
