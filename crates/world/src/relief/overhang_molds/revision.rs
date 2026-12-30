use crate::block::BlockMedium;
use crate::brick_arena::RawAtom;
use super::OverhangMolds;
use super::super::{AlteredDomain, DomainAlteration, MoldedStructure, NaturalStrata, ShaftExcavation};

impl OverhangMolds {
    pub fn coat_layer(&mut self, world_pos: glam::Vec3, u: i32, v: i32, layer_elev: f32, coat: crate::SurfaceCoat) -> Option<AlteredDomain> {
        DomainAlteration::new(&mut self.rigs, &mut self.fleet, &mut self.crust_body).coat_at(world_pos, u, v, layer_elev, coat)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn coat_surface_or_stratum(
        &mut self,
        strata: &NaturalStrata,
        shafts: &mut ShaftExcavation,
        world_pos: glam::Vec3,
        u: i32,
        v: i32,
        layer_elev: f32,
        ground_top: f32,
        sub: bool,
        coat: crate::SurfaceCoat,
    ) -> Option<AlteredDomain> {
        if let Some(domain) = self.coat_layer(world_pos, u, v, layer_elev, coat) {
            return Some(domain);
        }
        if !coat.painted() || layer_elev >= ground_top - 0.06 || !shafts.diggable_at(strata, u, v, layer_elev) {
            return None;
        }
        let medium = self.layer_medium_at(strata, shafts, u, v, layer_elev);
        let atom = RawAtom::full_cube(medium).with_coat(coat);
        let _ = atom.paintable().then_some(())?;
        let _ = shafts.excavate_layer(strata, self, u, v, layer_elev)?;
        self.stack_molded(u, v, ground_top, sub, layer_elev, atom)
            .then_some(AlteredDomain::Terrain((u, v)))
    }

    pub fn weld_layer(&mut self, world_pos: glam::Vec3, u: i32, v: i32, layer_elev: f32) -> Option<(BlockMedium, AlteredDomain)> {
        DomainAlteration::new(&mut self.rigs, &mut self.fleet, &mut self.crust_body)
            .revise_at(world_pos, u, v, layer_elev, |a| a.integrity().weldable().then(|| a.welded()))
            .map(|(atom, domain)| (atom.medium(), domain))
    }

    pub fn damage_layer(&mut self, world_pos: glam::Vec3, u: i32, v: i32, layer_elev: f32) -> Option<(crate::HullIntegrity, AlteredDomain)> {
        DomainAlteration::new(&mut self.rigs, &mut self.fleet, &mut self.crust_body)
            .revise_at(world_pos, u, v, layer_elev, |a| (!a.integrity().frame()).then(|| a.damaged()))
            .map(|(atom, domain)| (atom.integrity(), domain))
    }

    pub fn layer_integrity_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<crate::HullIntegrity> {
        self.decorated().hull_integrity_at(u, v, layer_elev)
    }

    pub fn apply_signal_layer(
        &mut self,
        world_pos: glam::Vec3,
        u: i32,
        v: i32,
        layer_elev: f32,
        command: crate::SignalCommand,
    ) -> Option<(bool, AlteredDomain)> {
        DomainAlteration::new(&mut self.rigs, &mut self.fleet, &mut self.crust_body)
            .signal_at(world_pos, u, v, layer_elev, command)
    }

    pub fn layer_coat_at(&self, u: i32, v: i32, layer_elev: f32) -> crate::SurfaceCoat {
        self.decorated()
            .surface_coat_at(u, v, layer_elev)
            .unwrap_or(crate::SurfaceCoat::Bare)
    }
}
