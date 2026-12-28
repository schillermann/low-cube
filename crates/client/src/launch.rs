use winit::event_loop::ActiveEventLoop;

use engine::{PlanetaryMesh, QuadBatch};
use world::{PlanetaryWorld, SolarProportions};
use crate::attire::{AttireProfile, FileAttire, HeldRelic};
use crate::aurora_cadence::AuroraCadence;
use crate::aurora_canopy::CalibratedCanopy;
use crate::avatar::PlanetaryAvatar;
use crate::black_box::{BlackBoxAvatar, FileBlackBox};
use crate::celestial::CelestialCadence;
use crate::controls::{BindingProfile, FileBindings, SprintControls};
use crate::host_env::{HostEnvironment, WgpuHostEnvironment};
use crate::menu::{
    ArcFurnaceOverlay, AssemblyBenchOverlay, AutoPunchModal, CargoPodOverlay, ChromaSynthOverlay,
    EscapeMenu, InspectionModal, LobbyGateModal, OverlayDeck, PortalInvite, ProximityChatOverlay,
    SessionModal, SolarChartOverlay, SuitFoundryOverlay, WallDisplayOverlay,
};
use crate::physics::PlanetaryPhysics;
use crate::portal_config::PortalConfig;
use crate::server_aurora::ServerAurora;
use crate::server_celestial::ServerCelestial;
use crate::server_physics::ServerPhysics;
use crate::server_satchel::ServerSatchel;
use crate::session::{
    GameSession, MountedRealm, PolaroidScenePass, Session, SessionDisplay, SessionStage,
    ShadedScenePass,
};
use crate::surface::PlatformSurface;
use crate::world_vault::{DiskWorldVault, RealmPort as _, WorldArchive as _, WorldSpec};

/// Interface for assembling an active display session.
pub trait SessionAssembly {
    fn assemble(&self, event_loop: &ActiveEventLoop) -> Box<dyn Session>;
}

struct LaunchCosmos {
    proportions: SolarProportions,
    physics: Box<dyn PlanetaryPhysics>,
    celestial: Box<dyn CelestialCadence>,
    aurora: Box<dyn AuroraCadence>,
}

impl LaunchCosmos {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(
        proportions: SolarProportions,
        physics: Box<dyn PlanetaryPhysics>,
        celestial: Box<dyn CelestialCadence>,
        aurora: Box<dyn AuroraCadence>,
    ) -> Self {
        Self { proportions, physics, celestial, aurora }
    }
}

/// Environment assembly mechanism for constructing `GameSession` (`2` private fields).
pub struct SessionLaunch {
    host_env: Box<dyn HostEnvironment>,
    cosmos: LaunchCosmos,
}

impl SessionLaunch {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn with_cosmos(host_env: Box<dyn HostEnvironment>, cosmos: LaunchCosmos) -> Self {
        Self { host_env, cosmos }
    }

    /// Secondary constructor assembling `LaunchCosmos` from host environment and planetary cadences.
    pub fn new(
        host_env: Box<dyn HostEnvironment>,
        proportions: SolarProportions,
        physics: Box<dyn PlanetaryPhysics>,
        celestial: Box<dyn CelestialCadence>,
        aurora: Box<dyn AuroraCadence>,
    ) -> Self {
        Self::with_cosmos(host_env, LaunchCosmos::new(proportions, physics, celestial, aurora))
    }

    /// Secondary constructor initializing with `wgpu` window dimensions and scalable solar proportions.
    pub fn windowed_cosmos(
        title: &'static str,
        width: f64,
        height: f64,
        proportions: SolarProportions,
    ) -> Self {
        let celestial = Box::new(ServerCelestial::assembled());
        let aurora = Box::new(ServerAurora::assembled(celestial.duration_seconds()));
        Self::new(
            Box::new(WgpuHostEnvironment::new(title, width, height)),
            proportions,
            Box::new(ServerPhysics::assembled()),
            celestial,
            aurora,
        )
    }
}

/// Focused polymorphic cold-launch strategy eliminating external topology switches.
trait ColdLaunch {
    fn prepare_cursor(&self, surface: &dyn PlatformSurface);
    fn mount_planet(
        &self,
        portal: &PortalConfig,
        proportions: SolarProportions,
        vault: &mut DiskWorldVault,
    ) -> Box<dyn PlanetaryWorld>;
    fn assemble_shell(
        self: Box<Self>,
        vault: DiskWorldVault,
        invite: PortalInvite,
        surface: &dyn PlatformSurface,
    ) -> (Box<dyn SessionModal>, MountedRealm);
}

struct TitleLaunch;
struct ContinuedLaunch { spec: WorldSpec }
struct DirectPortalLaunch;

impl ContinuedLaunch {
    const fn new(spec: WorldSpec) -> Self { Self { spec } }
}

impl ColdLaunch for TitleLaunch {
    fn prepare_cursor(&self, surface: &dyn PlatformSurface) { surface.release_cursor(); }
    fn mount_planet(&self, _p: &PortalConfig, _prop: SolarProportions, _v: &mut DiskWorldVault) -> Box<dyn PlanetaryWorld> {
        world::CelestialSystem::heliosphere(SolarProportions::true_scale(128), 1.0)
    }
    fn assemble_shell(self: Box<Self>, vault: DiskWorldVault, invite: PortalInvite, surface: &dyn PlatformSurface) -> (Box<dyn SessionModal>, MountedRealm) {
        let menu = EscapeMenu::startup_title(vault.clone(), invite, surface.attach_clipboard(), surface.attach_clipboard());
        (Box::new(LobbyGateModal::guarding(menu)), MountedRealm::title_backdrop(Box::new(vault)))
    }
}

impl ColdLaunch for ContinuedLaunch {
    fn prepare_cursor(&self, surface: &dyn PlatformSurface) { surface.capture_cursor(); }
    fn mount_planet(&self, _p: &PortalConfig, _prop: SolarProportions, vault: &mut DiskWorldVault) -> Box<dyn PlanetaryWorld> {
        vault.touch_played(&self.spec);
        vault.mount_solitary(&self.spec)
    }
    fn assemble_shell(self: Box<Self>, vault: DiskWorldVault, invite: PortalInvite, surface: &dyn PlatformSurface) -> (Box<dyn SessionModal>, MountedRealm) {
        let menu = EscapeMenu::with_vault_and_clipboards(vault.clone(), invite, surface.attach_clipboard(), surface.attach_clipboard())
            .with_active_world(self.spec.slug().clone());
        (Box::new(menu), MountedRealm::local(Box::new(vault), self.spec))
    }
}

impl ColdLaunch for DirectPortalLaunch {
    fn prepare_cursor(&self, surface: &dyn PlatformSurface) { surface.capture_cursor(); }
    fn mount_planet(&self, portal: &PortalConfig, proportions: SolarProportions, _v: &mut DiskWorldVault) -> Box<dyn PlanetaryWorld> {
        portal.assemble_planet(proportions)
    }
    fn assemble_shell(self: Box<Self>, vault: DiskWorldVault, invite: PortalInvite, surface: &dyn PlatformSurface) -> (Box<dyn SessionModal>, MountedRealm) {
        let menu = EscapeMenu::with_vault_and_clipboards(vault.clone(), invite, surface.attach_clipboard(), surface.attach_clipboard());
        (Box::new(menu), MountedRealm::ephemeral(Box::new(vault)))
    }
}

impl SessionLaunch {
    fn resolve_entry(&self, portal: &PortalConfig, vault: &DiskWorldVault) -> Box<dyn ColdLaunch> {
        match portal {
            PortalConfig::Solitary => Box::new(TitleLaunch),
            PortalConfig::ContinueRecent => match vault.most_recent() {
                Some(spec) => Box::new(ContinuedLaunch::new(spec)),
                None => Box::new(TitleLaunch),
            },
            PortalConfig::HostSanctuary { .. } | PortalConfig::JoinRemote { .. } => Box::new(DirectPortalLaunch),
        }
    }
}

impl SessionAssembly for SessionLaunch {
    fn assemble(&self, event_loop: &ActiveEventLoop) -> Box<dyn Session> {
        let surface = self.host_env.attach(event_loop);
        let portal_cfg = PortalConfig::from_process();
        let mut vault = DiskWorldVault::live(self.cosmos.proportions);
        let entry = self.resolve_entry(&portal_cfg, &vault);
        entry.prepare_cursor(surface.as_ref());
        surface.request_redraw();

        let world_blocks = self.cosmos.proportions.earth_blocks();
        let mut planet = entry.mount_planet(&portal_cfg, self.cosmos.proportions, &mut vault);
        let initial_invite = PortalInvite::hosted(
            planet.portal_phrase().unwrap_or_default(),
            planet.portal_ticket().unwrap_or_default(),
        );

        let spawn_position = crate::avatar::BodySpan::landed_on(planet.as_ref()).current();
        let flight = self.cosmos.physics.surface_flight(1.0);
        let attire = FileAttire::profile()
            .load_or_astronaut()
            .with_relics(HeldRelic::RigWrench, HeldRelic::EmptyPalm);
        let bindings = FileBindings::profile().load_or_seeded();
        let mut embodied = PlanetaryAvatar::with_attire_and_bindings(
            spawn_position,
            flight,
            attire,
            bindings,
        )
        .with_starting_satchel(&ServerSatchel::assembled());
        {
            use crate::avatar::Avatar as _;
            embodied.land_on_world(planet.as_mut());
        }
        let slated = Box::new(crate::holo_slate::HoloSlateAvatar::wrapping(Box::new(embodied), bindings));
        let tooled = Box::new(crate::multi_tool::MultiToolAvatar::wrapping(slated, bindings));
        let airlocked = Box::new(crate::avatar::AirlockAvatar::wrapping(tooled));
        let avatar = Box::new(BlackBoxAvatar::wrapping(
            airlocked,
            FileBlackBox::profile().load_tape(),
        ));

        let slice_count = planet.face_count() * 2;
        let initial_mask = planet.visible_slice_mask(spawn_position);
        let mut primary_faces: Vec<Box<dyn engine::Mesh>> = Vec::with_capacity(slice_count + 1);
        let empty_cpu = QuadBatch::empty();
        let mut patch_buf = QuadBatch::with_quad_capacity(2_048);
        for idx in 0..slice_count {
            if (initial_mask >> idx.min(31)) & 1 == 0 {
                primary_faces.push(surface.upload_mesh(&empty_cpu));
                continue;
            }
            let patch_count = planet.face_patch_count(idx);
            if patch_count > 0 {
                let mut patches = Vec::with_capacity(patch_count);
                for slot in 0..patch_count {
                    patch_buf.clear();
                    planet.emit_face_patch(idx, slot, &mut patch_buf);
                    patches.push(surface.upload_mesh(&patch_buf));
                }
                primary_faces.push(Box::new(engine::SectorGridMesh::new(patches)));
            } else {
                let mut cpu_buf = QuadBatch::empty();
                planet.emit_face(idx, &mut cpu_buf);
                primary_faces.push(surface.upload_mesh(&cpu_buf));
            }
        }
        let mut initial_ring = world::MeadowRing::cold();
        let mut meadow_patches: Vec<Box<dyn engine::Mesh>> =
            (0..world::MEADOW_RING_SLOTS).map(|_| surface.upload_mesh(&empty_cpu)).collect();
        while let Some(slot) = planet.drain_stale_meadow_patch(spawn_position, &mut initial_ring, &mut patch_buf) {
            meadow_patches[slot] = surface.upload_mesh(&patch_buf);
            patch_buf.clear();
        }
        primary_faces.push(Box::new(engine::SectorGridMesh::new(meadow_patches)));

        let primary_mesh = PlanetaryMesh::with_horizon(primary_faces, initial_mask, initial_mask);
        let canopy = Box::new(CalibratedCanopy::planetary(world_blocks));
        let primary_pipeline = surface.assemble_diurnal_pipeline(
            self.cosmos.celestial.clone_cadence(),
            self.cosmos.aurora.clone_cadence(),
            canopy,
        );

        let controls = Box::new(SprintControls::with_bindings(bindings));
        let cargo_path = std::path::PathBuf::from("worlds/cargo.toml");
        let (modal, realm) = entry.assemble_shell(vault, initial_invite.clone(), surface.as_ref());
        let primary: Box<dyn SessionModal> = Box::new(AutoPunchModal::wrapping(
            InspectionModal::new(modal),
            initial_invite,
            surface.attach_clipboard(),
        ));
        let modal: Box<dyn SessionModal> = Box::new(OverlayDeck::new(
            primary,
            vec![
                Box::new(WallDisplayOverlay::closed()),
                Box::new(SuitFoundryOverlay::closed()),
                Box::new(ArcFurnaceOverlay::closed()),
                Box::new(AssemblyBenchOverlay::closed()),
                Box::new(ChromaSynthOverlay::closed()),
                Box::new(CargoPodOverlay::at_path(cargo_path)),
                Box::new(ProximityChatOverlay::idle()),
                Box::new(SolarChartOverlay::with_bindings(bindings)),
            ],
        ));
        let shaded_pass = PolaroidScenePass::new(ShadedScenePass::new(
            primary_pipeline,
            primary_mesh,
            engine::StreamingMesh::with_quad_capacity(4_096),
            initial_ring,
        ));
        let display = SessionDisplay::new(surface, Box::new(shaded_pass));
        let stage = SessionStage::with_realm(planet, avatar, controls, modal, realm);

        Box::new(GameSession::new(stage, display))
    }
}
