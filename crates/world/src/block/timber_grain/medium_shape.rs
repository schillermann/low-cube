use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, TurfMeshTarget};
use super::super::aerospace_hull::AerospacePlating;
use super::super::blueprint_block::BlueprintBlockMesh;
use super::super::boarding_parts::{BoardingLadderMesh, CockpitHatchMesh, HatchPose};
use super::super::cell::GridCell;
use super::super::cargo_pod::CargoPodMesh;
use super::super::chroma_synth::ChromaSynthMesh;
use super::super::cockpit_bulkhead::{CabinCabinetMesh, CabinLightMesh, CabinPanelMesh};
use super::super::crash_couch::CrashCouchMesh;
use super::super::earth_clods::EarthClods;
use super::super::field_camera::FieldCameraTripod;
use super::super::forensic_blocks::{BlackBoxPodMesh, LaserBeaconMesh, VitrifiedBasaltMesh};
use super::super::martian_parts::{ArmoredViewportMesh, LandingLegMesh};
use super::super::mineral_seam::MineralSeam;
use super::super::mold::MoldArchetype;
use super::super::pedal_cluster::{FootwellPlinth, PedalClusterMesh};
use super::super::shape::VoxelShape;
use super::super::space_parts::SpaceBlockMesh;
use super::super::spawn_plinth::{OriginPlinthMesh, SpawnPlinthMesh};
use super::super::suit_foundry::SuitFoundryMesh;
use super::super::vehicle_parts::{VehicleBlockMesh, WheelProfile};
use super::super::wall_display::WallDisplayMesh;
use super::super::wedge::WedgeHeading;
use super::BlockMedium;

/// Decorator binding a material medium to a VoxelShape.
pub struct MediumShape<S> {
    inner: S,
    medium: BlockMedium,
    archetype: MoldArchetype,
    heading: WedgeHeading,
}

impl<S: VoxelShape> MediumShape<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn with_archetype(
        inner: S,
        medium: BlockMedium,
        archetype: MoldArchetype,
        heading: WedgeHeading,
    ) -> Self {
        Self { inner, medium, archetype, heading }
    }

    pub fn with_heading(inner: S, medium: BlockMedium, full_cube: bool, heading: WedgeHeading) -> Self {
        let archetype = if full_cube { MoldArchetype::FullCube } else { MoldArchetype::HalfSlab };
        Self::with_archetype(inner, medium, archetype, heading)
    }

    pub fn new(inner: S, medium: BlockMedium, full_cube: bool, cross_grain: bool) -> Self {
        Self::with_heading(inner, medium, full_cube, if cross_grain { WedgeHeading::East } else { WedgeHeading::South })
    }

    const fn cross_grain(&self) -> bool {
        matches!(self.heading, WedgeHeading::East | WedgeHeading::West)
    }

    fn emit_sculpted_turf(&self, cell: GridCell, floor_elevation: f32, frame: &SurfaceFrame, cap: Vec3, wall: Vec3, target: &mut dyn MeshTarget) {
        let mut turf = TurfMeshTarget::new(target, frame.normal(), cell.corner_points(frame, floor_elevation), cap, wall, false);
        self.inner.emit_shape(cell, floor_elevation, frame, wall, &mut turf);
        if self.inner.flat_base_envelope() {
            turf.seal_underside();
        }
    }
}

impl<S: VoxelShape> VoxelShape for MediumShape<S> {
    fn elevation_at(&self, local_u: f32, local_v: f32) -> f32 {
        if self.medium.boarding_access() && HatchPose::from_code(self.archetype.code()).passable() {
            return 0.0;
        }
        if self.medium.mechanical_part()
            || matches!(
                self.medium,
                BlockMedium::CantileverRig
                    | BlockMedium::FieldCamera
                    | BlockMedium::VehicleBlueprint
                    | BlockMedium::SpawnStone
                    | BlockMedium::OriginStone
                    | BlockMedium::BlackBoxPod
                    | BlockMedium::LaserBeacon
            )
        {
            GridCell::SPAN
        } else {
            self.inner.elevation_at(local_u, local_v)
        }
    }
    fn shape_color(&self) -> Vec3 { self.inner.shape_color() }
    fn block_medium(&self) -> BlockMedium { self.medium }
    fn block_heading(&self) -> WedgeHeading { self.heading }
    fn shape_stamp(&self) -> [u8; 3] {
        [self.archetype.code(), self.heading.code(), self.medium.code()]
    }
    fn wheel_radius(&self) -> f32 { WheelProfile::from_archetype(self.archetype).radius() }
    fn full_cube_envelope(&self) -> bool {
        self.archetype.full_height_flat()
            && !self.medium.mechanical_part()
            && !matches!(self.medium, BlockMedium::FieldCamera | BlockMedium::VehicleBlueprint)
    }
    fn step_camera_turn(&mut self, delta: i32) -> bool {
        self.archetype = match self.medium {
            BlockMedium::FieldCamera => MoldArchetype::from_code((self.archetype.code() as i32 + delta).rem_euclid(8) as u8),
            BlockMedium::LaserBeacon => MoldArchetype::from_code((self.archetype.code() as i32 + delta).rem_euclid(2) as u8),
            med if med.boarding_access() => HatchPose::step_toggle(self.archetype, delta),
            _ => return false,
        };
        true
    }
    fn camera_tripod_hub(&self, cell: GridCell, floor_elevation: f32, frame: &SurfaceFrame) -> Option<(Vec3, Vec3, Vec3)> {
        (self.medium == BlockMedium::FieldCamera)
            .then(|| FieldCameraTripod::new(self.heading, self.archetype).tripod_hub(cell, floor_elevation, frame))
    }
    fn rotate_quarter(&mut self) {
        self.inner.rotate_quarter();
        self.heading = self.heading.rotated_ccw();
    }

    fn emit_shape(&self, cell: GridCell, floor_elevation: f32, frame: &SurfaceFrame, color: Vec3, target: &mut dyn MeshTarget) {
        self.emit_terraced_shape(cell, floor_elevation, frame, color, color, true, target);
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_driven_part(&self, cell: GridCell, floor_elevation: f32, spin_angle: f32, steer_angle: f32, frame: &SurfaceFrame, top_color: Vec3, wall_color: Vec3, target: &mut dyn MeshTarget) {
        if self.medium == BlockMedium::VehicleBlueprint {
            BlueprintBlockMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::PedalCluster {
            PedalClusterMesh::mounted(self.heading).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::FieldCamera {
            FieldCameraTripod::new(self.heading, self.archetype).emit(cell, floor_elevation, frame, target);
        } else if matches!(
            self.medium,
            BlockMedium::FlightConsole | BlockMedium::RocketNozzle | BlockMedium::RocketCamera | BlockMedium::FusionTorch
        ) {
            SpaceBlockMesh::with_motion(self.medium, self.heading, self.archetype, (spin_angle, steer_angle)).emit(cell, floor_elevation, frame, target);
        } else if matches!(self.medium, BlockMedium::SteeringWheel | BlockMedium::AircraftEngine | BlockMedium::CarWheel) {
            VehicleBlockMesh::with_motion(self.medium, self.heading, self.archetype, (spin_angle, steer_angle)).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::ArmoredViewport {
            ArmoredViewportMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::LandingLeg {
            LandingLegMesh::from_flight_channel(self.archetype, self.heading, steer_angle)
                .emit(cell, floor_elevation, frame, target);
        } else if self.medium.boarding_access() {
            let sealed_in_flight = steer_angle >= 3.5;
            let hatch = if sealed_in_flight {
                let form = HatchPose::from_code(self.archetype.code()).form();
                CockpitHatchMesh::with_faction(
                    self.heading,
                    form,
                    0.0,
                    super::super::boarding_parts::HatchFaction::from_medium(self.medium),
                )
            } else {
                CockpitHatchMesh::for_medium(self.medium, self.heading, self.archetype.code())
            };
            hatch.emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::BoardingLadder {
            BoardingLadderMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::CrashCouch {
            CrashCouchMesh::parked(self.heading).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::CabinLight {
            CabinLightMesh::new(self.heading, false).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::CabinPanel {
            CabinPanelMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::CargoPod {
            CargoPodMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::CabinCabinet {
            CabinCabinetMesh::new(self.heading, self.archetype).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::SuitFoundry {
            SuitFoundryMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::WallDisplay {
            WallDisplayMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
        } else if self.medium == BlockMedium::ChromaSynth {
            ChromaSynthMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
        } else {
            self.emit_terraced_shape(cell, floor_elevation, frame, top_color, wall_color, true, target);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_terraced_shape(&self, cell: GridCell, floor_elevation: f32, frame: &SurfaceFrame, top_color: Vec3, _wall_color: Vec3, bare_top: bool, target: &mut dyn MeshTarget) {
        match (self.medium, self.archetype.full_height_flat()) {
            (BlockMedium::TurfEarth, true) => EarthClods::new(cell, floor_elevation).emit_terraced(top_color, bare_top, frame, target),
            (BlockMedium::CrustRock, true) => super::cubes::GrainCubeMesh::new(cell, floor_elevation).emit_crust_rock(frame, target),
            (med, true) if med.mineral_ore() => MineralSeam::new(med).emit_ore_cube(cell, floor_elevation, frame, target),
            (BlockMedium::RawTimber, true) => super::cubes::GrainCubeMesh::new(cell, floor_elevation).emit_raw_timber(frame, target),
            (BlockMedium::PlanedPlanks, true) | (BlockMedium::CantileverRig, _) => {
                super::cubes::GrainCubeMesh::new(cell, floor_elevation).emit_planed_planks(self.cross_grain(), frame, target);
            }
            (med, true) if med.aerospace_hull() => {
                AerospacePlating::new(med, self.cross_grain()).emit_cube(cell, floor_elevation, frame, target);
            }
            (med, false) if med.aerospace_hull() => {
                AerospacePlating::new(med, self.cross_grain()).emit_shaped(&self.inner, cell, floor_elevation, frame, target);
            }
            (BlockMedium::VehicleBlueprint, _) => BlueprintBlockMesh::new(self.heading).emit(cell, floor_elevation, frame, target),
            (BlockMedium::PedalCluster, _) => PedalClusterMesh::mounted(self.heading).emit(cell, floor_elevation, frame, target),
            (BlockMedium::FieldCamera, _) => FieldCameraTripod::new(self.heading, self.archetype).emit(cell, floor_elevation, frame, target),
            (BlockMedium::SpawnStone, _) => SpawnPlinthMesh::new(cell, floor_elevation).emit(frame, target),
            (BlockMedium::OriginStone, _) => OriginPlinthMesh::new(cell, floor_elevation).emit(frame, target),
            (BlockMedium::BlackBoxPod, _) => BlackBoxPodMesh::new(cell, floor_elevation).emit(frame, target),
            (BlockMedium::LaserBeacon, _) => {
                LaserBeaconMesh::with_lit(cell, floor_elevation, self.archetype.code() % 2 == 0).emit(frame, target)
            }
            (BlockMedium::VitrifiedBasalt, full) => {
                let h = if full { GridCell::SPAN } else { GridCell::SPAN * 0.5 };
                VitrifiedBasaltMesh::new(cell, floor_elevation, h).emit(frame, target);
            }
            (
                BlockMedium::FlightConsole | BlockMedium::RocketNozzle | BlockMedium::RocketCamera | BlockMedium::FusionTorch,
                _,
            ) => {
                SpaceBlockMesh::parked(self.medium, self.heading, self.archetype).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::SteeringWheel | BlockMedium::AircraftEngine | BlockMedium::CarWheel, _) => {
                VehicleBlockMesh::with_archetype(self.medium, self.heading, self.archetype).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::ArmoredViewport, _) => {
                ArmoredViewportMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::LandingLeg, _) => {
                LandingLegMesh::new(self.archetype, self.heading).emit(cell, floor_elevation, frame, target);
            }
            (med, _) if med.boarding_access() => {
                CockpitHatchMesh::for_medium(med, self.heading, self.archetype.code())
                    .emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::BoardingLadder, _) => {
                BoardingLadderMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::CrashCouch, _) => {
                CrashCouchMesh::parked(self.heading).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::CabinLight, _) => {
                CabinLightMesh::new(self.heading, false).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::CabinPanel, _) => {
                CabinPanelMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::CargoPod, _) => {
                CargoPodMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::CabinCabinet, _) => {
                CabinCabinetMesh::new(self.heading, self.archetype).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::SuitFoundry, _) => {
                SuitFoundryMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::WallDisplay, _) => {
                WallDisplayMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::ChromaSynth, _) => {
                ChromaSynthMesh::new(self.heading).emit(cell, floor_elevation, frame, target);
            }
            (BlockMedium::TurfEarth, false) => {
                EarthClods::new(cell, floor_elevation).emit_shaped(&self.inner, top_color, bare_top, frame, target);
            }
            _ => {
                let (cap, wall) = self.medium.sculpted_tones();
                self.emit_sculpted_turf(cell, floor_elevation, frame, cap, wall, target);
            }
        }
    }
}
