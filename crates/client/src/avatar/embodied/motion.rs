use world::PlanetaryWorld;
use crate::controls::KeyboardControls;
use crate::eva_hull::{ClearHorizon, EvaContact, EvaHullSurvey};
use crate::menu::VisorNoticeKind;
use crate::order::LocomotionOrder;
use super::EmbodiedAvatar;

impl EmbodiedAvatar {
    pub(super) fn advance_motion(
        &mut self,
        dt: f32,
        controls: &dyn KeyboardControls,
        world: &dyn PlanetaryWorld,
    ) {
        let rig = self.gear.suit_rig();
        let g_vest = rig.g_vest_equipped();
        self.body.sync_suit_rig(rig);
        self.tick_ambient(dt);
        let pos = self.body.position();
        let prev_posture = self.body.posture();
        let terrain_up = world.surface_up_at(pos);
        let cargo = self.gear.cargo_ballast();
        if self.body.step_driving(dt, cargo, g_vest, controls, &mut self.sight_line, world) {
            let cur = self.body.position();
            let posture = self.body.posture();
            if posture.strain_warning_beat(prev_posture) {
                self.bearing.thump_strain_pulse();
            }
            self.sight_line.advance_lens(&LocomotionOrder::idle(), posture, dt);
            self.bearing.step_vehicle_stride(self.body.driving(), cur, world.surface_up_at(cur), dt);
            self.gear.sync_jetpack_plume(false);
            self.body.sync_visor_cues(self.pose_at(cur).eye_origin(), self.sight_line.view_direction(), world);
            return;
        }
        let landable = world.surface_contact(pos, 1.0).landable();
        let deck_or_hull_up = self.body.active_deck_up(world).or_else(|| self.body.latched_hull_up());
        let airlock_pos =
            ClearHorizon::new(pos, world).align_motion(&mut self.sight_line, deck_or_hull_up, landable, terrain_up, dt);
        if let Some(clear_pos) = airlock_pos {
            self.body.nudge_position(clear_pos);
        }
        let pos = self.body.position();
        let mut order = LocomotionOrder::idle();
        self.sight_line.drive_order(controls, &mut order);
        if deck_or_hull_up.is_none() && !landable && airlock_pos.is_none() && rig.jetpack_equipped() {
            ClearHorizon::new(pos, world).step_collar(&mut self.sight_line, order.eva_roll(), dt);
        }
        let order = self.gear.encumber_order(order);
        if let Some((deck_pos, deck_up)) = self.body.step_ship_deck(&order, g_vest, dt, world) {
            let posture = self.body.posture();
            if posture.strain_warning_beat(prev_posture) {
                self.bearing.thump_strain_pulse();
            }
            self.sight_line.reorient_cockpit(deck_up, dt);
            self.bearing.decay_tilt(dt);
            self.sight_line.advance_lens(&order, posture, dt);
            self.bearing.advance_stride(pos, deck_pos, deck_up, dt);
            self.body.relocate(deck_pos);
            self.sight_line.constrain_shoulders(false, 0.0);
            self.gear.sync_jetpack_plume(false);
            return;
        }
        if let world::CraneDockQueryReply::TurntableSpin(spin) =
            world.query_crane_mooring(world::CraneDockQueryOrder::TurntableSpin(pos - terrain_up))
        {
            spin.carry(pos, dt, |rotated_pos, axis, delta_rad| {
                self.body.nudge_position(rotated_pos);
                self.sight_line.swivel_around(axis, delta_rad);
            });
        }
        let pos = self.body.position();
        let motion_up = if landable { terrain_up } else { self.sight_line.surface_up() };
        let facing = self.sight_line.view_direction();
        self.bearing.decay_tilt(dt);
        let (final_pos, wedged) = self.body.step_pedestrian(
            &order,
            self.gear.standing_envelope(facing),
            facing,
            motion_up,
            dt,
            world,
        );
        self.gear.sync_jetpack_plume(self.body.jetpack_firing());
        self.body.reconcile_jetpack_notice(rig.jetpack_equipped());
        if !rig.jetpack_equipped()
            && !landable
            && deck_or_hull_up.is_none()
            && self.body.latched_hull_up().is_none()
            && order.thrust_commanded()
            && matches!(EvaHullSurvey::new(motion_up, world).contact(final_pos, false), EvaContact::FreeDrift)
        {
            let in_pack = self.gear.survivor_manifest().count_of(world::EVA_JETPACK_CODE) > 0;
            let kind = if in_pack {
                VisorNoticeKind::NoJetpackInPack
            } else {
                VisorNoticeKind::NoJetpackMissing
            };
            self.body.post_visor_notice(kind);
        }
        self.sight_line.advance_lens(&order, self.body.posture(), dt);
        if let Some(hull_up) = self.body.latched_hull_up() {
            self.sight_line.reorient_cockpit(hull_up, dt);
            self.bearing.advance_stride(pos, final_pos, hull_up, dt);
        } else if world.surface_contact(final_pos, 1.0).landable() {
            self.bearing.advance_stride(pos, final_pos, terrain_up, dt);
        } else {
            self.bearing.advance_stride(pos, pos, motion_up, dt);
        }
        self.body.relocate(final_pos);
        self.sight_line.constrain_shoulders(wedged, self.gear.shaft_yaw_play());
        self.body.sync_visor_cues(self.pose_at(final_pos).eye_origin(), self.sight_line.view_direction(), world);
    }
}
