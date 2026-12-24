use crate::block::{BlockMedium, HatchPose};
use super::arena::BrickArena;
use super::atom::RawAtom;
use super::brick::BrickCell;
use super::coord::CellCoord;
use super::inertia::{BrickVolume, InertialBricks};

const HATCH_STEP_SECS: f32 = 0.22;
const HATCH_OPEN_STAGE: u8 = 8;

/// Local-grid Expanse airlock hatch sequence (`0` = sealed, `1..=3` = retract, `4..=8` = slide, `4` fields).
#[derive(Clone, Copy, Debug)]
pub struct ActuatedHatch {
    coord: CellCoord,
    current: u8,
    goal: u8,
    accum: f32,
}

impl ActuatedHatch {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(coord: CellCoord, current: u8, goal: u8, accum: f32) -> Self {
        Self { coord, current, goal, accum }
    }

    pub const fn targets(self, coord: CellCoord) -> bool {
        self.coord.planar().0 == coord.planar().0
            && self.coord.planar().1 == coord.planar().1
            && self.coord.layer_w() == coord.layer_w()
    }

    pub const fn finished(self) -> bool {
        self.current == self.goal
    }

    pub fn reverse(&mut self) -> (u8, bool) {
        self.goal = if self.goal > 0 { 0 } else { HATCH_OPEN_STAGE };
        self.accum = 0.0;
        if self.current < self.goal {
            self.current += 1;
        } else if self.current > self.goal {
            self.current -= 1;
        }
        (self.current, self.goal > 0)
    }

    fn advance_stage(&mut self, dt: f32) -> Option<u8> {
        if self.current == self.goal {
            return None;
        }
        self.accum += dt.max(0.0);
        let mut moved = false;
        while self.current != self.goal && self.accum >= HATCH_STEP_SECS {
            self.accum -= HATCH_STEP_SECS;
            if self.current < self.goal {
                self.current += 1;
            } else {
                self.current -= 1;
            }
            moved = true;
        }
        moved.then_some(self.current)
    }

    pub fn step_brick(&mut self, dt: f32, bricks: &mut InertialBricks<BrickArena>) -> Option<CellCoord> {
        let stage = self.advance_stage(dt)?;
        let BrickCell::RawAtom(mut atom) = bricks.cell_at(self.coord) else {
            self.current = self.goal;
            return None;
        };
        let updated = atom.map_molded_archetype(|medium, archetype| {
            if medium != BlockMedium::CockpitHatch {
                return None;
            }
            Some(HatchPose::from_code(archetype.code()).at_stage(stage).archetype())
        });
        if updated {
            let _ = bricks.place_atom(self.coord, atom);
            Some(self.coord)
        } else {
            self.current = self.goal;
            None
        }
    }
}

/// Active local-`CellCoord` airlock hatch sequences owned directly by a `BrickStructure` (`1` field).
#[derive(Clone, Debug)]
pub struct ActiveHatches {
    entries: Vec<ActuatedHatch>,
}

impl ActiveHatches {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(entries: Vec<ActuatedHatch>) -> Self {
        Self { entries }
    }

    pub const fn empty() -> Self {
        Self::new(Vec::new())
    }

    pub fn active(&self) -> bool {
        !self.entries.is_empty()
    }

    pub fn cancel(&mut self, coord: CellCoord) {
        self.entries.retain(|h| !h.targets(coord));
    }

    pub fn toggle(&mut self, coord: CellCoord, atom: &mut RawAtom) -> Option<bool> {
        let mut pose_opt = None;
        atom.map_molded_archetype(|medium, archetype| {
            if medium == BlockMedium::CockpitHatch {
                pose_opt = Some(HatchPose::from_code(archetype.code()));
            }
            None
        });
        let pose = pose_opt?;
        let (next_stage, opening) = if let Some(existing) = self.entries.iter_mut().find(|h| h.targets(coord)) {
            existing.reverse()
        } else {
            let opening = !pose.passable();
            let goal = if opening { HATCH_OPEN_STAGE } else { 0 };
            let first = if opening { 1 } else { HATCH_OPEN_STAGE - 1 };
            self.entries.push(ActuatedHatch::new(coord, first, goal, 0.0));
            (first, opening)
        };
        self.entries.retain(|h| !h.finished());
        let _ = atom.map_molded_archetype(|_, archetype| {
            Some(HatchPose::from_code(archetype.code()).at_stage(next_stage).archetype())
        });
        Some(opening)
    }

    pub fn step(
        &mut self,
        dt: f32,
        bricks: &mut InertialBricks<BrickArena>,
        mut on_changed: impl FnMut(CellCoord),
    ) -> bool {
        if self.entries.is_empty() {
            return false;
        }
        let step_dt = dt.max(0.0);
        let mut changed = false;
        for hatch in &mut self.entries {
            if let Some(coord) = hatch.step_brick(step_dt, bricks) {
                on_changed(coord);
                changed = true;
            }
        }
        self.entries.retain(|h| !h.finished());
        changed
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::{
        AimedFace, BiomedCubeWorld, BlockMedium, CraftBlueprint, CraftPose, HatchPose,
        McrnDartBlueprint, OrbitalFleetWorld, PlanetaryWorld, SignalCommand, VehicleAssembly,
        VehicleAxes, VesselDeck, VesselSink, WorldEarthworks,
    };

    struct HatchProbe(f32);

    impl HatchProbe {
        fn progress_in(world: &dyn VesselDeck) -> f32 {
            let mut probe = Self(-1.0);
            world.present_vessels(&mut probe);
            probe.0
        }
    }

    impl VesselSink for HatchProbe {
        fn receive_vessel(&mut self, bp: &CraftBlueprint, _: CraftPose) {
            if let Some(p) = bp.parts().iter().find(|p| p.block_medium() == BlockMedium::CockpitHatch) {
                self.0 = HatchPose::from_code(p.canonical_key().3[0]).progress();
            }
        }
    }

    #[test]
    fn moving_and_spinning_orbital_dart_hatch_opens_fully_and_reverses_mid_motion() {
        let mut world = OrbitalFleetWorld::wrapping(BiomedCubeWorld::barren(16));
        let bp = McrnDartBlueprint::new().craft();
        let lift = bp.wheel_ground_lift();
        let pose = CraftPose::parked(
            Vec3::new(0.0, 260.0, 0.0),
            VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y),
            Vec3::Z,
        );
        assert!(world.park_moving_vehicle(
            VehicleAssembly::from_blueprint(bp, pose),
            Vec3::new(20.0, 0.0, 15.0),
            Vec3::new(0.0, 2.5, 0.0),
            Vec3::ZERO,
        ));
        let eye = pose.world_point_at(Vec3::new(0.62, 6.0 + lift, -2.6));
        let face = world.aimed_surface_face(eye, Vec3::Z).expect("panel");
        let target = face.transfer(|c, n, _, _| c - n * AimedFace::HALF_SPAN);
        assert_eq!(world.apply_signal_at(target, SignalCommand::Toggle), Some(true));
        for _ in 0..100 {
            let _ = world.step_surface(0.02);
        }
        let open = HatchProbe::progress_in(&world);
        assert!((open - 1.0).abs() < 1e-4, "Moving+spinning ship hatch must reach 100% stage 8, got {open}");

        // Trigger close at ship's new moved & rotated pose, then reverse mid-way back to open
        let moved_pose = world.fleet().bodies()[0].pose();
        let moved_eye = moved_pose.world_point_at(Vec3::new(0.62, 6.0 + lift, -2.6));
        let moved_dir = (moved_pose.world_point_at(Vec3::new(0.62, 6.0 + lift, 0.0)) - moved_eye).normalize();
        let face2 = world.aimed_surface_face(moved_eye, moved_dir).expect("panel after move+spin");
        let target2 = face2.transfer(|c, n, _, _| c - n * AimedFace::HALF_SPAN);
        assert_eq!(world.apply_signal_at(target2, SignalCommand::Toggle), Some(false));
        for _ in 0..35 {
            let _ = world.step_surface(0.02);
        }
        let mid = HatchProbe::progress_in(&world);
        assert!(mid > 0.1 && mid < 0.9, "Hatch must be mid-close before reversal, got {mid}");

        let mid_pose = world.fleet().bodies()[0].pose();
        let mid_eye = mid_pose.world_point_at(Vec3::new(0.62, 6.0 + lift, -2.6));
        let mid_dir = (mid_pose.world_point_at(Vec3::new(0.62, 6.0 + lift, 0.0)) - mid_eye).normalize();
        let face3 = world.aimed_surface_face(mid_eye, mid_dir).expect("panel mid-motion");
        let target3 = face3.transfer(|c, n, _, _| c - n * AimedFace::HALF_SPAN);
        assert_eq!(world.apply_signal_at(target3, SignalCommand::Toggle), Some(true));
        for _ in 0..100 {
            let _ = world.step_surface(0.02);
        }
        let reopened = HatchProbe::progress_in(&world);
        assert!((reopened - 1.0).abs() < 1e-4, "Mid-motion reversed hatch must reach 100% open, got {reopened}");
    }
}
