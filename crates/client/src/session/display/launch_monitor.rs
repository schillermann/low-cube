use glam::Vec3;
use world::{CockpitScreen, LaunchReadiness, LaunchTriptych, MeshTarget, PlanetaryWorld, Quad};
use crate::attire::LimbFrame;
use crate::menu::PixelStamp;

const OBSIDIAN: Vec3 = Vec3::new(0.014, 0.030, 0.064);
const CRIMSON_WELL: Vec3 = Vec3::new(0.24, 0.035, 0.065);
const CYAN_WELL: Vec3 = Vec3::new(0.03, 0.14, 0.22);
const CYAN: Vec3 = Vec3::new(0.24, 0.88, 1.00);
const ICE: Vec3 = Vec3::new(0.88, 0.97, 1.00);
const EMERALD: Vec3 = Vec3::new(0.20, 0.96, 0.56);
const CRIMSON: Vec3 = Vec3::new(1.00, 0.24, 0.34);
const AMBER: Vec3 = Vec3::new(1.00, 0.68, 0.18);
const SLATE_TRACK: Vec3 = Vec3::new(0.06, 0.12, 0.20);

/// Encapsulated 3D tilted cockpit monitor glass coordinate surface (`3` private fields).
struct MonitorCanvas {
    frame: LimbFrame,
    span: (f32, f32),
    normal: Vec3,
}

impl MonitorCanvas {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(frame: LimbFrame, span: (f32, f32), normal: Vec3) -> Self {
        Self { frame, span, normal }
    }

    fn from_screen(pane: CockpitScreen) -> Self {
        let normal = pane.inward_normal();
        let frame = LimbFrame::new(pane.center(), pane.right_axis(), pane.up_axis(), normal);
        Self::new(frame, (pane.width() * 0.5, pane.height() * 0.5), normal)
    }

    fn half_span(&self) -> (f32, f32) {
        self.span
    }

    fn fill_rect(
        &self,
        bounds: [f32; 4],
        z: f32,
        color: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let [x0, y0, x1, y1] = bounds;
        target.push_quad(Quad::glowing(
            self.frame.point(x0, y0, z),
            self.frame.point(x1, y0, z),
            self.frame.point(x1, y1, z),
            self.frame.point(x0, y1, z),
            self.normal,
            color,
            glow,
        ));
    }

    fn stamp(&self, text: &str, scale: f32, y: f32, color: Vec3, target: &mut dyn MeshTarget) {
        PixelStamp::new(scale, scale, color).emit_on_frame(text, 0.0, y, 0.0038, &self.frame, target);
    }

    fn paint_with(&self, display: &dyn PaneDisplay, target: &mut dyn MeshTarget) {
        display.paint(self, target);
    }
}

/// Focused 1-method contract for composable 3D cockpit monitor surface decorators.
trait PaneDisplay {
    fn paint(&self, canvas: &MonitorCanvas, target: &mut dyn MeshTarget);
}

/// Origin `PaneDisplay` painting the opaque dark obsidian glass backing (`1` field).
struct ObsidianPane {
    well: Vec3,
}

impl ObsidianPane {
    const fn new(well: Vec3) -> Self {
        Self { well }
    }
}

impl PaneDisplay for ObsidianPane {
    fn paint(&self, canvas: &MonitorCanvas, target: &mut dyn MeshTarget) {
        let (hw, hh) = canvas.half_span();
        canvas.fill_rect([-hw, -hh, hw, hh], 0.0, OBSIDIAN, 0.42, target);
        canvas.fill_rect([-hw + 0.016, -hh + 0.016, hw - 0.016, hh - 0.016], 0.001, self.well, 0.72, target);
    }
}

/// `PaneDisplay` decorator framing a cockpit glass pane with a status-colored glowing bezel (`2` fields).
struct BezelFrame<D> {
    origin: D,
    accent: Vec3,
}

impl<D> BezelFrame<D> {
    const fn new(origin: D, accent: Vec3) -> Self {
        Self { origin, accent }
    }
}

impl<D: PaneDisplay> PaneDisplay for BezelFrame<D> {
    fn paint(&self, canvas: &MonitorCanvas, target: &mut dyn MeshTarget) {
        self.origin.paint(canvas, target);
        let (hw, hh) = canvas.half_span();
        let (x0, y0, x1, y1, t) = (-hw + 0.005, -hh + 0.005, hw - 0.005, hh - 0.005, 0.009);
        canvas.fill_rect([x0, y0, x1, y0 + t], 0.0018, self.accent, 0.96, target);
        canvas.fill_rect([x0, y1 - t, x1, y1], 0.0018, self.accent, 0.96, target);
        canvas.fill_rect([x0, y0, x0 + t, y1], 0.0018, self.accent, 0.96, target);
        canvas.fill_rect([x1 - t, y0, x1, y1], 0.0018, self.accent, 0.96, target);
    }
}

/// `PaneDisplay` decorator painting the Port (left) giant 2-line GO / NO-GO / HULL BREACH status tile (`3` fields).
struct StatusTile<D> {
    origin: D,
    readiness: LaunchReadiness,
    hull: world::HullBreachState,
}

impl<D> StatusTile<D> {
    const fn new(origin: D, readiness: LaunchReadiness, hull: world::HullBreachState) -> Self {
        Self { origin, readiness, hull }
    }
}

impl<D: PaneDisplay> PaneDisplay for StatusTile<D> {
    fn paint(&self, canvas: &MonitorCanvas, target: &mut dyn MeshTarget) {
        self.origin.paint(canvas, target);
        let (frames, damaged) = self.hull.counts();
        let (headline, subline, head_col, sub_col) = if self.hull.breached() {
            ("HULL BREACH", format!("FRAMES {frames}"), CRIMSON, AMBER)
        } else if damaged > 0 {
            ("HULL DMG", format!("PATCH {damaged}"), AMBER, ICE)
        } else if self.readiness.weightless() {
            ("0G GO", "ORBITAL".to_owned(), CYAN, ICE)
        } else if self.readiness.capable() {
            ("GO", "LIFT READY".to_owned(), EMERALD, ICE)
        } else if self.readiness.cargo_overloaded() {
            ("NO-GO", "OVERWEIGHT".to_owned(), CRIMSON, AMBER)
        } else {
            ("NO-GO", "LOW THRUST".to_owned(), CRIMSON, AMBER)
        };
        let head_scale = if self.hull.breached() { 0.0052 } else { 0.0076 };
        canvas.stamp(headline, head_scale, 0.052, head_col, target);
        canvas.stamp(&subline, 0.0044, -0.058, sub_col, target);
    }
}

/// `PaneDisplay` decorator painting the Center giant TWR readout and `1.0` liftoff threshold gauge (`2` fields).
struct TwrTile<D> {
    origin: D,
    readiness: LaunchReadiness,
}

impl<D> TwrTile<D> {
    const fn new(origin: D, readiness: LaunchReadiness) -> Self {
        Self { origin, readiness }
    }
}

impl<D: PaneDisplay> PaneDisplay for TwrTile<D> {
    fn paint(&self, canvas: &MonitorCanvas, target: &mut dyn MeshTarget) {
        self.origin.paint(canvas, target);
        let (hw, _) = canvas.half_span();
        let bar_col = if self.readiness.weightless() {
            CYAN
        } else if self.readiness.capable() {
            EMERALD
        } else {
            CRIMSON
        };
        let label = if self.readiness.weightless() {
            "TWR 0G".to_owned()
        } else {
            format!("TWR {:.2}", self.readiness.twr())
        };
        canvas.stamp(&label, 0.0056, 0.062, bar_col, target);

        let ix = hw - 0.028;
        let (y0, y1) = (-0.068, -0.004);
        canvas.fill_rect([-ix, y0, ix, y1], 0.0020, SLATE_TRACK, 0.80, target);
        let frac = (self.readiness.twr() / 2.0).clamp(0.04, 1.0);
        let fill_x1 = -ix + (2.0 * ix) * frac;
        canvas.fill_rect([-ix, y0, fill_x1, y1], 0.0028, bar_col, 0.98, target);
        canvas.fill_rect([-0.004, y0 - 0.012, 0.004, y1 + 0.012], 0.0036, ICE, 1.00, target);
        canvas.stamp("MIN 1.0", 0.0036, -0.118, ICE, target);
    }
}

/// `PaneDisplay` decorator painting the Starboard (right) giant 2-line cargo & action tile (`2` fields).
struct PayloadTile<D> {
    origin: D,
    readiness: LaunchReadiness,
}

impl<D> PayloadTile<D> {
    const fn new(origin: D, readiness: LaunchReadiness) -> Self {
        Self { origin, readiness }
    }
}

impl<D: PaneDisplay> PaneDisplay for PayloadTile<D> {
    fn paint(&self, canvas: &MonitorCanvas, target: &mut dyn MeshTarget) {
        self.origin.paint(canvas, target);
        let (_, cargo, accel, _) = self.readiness.transfer(|d, c, a, g| (d, c, a, g));
        let (top, bot, top_col, bot_col) = if self.readiness.cargo_overloaded() {
            let drop_t = self.readiness.excess_tonnage().ceil() as u32;
            (format!("CARGO {:.0}T", cargo), format!("DROP {drop_t}T"), ICE, AMBER)
        } else if !self.readiness.capable() {
            (format!("ACC {:.1}", accel), "ADD ENGINE".to_owned(), ICE, AMBER)
        } else if self.readiness.weightless() {
            (format!("CARGO {:.0}T", cargo), "FREE DRIFT".to_owned(), ICE, CYAN)
        } else {
            let free_t = self.readiness.margin_tonnage().floor() as u32;
            (format!("CARGO {:.0}T", cargo), format!("+{free_t}T FREE"), ICE, EMERALD)
        };
        canvas.stamp(&top, 0.0046, 0.056, top_col, target);
        canvas.stamp(&bot, 0.0054, -0.056, bot_col, target);
    }
}

/// Live 3-monitor cockpit launch-readiness triptych (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct LaunchMonitor {
    triptych: LaunchTriptych,
    readiness: LaunchReadiness,
}

impl LaunchMonitor {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(triptych: LaunchTriptych, readiness: LaunchReadiness) -> Self {
        Self { triptych, readiness }
    }

    pub(super) fn sampled(triptych: LaunchTriptych, cargo_mass: f32, world: &dyn PlanetaryWorld) -> Self {
        Self::new(triptych, triptych.readiness_in(cargo_mass, world))
    }

    pub(super) fn emit(&self, target: &mut dyn MeshTarget) {
        let hull = self.triptych.hull_breach();
        let ready = self.readiness.capable() && !hull.breached();
        let accent = if ready { CYAN } else { CRIMSON };
        let well = if ready { CYAN_WELL } else { CRIMSON_WELL };
        self.triptych.present_panes(|[port, center, stbd]| {
            let left = StatusTile::new(BezelFrame::new(ObsidianPane::new(well), accent), self.readiness, hull);
            let mid = TwrTile::new(BezelFrame::new(ObsidianPane::new(well), accent), self.readiness);
            let right = PayloadTile::new(BezelFrame::new(ObsidianPane::new(well), accent), self.readiness);
            MonitorCanvas::from_screen(port).paint_with(&left, target);
            MonitorCanvas::from_screen(center).paint_with(&mid, target);
            MonitorCanvas::from_screen(stbd).paint_with(&right, target);
        });
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use shipyard::McrnDartBlueprint;
    use world::{CraftPose, LaunchTriptych, MeshTarget, Quad};
    use super::LaunchMonitor;

    struct QuadTally {
        count: usize,
    }
    impl MeshTarget for QuadTally {
        fn push_quad(&mut self, _: Quad) {
            self.count += 1;
        }
    }

    #[test]
    fn launch_monitor_emits_three_decorated_tiles_for_overloaded_and_ready_dart() {
        let bp = McrnDartBlueprint::new().craft();
        let pose = CraftPose::parked(Vec3::ZERO, glam::Quat::IDENTITY, Vec3::Z);
        let triptych = LaunchTriptych::resolve(&bp, pose).expect("MCRN DART 3-monitor triptych");

        let mut overloaded = QuadTally { count: 0 };
        LaunchMonitor::new(triptych, triptych.readiness_at(109.92, 9.81)).emit(&mut overloaded);
        assert!(overloaded.count > 45, "Overloaded 3-monitor triptych must emit bezel + giant SDF tiles");

        let mut ready = QuadTally { count: 0 };
        LaunchMonitor::new(triptych, triptych.readiness_at(0.0, 9.81)).emit(&mut ready);
        assert!(ready.count > 45, "Ready 3-monitor triptych must emit bezel + giant SDF tiles");
    }
}
