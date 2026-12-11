use glam::{Mat4, Vec3};
use world::{MeshTarget, PlanetaryWorld, SightCone, SignalRelay};
use crate::attire::{EvaAttire, PhotoShutter, SightMode};
use crate::black_box::{IncidentMedium, PresenceSink};
use crate::controls::{ActionBindings, ControlAction, InputTrigger, KeyboardControls};
use super::{Avatar, AvatarMotor, AvatarOptics, AvatarPresence, BlackBoxDeck, PhotoPort, SatchelPort};

/// Pure-OOP `Avatar` decorator managing wireless `SignalButton` radio-channel links and Variant-4 visuals (`3` fields).
pub struct SignalAvatar {
    origin: Box<dyn Avatar>,
    bindings: ActionBindings,
    relay: SignalRelay,
}

impl SignalAvatar {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: Box<dyn Avatar>, bindings: ActionBindings, relay: SignalRelay) -> Self {
        Self { origin, bindings, relay }
    }

    /// Secondary constructor decorating an `Avatar` with an empty wireless `SignalRelay`.
    pub fn wrapping(origin: Box<dyn Avatar>, bindings: ActionBindings) -> Self {
        Self::new(origin, bindings, SignalRelay::empty())
    }

    fn aimed_face(&self, world: &dyn PlanetaryWorld) -> Option<world::AimedFace> {
        self.origin
            .sight_cone()
            .gaze(|eye, dir| world.aimed_surface_face(eye, dir))
    }
}

impl AvatarOptics for SignalAvatar {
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

impl AvatarPresence for SignalAvatar {
    fn emit_appearance(&self, target: &mut dyn MeshTarget) { self.origin.emit_appearance(target); }
    fn emit_appearance_for_sight(&self, sight: SightMode, target: &mut dyn MeshTarget) {
        self.origin.emit_appearance_for_sight(sight, target);
    }
    fn emit_figure(&self, target: &mut dyn MeshTarget) { self.origin.emit_figure(target); }
    fn emit_figure_for_sight(&self, sight: SightMode, target: &mut dyn MeshTarget) {
        self.origin.emit_figure_for_sight(sight, target);
    }
    fn emit_tool_hologram(&self, sight: Option<SightMode>, hologram: crate::attire::ToolHologram, target: &mut dyn MeshTarget) {
        self.origin.emit_tool_hologram(sight, hologram, target);
    }
    fn tool_muzzle(&self) -> Option<Vec3> { self.origin.tool_muzzle() }
    fn present_vessel(&self, sink: &mut dyn world::VesselSink) { self.origin.present_vessel(sink); }
    fn planned_mount(&self, world: &dyn PlanetaryWorld) -> Option<world::PlannedMount> {
        self.origin.planned_mount(world)
    }
    fn emit_placement_preview(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        self.origin.emit_placement_preview(world, target);
        self.relay.emit_world_cues(target);
    }
    fn emit_signal_xray(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        self.origin.emit_signal_xray(world, target);
        if self.relay.link_count() == 0 && !self.relay.pairing_armed() {
            return;
        }
        let aimed = self.aimed_face(world);
        self.relay.emit_xray(aimed, target);
    }
    fn sector_stamp(&self) -> (u8, i32, i32, i32) { self.origin.sector_stamp() }
    fn visible_slices(&self, world: &dyn PlanetaryWorld) -> u32 { self.origin.visible_slices(world) }
    fn drain_meadow(&self, world: &dyn PlanetaryWorld, ring: &mut world::MeadowRing, target: &mut dyn MeshTarget) -> Option<usize> {
        self.origin.drain_meadow(world, ring, target)
    }
    fn sync_world_presence(&self, world: &mut dyn PlanetaryWorld) { self.origin.sync_world_presence(world); }
    fn report_presence(&self, sink: &mut dyn PresenceSink) { self.origin.report_presence(sink); }
    fn helm_occupied(&self) -> bool { self.origin.helm_occupied() }
}

impl PhotoPort for SignalAvatar {
    fn take_photo_shutter(&mut self) -> PhotoShutter { self.origin.take_photo_shutter() }
    fn apply_polaroid_mosaic(&mut self, mosaic: Vec<Vec3>) { self.origin.apply_polaroid_mosaic(mosaic); }
    fn trigger_log_sheet(&mut self, ticks: u16, anomalies: u8) { self.origin.trigger_log_sheet(ticks, anomalies); }
    #[cfg(test)]
    fn polaroid_tilt(&self) -> f32 { self.origin.polaroid_tilt() }
}

impl BlackBoxDeck for SignalAvatar {
    fn black_box_active(&self) -> bool { self.origin.black_box_active() }
    fn black_box_populated(&self) -> bool { self.origin.black_box_populated() }
    fn black_box_summary(&self) -> (usize, u8) { self.origin.black_box_summary() }
    fn toggle_black_box(&mut self) -> bool { self.origin.toggle_black_box() }
    fn export_incident_dossier(&mut self, medium: &mut dyn IncidentMedium) -> Option<u8> {
        self.origin.export_incident_dossier(medium)
    }
}

impl SatchelPort for SignalAvatar {
    fn satchel_open(&self) -> bool { self.origin.satchel_open() }
    fn snapshot_manifest(&self) -> world::SatchelManifest { self.origin.snapshot_manifest() }
    fn commit_manifest(&mut self, manifest: world::SatchelManifest) { self.origin.commit_manifest(manifest); }
    fn mounted_nozzle(&self) -> crate::attire::ToolNozzle { self.origin.mounted_nozzle() }
    fn mount_nozzle(&mut self, nozzle: crate::attire::ToolNozzle) { self.origin.mount_nozzle(nozzle); }
    fn turn_nozzle(&mut self, radians: f32) { self.origin.turn_nozzle(radians); }
    fn present_tablet(&mut self, tablet: crate::attire::TabletPresentation) { self.origin.present_tablet(tablet); }
    fn selected_satchel_block(&self) -> Option<(crate::attire::HeldRelic, world::BlockMold)> {
        self.origin.selected_satchel_block()
    }
    fn print_armed_blueprint(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.origin.print_armed_blueprint(world)
    }
}

impl AvatarMotor for SignalAvatar {
    fn rotate_view(&mut self, dx: f32, dy: f32) { self.origin.rotate_view(dx, dy); }

    fn act_hand(&mut self, side: f32, world: &mut dyn PlanetaryWorld) -> bool {
        if side > 0.0 {
            if let Some(face) = self.aimed_face(world) {
                if self.relay.press_at(face, world) {
                    return true;
                }
            }
        }
        self.origin.act_hand(side, world)
    }

    fn release_hand(&mut self, world: &mut dyn PlanetaryWorld) -> bool { self.origin.release_hand(world) }

    fn step_digging(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        let hatch_moved = self.relay.step_world_signals(world);
        self.origin.step_digging(world) || hatch_moved
    }

    fn adjust_aimed_rig(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        if self.bindings.matches(ControlAction::SignalSwitch, trigger) {
            if let Some(face) = self.aimed_face(world) {
                if self.relay.press_at(face, world) {
                    return true;
                }
            }
        }
        if self.bindings.matches(ControlAction::SignalLink, trigger) {
            let aimed = self.aimed_face(world);
            if !matches!(self.relay.pair_at(aimed), world::PairingOutcome::Ignored) {
                return true;
            }
        }
        self.origin.adjust_aimed_rig(trigger, world)
    }

    fn cast_triggered_relic(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        self.origin.cast_triggered_relic(trigger, world)
    }

    fn step_motion(&mut self, dt: f32, controls: &dyn KeyboardControls, world: &dyn PlanetaryWorld) {
        self.relay.advance(dt);
        self.origin.step_motion(dt, controls, world);
    }

    fn emit_reticle_for_aspect(&self, aspect: f32, target: &mut dyn MeshTarget) {
        self.origin.emit_reticle_for_aspect(aspect, target);
    }
}

impl Avatar for SignalAvatar {
    fn apply_attire(&mut self, attire: EvaAttire) { self.origin.apply_attire(attire); }
    fn apply_bindings(&mut self, bindings: ActionBindings) {
        self.bindings = bindings;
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
    fn land_on_world(&mut self, world: &dyn PlanetaryWorld) {
        self.relay = SignalRelay::empty();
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
