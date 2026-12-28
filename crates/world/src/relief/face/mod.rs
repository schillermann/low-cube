mod blueprints;
mod cache;
mod facets;
mod meadow_ring;
mod patch_grid;

use crate::brick_arena::RawAtom;
use crate::topology::ClimateZone;
use crate::WorldSeed;
use super::elevation::{ReliefElevation, ZonedRelief};
use super::mineral_vein::{HollowVeins, LivingVeins, SubterraneanVeins};
use super::palette::ReliefPalette;
use super::strata::ReliefStrata;
use super::terraced::TerracedRelief;
use self::blueprints::ReliefDomain;
use self::cache::ReliefCellCache;
pub use self::meadow_ring::{MeadowRing, MeadowStamp, MEADOW_RING_SLOTS};

/// Planetary relief face generating undulating climbable terrain and subterranean cavities ("Tell, Don't Ask").
pub struct FacetedReliefFace {
    domain: ReliefDomain,
    palette: ReliefPalette,
    cache: ReliefCellCache,
}

impl FacetedReliefFace {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(domain: ReliefDomain, palette: ReliefPalette, cache: ReliefCellCache) -> Self {
        Self { domain, palette, cache }
    }

    /// Secondary constructor assembling a relief face with explicit subterranean vein authority.
    pub fn in_zone_with_veins(
        zone: ClimateZone,
        half_size: f32,
        divisions: u32,
        veins: Box<dyn SubterraneanVeins>,
    ) -> Self {
        let zoned = Box::new(ZonedRelief::in_climate(zone, half_size));
        Self::alien_with_palette(zone, half_size, divisions, zoned, ReliefPalette::for_zone(zone), veins)
    }

    /// Secondary constructor assembling an authoritative relief face with living mineral veins.
    pub fn in_zone(zone: ClimateZone, half_size: f32, divisions: u32) -> Self {
        Self::seeded_in_zone(zone, half_size, divisions, WorldSeed::origin())
    }

    /// Secondary constructor assembling a seeded authoritative relief face with living mineral veins.
    pub fn seeded_in_zone(zone: ClimateZone, half_size: f32, divisions: u32, seed: WorldSeed) -> Self {
        let zoned = Box::new(ZonedRelief::in_climate_seeded(zone, half_size, seed));
        let veins = Box::new(LivingVeins::ambient(seed.mix_vein(zone.index() as u64 + 1)));
        Self::alien_with_palette(zone, half_size, divisions, zoned, ReliefPalette::for_zone(zone), veins)
    }

    /// Secondary constructor assembling a zero-knowledge client relief face without unexposed ores.
    pub fn hollow_in_zone(zone: ClimateZone, half_size: f32, divisions: u32) -> Self {
        Self::hollow_seeded_in_zone(zone, half_size, divisions, WorldSeed::origin())
    }

    /// Secondary constructor assembling a seeded zero-knowledge client relief face without unexposed ores.
    pub fn hollow_seeded_in_zone(zone: ClimateZone, half_size: f32, divisions: u32, seed: WorldSeed) -> Self {
        let zoned = Box::new(ZonedRelief::in_climate_seeded(zone, half_size, seed));
        Self::alien_with_palette(zone, half_size, divisions, zoned, ReliefPalette::for_zone(zone), Box::new(HollowVeins::untouched()))
    }

    /// Secondary constructor assembling a cratered lunar regolith face with explicit vein authority.
    pub fn lunar_with_veins(
        zone: ClimateZone,
        half_size: f32,
        divisions: u32,
        crater_relief: Box<dyn ReliefElevation>,
        veins: Box<dyn SubterraneanVeins>,
    ) -> Self {
        Self::alien_with_palette(zone, half_size, divisions, crater_relief, ReliefPalette::lunar_regolith(zone), veins)
    }

    /// Secondary constructor assembling an alien planetary or asteroidal face with bespoke elevation and palette.
    pub fn alien_with_palette(
        zone: ClimateZone,
        half_size: f32,
        divisions: u32,
        elevation: Box<dyn ReliefElevation>,
        palette: ReliefPalette,
        veins: Box<dyn SubterraneanVeins>,
    ) -> Self {
        let frame = zone.surface_frame(half_size);
        let relief = Box::new(TerracedRelief::with_veins(elevation, (divisions as i32) / 2, veins));
        Self::new(
            ReliefDomain::new(frame, relief),
            palette,
            ReliefCellCache::empty(ReliefStrata::new(), divisions),
        )
    }

    /// Returns this relief face with a zero-brick `OriginStone` sanctuary plinth at `(-1, -1)`.
    pub fn with_origin_plinth(mut self) -> Self {
        self.domain.relief.crown_origin_plinth();
        self
    }

    /// Returns this relief face with an additional unboxed `RawAtom` stacked at `(u, v, base)`.
    pub fn with_molded_block(mut self, u: i32, v: i32, base: f32, atom: RawAtom) -> Self {
        self.domain.relief.stack_molded_cell(u, v, base, atom);
        self.cache.record_molded(u, v);
        self
    }

    fn refresh_neighborhood(&mut self, cu: i32, cv: i32, half: i32, radius: i32) {
        self.cache.refresh_neighborhood(cu, cv, half, radius, &self.domain.frame, self.domain.relief.as_ref(), &self.palette);
    }

    fn scan_column_world(
        &self,
        base: glam::Vec3,
        up_step: glam::Vec3,
        overhead_probes: usize,
        out_solid: &mut [bool],
    ) -> bool {
        let (u0, v0) = self.domain.frame.decompose(base);
        let (u1, v1) = self.domain.frame.decompose(base + up_step);
        if (u1 - u0).abs() < 1e-4 && (v1 - v0).abs() < 1e-4 {
            let elev0 = self.domain.frame.elevation_of(base);
            let d_elev = self.domain.frame.elevation_of(base + up_step) - elev0;
            return self.domain.relief.scan_column_opacity(u0, v0, elev0, d_elev, overhead_probes, out_solid);
        }
        for (step, slot) in out_solid.iter_mut().enumerate() {
            *slot = self.domain.relief.solid_at_world(&self.domain.frame, base + up_step * (step as f32));
        }
        if out_solid.last().copied().unwrap_or(false) {
            return false;
        }
        let top_step = out_solid.len();
        for probe in 0..overhead_probes {
            if self.domain.relief.solid_at_world(&self.domain.frame, base + up_step * ((top_step + probe) as f32)) {
                return false;
            }
        }
        true
    }
}
