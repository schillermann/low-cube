use crate::{ClimateZone, Face, SurfaceFrame, WorldSeed};
use super::full_cube_ground::FullCubeGround;
use super::meridian_ground::MeridianGround;
use super::planting_ground::PlantingGround;
use super::seeded_ground::SeededGround;
use super::spawn_ground::SpawnSanctuaryGround;
use super::surface_ground::SurfaceGround;
use super::woodland_ground::WoodlandGround;

struct ZoneWoodland<'a> {
    origin: WoodlandGround<FullCubeGround<'a, SurfaceGround<'a>>>,
}

impl<'a> ZoneWoodland<'a> {
    const fn new(origin: WoodlandGround<FullCubeGround<'a, SurfaceGround<'a>>>) -> Self {
        Self { origin }
    }

    fn on_face(origin: &'a dyn Face, frame: &'a SurfaceFrame, half_size: f32, zone: ClimateZone) -> Self {
        let surface = SurfaceGround::new(origin, frame, half_size);
        let full_cube = FullCubeGround::new(surface, origin, frame, half_size);
        Self::new(WoodlandGround::in_zone(full_cube, zone))
    }
}

impl PlantingGround for ZoneWoodland<'_> {
    fn ground_elevation(&self, cell_u: i32, cell_v: i32) -> f32 {
        self.origin.ground_elevation(cell_u, cell_v)
    }

    fn receptive(&self, cell_u: i32, cell_v: i32, hash: i32) -> bool {
        self.origin.receptive(cell_u, cell_v, hash)
    }
}

/// Domain envelope concealing the seeded, meridian-cleared, spawn-sanctuary woodland ground (`1` field).
pub(super) struct SanctuarySoil<'a> {
    origin: SpawnSanctuaryGround<MeridianGround<SeededGround<ZoneWoodland<'a>>>>,
}

impl<'a> SanctuarySoil<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: SpawnSanctuaryGround<MeridianGround<SeededGround<ZoneWoodland<'a>>>>) -> Self {
        Self { origin }
    }

    /// Secondary constructor assembling the biome planting ground for a planetary face.
    pub(super) fn for_zone(
        origin: &'a dyn Face,
        frame: &'a SurfaceFrame,
        half_size: f32,
        biome: (ClimateZone, WorldSeed),
    ) -> Self {
        let (zone, seed) = biome;
        let woodland = ZoneWoodland::on_face(origin, frame, half_size, zone);
        let seeded = SeededGround::new(woodland, seed);
        let meridian = MeridianGround::new(seeded, 1.2);
        Self::new(SpawnSanctuaryGround::new(meridian, zone, 4.5))
    }
}

impl PlantingGround for SanctuarySoil<'_> {
    fn ground_elevation(&self, cell_u: i32, cell_v: i32) -> f32 {
        self.origin.ground_elevation(cell_u, cell_v)
    }

    fn receptive(&self, cell_u: i32, cell_v: i32, hash: i32) -> bool {
        self.origin.receptive(cell_u, cell_v, hash)
    }
}
