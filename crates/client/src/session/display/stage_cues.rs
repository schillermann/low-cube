use world::{MeshTarget, PlanetaryWorld, SightCone};
use crate::attire::SightMode;
use crate::avatar::Avatar;
use crate::companion::CompanionFigure;
use crate::surface::PlatformSurface;
use super::scene_actors::SceneFigures;

/// Polymorphic viewing lens distinguishing live frame rendering from Polaroid sight captures.
#[derive(Clone, Copy, Debug)]
pub(super) enum StageLens {
    Live(f32),
    Capture(SightMode, f32),
}

impl StageLens {
    fn sight_cone(self, avatar: &dyn Avatar) -> SightCone {
        match self {
            Self::Live(scale) => avatar.sight_cone().scaled(scale),
            Self::Capture(sight, scale) => avatar.sight_cone_for_mode(sight).scaled(scale),
        }
    }

    fn emit_avatar_figure(self, avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        match self {
            Self::Live(_) => avatar.emit_figure(target),
            Self::Capture(sight, _) => avatar.emit_figure_for_sight(sight, target),
        }
    }

    fn emit_preview(self, avatar: &dyn Avatar, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        if matches!(self, Self::Live(_)) {
            avatar.emit_placement_preview(world, target);
        }
    }
}

/// Focused contract populating a frame's dynamic scene streams and physical point-light cluster.
pub(super) trait DynamicStage {
    fn populate(
        &self,
        lens: StageLens,
        surface: &dyn PlatformSurface,
        world: &dyn PlanetaryWorld,
        avatar: &dyn Avatar,
        actors: &mut SceneFigures,
    );
}

/// Physical world-body stage routing vessels, avatar, and companions through `LuminanceHarvestTarget`.
#[derive(Clone, Copy, Debug)]
pub(super) struct PhysicalFigureStage;

impl PhysicalFigureStage {
    /// Primary constructor doing nothing except returning the stateless stage instance.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl DynamicStage for PhysicalFigureStage {
    fn populate(
        &self,
        lens: StageLens,
        surface: &dyn PlatformSurface,
        world: &dyn PlanetaryWorld,
        avatar: &dyn Avatar,
        actors: &mut SceneFigures,
    ) {
        let (viewer, view_dir) = lens.sight_cone(avatar).gaze(|eye, dir| (eye, dir));
        actors.reset(viewer);
        let mut wall_boards = Vec::new();
        world.collect_wall_displays(viewer, 30.0, &mut wall_boards);
        actors.collect_vessels(surface, |sink| {
            let mut tap = super::digital_screen::VesselDisplayTap::new(sink, viewer, &mut wall_boards);
            avatar.present_vessel(&mut tap);
            world.present_vessels_near(viewer, 2_400.0, &mut tap);
        });
        let mut crane_terminals = Vec::new();
        world.collect_crane_terminals(viewer, view_dir, &mut crane_terminals);
        for terminal in &crane_terminals {
            terminal.visit_lit_beams(|origin, direction, color, optics| {
                optics.transfer(|cos_outer, radius, intensity| {
                    actors.offer_steady_light(engine::PointLightEntry::spotlight(
                        origin, direction, cos_outer, radius, color, intensity,
                    ));
                });
            });
        }
        let launch_triptych = avatar.launch_triptych().or_else(|| actors.launch_triptych());
        let cargo_mass = avatar.cargo_ballast();
        actors.emit_actors(|figures| {
            lens.emit_avatar_figure(avatar, figures);
            CompanionFigure::emit_figures(world, figures);
            if let Some(triptych) = launch_triptych {
                super::launch_monitor::LaunchMonitor::sampled(triptych, cargo_mass, world).emit(figures);
            }
            for terminal in crane_terminals {
                super::crane_terminal::CraneTerminalFace::new(terminal, viewer).emit(figures);
            }
            for board in &wall_boards {
                super::digital_screen::WallDisplayFace::new(board, viewer).emit(figures);
            }
            super::station_console::StationConsoleStage::new(viewer).emit(world, figures);
        });
    }
}

/// Yegor `DynamicStage` decorator routing 3D preview & tool holograms through `HoloAuraTarget` (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct HoloAuraStage<S> {
    origin: S,
}

impl<S> HoloAuraStage<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S) -> Self {
        Self { origin }
    }
}

impl<S: DynamicStage> DynamicStage for HoloAuraStage<S> {
    fn populate(
        &self,
        lens: StageLens,
        surface: &dyn PlatformSurface,
        world: &dyn PlanetaryWorld,
        avatar: &dyn Avatar,
        actors: &mut SceneFigures,
    ) {
        self.origin.populate(lens, surface, world, avatar, actors);
        actors.emit_holo_aura(|holos| {
            lens.emit_preview(avatar, world, holos);
        });
    }
}

/// Yegor `DynamicStage` decorator layering distant cosmic cues without harvesting local point lights (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct CosmicCueStage<S> {
    origin: S,
}

impl<S> CosmicCueStage<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S) -> Self {
        Self { origin }
    }
}

impl<S: DynamicStage> DynamicStage for CosmicCueStage<S> {
    fn populate(
        &self,
        lens: StageLens,
        surface: &dyn PlatformSurface,
        world: &dyn PlanetaryWorld,
        avatar: &dyn Avatar,
        actors: &mut SceneFigures,
    ) {
        self.origin.populate(lens, surface, world, avatar, actors);
        let cone = lens.sight_cone(avatar);
        actors.emit_cosmic_cues(|cues| {
            world.emit_cosmic_field(cone, cues);
        });
    }
}
