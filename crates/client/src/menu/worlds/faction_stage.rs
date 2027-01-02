use std::sync::OnceLock;
use glam::Vec3;
use shipyard::{
    McrnDartBlueprint, ShardSkeletalBlueprint, SmtcHeavyCapsuleBlueprint, UnnAscentPodBlueprint,
};
use world::{CraftBlueprint, FactionOrigin, MeshTarget, Quad};
use crate::attire::LimbFrame;
use crate::holo_slate::{DaylightInk, SlabInk, TabletInk};
use crate::menu::nostromo_button::{bounds_to_tablet_rect, AMBER, COBALT, ICE_BLUE, MUTED_BLUE};
use crate::menu::pause_slab::MenuSlabPane;
use crate::menu::widget::ScreenBounds;
use crate::world_vault::WallEpoch;

const WELL_DEPTH: f32 = 0.0144;
const BANNER_DEPTH: f32 = 0.0136;
const STAGE_LIFT_Z: f32 = -0.026;
const TURNTABLE_RAD_PER_SEC: f32 = 0.42;
const STAGE_PITCH_RAD: f32 = -0.16;

const EMERALD: Vec3 = Vec3::new(0.22, 0.92, 0.62);
const MARS_ORANGE: Vec3 = Vec3::new(0.96, 0.44, 0.14);
const STEEL_LIGHT: Vec3 = Vec3::new(0.78, 0.86, 0.92);

/// Tell-Don't-Ask `MeshTarget` sink capturing a `CraftBlueprint`'s 1:1 local voxel hull (`1` field).
struct QuadCollector {
    quads: Vec<Quad>,
}

impl QuadCollector {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(quads: Vec<Quad>) -> Self {
        Self { quads }
    }

    fn capture(blueprint: &CraftBlueprint) -> Vec<Quad> {
        let mut sink = Self::new(Vec::with_capacity(blueprint.part_count() * 14));
        blueprint.emit_local_hull(&mut sink);
        sink.quads
    }
}

impl MeshTarget for QuadCollector {
    fn push_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }
}

/// Cached 1:1 in-game `CraftBlueprint` 3D mesh normalized for miniature turntable display (`3` fields).
struct CraftMiniature {
    quads: Vec<Quad>,
    center: Vec3,
    height: f32,
}

impl CraftMiniature {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(quads: Vec<Quad>, center: Vec3, height: f32) -> Self {
        Self { quads, center, height }
    }

    fn from_blueprint(blueprint: &CraftBlueprint) -> Self {
        let quads = QuadCollector::capture(blueprint);
        let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for quad in &quads {
            quad.transfer(|v0, v1, v2, v3, _, _| {
                for v in [v0, v1, v2, v3] {
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
            });
        }
        let center = (lo + hi) * 0.5;
        let height = (hi.y - lo.y).max(1.0);
        Self::new(quads, center, height)
    }

    fn catalog() -> &'static [Self; 4] {
        static CACHE: OnceLock<[CraftMiniature; 4]> = OnceLock::new();
        CACHE.get_or_init(|| {
            [
                Self::from_blueprint(&UnnAscentPodBlueprint::new().craft()),
                Self::from_blueprint(&McrnDartBlueprint::new().craft()),
                Self::from_blueprint(&SmtcHeavyCapsuleBlueprint::new().craft()),
                Self::from_blueprint(&ShardSkeletalBlueprint::new().craft()),
            ]
        })
    }

    fn of(faction: FactionOrigin) -> &'static Self {
        let idx = match faction {
            FactionOrigin::Utn => 0,
            FactionOrigin::Mir => 1,
            FactionOrigin::Smtc => 2,
            FactionOrigin::Shard => 3,
        };
        &Self::catalog()[idx]
    }

    fn emit_turntable(
        &self,
        stage_origin: (f32, f32),
        fit_height: f32,
        yaw: f32,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        let scale = fit_height / self.height;
        let stage = frame
            .shifted(stage_origin.0, stage_origin.1, STAGE_LIFT_Z)
            .pitched(STAGE_PITCH_RAD)
            .yawed(yaw)
            .scaled(scale);
        let origin = stage.point(0.0, 0.0, 0.0);
        let c = self.center;
        for quad in &self.quads {
            let glow = quad.radiate(|g| g);
            let mapped = quad.transfer(|v0, v1, v2, v3, normal, color| {
                let p = |v: Vec3| stage.point(v.x - c.x, v.y - c.y, v.z - c.z);
                let n = (stage.point(normal.x, normal.y, normal.z) - origin).normalize_or_zero();
                Quad::glowing(p(v0), p(v1), p(v2), p(v3), n, color, glow)
            });
            target.push_quad(mapped);
        }
    }
}

/// Visual identity, accent palette, and vessel caption for a selectable `FactionOrigin` (`4` fields).
#[derive(Clone, Copy)]
struct FactionPalette {
    primary: Vec3,
    secondary: Vec3,
    backdrop: Vec3,
    vessel_and_brief: (&'static str, &'static str),
}

impl FactionPalette {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        primary: Vec3,
        secondary: Vec3,
        backdrop: Vec3,
        vessel_and_brief: (&'static str, &'static str),
    ) -> Self {
        Self { primary, secondary, backdrop, vessel_and_brief }
    }

    const fn of(faction: FactionOrigin) -> Self {
        match faction {
            FactionOrigin::Utn => Self::new(
                COBALT,
                ICE_BLUE,
                Vec3::new(0.016, 0.056, 0.088),
                ("UNN ASCENT POD", "BREATHABLE ATMOSPHERE // EARTH SURFACE"),
            ),
            FactionOrigin::Mir => Self::new(
                MARS_ORANGE,
                AMBER,
                Vec3::new(0.072, 0.026, 0.014),
                ("MCRN TACTICAL DART", "PRESSURIZED HABITAT // LOW-GRAVITY MARS"),
            ),
            FactionOrigin::Smtc => Self::new(
                AMBER,
                STEEL_LIGHT,
                Vec3::new(0.058, 0.044, 0.016),
                ("SMTC HEAVY CAPSULE", "DEEP-SPACE CORRIDOR // TRANSIT STATION"),
            ),
            FactionOrigin::Shard => Self::new(
                EMERALD,
                Vec3::new(0.84, 0.46, 0.24),
                Vec3::new(0.014, 0.056, 0.044),
                ("SHARD BELTER SKIFF", "CERES ASTEROID RIG // HARDCORE BELT START"),
            ),
        }
    }
}

/// Hero faction showcase pairing Nostromo dossier typography with a real 1:1 3D `shipyard` spacecraft (`3` fields).
pub(super) struct FactionShowcase<'a> {
    faction: FactionOrigin,
    bounds: ScreenBounds,
    summary: &'a str,
}

impl<'a> FactionShowcase<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(faction: FactionOrigin, bounds: ScreenBounds, summary: &'a str) -> Self {
        Self { faction, bounds, summary }
    }

    pub(super) fn emit(self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let palette = FactionPalette::of(self.faction);
        let (x0, y0, x1, y1) = bounds_to_tablet_rect(self.bounds);
        let w = x1 - x0;
        let h = y1 - y0;

        // Recessed showcase well with clean faction accent bar
        MenuSlabPane::solid((x0, y0, x1, y1), WELL_DEPTH, palette.backdrop).emit_solid(frame, target);
        MenuSlabPane::new((x0, y1 - 0.0024, x1, y1), BANNER_DEPTH, palette.primary, -8.22)
            .emit(frame, Vec3::Z, target);
        MenuSlabPane::solid((x0, y0, x0 + 0.0048, y1), BANNER_DEPTH, palette.primary)
            .emit_solid(frame, target);

        // Real 1:1 in-game 3D voxel spacecraft rotating smoothly on the right showcase stage
        let secs = ((WallEpoch::new().nanos() / 1_000_000) % 60_000) as f32 * 0.001;
        let yaw = 0.55 + secs * TURNTABLE_RAD_PER_SEC;
        let stage_xy = (x0 + w * 0.78, y0 + h * 0.54);
        CraftMiniature::of(self.faction).emit_turntable(stage_xy, h * 0.78, yaw, frame, target);

        // Clean Nostromo dossier typography on the left
        let text_x = x0 + 0.015;
        let (vessel_name, brief) = palette.vessel_and_brief;
        let tag_line = format!("FACTION // {}", self.faction.tag());
        DaylightInk::new(SlabInk::meta(palette.primary))
            .left(&tag_line, text_x, y1 - 0.018, frame, target);
        DaylightInk::new(SlabInk::row(ICE_BLUE))
            .left(self.faction.title(), text_x, y1 - 0.038, frame, target);
        let spawn_line = format!("START // {}", self.faction.spawn_caption());
        DaylightInk::new(SlabInk::meta(palette.secondary))
            .left(&spawn_line, text_x, y1 - 0.056, frame, target);
        let vessel_line = format!("CRAFT // {vessel_name}");
        DaylightInk::new(SlabInk::meta(ICE_BLUE))
            .left(&vessel_line, text_x, y1 - 0.072, frame, target);
        DaylightInk::new(SlabInk::meta(MUTED_BLUE))
            .left(brief, text_x, y1 - 0.088, frame, target);

        // Compact world configuration summary strip along the bottom edge
        MenuSlabPane::solid((x0 + 0.0048, y0, x1, y0 + 0.017), BANNER_DEPTH, Vec3::new(0.012, 0.034, 0.052))
            .emit_solid(frame, target);
        DaylightInk::new(SlabInk::meta(MUTED_BLUE))
            .left(self.summary, text_x, y0 + 0.0085, frame, target);
    }
}
