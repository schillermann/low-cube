use glam::Vec3;
use engine::{
    PointLightCluster, RadianceAnchor, RadianceLoom, RadianceVolume, VoxelOcclusion,
};
use world::{MeadowRing, PlanetaryWorld};
use crate::surface::PlatformSurface;
use super::frame_probe::FrameProbe;

/// Adapts a `PlanetaryWorld` into a `VoxelOcclusion` source for 3D radiance baking (`2` private fields).
pub struct WorldOcclusion<'a> {
    world: &'a dyn PlanetaryWorld,
    viewer: Vec3,
}

impl<'a> WorldOcclusion<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(world: &'a dyn PlanetaryWorld, viewer: Vec3) -> Self {
        Self { world, viewer }
    }
}

impl VoxelOcclusion for WorldOcclusion<'_> {
    fn opaque_voxel(&self, world_pos: Vec3) -> bool {
        self.world.opaque_at(world_pos)
    }

    fn scan_column(
        &self,
        base: Vec3,
        up_step: Vec3,
        overhead_probes: usize,
        out_solid: &mut [bool],
    ) -> bool {
        self.world.scan_opaque_column(base, up_step, overhead_probes, out_solid)
    }

    fn sky_axis(&self) -> Vec3 {
        self.world.surface_up_at(self.viewer)
    }

    fn vacuum_ambient(&self) -> bool {
        self.world.vacuum_medium_at(self.viewer)
    }
}

/// Dirty-tracked `32³` scene radiance cache uploading to `PlatformSurface` via async worker (`4` private fields).
pub struct SceneRadiance {
    volume: RadianceVolume,
    loom: RadianceLoom,
    world_revision: u64,
    uploaded_revision: u64,
}

impl SceneRadiance {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        volume: RadianceVolume,
        loom: RadianceLoom,
        world_revision: u64,
        uploaded_revision: u64,
    ) -> Self {
        Self { volume, loom, world_revision, uploaded_revision }
    }

    pub fn dormant() -> Self {
        Self::new(RadianceVolume::dormant(), RadianceLoom::spawned(), 1, 0)
    }

    pub fn mark_world_changed(&mut self) {
        self.world_revision = self.world_revision.wrapping_add(1);
    }

    pub fn sync(
        &mut self,
        surface: &dyn PlatformSurface,
        world: &dyn PlanetaryWorld,
        viewer: Vec3,
        lights: &PointLightCluster,
    ) -> RadianceAnchor {
        let occlusion = WorldOcclusion::new(world, viewer);
        self.volume.refresh_async(viewer, self.world_revision, &occlusion, lights, &mut self.loom);
        if self.volume.revision() != self.uploaded_revision {
            surface.upload_radiance_volume(self.volume.texels());
            self.uploaded_revision = self.volume.revision();
        }
        self.volume.anchor_for(viewer)
    }

    #[cfg(test)]
    pub fn revision(&self) -> u64 {
        self.volume.revision()
    }

    #[cfg(test)]
    pub fn sample_voxel(&self, world_pos: Vec3) -> [u8; 4] {
        self.volume.sample_voxel(world_pos)
    }
}

/// Cohesive local terrain ring, 3D radiance cache, and frame probe keeping `ShadedScenePass` within 4 fields (`3` fields).
pub struct LocalRadianceRing {
    meadow: MeadowRing,
    radiance: SceneRadiance,
    probe: FrameProbe,
}

impl LocalRadianceRing {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(meadow: MeadowRing, radiance: SceneRadiance) -> Self {
        Self { meadow, radiance, probe: FrameProbe::from_cli() }
    }

    pub fn meadow_mut(&mut self) -> &mut MeadowRing {
        &mut self.meadow
    }

    pub fn radiance_mut(&mut self) -> &mut SceneRadiance {
        &mut self.radiance
    }

    pub fn probe_mut(&mut self) -> &mut FrameProbe {
        &mut self.probe
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;
    use glam::Vec3;
    use engine::PointLightCluster;
    use world::{BlockMold, PlanetaryWorld, WorldEarthworks, WorldSeed};
    use crate::session::headless::HeadlessSurface;
    use super::*;

    #[test]
    fn test_real_sealed_shaft_in_biomed_cube_world_is_completely_pitch_black() {
        let mut world = world::BiomedCubeWorld::seeded(16, WorldSeed::new(7));
        let probe = Vec3::new(1.25, 12.0, 1.25);
        let ground = world.constrain_to_surface(probe, 0.0);

        // Excavate a 6-layer (3.0m) deep vertical shaft straight down.
        for step in 0..6 {
            let dig_eye = ground + Vec3::new(0.0, 1.5 - (step as f32) * 0.5, 0.0);
            let _ = world.harvest_surface(dig_eye, Vec3::NEG_Y);
        }
        let shaft_floor = world.constrain_to_surface(Vec3::new(ground.x, ground.y - 3.5, ground.z), 0.0);
        assert!(
            shaft_floor.y <= ground.y - 1.9,
            "Shaft must be excavated at least 2m deep (ground={}, floor={})",
            ground.y,
            shaft_floor.y
        );

        let deep_eye = shaft_floor + Vec3::new(0.0, 0.75, 0.0);
        let lights = PointLightCluster::centered_on(deep_eye);
        let surface = HeadlessSurface::hd(Rc::new(RefCell::new(Vec::new())));
        let mut radiance = SceneRadiance::dormant();

        // While open from above, sky visibility reaches the bottom of the shaft.
        let _ = radiance.sync(&surface, &world, deep_eye, &lights);
        let open_sample = radiance.sample_voxel(deep_eye);
        assert_eq!(open_sample[3], 255, "Open vertical shaft must receive full sky visibility from above");

        // Now seal the shaft from above by aiming at the upper shaft wall from inside and placing a roof block.
        let placed = world.place_molded_surface_block(
            Vec3::new(ground.x, ground.y - 0.25, ground.z),
            Vec3::X,
            shaft_floor + Vec3::new(0.0, 0.25, 0.0),
            BlockMold::cube(),
        );
        assert!(placed, "Roof block placement against upper shaft wall must succeed");

        // Verify overhead voxel is solid above the shaft interior.
        let mut has_roof = false;
        for dy in 1..12 {
            if world.opaque_at(deep_eye + Vec3::new(0.0, (dy as f32) * 0.5, 0.0)) {
                has_roof = true;
                break;
            }
        }
        assert!(has_roof, "Roof block must seal the shaft overhead");

        radiance.mark_world_changed();
        let _ = radiance.sync(&surface, &world, deep_eye, &lights);
        let sealed_sample = radiance.sample_voxel(deep_eye);
        assert_eq!(
            sealed_sample,
            [0, 0, 0, 0],
            "Sealed deep shaft without light sources must bake to exact [0, 0, 0, 0] (pitch black)"
        );

        // Rotating 360 degrees in place (eye_origin orbiting cranium by ~0.1m) must trigger ZERO rebakes (zero stutter).
        let stable_rev = radiance.revision();
        for step in 0..36 {
            let angle = (step as f32) * (std::f32::consts::TAU / 36.0);
            let orbit_eye = deep_eye + Vec3::new(angle.cos() * 0.12, 0.0, angle.sin() * 0.12);
            let _ = radiance.sync(&surface, &world, orbit_eye, &lights);
            assert_eq!(
                radiance.revision(),
                stable_rev,
                "Head rotation inside hysteresis deadzone must never rebake the 3D radiance volume"
            );
            assert_eq!(
                radiance.sample_voxel(orbit_eye),
                [0, 0, 0, 0],
                "Every angle inside sealed chamber must stay completely pitch black"
            );
        }
    }

    #[test]
    fn test_helmet_lamp_key_toggles_off_axis_spotlight_beam() {
        use crate::avatar::{Avatar, AvatarOptics, PlanetaryAvatar};
        use crate::controls::{ActionBindings, ControlAction};

        let bindings = ActionBindings::seeded();
        let lamp_trigger = bindings.trigger_for(ControlAction::HelmetLamp);
        let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 9.0, 0.0));
        assert!(avatar.helmet_beam().active(), "Illuminated EVA suit must emit active helmet spotlight");

        assert!(avatar.dispatch_trigger(lamp_trigger));
        assert!(!avatar.helmet_beam().active(), "Pressing HelmetLamp key (L) must extinguish the spotlight");

        assert!(avatar.dispatch_trigger(lamp_trigger));
        assert!(avatar.helmet_beam().active(), "Pressing HelmetLamp key (L) again must reignite the spotlight");
    }

    #[test]
    fn test_vertical_step_scroll_matches_fresh_radiance_bake_and_stationary_vessel_streams_zero_quads() {
        use shipyard::McrnDartBlueprint;
        use world::{CraftPose, Quad};
        use super::super::vessel_stage::VesselStage;

        let world = world::BiomedCubeWorld::seeded(16, WorldSeed::new(7));
        let base = world.constrain_to_surface(Vec3::new(1.25, 16.0, 1.25), 0.0) + Vec3::Y * 1.5;
        let stepped = base + Vec3::new(2.5, 0.5, 0.0);
        let lights = PointLightCluster::centered_on(base);
        let surface = HeadlessSurface::hd(Rc::new(RefCell::new(Vec::new())));

        let mut scrolled = SceneRadiance::dormant();
        let _ = scrolled.sync(&surface, &world, base, &lights);
        let _ = scrolled.sync(&surface, &world, stepped, &lights);

        let mut fresh = SceneRadiance::dormant();
        let _ = fresh.sync(&surface, &world, stepped, &lights);
        assert_eq!(
            scrolled.sample_voxel(stepped),
            fresh.sample_voxel(stepped),
            "3D vertical step scroll (dh != 0) must match a fresh radiance bake"
        );

        struct QuadTally(usize);
        impl world::MeshTarget for QuadTally {
            fn push_quad(&mut self, _: Quad) { self.0 += 1; }
        }
        let dart = McrnDartBlueprint::new().craft();
        let pose = CraftPose::parked(Vec3::ZERO, glam::Quat::IDENTITY, Vec3::Z);
        let mut stage = VesselStage::empty();
        let mut streamed = QuadTally(0);
        stage.record_vessel(&surface, &dart, pose, &mut streamed);
        assert_eq!(streamed.0, 0, "Stationary MCRN Dart must stream zero CPU quads per frame");
    }
}
