use glam::Vec3;
use world::{BlockMedium, CraftBlueprint, CraftPose, PlanetaryWorld, VesselSink};
use crate::attire::{EvaAttire, HeldRelic};
use crate::controls::ActionBindings;
use crate::flight::SurfaceFlight;
use crate::holo_slate::SightCapture;
use crate::zero_g_flight::ZeroGFlight;
use super::{Avatar, AvatarOptics, HandGesture, PlanetaryAvatar};

/// Reusable Pure-OOP test collaborator seating an EVA pilot in any crane-mounted or parked rocket cockpit (`2` fields).
pub struct CockpitBoardingTrial {
    planet_half: f32,
    stand_offset: Vec3,
}

impl CockpitBoardingTrial {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(planet_half: f32, stand_offset: Vec3) -> Self {
        Self { planet_half, stand_offset }
    }

    /// Secondary constructor calibrated for a `BiomedCubeWorld::barren(blocks)` planet.
    pub const fn for_cube_blocks(blocks: u32) -> Self {
        Self::new((blocks as f32) * 0.5, Vec3::new(0.50, 1.0, -0.50))
    }

    pub fn spawn_pilot(&self, pos: Vec3) -> PlanetaryAvatar {
        PlanetaryAvatar::with_attire_and_bindings(
            pos,
            Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
            EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm),
            ActionBindings::seeded(),
        )
    }

    pub fn aim_at(&self, pilot: &mut PlanetaryAvatar, target: Vec3) {
        let (eye, cur_dir, _, _, _) = SightCapture::from_avatar(pilot).aim_ray();
        let want = (target - eye).normalize();
        let mut dyaw = want.z.atan2(want.x) - cur_dir.z.atan2(cur_dir.x);
        while dyaw > std::f32::consts::PI {
            dyaw -= std::f32::consts::TAU;
        }
        while dyaw < -std::f32::consts::PI {
            dyaw += std::f32::consts::TAU;
        }
        let (cur_p, tgt_p) = ((-cur_dir.y).asin(), (-want.y).asin());
        pilot.rotate_degrees(dyaw.to_degrees(), (tgt_p - cur_p).to_degrees());
    }

    fn locate_seat(&self, world: &dyn PlanetaryWorld) -> Vec3 {
        let mut snaps = Vec::new();
        world.collect_sector_snapshots(&mut snaps);
        let half = self.planet_half;
        let rig_seat = snaps.iter().flat_map(|s| {
            let sec = s.sector();
            s.columns().rigs().iter().filter_map(move |rig| {
                let &(du, dv, fq, _) = rig.craft_cells().iter().find(|(_, _, _, st)| {
                    BlockMedium::from_code(st[2]) == BlockMedium::CrashCouch
                })?;
                let (mu, mv) = world::SectorSnapshot::unpack_uv(rig.local_uv(), sec.0, sec.1);
                Some(Vec3::new(
                    (mu + i32::from(du)) as f32 * 0.5 + 0.25,
                    half + (fq as f32) * 0.25,
                    (mv + i32::from(dv)) as f32 * 0.5 + 0.25,
                ))
            })
        }).next();
        rig_seat.unwrap_or_else(|| {
            struct PoseSink(Option<(CraftPose, f32)>);
            impl VesselSink for PoseSink {
                fn receive_vessel(&mut self, bp: &CraftBlueprint, pose: CraftPose) {
                    self.0 = Some((pose, bp.seat_floor_offset()));
                }
            }
            let mut probe = PoseSink(None);
            world.present_vessels(&mut probe);
            let (pose, seat_h) = probe.0.expect("Parked craft must present pose");
            pose.origin() + pose.normal() * seat_h
        })
    }

    pub fn board_console(&self, world: &mut dyn PlanetaryWorld) -> PlanetaryAvatar {
        let seat_world = self.locate_seat(world);
        let mut pilot = self.spawn_pilot(seat_world + self.stand_offset);
        self.aim_at(&mut pilot, seat_world + Vec3::Y * 0.50);
        assert!(pilot.use_left_hand(world), "Pilot must sit on rocket CrashCouch");
        let (screen, _) = pilot.cockpit_screen().expect("Seated pilot must see cockpit flatscreen");
        let corners = screen.corners();
        let screen_center = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
        self.aim_at(&mut pilot, screen_center);
        assert!(
            HandGesture::RightTap.perform(&mut pilot, world),
            "Right-clicking FlightConsole must engage cockpit"
        );
        pilot
    }
}
