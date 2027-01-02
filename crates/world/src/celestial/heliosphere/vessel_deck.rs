use glam::Vec3;
use crate::{
    BlockMold, CraftBlueprint, CraneTerminal, PlannedMount, SignAnchor, SignInscription,
    VesselDeck, VesselSink, WallDisplayBoard, WorldEarthworks, WorldFact,
};
use super::HeliosphereWorld;

pub(super) struct NearBody<'a> {
    world: &'a mut HeliosphereWorld,
}

impl<'a> NearBody<'a> {
    pub(super) const fn new(world: &'a mut HeliosphereWorld) -> Self { Self { world } }

    pub(super) fn enact<R>(self, probe: Vec3, op: impl FnOnce(&mut dyn WorldEarthworks) -> R) -> R {
        let mut vic = self.world.vicinity.borrow_mut();
        if let Some(body) = vic.ensure_near_mut(probe, self.world.ephemeris) {
            return op(body.planet_mut());
        }
        drop(vic);
        op(&mut self.world.earth)
    }

    pub(super) fn enact_recorded<R>(
        self,
        probe: Vec3,
        op: impl FnOnce(&mut dyn WorldEarthworks) -> R,
        should_record: impl FnOnce(&R) -> bool,
        fact: impl FnOnce(Vec3) -> WorldFact,
    ) -> R {
        let mut vic = self.world.vicinity.borrow_mut();
        if let Some(body) = vic.ensure_near_mut(probe, self.world.ephemeris) {
            let (id, c) = (body.body_id(), body.center());
            let out = op(body.planet_mut());
            if should_record(&out) {
                vic.record_local_fact(id, fact(c));
            }
            return out;
        }
        drop(vic);
        op(&mut self.world.earth)
    }

    pub(super) fn enact_chronicled(
        self,
        probe: Vec3,
        op: impl FnOnce(&mut dyn WorldEarthworks) -> bool,
        fact: impl FnOnce(Vec3) -> WorldFact,
    ) -> bool {
        self.enact_recorded(probe, op, |&ok| ok, fact)
    }
}

pub(super) struct NearBodyView<'a> {
    world: &'a HeliosphereWorld,
}

impl<'a> NearBodyView<'a> {
    pub(super) const fn new(world: &'a HeliosphereWorld) -> Self { Self { world } }

    pub(super) fn query<R>(self, probe: Vec3, op: impl FnOnce(&dyn WorldEarthworks) -> R) -> R {
        let mut vic = self.world.vicinity.borrow_mut();
        if let Some(body) = vic.ensure_near_mut(probe, self.world.ephemeris) {
            return op(body.planet_mut());
        }
        drop(vic);
        op(&self.world.earth)
    }
}

impl VesselDeck for HeliosphereWorld {
    fn present_vessels(&self, sink: &mut dyn VesselSink) {
        self.earth.present_vessels(sink);
        let vic = self.vicinity.borrow();
        for slot in 0..2 {
            if let Some(body) = vic.slot_body(slot) {
                body.planet().present_vessels(sink);
            }
        }
    }

    fn present_vessels_near(&self, center: Vec3, radius: f32, sink: &mut dyn VesselSink) {
        let handoff = super::orbital_earth::OrbitalEarthShell::voxel_handoff(
            self.ephemeris.proportions().earth_half(),
        );
        if self.ephemeris.frame().earth_centered() && center.length() <= handoff {
            self.earth.present_vessels_near(center, radius, sink);
        }
        let vic = self.vicinity.borrow();
        for slot in 0..2 {
            if let Some(body) = vic.slot_body(slot) {
                if body.near(center, radius) {
                    body.planet().present_vessels_near(center, radius, sink);
                }
            }
        }
    }

    fn plan_molded_block(&self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> Option<PlannedMount> {
        if let Some(body) = self.vicinity.borrow_mut().ensure_near(eye, self.ephemeris) {
            if body.near(eye, 32.0) {
                return body.planet().plan_molded_block(eye, direction, avatar_pos, mold);
            }
        }
        self.earth.plan_molded_block(eye, direction, avatar_pos, mold)
    }

    fn capture_vehicle_blueprint(&self, eye: Vec3, direction: Vec3) -> Option<CraftBlueprint> {
        if let Some(body) = self.vicinity.borrow_mut().ensure_near(eye, self.ephemeris) {
            if body.near(eye, 32.0) {
                return body.planet().capture_vehicle_blueprint(eye, direction);
            }
        }
        self.earth.capture_vehicle_blueprint(eye, direction)
    }

    fn aimed_empty_rig(&self, eye: Vec3, direction: Vec3, avatar_pos: Vec3) -> bool {
        if let Some(body) = self.vicinity.borrow_mut().ensure_near(eye, self.ephemeris) {
            if body.near(eye, 32.0) {
                return body.planet().aimed_empty_rig(eye, direction, avatar_pos);
            }
        }
        self.earth.aimed_empty_rig(eye, direction, avatar_pos)
    }

    fn collect_crane_terminals(&self, eye: Vec3, dir: Vec3, out: &mut Vec<CraneTerminal>) {
        if self.ephemeris.frame().earth_centered() && self.near_earth(eye) {
            self.earth.collect_crane_terminals(eye, dir, out);
        }
        let vic = self.vicinity.borrow();
        for slot in 0..2 {
            if let Some(body) = vic.slot_body(slot) {
                if body.near(eye, 36.0) {
                    body.planet().collect_crane_terminals(eye, dir, out);
                }
            }
        }
    }

    fn collect_wall_displays(&self, center: Vec3, radius: f32, out: &mut Vec<WallDisplayBoard>) {
        if self.ephemeris.frame().earth_centered() && self.near_earth(center) {
            self.earth.collect_wall_displays(center, radius, out);
        }
        let vic = self.vicinity.borrow();
        for slot in 0..2 {
            if let Some(body) = vic.slot_body(slot) {
                if body.near(center, radius) {
                    body.planet().collect_wall_displays(center, radius, out);
                }
            }
        }
    }

    fn display_inscription(&self, anchor: SignAnchor) -> SignInscription {
        let earth = self.earth.display_inscription(anchor);
        if !earth.vacant() {
            return earth;
        }
        let vic = self.vicinity.borrow();
        for slot in 0..2 {
            if let Some(body) = vic.slot_body(slot) {
                let ins = body.planet().display_inscription(anchor);
                if !ins.vacant() {
                    return ins;
                }
            }
        }
        SignInscription::blank()
    }
}
