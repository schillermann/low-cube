use glam::{Mat4, Vec3};
use world::{MeshTarget, PlanetaryWorld, SightCone};
use crate::attire::{EvaAttire, PhotoShutter, SightMode, ToolNozzle};
use crate::avatar::{Avatar, AvatarOptics, BlackBoxDeck, PhotoPort, SatchelPort};
use crate::black_box::IncidentMedium;
use crate::controls::{ActionBindings, InputTrigger};
use super::MultiToolAvatar;

impl AvatarOptics for MultiToolAvatar {
    fn sight_cone(&self) -> SightCone { self.origin.sight_cone() }
    fn sight_cone_for_mode(&self, sight: SightMode) -> SightCone { self.origin.sight_cone_for_mode(sight) }
    fn helmet_beam(&self) -> engine::SpotlightBeam { self.origin.helmet_beam() }
    fn view_projection_matrix(&self, aspect: f32) -> Mat4 { self.origin.view_projection_matrix(aspect) }
    fn view_projection_for_sight(&self, aspect: f32, sight: SightMode) -> Mat4 {
        self.origin.view_projection_for_sight(aspect, sight)
    }
    fn collect_camera_previews(&self, aspect: f32, out: &mut Vec<Mat4>) -> u8 {
        self.origin.collect_camera_previews(aspect, out)
    }
    fn emit_intercom_bust(&self, aspect: f32, target: &mut dyn MeshTarget) -> Option<Mat4> {
        self.origin.emit_intercom_bust(aspect, target)
    }
    fn emit_inspection_stage(&self, aspect: f32, target: &mut dyn MeshTarget) -> Option<(Mat4, Vec3)> {
        self.origin.emit_inspection_stage(aspect, target)
    }
}

impl PhotoPort for MultiToolAvatar {
    fn take_photo_shutter(&mut self) -> PhotoShutter { self.origin.take_photo_shutter() }
    fn apply_polaroid_mosaic(&mut self, mosaic: Vec<Vec3>) { self.origin.apply_polaroid_mosaic(mosaic); }
    fn trigger_log_sheet(&mut self, ticks: u16, anomalies: u8) { self.origin.trigger_log_sheet(ticks, anomalies); }
    #[cfg(test)]
    fn polaroid_tilt(&self) -> f32 { self.origin.polaroid_tilt() }
}

impl BlackBoxDeck for MultiToolAvatar {
    fn black_box_active(&self) -> bool { self.origin.black_box_active() }
    fn black_box_populated(&self) -> bool { self.origin.black_box_populated() }
    fn black_box_summary(&self) -> (usize, u8) { self.origin.black_box_summary() }
    fn toggle_black_box(&mut self) -> bool { self.origin.toggle_black_box() }
    fn export_incident_dossier(&mut self, medium: &mut dyn IncidentMedium) -> Option<u8> {
        self.origin.export_incident_dossier(medium)
    }
}

impl SatchelPort for MultiToolAvatar {
    fn satchel_open(&self) -> bool { self.origin.satchel_open() }
    fn snapshot_manifest(&self) -> world::SatchelManifest { self.origin.snapshot_manifest() }
    fn commit_manifest(&mut self, manifest: world::SatchelManifest) { self.origin.commit_manifest(manifest); }
    fn mounted_nozzle(&self) -> ToolNozzle { self.origin.mounted_nozzle() }
    fn mount_nozzle(&mut self, nozzle: ToolNozzle) { self.origin.mount_nozzle(nozzle); }
}

impl Avatar for MultiToolAvatar {
    fn apply_attire(&mut self, attire: EvaAttire) { self.apply_tool_attire(attire); }
    fn apply_bindings(&mut self, bindings: ActionBindings) { self.apply_tool_bindings(bindings); }
    fn dispatch_trigger(&mut self, trigger: InputTrigger) -> bool { self.dispatch_tool_trigger(trigger) }
    fn typing_text(&self) -> bool { self.origin.typing_text() }
    fn accept_typed_text(&mut self, text: &str) -> bool { self.origin.accept_typed_text(text) }
    fn blend_subtick(&mut self, alpha: f32) { self.origin.blend_subtick(alpha); }
    fn reconcile_cosmic_frame(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.origin.reconcile_cosmic_frame(world)
    }
    fn land_on_world(&mut self, world: &dyn PlanetaryWorld) { self.origin.land_on_world(world); }
    fn flush_world_notes(&mut self, world: &mut dyn PlanetaryWorld) { self.origin.flush_world_notes(world); }
    fn solar_chart_snapshot(&self, world: &dyn PlanetaryWorld) -> (crate::drive::OrrerySnapshot, f32, bool) {
        self.origin.solar_chart_snapshot(world)
    }
    fn install_navigation_course(&mut self, course: crate::drive::NavigationCourse) {
        self.origin.install_navigation_course(course);
    }
    #[cfg(test)]
    fn install_blueprint_archive(&mut self, archive: Box<dyn crate::blueprint::BlueprintArchive>) {
        self.origin.install_blueprint_archive(archive);
    }
}
