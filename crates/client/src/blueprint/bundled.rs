use world::McrnDartBlueprint;
use super::archive::BlueprintArchive;
use super::SavedBlueprint;

/// `BlueprintArchive` decorator merging compiled-in spacecraft blueprints (such as `MCRN DART`) with player storage (`1` field).
pub struct BundledBlueprints<A> {
    inner: A,
}

impl<A: BlueprintArchive> BundledBlueprints<A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: A) -> Self {
        Self { inner }
    }

    fn shipped_entries(&self) -> Vec<SavedBlueprint> {
        vec![SavedBlueprint::new(
            McrnDartBlueprint::TITLE.to_owned(),
            McrnDartBlueprint::new().craft(),
        )]
    }
}

impl<A: BlueprintArchive> BlueprintArchive for BundledBlueprints<A> {
    fn load_saved(&self) -> Vec<SavedBlueprint> {
        let mut entries = self.inner.load_saved();
        for bundled in self.shipped_entries() {
            let exists = entries
                .iter()
                .any(|e| e.title_text().eq_ignore_ascii_case(bundled.title_text()));
            if !exists {
                entries.push(bundled);
            }
        }
        entries.sort_by(|a, b| {
            a.title_text()
                .to_ascii_uppercase()
                .cmp(&b.title_text().to_ascii_uppercase())
        });
        entries
    }

    fn store(&mut self, entry: &SavedBlueprint) {
        self.inner.store(entry);
    }

    fn expunge(&mut self, title: &str) {
        self.inner.expunge(title);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::archive::MemoryBlueprints;

    #[test]
    fn bundled_blueprints_include_mcrn_dart_even_when_directory_empty() {
        let archive = BundledBlueprints::new(MemoryBlueprints::empty());
        let saved = archive.load_saved();
        let dart = saved
            .iter()
            .find(|e| e.title_text() == McrnDartBlueprint::TITLE)
            .expect("MCRN DART must be shipped as a built-in blueprint");
        assert!(dart.blueprint().drivable());
        assert!(dart.blueprint().spacefaring());
        assert!(dart.blueprint().attitude_capable());
        assert!(dart.blueprint().aerospace_framed());
        assert!(dart.blueprint().thermal_shielded());
        assert!(dart.blueprint().camera_equipped());
        assert!(dart.blueprint().wheel_ground_lift() > 0.20);
    }

    #[test]
    fn bundled_blueprints_do_not_duplicate_saved_mcrn_dart() {
        let mut mem = MemoryBlueprints::empty();
        mem.store(&SavedBlueprint::new(
            McrnDartBlueprint::TITLE.to_owned(),
            McrnDartBlueprint::new().craft(),
        ));
        let archive = BundledBlueprints::new(mem);
        let count = archive
            .load_saved()
            .iter()
            .filter(|e| e.title_text() == McrnDartBlueprint::TITLE)
            .count();
        assert_eq!(count, 1);
    }

    #[test]
    fn world_2_spawns_with_mcrn_dart_hanging_on_crane_when_present() {
        use std::path::PathBuf;
        use world::SatchelManifest;
        use crate::world_vault::{DiskWorldVault, RealmPort, WorldArchive, WorldSlug};

        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let worlds_dir = root.join("worlds");
        if !worlds_dir.join("world_2/chronicle.wal").exists() {
            return;
        }
        // Copy world_2 to a scratch dir so interactive helm release never mutates the user's save
        let tmp_root = std::env::temp_dir().join(format!("lc_world2_test_{}", std::process::id()));
        let tmp_w2 = tmp_root.join("world_2");
        let _ = std::fs::remove_dir_all(&tmp_root);
        std::fs::create_dir_all(&tmp_w2).unwrap();
        for entry in std::fs::read_dir(worlds_dir.join("world_2")).unwrap().flatten() {
            if entry.path().is_file() {
                std::fs::copy(entry.path(), tmp_w2.join(entry.file_name())).unwrap();
            }
        }
        let vault = DiskWorldVault::at_path(tmp_root.clone(), SatchelManifest::empty());
        let target_slug = WorldSlug::new("world_2".to_owned());
        let Some(spec) = vault.load_roster().into_iter().find(|s| s.same_slug(&target_slug)) else {
            let _ = std::fs::remove_dir_all(&tmp_root);
            return;
        };
        let world = vault.mount_solitary(&spec);
        let mut snaps = Vec::new();
        world.collect_sector_snapshots(&mut snaps);
        let dart_count = McrnDartBlueprint::new().craft().part_count();
        let dart_rig = snaps
            .iter()
            .flat_map(|s| s.columns().rigs().iter())
            .find(|rig| rig.craft_cells().len() == dart_count);
        if let Some(rig) = dart_rig {
            let diagonal_legs = rig
                .craft_cells()
                .iter()
                .filter(|(_, _, _, stamp)| {
                    world::BlockMedium::from_code(stamp[2]) == world::BlockMedium::LandingLeg
                        && world::MoldArchetype::from_code(stamp[0]) == world::MoldArchetype::VerticalChamfer
                })
                .count();
            assert_eq!(diagonal_legs, 4, "Expected 4 diagonal 45° X-stance landing legs on WORLD 2 MCRN DART");
        } else {
            let mut found_vessel = false;
            struct DartProbe<'a>(&'a mut bool, usize);
            impl world::VesselSink for DartProbe<'_> {
                fn receive_vessel(&mut self, blueprint: &world::CraftBlueprint, _pose: world::CraftPose) {
                    if blueprint.part_count() == self.1 {
                        *self.0 = true;
                    }
                }
            }
            world.present_vessels(&mut DartProbe(&mut found_vessel, dart_count));
            assert!(found_vessel, "Expected MCRN DART on crane or active fleet in WORLD 2");
        }
        let _ = std::fs::remove_dir_all(&tmp_root);
    }

    #[test]
    fn full_stack_avatar_perches_on_mcrn_dart_crash_couch_and_engages_wall_console_camera() {
        use glam::Vec3;
        use world::{
            BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, MoldArchetype, PlanetaryWorld,
            WorldEarthworks,
        };
        use crate::attire::{EvaAttire, HeldRelic};
        use crate::avatar::{AirlockAvatar, Avatar, AvatarMotor, AvatarOptics, PlanetaryAvatar};
        use crate::controls::ActionBindings;
        use crate::holo_slate::{HoloSlateAvatar, SightCapture};
        use crate::multi_tool::MultiToolAvatar;

        let mut world = BiomedCubeWorld::barren(16);
        let spot = world.constrain_to_surface(Vec3::new(1.25, 10.0, 1.25), 1.0);
        let rig_eye = spot + Vec3::Y * 1.62;
        let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
        assert!(world.place_molded_surface_block(rig_eye, Vec3::NEG_Y, spot + Vec3::X * 2.0, rig_mold));
        assert!(world.build_rig_blueprint(rig_eye, Vec3::NEG_Y, &McrnDartBlueprint::new().craft()));

        let mut snaps = Vec::new();
        world.collect_sector_snapshots(&mut snaps);
        let (cu, cv, seat_y) = snaps
            .iter()
            .flat_map(|s| {
                let sec = s.sector();
                s.columns().rigs().iter().filter_map(move |rig| {
                    let &(su, sv, sfq, _) = rig
                        .craft_cells()
                        .iter()
                        .find(|(_, _, _, st)| BlockMedium::from_code(st[2]) == BlockMedium::CrashCouch)?;
                    let (mu, mv) = world::SectorSnapshot::unpack_uv(rig.local_uv(), sec.0, sec.1);
                    Some((mu + i32::from(su), mv + i32::from(sv), (rig.arm().0 as f32 + sfq as f32) * 0.25))
                })
            })
            .next()
            .expect("Expected CrashCouch inside mounted MCRN DART");

        let half = 8.0_f32;
        let backrest_pos = Vec3::new(cu as f32 * 0.5 + 0.25, half + seat_y + 0.95, cv as f32 * 0.5 + 0.25);
        let stand_pos = Vec3::new(cu as f32 * 0.5 + 0.75, half + seat_y, cv as f32 * 0.5 - 0.25);
        let bindings = ActionBindings::seeded();
        let attire = EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm);
        let mut inner = PlanetaryAvatar::with_attire_and_bindings(
            stand_pos,
            Box::new(crate::flight::SurfaceFlight::terrestrial(1.0)),
            attire,
            bindings,
        );
        let eye = stand_pos + Vec3::Y * 1.62;
        let to_seat = (backrest_pos - eye).normalize();
        let yaw_deg = to_seat.z.atan2(to_seat.x).to_degrees() + 90.0;
        let pitch_deg = (-to_seat.y).asin().to_degrees();
        inner.rotate_degrees(yaw_deg, pitch_deg);
        let slated = HoloSlateAvatar::wrapping(Box::new(inner), bindings);
        let tooled = MultiToolAvatar::wrapping(Box::new(slated), bindings);
        let mut avatar = AirlockAvatar::wrapping(Box::new(tooled));

        assert!(
            avatar.use_left_hand(&mut world),
            "Full Airlock/MultiTool avatar stack must sit on CrashCouch via mouse click with empty hand"
        );
        let seated_pos = SightCapture::from_avatar(&avatar).aim_ray().2;
        assert!(
            (seated_pos.x - (cu as f32 * 0.5 + 0.25)).abs() < 0.05
                && (seated_pos.z - (cv as f32 * 0.5 + 0.25)).abs() < 0.05,
            "Avatar must snap onto CrashCouch center after click-release (got {seated_pos:?})"
        );
        let (screen, _) = avatar
            .cockpit_screen()
            .expect("Seated pilot in World 2 MCRN Dart CrashCouch must see wall-to-wall cockpit flatscreen");
        let seated_eye = SightCapture::from_avatar(&avatar).aim_ray().0;
        let corners = screen.corners();
        let center = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
        assert!((screen.width() - 1.45).abs() < 0.03, "expected ~1.45m cockpit flatscreen width, got {}", screen.width());
        assert!((screen.height() - 0.92).abs() < 0.03, "expected ~0.92m landscape cockpit flatscreen height, got {}", screen.height());
        assert!(
            (center.z - seated_eye.z).abs() < 0.05 && center.x > seated_eye.x + 0.85 && center.x < seated_eye.x + 1.15,
            "Flatscreen center {center:?} must sit directly in front of seated_eye {seated_eye:?}"
        );
        assert!(
            corners[0].y < seated_eye.y && corners[2].y > seated_eye.y + 0.35,
            "Flatscreen vertical span {:?}..{:?} must cover seated head height {}",
            corners[0].y, corners[2].y, seated_eye.y
        );

        let to_screen = (center - seated_eye).normalize();
        let cur_dir = SightCapture::from_avatar(&avatar).aim_ray().1;
        let mut dyaw = to_screen.z.atan2(to_screen.x) - cur_dir.z.atan2(cur_dir.x);
        while dyaw > std::f32::consts::PI { dyaw -= std::f32::consts::TAU; }
        while dyaw < -std::f32::consts::PI { dyaw += std::f32::consts::TAU; }
        let (cur_pitch, tgt_pitch) = ((-cur_dir.y).asin(), (-to_screen.y).asin());
        avatar.rotate_view(dyaw / 0.0022, (tgt_pitch - cur_pitch) / 0.0022);
        assert!(
            avatar.use_right_hand(&mut world),
            "Clicking center of Cockpit Flatscreen while seated in CrashCouch must engage helm & switch into Nose Camera"
        );
        let mut previews = Vec::new();
        let active_cam = avatar.collect_camera_previews(1.62, &mut previews);
        assert_eq!(previews.len(), 2, "MCRN Dart must expose Nose + Belly exterior RocketCameras");
        assert_eq!(active_cam, 1, "Clicking Flatscreen/WallConsole must switch straight into exterior Nose Camera");
        assert!(avatar.cockpit_screen().is_none(), "Fullscreen exterior Nose Camera must skip 3D cockpit flatscreen pass");
        let mut intercom = engine::QuadBatch::empty();
        assert!(
            avatar.emit_intercom_bust(1.62, &mut intercom).is_none(),
            "Flatscreen-equipped MCRN Dart in exterior camera view must omit the Intercom helmet bust"
        );
        assert!(avatar.dispatch_trigger(crate::controls::InputTrigger::WheelDown));
        previews.clear();
        assert_eq!(avatar.collect_camera_previews(1.62, &mut previews), 2);
        assert!(avatar.dispatch_trigger(crate::controls::InputTrigger::WheelDown));
        previews.clear();
        assert_eq!(avatar.collect_camera_previews(1.62, &mut previews), 1);

        assert!(avatar.use_right_hand(&mut world), "Releasing helm must return pilot to perched CrashCouch");
        let after_release = SightCapture::from_avatar(&avatar).aim_ray().2;
        assert!(
            (after_release.y - seated_pos.y).abs() < 1.25,
            "Releasing helm must keep pilot on CrashCouch inside cockpit (was {}, now {}) instead of nose tip",
            seated_pos.y,
            after_release.y
        );

        // Standing in front of the flatscreen on a parked MCRN Dart and clicking the flatscreen routes cleanly onto CrashCouch inside the cockpit
        let standing_eye = Vec3::new(cu as f32 * 0.5 + 0.75, half + seat_y + 1.62, cv as f32 * 0.5 + 0.25);
        let wall_dir = (center - standing_eye).normalize();
        let routed = world
            .board_vehicle(standing_eye, wall_dir, false)
            .expect("Clicking flatscreen while standing must route cleanly onto CrashCouch");
        assert!(
            (routed.origin().y - (half + seat_y)).abs() < 0.75,
            "Routed CrashCouch seat must sit inside cockpit near {}, got {}",
            half + seat_y,
            routed.origin().y
        );
    }

    #[test]
    fn crash_couch_high_g_onset_protects_pilot_above_4g_unlike_plain_block() {
        let mut plain = crate::posture::AvatarPosture::crouching();
        let mut couch = crate::posture::AvatarPosture::crouching();
        for _ in 0..90 {
            plain = plain.sustain_high_g(7.5, 4.0, 1.0 / 60.0);
            couch = couch.sustain_high_g(7.5, 8.5, 1.0 / 60.0);
        }
        assert!(plain.cardiac_constriction() > 0.35, "7.5 G on plain block must trigger strong high-G tunnel vision");
        assert!(couch.cardiac_constriction() < 0.01, "7.5 G in gimbaled CrashCouch must stay clear below 8.5 G onset");
    }
}
