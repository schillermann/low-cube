use glam::Vec3;
use crate::lighting::{PointLightCluster, PointLightEntry};
use super::{
    DarkCavityField, OccludedEmitterField, RadianceVolume, SkyColumnField, VoxelOcclusion,
};

struct SealedChamber {
    open_roof: bool,
    sky: Vec3,
    vacuum: bool,
}

impl SealedChamber {
    const fn sealed(sky: Vec3) -> Self {
        Self { open_roof: false, sky, vacuum: false }
    }

    const fn roof_opening(sky: Vec3) -> Self {
        Self { open_roof: true, sky, vacuum: false }
    }

    const fn vacuum_sealed(sky: Vec3) -> Self {
        Self { open_roof: false, sky, vacuum: true }
    }
}

impl VoxelOcclusion for SealedChamber {
    fn opaque_voxel(&self, p: Vec3) -> bool {
        if self.sky.y > 0.5 {
            let inside_shaft = p.x.abs() < 1.0 && p.z.abs() < 1.0 && p.y > -5.0 && p.y < 1.5;
            if p.y <= -5.0 {
                return true;
            }
            if p.y >= 1.5 && p.y <= 2.5 {
                return !self.open_roof || p.x.abs() >= 1.0 || p.z.abs() >= 1.0;
            }
            if p.y > 2.5 {
                return false;
            }
            !inside_shaft
        } else {
            let inside_shaft = p.y.abs() < 1.0 && p.z.abs() < 1.0 && p.x > -5.0 && p.x < 1.5;
            if p.x <= -5.0 {
                return true;
            }
            if p.x >= 1.5 && p.x <= 2.5 {
                return !self.open_roof || p.y.abs() >= 1.0 || p.z.abs() >= 1.0;
            }
            if p.x > 2.5 {
                return false;
            }
            !inside_shaft
        }
    }

    fn sky_axis(&self) -> Vec3 {
        self.sky
    }

    fn vacuum_ambient(&self) -> bool {
        self.vacuum
    }
}

struct PartitionedRooms;

impl VoxelOcclusion for PartitionedRooms {
    fn opaque_voxel(&self, p: Vec3) -> bool {
        // Two sealed rooms separated by a 0.5m solid wall at x in [0.0, 0.5].
        let roof = p.y >= 2.0 && p.y <= 3.0;
        let floor = p.y <= -1.0;
        let wall = p.x >= 0.0 && p.x <= 0.5 && p.y > -1.0 && p.y < 2.0;
        roof || floor || wall
    }

    fn sky_axis(&self) -> Vec3 {
        Vec3::Y
    }

    fn vacuum_ambient(&self) -> bool {
        false
    }
}

#[test]
fn test_sealed_underground_chamber_is_completely_pitch_black() {
    let lights = PointLightCluster::centered_on(Vec3::ZERO);
    let field = OccludedEmitterField::new(SkyColumnField::new(DarkCavityField::new()), &lights);
    let mut vol = RadianceVolume::dormant();
    vol.refresh(Vec3::new(0.0, -2.0, 0.0), 1, &SealedChamber::sealed(Vec3::Y), &field);

    let center = vol.sample_voxel(Vec3::new(0.25, -2.25, 0.25));
    assert_eq!(center, [0, 0, 0, 0], "Sealed underground room without lights must be exact [0, 0, 0, 0]");
    assert!(!vol.solid_voxel(Vec3::new(0.25, -2.25, 0.25)), "Sealed air voxel must remain non-solid for spotlight raymarching");
    assert!(vol.solid_voxel(Vec3::new(0.25, 2.0, 0.25)), "Roof slab must be encoded as solid (a == 0) for spotlight shadows");
    let above_roof = vol.sample_voxel(Vec3::new(0.25, 3.25, 0.25));
    assert_eq!(above_roof[3], 255, "Open air above roof must receive full sky visibility");
}

#[test]
fn test_open_roof_shaft_admits_full_sky_visibility() {
    let lights = PointLightCluster::centered_on(Vec3::ZERO);
    let field = OccludedEmitterField::new(SkyColumnField::new(DarkCavityField::new()), &lights);
    let mut vol = RadianceVolume::dormant();
    vol.refresh(Vec3::new(0.0, -2.0, 0.0), 1, &SealedChamber::roof_opening(Vec3::Y), &field);

    let inside = vol.sample_voxel(Vec3::new(0.25, -2.25, 0.25));
    assert_eq!(inside[3], 255, "Opening the roof directly above must flood the shaft with sky visibility");
}

#[test]
fn test_sealed_chamber_on_lateral_cube_face_is_pitch_black() {
    let lights = PointLightCluster::centered_on(Vec3::ZERO);
    let field = OccludedEmitterField::new(SkyColumnField::new(DarkCavityField::new()), &lights);
    let mut vol = RadianceVolume::dormant();
    vol.refresh(Vec3::new(-2.0, 0.0, 0.0), 1, &SealedChamber::vacuum_sealed(Vec3::X), &field);

    let inside = vol.sample_voxel(Vec3::new(-2.25, 0.25, 0.25));
    assert_eq!(inside, [0, 0, 0, 0], "Sealed chamber on +X cube face must also be completely black");
}

#[test]
fn test_solid_wall_completely_blocks_point_light_bleed() {
    let mut lights = PointLightCluster::centered_on(Vec3::ZERO);
    lights.offer(PointLightEntry::emitter(
        Vec3::new(-1.25, 0.75, 0.25),
        8.0,
        Vec3::new(1.0, 0.7, 0.3),
        1.2,
    ));
    let field = OccludedEmitterField::new(SkyColumnField::new(DarkCavityField::new()), &lights);
    let mut vol = RadianceVolume::dormant();
    vol.refresh(Vec3::new(0.0, 0.5, 0.0), 1, &PartitionedRooms, &field);

    let lit_room = vol.sample_voxel(Vec3::new(-1.25, 0.75, 0.25));
    let dark_room = vol.sample_voxel(Vec3::new(1.25, 0.75, 0.25));
    assert!(lit_room[0] > 100, "Emitter room must be warmly illuminated");
    assert_eq!(
        dark_room,
        [0, 0, 0, 0],
        "Sealed room behind solid 0.5m partition wall must receive zero point-light bleed"
    );
}

#[test]
fn test_radiance_volume_skips_rebake_when_signature_unchanged() {
    let lights = PointLightCluster::centered_on(Vec3::ZERO);
    let field = OccludedEmitterField::new(SkyColumnField::new(DarkCavityField::new()), &lights);
    let mut vol = RadianceVolume::dormant();
    let chamber = SealedChamber::sealed(Vec3::Y);
    vol.refresh(Vec3::new(0.1, -2.0, 0.1), 5, &chamber, &field);
    let rev_after_first = vol.revision();
    vol.refresh(Vec3::new(0.2, -2.0, 0.2), 5, &chamber, &field);
    assert_eq!(
        vol.revision(),
        rev_after_first,
        "Sub-voxel movement within same snapped cell must reuse cached radiance volume"
    );
}

#[test]
fn test_moving_emitter_within_deadzone_reuses_geometry_scan_without_world_queries() {
    let chamber = CountingOcclusion::new(SealedChamber::sealed(Vec3::Y));
    let mut vol = RadianceVolume::dormant();
    let viewer = Vec3::new(0.0, -2.0, 0.0);

    let mut lights_a = PointLightCluster::centered_on(viewer);
    lights_a.offer(PointLightEntry::emitter(
        Vec3::new(-0.25, -2.25, 0.25),
        8.0,
        Vec3::new(1.0, 0.9, 0.8),
        1.2,
    ));
    let field_a = OccludedEmitterField::new(SkyColumnField::new(DarkCavityField::new()), &lights_a);
    vol.refresh(viewer, 1, &chamber, &field_a);
    assert_eq!(chamber.column_scans(), 32 * 32, "Initial bake must scan 32x32 columns once");
    assert!(vol.sample_voxel(Vec3::new(-0.25, -2.25, 0.25))[0] > 100);

    let mut lights_b = PointLightCluster::centered_on(viewer);
    lights_b.offer(PointLightEntry::emitter(
        Vec3::new(0.25, -2.25, 0.25),
        8.0,
        Vec3::new(1.0, 0.9, 0.8),
        1.2,
    ));
    let field_b = OccludedEmitterField::new(SkyColumnField::new(DarkCavityField::new()), &lights_b);
    vol.refresh(viewer + Vec3::new(0.5, 0.0, 0.0), 1, &chamber, &field_b);
    assert_eq!(
        chamber.column_scans(),
        32 * 32,
        "Moving point light within deadzone must NEVER rescan world geometry"
    );
    assert!(vol.sample_voxel(Vec3::new(0.25, -2.25, 0.25))[0] > 100);
    assert_eq!(
        vol.sample_voxel(Vec3::new(0.25, -2.25, 0.25))[3],
        0,
        "Cached sealed sky visibility must remain preserved across emitter-only updates"
    );
}

struct CountingOcclusion<O> {
    origin: O,
    scans: std::cell::Cell<usize>,
}

impl<O> CountingOcclusion<O> {
    const fn new(origin: O) -> Self {
        Self { origin, scans: std::cell::Cell::new(0) }
    }

    fn column_scans(&self) -> usize {
        self.scans.get()
    }
}

impl<O: VoxelOcclusion> VoxelOcclusion for CountingOcclusion<O> {
    fn opaque_voxel(&self, world_pos: Vec3) -> bool {
        self.origin.opaque_voxel(world_pos)
    }

    fn scan_column(&self, base: Vec3, up_step: Vec3, probes: usize, out_solid: &mut [bool]) -> bool {
        self.scans.set(self.scans.get() + 1);
        self.origin.scan_column(base, up_step, probes, out_solid)
    }

    fn sky_axis(&self) -> Vec3 {
        self.origin.sky_axis()
    }

    fn vacuum_ambient(&self) -> bool {
        self.origin.vacuum_ambient()
    }
}

struct PillarField;

impl VoxelOcclusion for PillarField {
    fn opaque_voxel(&self, p: Vec3) -> bool {
        p.y <= -0.25 || (p.x >= 2.0 && p.x < 3.0 && p.z >= 0.0 && p.z < 1.0 && p.y < 3.0)
    }
    fn sky_axis(&self) -> Vec3 { Vec3::Y }
    fn vacuum_ambient(&self) -> bool { false }
}

#[test]
fn test_horizontal_walk_scroll_scans_only_border_columns_and_matches_fresh_bake() {
    let world = CountingOcclusion::new(PillarField);
    let lights = PointLightCluster::centered_on(Vec3::ZERO);
    let field = OccludedEmitterField::new(SkyColumnField::new(DarkCavityField::new()), &lights);

    let mut scrolled = RadianceVolume::dormant();
    scrolled.refresh(Vec3::new(0.0, 1.0, 0.0), 1, &world, &field);
    assert_eq!(world.column_scans(), 32 * 32);

    scrolled.refresh(Vec3::new(2.0, 1.0, 0.0), 1, &world, &field);
    assert_eq!(
        world.column_scans(),
        32 * 32 + 4 * 32,
        "Horizontal 2.0m scroll must only scan the 4x32=128 newly entered border columns"
    );

    let mut fresh = RadianceVolume::dormant();
    fresh.refresh(Vec3::new(2.0, 1.0, 0.0), 1, &world, &field);
    assert_eq!(
        scrolled.texels(),
        fresh.texels(),
        "Incrementally scrolled radiance volume must be bit-identical to a fresh full bake"
    );
}

#[test]
fn test_air_neighborhood_probe_ignores_solid_slope_voxel_while_keeping_caves_dark() {
    let lights = PointLightCluster::centered_on(Vec3::ZERO);
    let field = OccludedEmitterField::new(SkyColumnField::new(DarkCavityField::new()), &lights);

    let mut valley = RadianceVolume::dormant();
    valley.refresh(Vec3::new(2.25, 2.75, 0.25), 1, &PillarField, &field);
    let on_solid_edge = Vec3::new(2.25, 2.75, 0.25);
    assert!(valley.solid_voxel(on_solid_edge), "Probe point must sit on a solid pillar/slope voxel");
    assert_eq!(
        valley.anchor_for(on_solid_edge).viewer_sky(),
        1.0,
        "AirNeighborhoodProbe must ignore solid voxels and read open valley sky (1.0)"
    );

    let mut cave = RadianceVolume::dormant();
    cave.refresh(Vec3::new(0.0, -2.0, 0.0), 1, &SealedChamber::sealed(Vec3::Y), &field);
    assert_eq!(
        cave.anchor_for(Vec3::new(0.25, -2.25, 0.25)).viewer_sky(),
        0.0,
        "Sealed underground chamber must still report 0.0 sky visibility"
    );
}
