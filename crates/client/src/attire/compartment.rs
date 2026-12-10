use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::holo_slate::{DaylightInk, SlabInk, TabletInk};
use super::burden::SlotBurden;
use super::inventory_slab::GlassTile;
use super::limb::LimbFrame;
use super::relic::{RelicDossier, RelicFigure, ToolCondition};

const SLOT_SMOKY_GLOW: f32 = -8.46;
const SLOT_SELECTED_GLOW: f32 = -8.38;
const SLOT_RIM_GLOW: f32 = -8.28;
const LEGEND_SMOKY_GLOW: f32 = -8.54;
const DOSSIER_WELL_GLOW: f32 = -8.82;
const DOSSIER_FRAME_GLOW: f32 = -8.26;
const DOSSIER_HAIRLINE_GLOW: f32 = -8.40;

/// Focused interface for composable satchel compartment and plaque layers.
pub trait SlotPlaque {
    fn emit_slot(&self, frame: &LimbFrame, target: &mut dyn MeshTarget);
}

/// Expanse smoky-glass inventory tile replacing opaque framed backplates (`3` private fields).
#[derive(Clone, Copy)]
pub struct CompartmentBackplate {
    selected: bool,
    occupied: bool,
    rim: Vec3,
}

impl CompartmentBackplate {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(selected: bool, occupied: bool, rim: Vec3) -> Self {
        Self { selected, occupied, rim }
    }
}

impl SlotPlaque for CompartmentBackplate {
    fn emit_slot(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let normal = (frame.point(0.0, 1.0, 0.0) - frame.point(0.0, 0.0, 0.0))
            .cross(frame.point(1.0, 0.0, 0.0) - frame.point(0.0, 0.0, 0.0))
            .normalize_or_zero();
        let (rx, ry) = (0.044, 0.044);
        let (tint, glow) = match (self.occupied, self.selected) {
            (_, true) => (Vec3::new(0.14, 0.56, 0.80), SLOT_SELECTED_GLOW),
            (true, false) => (Vec3::new(0.04, 0.09, 0.14), SLOT_SMOKY_GLOW),
            (false, false) => (Vec3::new(0.02, 0.05, 0.08), -8.34),
        };
        target.push_quad(Quad::glowing(
            frame.point(-rx, -ry, 0.0155),
            frame.point(rx, -ry, 0.0155),
            frame.point(rx, ry, 0.0155),
            frame.point(-rx, ry, 0.0155),
            normal,
            tint,
            glow,
        ));
        let edge_col = if self.selected { Vec3::new(0.42, 0.94, 1.0) } else { self.rim * 0.72 };
        let b = if self.selected { 0.0022 } else { 0.0012 };
        let edges = [
            (-rx, ry - b, rx, ry),
            (-rx, -ry, rx, -ry + b),
            (-rx, -ry, -rx + b, ry),
            (rx - b, -ry, rx, ry),
        ];
        for (x0, y0, x1, y1) in edges {
            target.push_quad(Quad::glowing(
                frame.point(x0, y0, 0.0150),
                frame.point(x1, y0, 0.0150),
                frame.point(x1, y1, 0.0150),
                frame.point(x0, y1, 0.0150),
                normal,
                edge_col,
                SLOT_RIM_GLOW,
            ));
        }
    }
}

/// Decorator painting the unframed weight-grade corner triangle onto the compartment backplate behind the 3D item.
#[derive(Clone, Copy)]
pub struct WeightedCompartment<P> {
    origin: P,
    burden: SlotBurden,
}

impl<P> WeightedCompartment<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, burden: SlotBurden) -> Self {
        Self { origin, burden }
    }
}

impl<P: SlotPlaque> SlotPlaque for WeightedCompartment<P> {
    fn emit_slot(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit_slot(frame, target);
        self.burden.emit_corner_triangle(frame, target);
    }
}

/// Decorator rendering a 3D `RelicFigure` showcase in front of an underlying `SlotPlaque`.
#[derive(Clone, Copy)]
pub struct ShowcasedCompartment<P> {
    origin: P,
    figure: RelicFigure,
}

impl<P> ShowcasedCompartment<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, figure: RelicFigure) -> Self {
        Self { origin, figure }
    }
}

impl<P: SlotPlaque> SlotPlaque for ShowcasedCompartment<P> {
    fn emit_slot(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit_slot(frame, target);
        self.figure.emit_showcase(frame, target);
    }
}

/// Decorator stamping a foreground smoky-glass stack tally badge over an occupied compartment (`4` fields).
#[derive(Clone, Copy)]
pub struct TalliedCompartment<P> {
    origin: P,
    eye: Vec3,
    rim: Vec3,
    count: u32,
}

impl<P> TalliedCompartment<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, eye: Vec3, rim: Vec3, count: u32) -> Self {
        Self { origin, eye, rim, count }
    }
}

impl<P: SlotPlaque> SlotPlaque for TalliedCompartment<P> {
    fn emit_slot(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit_slot(frame, target);
        if self.count > 0 {
            let badge = frame.projected_toward(self.eye, 0.62).shifted(0.031, -0.035, 0.0);
            let normal = (badge.point(0.0, 1.0, 0.0) - badge.point(0.0, 0.0, 0.0))
                .cross(badge.point(1.0, 0.0, 0.0) - badge.point(0.0, 0.0, 0.0))
                .normalize_or_zero();
            let (rx, ry) = (0.013, 0.0085);
            target.push_quad(Quad::glowing(
                badge.point(-rx, -ry, 0.0155),
                badge.point(rx, -ry, 0.0155),
                badge.point(rx, ry, 0.0155),
                badge.point(-rx, ry, 0.0155),
                normal,
                Vec3::new(0.02, 0.04, 0.06) + self.rim * 0.04,
                LEGEND_SMOKY_GLOW,
            ));
            DaylightInk::new(SlabInk::row(Vec3::new(0.90, 0.96, 1.0))).center(&format!("{}", self.count), 0.0, 0.0, &badge, target);
        }
    }
}

/// Expanse dark obsidian glass viewport with glowing cyan hairline border and divider (`1` private field).
#[derive(Clone, Copy)]
pub struct ObsidianWellPlaque {
    accent: Vec3,
}

impl ObsidianWellPlaque {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(accent: Vec3) -> Self {
        Self { accent }
    }

    /// Feeds this obsidian viewport's encapsulated `(x0, y0, x1, y1)` bounds to a consumer without exposing raw getters.
    pub(crate) fn enclose<T>(&self, consumer: impl FnOnce(f32, f32, f32, f32) -> T) -> T {
        let _ = self;
        consumer(-0.290, -0.052, 0.268, 0.052)
    }
}

impl SlotPlaque for ObsidianWellPlaque {
    fn emit_slot(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let normal = (frame.point(0.0, 1.0, 0.0) - frame.point(0.0, 0.0, 0.0))
            .cross(frame.point(1.0, 0.0, 0.0) - frame.point(0.0, 0.0, 0.0))
            .normalize_or_zero();
        let (vx0, vy0, vx1, vy1) = self.enclose(|x0, y0, x1, y1| (x0, y0, x1, y1));
        let t = 0.0020;
        GlassTile::new((vx0, vy0, vx1, vy1), 0.0155, Vec3::new(0.014, 0.022, 0.036), DOSSIER_WELL_GLOW)
            .emit(frame, normal, target);
        for edge in [
            (vx0, vy1 - t, vx1, vy1),
            (vx0, vy0, vx1, vy0 + t),
            (vx0, vy0, vx0 + t, vy1),
            (vx1 - t, vy0, vx1, vy1),
        ] {
            GlassTile::new(edge, 0.0150, self.accent, DOSSIER_FRAME_GLOW).emit(frame, normal, target);
        }
        GlassTile::new((vx0 + 0.012, 0.004, vx1 - 0.012, 0.006), 0.0150, self.accent * 0.72, DOSSIER_HAIRLINE_GLOW)
            .emit(frame, normal, target);
    }
}

/// Pure-OOP `SlotPlaque` decorator stamping component title and wear/weight telemetry onto a viewport (`3` private fields).
#[derive(Clone, Copy)]
pub struct TelemetryPlaque<P> {
    origin: P,
    burden: SlotBurden,
    condition: ToolCondition,
}

impl<P> TelemetryPlaque<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, burden: SlotBurden, condition: ToolCondition) -> Self {
        Self { origin, burden, condition }
    }
}

impl<P: SlotPlaque> SlotPlaque for TelemetryPlaque<P> {
    fn emit_slot(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit_slot(frame, target);
        self.burden.emit_headline(self.condition, frame, target);
    }
}

/// Pure-OOP `SlotPlaque` decorator stamping a component's Expanse `CLASS // WHAT / ROLE` dossier onto a viewport (`2` private fields).
#[derive(Clone, Copy)]
pub struct DossierPlaque<P> {
    origin: P,
    dossier: RelicDossier,
}

impl<P> DossierPlaque<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, dossier: RelicDossier) -> Self {
        Self { origin, dossier }
    }
}

impl<P: SlotPlaque> SlotPlaque for DossierPlaque<P> {
    fn emit_slot(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit_slot(frame, target);
        self.dossier.emit_inventory_dossier(frame, target);
    }
}
