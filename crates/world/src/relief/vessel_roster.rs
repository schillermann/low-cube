use crate::frame::SurfaceFrame;
use crate::grid_body::GridFleet;
use super::cantilever_rig::RigRegistry;
use super::craft_entity::VesselSink;

/// Polymorphic domain classification separating terrain-patch rebuilds from independent vessel buffer updates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlteredDomain {
    Terrain((i32, i32)),
    Vessel,
}

/// Focused polymorphic contract presenting active spacecraft hulls to a `VesselSink`.
pub trait VesselRoster {
    fn present_vessels(&self, frame: &SurfaceFrame, sink: &mut dyn VesselSink);
}

/// Fleet `VesselRoster` presenting parked and free-flying `GridFleet` vessels (`1` field).
pub struct FleetVessels<'a> {
    fleet: &'a GridFleet,
}

impl<'a> FleetVessels<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(fleet: &'a GridFleet) -> Self {
        Self { fleet }
    }
}

impl VesselRoster for FleetVessels<'_> {
    fn present_vessels(&self, _frame: &SurfaceFrame, sink: &mut dyn VesselSink) {
        self.fleet.present_vessels(sink);
    }
}

/// Pure-OOP `VesselRoster` decorator layering crane-hoisted `RigRegistry` vessels over an origin roster (`2` fields).
pub struct RiggedVessels<'a, R> {
    origin: R,
    rigs: &'a RigRegistry,
}

impl<'a, R> RiggedVessels<'a, R> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: R, rigs: &'a RigRegistry) -> Self {
        Self { origin, rigs }
    }
}

impl<R: VesselRoster> VesselRoster for RiggedVessels<'_, R> {
    fn present_vessels(&self, frame: &SurfaceFrame, sink: &mut dyn VesselSink) {
        self.origin.present_vessels(frame, sink);
        self.rigs.visit_entries(|mast, rig| rig.present_hoisted_vessel(mast, frame, sink));
    }
}

/// Focused collaborator routing coat and signal mutations across crane vessels, fleet, and terrain crust (`3` fields).
pub struct DomainAlteration<'a> {
    rigs: &'a mut RigRegistry,
    fleet: &'a mut GridFleet,
    crust: &'a mut crate::grid_body::GridBody,
}

impl<'a> DomainAlteration<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        rigs: &'a mut RigRegistry,
        fleet: &'a mut GridFleet,
        crust: &'a mut crate::grid_body::GridBody,
    ) -> Self {
        Self { rigs, fleet, crust }
    }

    pub fn revise_at(
        self,
        world_pos: glam::Vec3,
        u: i32,
        v: i32,
        layer_elev: f32,
        edit: impl Fn(crate::RawAtom) -> Option<crate::RawAtom>,
    ) -> Option<(crate::RawAtom, AlteredDomain)> {
        if let Some((_, _, atom)) = self.rigs.revise_atom_at(u, v, layer_elev, &edit).or_else(|| {
            crate::grid_body::FleetSurfaceOps::new(self.fleet).revise_atom_at(world_pos, &edit)
        }) {
            return Some((atom, AlteredDomain::Vessel));
        }
        self.crust
            .revise_atom_at(u, v, layer_elev, edit)
            .map(|(cu, cv, atom)| (atom, AlteredDomain::Terrain((cu, cv))))
    }

    pub fn coat_at(
        self,
        world_pos: glam::Vec3,
        u: i32,
        v: i32,
        layer_elev: f32,
        coat: crate::SurfaceCoat,
    ) -> Option<AlteredDomain> {
        if self.rigs.coat_at(u, v, layer_elev, coat).is_some()
            || crate::grid_body::FleetSurfaceOps::new(self.fleet)
                .coat_at(world_pos, coat)
                .is_some()
        {
            return Some(AlteredDomain::Vessel);
        }
        self.crust.coat_at(u, v, layer_elev, coat).map(AlteredDomain::Terrain)
    }

    pub fn signal_at(
        self,
        world_pos: glam::Vec3,
        u: i32,
        v: i32,
        layer_elev: f32,
        command: crate::SignalCommand,
    ) -> Option<(bool, AlteredDomain)> {
        if let Some(active) = self.rigs.apply_signal_at(u, v, layer_elev, command).or_else(|| {
            crate::grid_body::FleetSurfaceOps::new(self.fleet)
                .apply_signal_at(world_pos, u, v, layer_elev, command)
        }) {
            return Some((active, AlteredDomain::Vessel));
        }
        self.crust
            .apply_signal_at(u, v, layer_elev, command)
            .map(|active| (active, AlteredDomain::Terrain((u, v))))
    }

    pub fn step_hatches(self, dt: f32) -> (Vec<(i32, i32)>, bool) {
        let mut active = false;
        self.rigs.visit_bodies_mut(|rig| {
            let _ = rig.hull_mason().step_hatches(dt);
            active |= rig.structure().hatches_active();
        });
        let _ = self.fleet.step_hatches(dt);
        active |= self.fleet.hatches_active();
        let (cells, crust_active) = self.crust.crust_mut().step_hatches(dt);
        (cells, active || crust_active)
    }
}
