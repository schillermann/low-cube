use std::path::PathBuf;
use glam::{Vec2, Vec3};
use shipyard::{
    EarthCapsuleBlueprint, UnnAscentPodBlueprint, UnnOrbitalPodBlueprint, UnnVanguardBlueprint,
};
use world::{
    BlockMedium, CraftBlueprint, CraftPose, MoldArchetype, SatchelManifest, SectorSnapshot,
    VesselSink,
};
use crate::world_vault::{DiskWorldVault, RealmPort, WorldArchive, WorldSlug};

struct FootprintProbe {
    bounds: Vec<(Vec2, Vec2)>,
}

impl FootprintProbe {
    const fn empty() -> Self {
        Self { bounds: Vec::new() }
    }
}

impl VesselSink for FootprintProbe {
    fn receive_vessel(&mut self, bp: &CraftBlueprint, pose: CraftPose) {
        if bp.identity() == world::UnnOrbitalStationBlueprint::identity() {
            return;
        }
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = Vec2::splat(f32::NEG_INFINITY);
        for p in bp.parts() {
            let local = Vec3::new(p.cell_offset().0 as f32 * 0.5, 0.0, p.cell_offset().1 as f32 * 0.5);
            let wp = pose.origin() + pose.hull_rotation() * local;
            lo = lo.min(Vec2::new(wp.x, wp.z));
            hi = hi.max(Vec2::new(wp.x, wp.z));
        }
        self.bounds.push((lo, hi));
    }
}

#[test]
fn tes_world_spawns_with_unn_rockets_on_separate_towers_when_present() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let src = root.join("worlds/tes_world");
    if !src.join("chronicle.wal").exists() {
        return;
    }
    let tmp_root = std::env::temp_dir().join(format!("lc_tes_unn_test_{}", std::process::id()));
    let tmp_w = tmp_root.join("tes_world");
    let _ = std::fs::remove_dir_all(&tmp_root);
    std::fs::create_dir_all(&tmp_w).unwrap();
    for entry in std::fs::read_dir(&src).unwrap().flatten() {
        if entry.path().is_file() {
            std::fs::copy(entry.path(), tmp_w.join(entry.file_name())).unwrap();
        }
    }
    let vault = DiskWorldVault::at_path(tmp_root.clone(), SatchelManifest::empty());
    let target = WorldSlug::new("tes_world".to_owned());
    let Some(spec) = vault.load_roster().into_iter().find(|s| s.same_slug(&target)) else {
        let _ = std::fs::remove_dir_all(&tmp_root);
        return;
    };
    let world = vault.mount_solitary(&spec);
    let mut snaps = Vec::new();
    world.collect_sector_snapshots(&mut snaps);
    let mut masts: Vec<(i32, i32, usize, usize, (i32, i32, i32, i32), bool)> = Vec::new();
    for s in &snaps {
        let sec = s.sector();
        for rig in s.columns().rigs() {
            let (mu, mv) = SectorSnapshot::unpack_uv(rig.local_uv(), sec.0, sec.1);
            let wide_bells = rig
                .craft_cells()
                .iter()
                .filter(|(_, _, _, st)| {
                    BlockMedium::from_code(st[2]) == BlockMedium::RocketNozzle
                        && MoldArchetype::from_code(st[0]) == MoldArchetype::HullPlate
                })
                .count();
            let unn_coated = rig
                .craft_cells()
                .iter()
                .any(|(_, _, _, st)| world::SurfaceCoat::from_packed(st[1]) == world::SurfaceCoat::HullBlue);
            let (mut u0, mut u1, mut v0, mut v1) = (mu - 2, mu + 1, mv - 2, mv + 1);
            for &(du, dv, _, _) in rig.craft_cells() {
                u0 = u0.min(mu + i32::from(du));
                u1 = u1.max(mu + i32::from(du));
                v0 = v0.min(mv + i32::from(dv));
                v1 = v1.max(mv + i32::from(dv));
            }
            masts.push((mu, mv, rig.craft_cells().len(), wide_bells, (u0, u1, v0, v1), unn_coated));
        }
    }
    let vanguard_parts = UnnVanguardBlueprint::new().craft().part_count();
    let ascent_parts = UnnAscentPodBlueprint::new().craft().part_count();
    let starter_parts = EarthCapsuleBlueprint::new().craft().part_count();
    let orbital_parts = UnnOrbitalPodBlueprint::new().craft().part_count();
    let van_mast = masts.iter().find(|&&(_, _, c, _, _, _)| c == vanguard_parts).copied();
    let asc_mast = masts.iter().find(|&&(_, _, c, _, _, _)| c == ascent_parts).copied();
    let start_mast = masts.iter().find(|&&(_, _, c, _, _, _)| c == starter_parts).copied();
    let orb_mast = masts.iter().find(|&&(_, _, c, _, _, _)| c == orbital_parts).copied();
    assert_eq!(masts.len(), 5, "Expected 5 separate rocket crane towers in tes_world");
    assert!(van_mast.is_some(), "Expected UNN VANGUARD on its own crane tower in tes_world");
    assert!(asc_mast.is_some(), "Expected UNN ASCENT POD on its own crane tower in tes_world");
    assert!(start_mast.is_some(), "Expected EARTH STARTER on its own crane tower in tes_world");
    assert!(orb_mast.is_some(), "Expected UNN ORBITAL POD on its own crane tower in tes_world");
    assert_eq!(van_mast.unwrap().3, 1, "UNN VANGUARD in tes_world must have 1 hull-width chemical engine");
    assert_eq!(asc_mast.unwrap().3, 1, "UNN ASCENT POD in tes_world must have 1 hull-width chemical engine");
    assert_eq!(start_mast.unwrap().3, 1, "EARTH STARTER in tes_world must have 1 hull-width chemical engine");
    assert_eq!(orb_mast.unwrap().3, 1, "UNN ORBITAL POD in tes_world must have 1 hull-width chemical engine");
    assert!(start_mast.unwrap().5, "EARTH STARTER in tes_world must carry UNN HullBlue livery");
    let coords: std::collections::HashSet<(i32, i32)> = masts.iter().map(|&(u, v, _, _, _, _)| (u, v)).collect();
    assert_eq!(coords.len(), 5, "All 5 rocket crane towers in tes_world must occupy distinct mast coordinates");

    let mut probe = FootprintProbe::empty();
    world.present_vessels(&mut probe);
    assert_eq!(probe.bounds.len(), masts.len(), "tes_world must have zero stale parked fleet duplicates");
    for (i, &(a0, a1)) in probe.bounds.iter().enumerate() {
        for &(b0, b1) in &probe.bounds[i + 1..] {
            let disjoint = a1.x < b0.x || b1.x < a0.x || a1.y < b0.y || b1.y < a0.y;
            assert!(disjoint, "Rockets in tes_world must not overlap: ({a0:?}..{a1:?}) vs ({b0:?}..{b1:?})");
        }
    }

    let half = spec.proportions(1.0).earth_blocks() as f32 * 0.25;
    for (label, (_, _, _, _, (u0, u1, v0, v1), _)) in [
        ("UNN VANGUARD", van_mast.unwrap()),
        ("UNN ASCENT POD", asc_mast.unwrap()),
        ("EARTH STARTER", start_mast.unwrap()),
        ("UNN ORBITAL POD", orb_mast.unwrap()),
    ] {
        for u in u0..=u1 {
            for v in v0..=v1 {
                let x = u as f32 * 0.5 + 0.25;
                let z = v as f32 * 0.5 + 0.25;
                let g = world.constrain_to_surface(Vec3::new(x, half + 40.0, z), 0.0);
                for dh in [1.0, 2.5, 4.0, 5.5, 7.0, 9.0] {
                    assert!(
                        world.canopy_drag(g + Vec3::Y * dh) <= 0.01,
                        "{label} cell ({u},{v}) world=({x:.2},{z:.2}) must be clear of tree canopies"
                    );
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&tmp_root);
}
