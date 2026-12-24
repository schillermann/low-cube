use glam::{Mat4, Vec3};
use world::{MeshTarget, PlanetaryWorld, SightCone};
use crate::attire::{CameraMount, EvaAttire, SightMode};
use crate::controls::{ActionBindings, ControlAction, InputTrigger};
use super::super::{Avatar, AvatarOptics, AvatarPresence};
use super::EmbodiedAvatar;

impl AvatarOptics for EmbodiedAvatar {
    fn sight_cone(&self) -> SightCone {
        self.sight_cone_for_mode(self.bearing.sight())
    }

    fn sight_cone_for_mode(&self, sight: SightMode) -> SightCone {
        let vpos = self.body.visual_position();
        self.sight_line.sight_cone_at(sight, vpos, &self.pose_at(vpos), self.active_camera_lens())
    }

    fn helmet_beam(&self) -> engine::SpotlightBeam {
        if !self.gear.lamp_illuminated() || self.body.perished() {
            return engine::SpotlightBeam::extinguished();
        }
        let vf = self.visual_pose().view_frame();
        let origin = vf.point(0.11, 0.13, 0.04);
        engine::SpotlightBeam::illuminated(origin, self.sight_line.view_direction(), 16.0, 2.35)
    }

    fn view_projection_matrix(&self, aspect: f32) -> Mat4 {
        self.project_at_sight(aspect, self.bearing.sight(), self.body.hull_camera_lens())
    }

    fn view_projection_for_sight(&self, aspect: f32, sight: SightMode) -> Mat4 {
        self.project_at_sight(aspect, sight, self.active_camera_lens())
    }

    fn collect_camera_previews(&self, aspect: f32, out: &mut Vec<Mat4>) -> u8 {
        let mut rays = Vec::new();
        let active_slot = self.body.push_hull_camera_rays(&mut rays);
        for (cam_eye, cam_fwd, cam_up) in rays {
            out.push(self.sight_line.project_lens_view(aspect, cam_eye, cam_fwd, cam_up));
        }
        active_slot
    }

    fn cockpit_screen(&self) -> Option<(world::CockpitScreen, Mat4)> {
        if !matches!(self.bearing.sight(), SightMode::FirstPersonSight) {
            return None;
        }
        let (screen, lens) = self.body.cockpit_screen_feed()?;
        let feed_vp = self.sight_line.project_zoomed_lens(screen.aspect(), lens);
        Some((screen, feed_vp))
    }

    fn launch_triptych(&self) -> Option<world::LaunchTriptych> {
        self.body.launch_triptych()
    }

    fn cargo_ballast(&self) -> f32 {
        self.gear.cargo_ballast()
    }

    fn emit_intercom_bust(&self, aspect: f32, target: &mut dyn MeshTarget) -> Option<Mat4> {
        self.body.intercom_portrait().project(
            || {
                let torso = self.visual_pose().torso_frame();
                let t0 = torso.point(0.0, 0.0, 0.0);
                let tfwd = (torso.point(0.0, 0.0, 1.0) - t0).normalize_or_zero();
                let tright = (torso.point(1.0, 0.0, 0.0) - t0).normalize_or_zero();
                let tup = (torso.point(0.0, 1.0, 0.0) - t0).normalize_or_zero();
                let gaze = self.sight_line.view_direction();
                ((-gaze.dot(tright)).atan2(gaze.dot(tfwd)), gaze.dot(tup).clamp(-0.9, 0.9).asin())
            },
            |angles| self.gear.stage().emit_intercom(aspect, angles, target),
        )
    }

    fn emit_inspection_stage(&self, frame: crate::surface::DisplayFrame, target: &mut dyn MeshTarget) -> Option<(Mat4, Vec3)> {
        if self.body.perished() {
            return None;
        }
        let pose = self.visual_pose();
        if !self.emit_active_inspection(&pose, frame.dialog_canvas(), target) {
            return None;
        }
        let vp = self.project_at_sight(frame.aspect(), SightMode::FirstPersonSight, None);
        Some((vp, pose.inspection_light()))
    }
}

impl AvatarPresence for EmbodiedAvatar {
    fn emit_appearance(&self, target: &mut dyn MeshTarget) {
        self.body.emit_vehicle(target);
        self.emit_figure(target);
    }

    fn emit_appearance_for_sight(&self, sight: SightMode, target: &mut dyn MeshTarget) {
        self.body.emit_vehicle(target);
        self.emit_figure_for_sight(sight, target);
    }

    fn emit_figure(&self, target: &mut dyn MeshTarget) {
        let sight = if self.body.hull_camera_lens().is_some() {
            SightMode::LookingGlassSight
        } else {
            self.bearing.sight()
        };
        self.gear_stage().emit_appearance(
            &self.visual_pose(),
            sight,
            self.sight_line.view_direction(),
            self.sight_line.surface_up(),
            self.bearing.rhythm(),
            target,
        );
    }

    fn emit_figure_for_sight(&self, sight: SightMode, target: &mut dyn MeshTarget) {
        if !matches!(sight, SightMode::FirstPersonSight) {
            self.gear_stage().emit_appearance(
                &self.visual_pose(),
                sight,
                self.sight_line.view_direction(),
                self.sight_line.surface_up(),
                self.bearing.rhythm(),
                target,
            );
        }
    }

    fn emit_tool_hologram(&self, sight: Option<SightMode>, hologram: crate::attire::ToolHologram, target: &mut dyn MeshTarget) {
        let resolved = match sight {
            Some(SightMode::FirstPersonSight) => return,
            Some(explicit) => explicit,
            None if self.body.hull_camera_lens().is_some() => SightMode::LookingGlassSight,
            None => self.bearing.sight(),
        };
        self.gear_stage().emit_tool_hologram(&self.visual_pose(), resolved, hologram, target);
    }

    fn tool_muzzle(&self) -> Option<Vec3> {
        let sight = if self.body.hull_camera_lens().is_some() {
            SightMode::LookingGlassSight
        } else {
            self.bearing.sight()
        };
        self.gear_stage().tool_muzzle(&self.visual_pose(), sight)
    }

    fn present_vessel(&self, sink: &mut dyn world::VesselSink) {
        self.body.present_vessel(sink);
    }

    fn planned_mount(&self, world: &dyn PlanetaryWorld) -> Option<world::PlannedMount> {
        (!self.body.driving() && !self.body.perished() && self.body.hull_camera_lens().is_none())
            .then(|| self.gear.stage().planned_mount(self.surface_reach(), world))
            .flatten()
    }

    fn emit_placement_preview(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        if !self.body.driving() && !self.body.perished() && self.body.hull_camera_lens().is_none() {
            self.gear.stage().emit_preview(self.surface_reach(), world, target);
        }
    }

    fn sector_stamp(&self) -> (u8, i32, i32, i32) {
        self.body.sector_stamp()
    }

    fn visible_slices(&self, world: &dyn PlanetaryWorld) -> u32 {
        self.body.visible_slices(world)
    }

    fn drain_meadow(
        &self,
        world: &dyn PlanetaryWorld,
        ring: &mut world::MeadowRing,
        target: &mut dyn MeshTarget,
    ) -> Option<usize> {
        self.body.drain_meadow(world, ring, target)
    }

    fn sync_world_presence(&self, world: &mut dyn PlanetaryWorld) {
        world.sync_pilot_craft(self.body.pilot_craft());
        let sky_watch = self.body.hull_camera_lens().is_some_and(|(_, _, _, zoom)| zoom > 1.5);
        world.sync_sky_watch(sky_watch);
        let (pres, berth) = self.body.berth_presence(self.current_presence(), world);
        world.sync_berth_presence(pres, berth);
        let locus = world::SurvivorLocus::new(
            world.cosmic_frame(),
            self.body.position(),
            self.body.survivor_stance(),
        );
        world.commit_local_survivor(locus, self.gear.survivor_manifest());
    }

    fn seal_world_presence(&mut self, world: &mut dyn PlanetaryWorld) {
        let stance = self.body.survivor_stance();
        let position = self.body.position();
        self.body.park_helmed_craft(world);
        world.sync_pilot_craft(self.body.pilot_craft());
        let (pres, berth) = self.body.berth_presence(self.current_presence(), world);
        world.sync_berth_presence(pres, berth);
        let locus = world::SurvivorLocus::new(world.cosmic_frame(), position, stance);
        world.seal_local_survivor(locus, self.gear.survivor_manifest());
    }

    fn report_presence(&self, sink: &mut dyn crate::black_box::PresenceSink) {
        sink.receive_presence(self.current_presence());
    }

    fn helm_occupied(&self) -> bool {
        self.body.driving() || self.body.perished() || self.body.hull_camera_lens().is_some()
    }
}

impl Avatar for EmbodiedAvatar {
    fn apply_attire(&mut self, attire: EvaAttire) { self.gear.apply_attire(attire); }
    fn apply_bindings(&mut self, bindings: ActionBindings) { self.gear.apply_bindings(bindings); }
    fn dispatch_trigger(&mut self, trigger: InputTrigger) -> bool {
        if !self.body.perished() {
            if self.gear.satchel_open() && self.gear.bindings().matches(ControlAction::ControlsLegend, trigger) {
                let _ = self.gear.dispatch_trigger(InputTrigger::Key(winit::keyboard::KeyCode::Escape), &mut self.bearing, false);
                return self.body.handle_cockpit_trigger(trigger, self.gear.bindings());
            }
            if !self.gear.satchel_open() {
                if self.body.hull_camera_lens().is_some()
                    && trigger == InputTrigger::WheelClick
                    && self.bearing.press_shutter(CameraMount::Handheld(SightMode::FirstPersonSight))
                {
                    return true;
                }
                if self.body.handle_cockpit_trigger(trigger, self.gear.bindings()) {
                    return true;
                }
                if !self.body.driving()
                    && !self.body.controls_tablet_open()
                    && self.gear.bindings().matches(ControlAction::MagBoots, trigger)
                {
                    if self.gear.suit_rig().mag_boots_equipped() {
                        return self.body.toggle_mag_boots();
                    }
                    return false;
                }
                if self.body.hull_camera_lens().is_some()
                    && self.gear.bindings().matches(ControlAction::Satchel, trigger)
                {
                    return false;
                }
                if self.body.driving()
                    && (self.gear.bindings().matches(ControlAction::RollLeft, trigger)
                        || self.gear.bindings().matches(ControlAction::RollRight, trigger))
                {
                    return false;
                }
            }
        }
        self.gear.dispatch_trigger(trigger, &mut self.bearing, self.body.perished())
    }
    fn typing_text(&self) -> bool { self.gear.typing_text() }
    fn accept_typed_text(&mut self, text: &str) -> bool { self.gear.accept_text(text) }
    #[cfg(test)]
    fn install_blueprint_archive(&mut self, archive: Box<dyn crate::blueprint::BlueprintArchive>) {
        self.gear.install_blueprint_archive(archive);
    }
    fn blend_subtick(&mut self, alpha: f32) { self.body.blend_subtick(alpha); }
    fn land_on_world(&mut self, world: &mut dyn PlanetaryWorld) { self.land_from_world(world); }
    fn flush_world_notes(&mut self, world: &mut dyn PlanetaryWorld) { self.flush_world_notes(world); }
    fn reconcile_cosmic_frame(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.body.reconcile_cosmic_frame(world)
    }
    fn solar_chart_snapshot(&self, world: &dyn PlanetaryWorld) -> (crate::drive::OrrerySnapshot, f32, bool) {
        if let Some((snap, accel, fusion)) = self.body.solar_chart_snapshot() {
            let synced = snap.transfer(|_, pos, motion, course| {
                crate::drive::OrrerySnapshot::new(world.celestial_atlas(), pos, motion, course)
            });
            (synced, accel, fusion)
        } else {
            (
                crate::drive::OrrerySnapshot::new(
                    world.celestial_atlas(),
                    self.body.position(),
                    (self.sight_line.view_direction(), Vec3::ZERO),
                    crate::drive::NavigationCourse::Uncharted,
                ),
                0.0,
                false,
            )
        }
    }
    fn install_navigation_course(&mut self, course: crate::drive::NavigationCourse) {
        self.body.install_course(course);
    }
}
