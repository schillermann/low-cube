use world::PlanetaryWorld;
use crate::avatar::Avatar;
use crate::menu::PortalInvite;
use crate::world_vault::{RealmPort, WorldSlug, WorldSpec};

const TITLE_PAN_PIXELS_PER_SEC: f32 = 20.0;

/// Polymorphic session realm binding distinguishing Title Backdrop, Ephemeral/Remote, and Local worlds.
enum ActiveRealm {
    TitleBackdrop,
    Ephemeral,
    Local(WorldSpec),
}

/// Encapsulated local `RealmPort` and currently mounted player `WorldSpec` (`2` fields, zero `Rc<RefCell>`).
pub struct MountedRealm {
    port: Box<dyn RealmPort>,
    active: ActiveRealm,
}

impl MountedRealm {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(port: Box<dyn RealmPort>, active: ActiveRealm) -> Self {
        Self { port, active }
    }

    pub fn title_backdrop(port: Box<dyn RealmPort>) -> Self {
        Self::new(port, ActiveRealm::TitleBackdrop)
    }

    pub fn ephemeral(port: Box<dyn RealmPort>) -> Self {
        Self::new(port, ActiveRealm::Ephemeral)
    }

    pub fn local(port: Box<dyn RealmPort>, spec: WorldSpec) -> Self {
        Self::new(port, ActiveRealm::Local(spec))
    }

    pub(crate) fn pan_backdrop(&self, dt: f32, avatar: &mut dyn Avatar, world: &mut dyn PlanetaryWorld) {
        if matches!(self.active, ActiveRealm::TitleBackdrop) {
            avatar.rotate_view(TITLE_PAN_PIXELS_PER_SEC * dt, 0.0);
            let _ = world.step_surface(dt);
        }
    }

    pub(super) fn mount_solitary(&mut self, spec: WorldSpec) -> Box<dyn PlanetaryWorld> {
        let world = self.port.mount_solitary(&spec);
        self.active = ActiveRealm::Local(spec);
        world
    }

    pub(super) fn mount_hosted_if_local(&self) -> Option<(Box<dyn PlanetaryWorld>, PortalInvite)> {
        match self.active {
            ActiveRealm::TitleBackdrop | ActiveRealm::Ephemeral => None,
            ActiveRealm::Local(ref spec) => Some(self.port.mount_hosted(spec)),
        }
    }

    pub(super) fn enter_remote(&mut self) {
        self.active = ActiveRealm::Ephemeral;
    }

    pub(super) fn evict(&mut self, slug: &WorldSlug) {
        self.active = ActiveRealm::TitleBackdrop;
        self.port.purge_evicted(slug);
    }
}
