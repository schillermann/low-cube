use glam::Vec3;
use world::{
    BodyMotion, CraneDockOrder, CraneDockResult, CraftIdentity, CraftPose, GridBodyState,
    RigClampOutcome, VehicleAssembly, WorldFact,
};
use crate::chronicled_planet::ChronicledPlanet;

impl ChronicledPlanet<'_> {
    pub(crate) fn record_crane_mooring(&mut self, order: CraneDockOrder<'_>) -> CraneDockResult {
        match order {
            CraneDockOrder::ToggleClamp(eye, direction) => {
                let res = self.origin.enact_crane_mooring(CraneDockOrder::ToggleClamp(eye, direction));
                if let CraneDockResult::Toggled(ref outcome, _) = res {
                    self.record_clamp_outcome(outcome);
                }
                res
            }
            CraneDockOrder::UndockAtMast(mast_world) => {
                let CraneDockResult::Undocked(assembly, mast) =
                    self.origin.enact_crane_mooring(CraneDockOrder::UndockAtMast(mast_world))
                else {
                    return CraneDockResult::Unchanged;
                };
                let slot = self.journal.local_slot();
                let id = assembly.identity();
                if id.assigned() {
                    let bp = assembly.blueprint().clone();
                    if self.journal.register_local_blueprint(bp.clone()) {
                        self.journal.inscribe_fact(WorldFact::CraftCommissioned { blueprint: bp });
                    }
                    if !self.journal.claim_local_helm(id, slot) {
                        let _ = self.origin.park_vehicle(assembly);
                        return CraneDockResult::Unchanged;
                    }
                    self.record_scoped(mast_world, WorldFact::RigUndocked { craft: id, mast_world });
                }
                CraneDockResult::Undocked(assembly, mast)
            }
            CraneDockOrder::DockAssembly(assembly) => {
                let res = self.origin.enact_crane_mooring(CraneDockOrder::DockAssembly(assembly));
                if let CraneDockResult::Docked(ref clamped, _, _) = res {
                    let id = assembly.identity();
                    if id.assigned() {
                        let bp = assembly.blueprint().clone();
                        if self.journal.register_local_blueprint(bp.clone()) {
                            self.journal.inscribe_fact(WorldFact::CraftCommissioned { blueprint: bp });
                        }
                        self.journal.release_local_helm(id);
                        let rig_origin = clamped.clamped_mast().unwrap_or_else(|| assembly.origin());
                        self.record_scoped(rig_origin, WorldFact::CraftDockedOnRig { craft: id, rig_origin });
                    }
                }
                res
            }
            CraneDockOrder::DockById(craft, rig_origin, fallback) => {
                let res = self.origin.enact_crane_mooring(CraneDockOrder::DockById(craft, rig_origin, fallback));
                if matches!(res, CraneDockResult::DockedCell(_)) && craft.assigned() {
                    self.journal.release_local_helm(craft);
                    self.record_scoped(rig_origin, WorldFact::CraftDockedOnRig { craft, rig_origin });
                }
                res
            }
            other @ (CraneDockOrder::WeldNextLayer(_) | CraneDockOrder::CoatDockedHull(_, _)) => {
                self.origin.enact_crane_mooring(other)
            }
        }
    }

    fn record_clamp_outcome(&mut self, outcome: &RigClampOutcome) {
        match outcome {
            RigClampOutcome::Unchanged => {}
            RigClampOutcome::Undocked { blueprint, pose, mast_world } => {
                let id = blueprint.identity();
                if id.assigned() {
                    if self.journal.register_local_blueprint(blueprint.clone()) {
                        self.journal.inscribe_fact(WorldFact::CraftCommissioned { blueprint: blueprint.clone() });
                    }
                    self.record_scoped(*mast_world, WorldFact::RigUndocked { craft: id, mast_world: *mast_world });
                    self.journal.release_local_helm(id);
                    self.record_scoped(pose.origin(), WorldFact::HelmReleased { craft: id, pose: *pose });
                }
            }
            RigClampOutcome::Docked { craft, blueprint, mast_world } => {
                if craft.assigned() {
                    if self.journal.register_local_blueprint(blueprint.clone()) {
                        self.journal.inscribe_fact(WorldFact::CraftCommissioned { blueprint: blueprint.clone() });
                    }
                    self.journal.release_local_helm(*craft);
                    self.record_scoped(*mast_world, WorldFact::CraftDockedOnRig { craft: *craft, rig_origin: *mast_world });
                }
            }
        }
    }

    pub(crate) fn record_park_moving(
        &mut self,
        assembly: VehicleAssembly,
        linear_vel: Vec3,
        angular_vel: Vec3,
        proper_accel: Vec3,
    ) -> bool {
        let id = assembly.identity();
        let pose = assembly.pose();
        let bp = assembly.blueprint().clone();
        let ok = self.origin.park_moving_vehicle(assembly, linear_vel, angular_vel, proper_accel);
        if ok && id.assigned() {
            if self.journal.register_local_blueprint(bp.clone()) {
                self.journal.inscribe_fact(WorldFact::CraftCommissioned { blueprint: bp });
            }
            self.journal.release_local_helm(id);
            let moving = linear_vel.length_squared() > 1e-4
                || angular_vel.length_squared() > 1e-6
                || proper_accel.length_squared() > 1e-4;
            let fact = if moving {
                let motion = BodyMotion::new(pose, linear_vel, angular_vel, proper_accel);
                WorldFact::GridBodyState { state: GridBodyState::new(id, motion, None, Vec::new()) }
            } else {
                WorldFact::HelmReleased { craft: id, pose }
            };
            self.record_scoped(pose.origin(), fact);
        }
        ok
    }

    pub(crate) fn record_park_by_id(&mut self, craft: CraftIdentity, pose: CraftPose) -> bool {
        let ok = self.origin.park_craft_by_id(craft, pose);
        if ok {
            self.journal.release_local_helm(craft);
            self.record_scoped(pose.origin(), WorldFact::HelmReleased { craft, pose });
        }
        ok
    }

    pub(crate) fn record_park_body_state(&mut self, craft: CraftIdentity, motion: BodyMotion) -> bool {
        let ok = self.origin.park_body_state(craft, motion);
        if ok {
            self.journal.release_local_helm(craft);
            let state = GridBodyState::new(craft, motion, None, Vec::new());
            self.record_scoped(motion.pose().origin(), WorldFact::GridBodyState { state });
        }
        ok
    }
}
