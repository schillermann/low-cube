use glam::{Mat4, Vec3};
use world::{BlockMold, MeshTarget, PlanetaryWorld, SightCone};
use crate::attire::{EvaAttire, HeldRelic, LimbFrame, SightMode, ToolHologram};
use crate::avatar::{Avatar, AvatarMotor, AvatarOptics, AvatarPresence, BlackBoxDeck, PhotoPort, SatchelPort};
use crate::black_box::{IncidentMedium, PresenceSink};
use crate::controls::{ActionBindings, InputTrigger, KeyboardControls};
use super::catalog::{ReadyFirstCatalog, SlateCatalog, SpaceAgeCatalog};
use super::glass::SlateProjection;
use super::sight::SightCapture;
use super::state::{SlateConsole, SlateMode, SlateOutcome};

/// Pure-OOP `Avatar` decorator adding the frameless Expanse glass slate and EVA Multi-Tool holo-printing (`3` fields).
pub struct HoloSlateAvatar {
    origin: Box<dyn Avatar>,
    console: SlateConsole,
    catalog: Box<dyn SlateCatalog>,
}

impl HoloSlateAvatar {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: Box<dyn Avatar>, console: SlateConsole, catalog: Box<dyn SlateCatalog>) -> Self {
        Self { origin, console, catalog }
    }

    /// Secondary constructor wrapping an avatar with the prioritized Space-Age catalog and given bindings.
    pub fn wrapping(origin: Box<dyn Avatar>, bindings: ActionBindings) -> Self {
        Self::new(
            origin,
            SlateConsole::stowed(bindings),
            Box::new(ReadyFirstCatalog::new(SpaceAgeCatalog::new())),
        )
    }

    fn capture(&self) -> SightCapture {
        SightCapture::from_avatar(self.origin.as_ref())
    }

    fn try_holo_print(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        let sight = self.capture();
        if !sight.multi_tool_held() {
            return false;
        }
        let Some((entry, mold)) = self.console.blueprint().selected_entry() else {
            return false;
        };
        let manifest = self.origin.snapshot_manifest();
        let Some(remaining) = entry.consume_for_world_print(manifest) else {
            return false;
        };
        let (eye, forward, foot_pos, _, _) = sight.aim_ray();
        if !world.place_molded_surface_block(eye, forward, foot_pos, entry.print_mold(mold)) {
            return false;
        }
        self.origin.commit_manifest(remaining);
        true
    }

    fn emit_gun_hologram(&self, sight: Option<SightMode>, target: &mut dyn MeshTarget) {
        if self.console.open() {
            return;
        }
        let hologram = if let Some((entry, mold)) = self.console.blueprint().selected_entry() {
            let ready = entry.affordable_in(&self.origin.snapshot_manifest());
            Some(ToolHologram::for_readiness(entry.product(), entry.print_mold(mold), self.console.spin_phase(), ready))
        } else {
            self.capture().offhand_block_for_tool().map(|(relic, mold)| {
                ToolHologram::for_readiness(relic, mold, self.console.spin_phase(), true)
            })
        };
        if let Some(holo) = hologram {
            self.origin.emit_tool_hologram(sight, holo, target);
        }
    }
}

impl AvatarOptics for HoloSlateAvatar {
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
        let SlateMode::Open { category, cursor } = self.console.mode() else {
            return self.origin.emit_inspection_stage(aspect, target);
        };
        let (eye, forward, _, right, cam_up) = self.capture().aim_ray();
        let view_frame = LimbFrame::new(eye, right, cam_up, forward);
        let manifest = self.origin.snapshot_manifest();
        let mut entries = Vec::with_capacity(8);
        self.catalog.collect_category(category, &manifest, &mut entries);
        let armed_mold = self.console.blueprint().selected_entry().map_or(BlockMold::cube(), |(_, m)| m);
        SlateProjection::new(category, &entries, (cursor, self.console.spin_phase()), &manifest)
            .emit(&view_frame, armed_mold, target);
        let vp = self.origin.view_projection_for_sight(aspect, SightMode::FirstPersonSight);
        let light = (cam_up * 0.55 - forward * 0.80 + right * 0.20).normalize_or_zero();
        Some((vp, light))
    }
}

impl AvatarPresence for HoloSlateAvatar {
    fn emit_appearance(&self, target: &mut dyn MeshTarget) {
        self.origin.emit_appearance(target);
        self.emit_gun_hologram(None, target);
    }
    fn emit_appearance_for_sight(&self, sight: SightMode, target: &mut dyn MeshTarget) {
        self.origin.emit_appearance_for_sight(sight, target);
        self.emit_gun_hologram(Some(sight), target);
    }
    fn emit_figure(&self, target: &mut dyn MeshTarget) {
        self.origin.emit_figure(target);
        self.emit_gun_hologram(None, target);
    }
    fn emit_figure_for_sight(&self, sight: SightMode, target: &mut dyn MeshTarget) {
        self.origin.emit_figure_for_sight(sight, target);
        self.emit_gun_hologram(Some(sight), target);
    }
    fn present_vessel(&self, sink: &mut dyn world::VesselSink) { self.origin.present_vessel(sink); }

    fn planned_mount(&self, world: &dyn PlanetaryWorld) -> Option<world::PlannedMount> {
        if self.console.open() {
            return None;
        }
        let sight = self.capture();
        if sight.multi_tool_held() {
            if let Some((entry, mold)) = self.console.blueprint().selected_entry() {
                let (eye, forward, foot_pos, _, _) = sight.aim_ray();
                return world.plan_molded_block(eye, forward, foot_pos, entry.print_mold(mold));
            }
        }
        self.origin.planned_mount(world)
    }

    fn emit_placement_preview(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        if self.console.open() {
            return;
        }
        if self.capture().multi_tool_held() && self.console.blueprint().selected_entry().is_some() {
            if let Some(planned) = self.planned_mount(world) {
                planned.emit_hologram(target);
            }
            return;
        }
        self.origin.emit_placement_preview(world, target);
    }

    fn sector_stamp(&self) -> (u8, i32, i32, i32) { self.origin.sector_stamp() }
    fn visible_slices(&self, world: &dyn PlanetaryWorld) -> u32 { self.origin.visible_slices(world) }
    fn drain_meadow(&self, world: &dyn PlanetaryWorld, ring: &mut world::MeadowRing, target: &mut dyn MeshTarget) -> Option<usize> {
        self.origin.drain_meadow(world, ring, target)
    }
    fn sync_world_presence(&self, world: &mut dyn PlanetaryWorld) { self.origin.sync_world_presence(world); }
    fn report_presence(&self, sink: &mut dyn PresenceSink) { self.origin.report_presence(sink); }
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
    fn satchel_open(&self) -> bool { self.origin.satchel_open() }
    fn snapshot_manifest(&self) -> world::SatchelManifest { self.origin.snapshot_manifest() }
    fn commit_manifest(&mut self, manifest: world::SatchelManifest) { self.origin.commit_manifest(manifest); }
}

impl AvatarMotor for HoloSlateAvatar {
    fn rotate_view(&mut self, dx: f32, dy: f32) {
        if !self.console.open() {
            self.origin.rotate_view(dx, dy);
        }
    }

    fn act_hand(&mut self, side: f32, world: &mut dyn PlanetaryWorld) -> bool {
        if self.console.open() {
            let manifest = self.origin.snapshot_manifest();
            let (next, outcome) = self.console.activate_highlighted(manifest, self.catalog.as_ref());
            self.console = next;
            if let SlateOutcome::Fabricated(updated) = outcome {
                self.origin.commit_manifest(updated);
            }
            return false;
        }
        if self.origin.satchel_open() {
            return self.origin.act_hand(side, world);
        }
        if side > 0.0 && self.try_holo_print(world) {
            return true;
        }
        if side < 0.0 {
            let (right, left) = self.capture().hand_codes();
            if right == HeldRelic::RigWrench.code() && left != HeldRelic::RigWrench.code() {
                return self.origin.act_hand(1.0, world);
            }
        }
        self.origin.act_hand(side, world)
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
        if !self.console.open() {
            self.origin.step_motion(dt, controls, world);
        }
    }

    fn emit_reticle_for_aspect(&self, aspect: f32, target: &mut dyn MeshTarget) {
        if !self.console.open() {
            self.origin.emit_reticle_for_aspect(aspect, target);
        }
    }
}

impl Avatar for HoloSlateAvatar {
    fn apply_attire(&mut self, attire: EvaAttire) { self.origin.apply_attire(attire); }

    fn apply_bindings(&mut self, bindings: ActionBindings) {
        self.console = self.console.with_bindings(bindings);
        self.origin.apply_bindings(bindings);
    }

    fn dispatch_trigger(&mut self, trigger: InputTrigger) -> bool {
        if self.origin.typing_text() {
            return self.origin.dispatch_trigger(trigger);
        }
        let was_open = self.console.open();
        let manifest = self.origin.snapshot_manifest();
        let (next, outcome) = self.console.handle_trigger(
            trigger, self.capture().multi_tool_held(), manifest, self.catalog.as_ref(),
        );
        self.console = next;
        if !was_open && self.console.open() {
            let _ = self.origin.dispatch_trigger(InputTrigger::Key(winit::keyboard::KeyCode::Escape));
        }
        match outcome {
            SlateOutcome::Ignored => self.origin.dispatch_trigger(trigger),
            SlateOutcome::Consumed | SlateOutcome::ArmedWorldPrint => true,
            SlateOutcome::Fabricated(updated) => {
                self.origin.commit_manifest(updated);
                true
            }
        }
    }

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
