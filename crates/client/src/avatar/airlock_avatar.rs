use glam::{Mat4, Vec3};
use world::{AimedFace, MeshTarget, PlanetaryWorld, SightCone, SignalCommand};
use crate::attire::{EvaAttire, PhotoShutter, SightMode};
use crate::black_box::{IncidentMedium, PresenceSink};
use crate::controls::{ActionBindings, InputTrigger, KeyboardControls};
use crate::tool_belt::GripManifest;
use super::{Avatar, AvatarMotor, AvatarOptics, AvatarPresence, BlackBoxDeck, PhotoPort, SatchelPort};

/// Pure-OOP `Avatar` decorator routing empty-palm clicks on `CockpitHatch` panels to world actuation (`1` field).
pub struct AirlockAvatar {
    origin: Box<dyn Avatar>,
}

impl AirlockAvatar {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn wrapping(origin: Box<dyn Avatar>) -> Self {
        Self { origin }
    }

    fn aimed_face(&self, world: &dyn PlanetaryWorld) -> Option<AimedFace> {
        self.origin
            .sight_cone()
            .gaze(|eye, dir| world.aimed_surface_face(eye, dir))
    }
}

impl AvatarOptics for AirlockAvatar {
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
    fn cockpit_screen(&self) -> Option<(world::CockpitScreen, Mat4)> {
        self.origin.cockpit_screen()
    }
    fn launch_triptych(&self) -> Option<world::LaunchTriptych> {
        self.origin.launch_triptych()
    }
    fn cargo_ballast(&self) -> f32 {
        self.origin.cargo_ballast()
    }
    fn emit_intercom_bust(&self, aspect: f32, target: &mut dyn MeshTarget) -> Option<Mat4> {
        self.origin.emit_intercom_bust(aspect, target)
    }
    fn emit_inspection_stage(&self, frame: crate::surface::DisplayFrame, target: &mut dyn MeshTarget) -> Option<(Mat4, Vec3)> {
        self.origin.emit_inspection_stage(frame, target)
    }
}

impl AvatarPresence for AirlockAvatar {
    fn emit_appearance(&self, target: &mut dyn MeshTarget) { self.origin.emit_appearance(target); }
    fn emit_appearance_for_sight(&self, sight: SightMode, target: &mut dyn MeshTarget) {
        self.origin.emit_appearance_for_sight(sight, target);
    }
    fn emit_figure(&self, target: &mut dyn MeshTarget) { self.origin.emit_figure(target); }
    fn emit_figure_for_sight(&self, sight: SightMode, target: &mut dyn MeshTarget) {
        self.origin.emit_figure_for_sight(sight, target);
    }
    fn tool_muzzle(&self) -> Option<Vec3> { self.origin.tool_muzzle() }
    fn present_vessel(&self, sink: &mut dyn world::VesselSink) { self.origin.present_vessel(sink); }
    fn planned_mount(&self, world: &dyn PlanetaryWorld) -> Option<world::PlannedMount> {
        self.origin.planned_mount(world)
    }
    fn emit_placement_preview(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        self.origin.emit_placement_preview(world, target);
    }
    fn sector_stamp(&self) -> (u8, i32, i32, i32) { self.origin.sector_stamp() }
    fn visible_slices(&self, world: &dyn PlanetaryWorld) -> u32 { self.origin.visible_slices(world) }
    fn drain_meadow(&self, world: &dyn PlanetaryWorld, ring: &mut world::MeadowRing, target: &mut dyn MeshTarget) -> Option<usize> {
        self.origin.drain_meadow(world, ring, target)
    }
    fn sync_world_presence(&self, world: &mut dyn PlanetaryWorld) { self.origin.sync_world_presence(world); }
    fn seal_world_presence(&mut self, world: &mut dyn PlanetaryWorld) { self.origin.seal_world_presence(world); }
    fn report_presence(&self, sink: &mut dyn PresenceSink) { self.origin.report_presence(sink); }
    fn helm_occupied(&self) -> bool { self.origin.helm_occupied() }
}

impl PhotoPort for AirlockAvatar {
    fn take_photo_shutter(&mut self) -> PhotoShutter { self.origin.take_photo_shutter() }
    fn apply_polaroid_mosaic(&mut self, mosaic: Vec<Vec3>) { self.origin.apply_polaroid_mosaic(mosaic); }
    fn trigger_log_sheet(&mut self, ticks: u16, anomalies: u8) { self.origin.trigger_log_sheet(ticks, anomalies); }
    #[cfg(test)]
    fn polaroid_tilt(&self) -> f32 { self.origin.polaroid_tilt() }
}

impl BlackBoxDeck for AirlockAvatar {
    fn black_box_active(&self) -> bool { self.origin.black_box_active() }
    fn black_box_populated(&self) -> bool { self.origin.black_box_populated() }
    fn black_box_summary(&self) -> (usize, u8) { self.origin.black_box_summary() }
    fn toggle_black_box(&mut self) -> bool { self.origin.toggle_black_box() }
    fn export_incident_dossier(&mut self, medium: &mut dyn IncidentMedium) -> Option<u8> {
        self.origin.export_incident_dossier(medium)
    }
}

impl SatchelPort for AirlockAvatar {
    fn satchel_open(&self) -> bool { self.origin.satchel_open() }
    fn snapshot_manifest(&self) -> world::SatchelManifest { self.origin.snapshot_manifest() }
    fn commit_manifest(&mut self, manifest: world::SatchelManifest) { self.origin.commit_manifest(manifest); }
    fn mounted_bit(&self) -> crate::attire::DrillBit { self.origin.mounted_bit() }
    fn mount_bit(&mut self, bit: crate::attire::DrillBit) { self.origin.mount_bit(bit); }
    fn turn_bit(&mut self, radians: f32) { self.origin.turn_bit(radians); }
    fn present_tablet(&mut self, tablet: crate::attire::TabletPresentation) { self.origin.present_tablet(tablet); }
    fn selected_satchel_block(&self) -> Option<(crate::attire::HeldRelic, world::BlockMold)> {
        self.origin.selected_satchel_block()
    }
}

impl AvatarMotor for AirlockAvatar {
    fn rotate_view(&mut self, dx: f32, dy: f32) { self.origin.rotate_view(dx, dy); }

    fn act_hand(&mut self, side: f32, world: &mut dyn PlanetaryWorld) -> bool {
        if side > 0.0
            && !self.origin.satchel_open()
            && GripManifest::new(self.origin.snapshot_manifest()).palm_free_on_side(1.0)
        {
            if let Some(face) = self.aimed_face(world) {
                if face.medium().boarding_access() {
                    let target = face.transfer(|center, normal, _, _| {
                        center - normal * AimedFace::HALF_SPAN
                    });
                    if world.apply_signal_at(target, SignalCommand::Toggle).is_some() {
                        return true;
                    }
                }
            }
        }
        self.origin.act_hand(side, world)
    }

    fn release_hand(&mut self, world: &mut dyn PlanetaryWorld) -> bool { self.origin.release_hand(world) }

    fn step_digging(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.origin.step_digging(world)
    }

    fn adjust_aimed_rig(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        self.origin.adjust_aimed_rig(trigger, world)
    }

    fn cast_triggered_relic(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        self.origin.cast_triggered_relic(trigger, world)
    }

    fn step_motion(&mut self, dt: f32, controls: &dyn KeyboardControls, world: &dyn PlanetaryWorld) {
        self.origin.step_motion(dt, controls, world);
    }

    fn emit_reticle_for_frame(&self, frame: crate::surface::DisplayFrame, target: &mut dyn MeshTarget) {
        self.origin.emit_reticle_for_frame(frame, target);
    }
}

impl Avatar for AirlockAvatar {
    fn apply_attire(&mut self, attire: EvaAttire) { self.origin.apply_attire(attire); }
    fn apply_bindings(&mut self, bindings: ActionBindings) {
        self.origin.apply_bindings(bindings);
    }
    fn dispatch_trigger(&mut self, trigger: InputTrigger) -> bool { self.origin.dispatch_trigger(trigger) }
    fn typing_text(&self) -> bool { self.origin.typing_text() }
    fn accept_typed_text(&mut self, text: &str) -> bool { self.origin.accept_typed_text(text) }
    fn blend_subtick(&mut self, alpha: f32) { self.origin.blend_subtick(alpha); }
    fn reconcile_cosmic_frame(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.origin.reconcile_cosmic_frame(world)
    }
    #[cfg(test)]
    fn install_blueprint_archive(&mut self, archive: Box<dyn crate::blueprint::BlueprintArchive>) {
        self.origin.install_blueprint_archive(archive);
    }
    fn land_on_world(&mut self, world: &mut dyn PlanetaryWorld) {
        self.origin.land_on_world(world);
    }
    fn flush_world_notes(&mut self, world: &mut dyn PlanetaryWorld) { self.origin.flush_world_notes(world); }
    fn solar_chart_snapshot(&self, world: &dyn PlanetaryWorld) -> (crate::drive::OrrerySnapshot, f32, bool) {
        self.origin.solar_chart_snapshot(world)
    }
    fn install_navigation_course(&mut self, course: crate::drive::NavigationCourse) {
        self.origin.install_navigation_course(course);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attire::HeldRelic;
    use crate::avatar::PlanetaryAvatar;
    use world::{BiomedCubeWorld, BlockMedium, BlockMold, WorldEarthworks};

    #[test]
    fn door_toggle_requires_free_right_hand_and_rejects_left_hand_or_occupied_right_hand() {
        let mut world = BiomedCubeWorld::barren(16);
        let spawn = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 1.0);
        let hatch_eye = Vec3::new(-0.25, spawn.y + 1.5, -0.75);
        assert!(world.place_molded_surface_block(
            hatch_eye,
            Vec3::NEG_Y,
            spawn,
            BlockMold::cube().in_medium(BlockMedium::CockpitHatch),
        ));

        let mut inner = PlanetaryAvatar::at(spawn);
        inner.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::CoreDrill, HeldRelic::EmptyPalm));
        inner.rotate_degrees(0.0, 14.0);
        let mut avatar = AirlockAvatar::wrapping(Box::new(inner));
        let face = avatar.aimed_face(&world).expect("must aim at placed CockpitHatch");
        assert_eq!(face.medium(), BlockMedium::CockpitHatch);

        // Occupied right hand (CoreDrill / ArcFurnace) must not open door, nor may free left hand open it.
        assert!(!avatar.use_left_hand(&mut world), "Left hand must never open doors");
        let mut occupied_manifest = avatar.snapshot_manifest();
        occupied_manifest.credit_code(HeldRelic::ArcFurnace.code(), 1);
        occupied_manifest.reconcile_hands(HeldRelic::ArcFurnace.code(), 0);
        avatar.commit_manifest(occupied_manifest);
        assert!(!avatar.use_left_hand(&mut world), "Left hand must not open door while right holds ArcFurnace");

        // Free right hand -> right-click toggles the CockpitHatch immediately.
        let mut free_manifest = avatar.snapshot_manifest();
        free_manifest.reconcile_hands(0, 0);
        avatar.commit_manifest(free_manifest);
        assert!(avatar.use_right_hand(&mut world), "Free right hand must open aimed CockpitHatch");
    }
}
