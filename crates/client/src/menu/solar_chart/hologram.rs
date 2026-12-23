use world::MeshTarget;
use crate::drive::{CourseMode, OrrerySnapshot};
use super::beacon::{ChartLayer, ChartLegendLayer, ChartPen, RocketBeaconLayer};
use super::layers::{CelestialBodiesLayer, ChartFrameLayer, EclipticGridLayer, TrajectoriesLayer};
use super::viewport::{ChartSelection, ChartViewport};

/// Composite `ChartLayer` painting an ordered slice of Solar Chart layers (`1` field).
#[derive(Clone, Copy)]
struct ChartLayers<'a> {
    layers: &'a [&'a dyn ChartLayer],
}

impl<'a> ChartLayers<'a> {
    const fn new(layers: &'a [&'a dyn ChartLayer]) -> Self {
        Self { layers }
    }
}

impl ChartLayer for ChartLayers<'_> {
    fn paint(&self, pen: ChartPen, target: &mut dyn MeshTarget) {
        for layer in self.layers {
            layer.paint(pen, target);
        }
    }
}

/// Pure composition root assembling the 6 flat `ChartLayer` passes for the 3D Solar Map (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ChartHologram {
    snapshot: OrrerySnapshot,
    viewport: ChartViewport,
    selection: ChartSelection,
    mode_and_aspect: (CourseMode, f32),
}

impl ChartHologram {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        snapshot: OrrerySnapshot,
        viewport: ChartViewport,
        selection: ChartSelection,
        mode_and_aspect: (CourseMode, f32),
    ) -> Self {
        Self { snapshot, viewport, selection, mode_and_aspect }
    }

    pub(super) fn emit(self, target: &mut dyn MeshTarget) {
        let (mode, ux) = self.mode_and_aspect;
        let pen = ChartPen::new(self.viewport, ux);
        let frame = ChartFrameLayer::new(mode, self.viewport.cursor_point());
        self.snapshot.transfer(|atlas, ship_pos, motion, course| {
            let ecliptic_y = atlas
                .ephemeris()
                .map_or(0.0, |eph| eph.snapshot_all(0.0)[0].center().y);
            let grid = EclipticGridLayer::new(ecliptic_y);
            let bodies = CelestialBodiesLayer::new(atlas, self.selection, ecliptic_y);
            let paths = TrajectoriesLayer::new(atlas, (ship_pos, motion.1), (course, ecliptic_y));
            let beacon = RocketBeaconLayer::new(ship_pos, motion, ecliptic_y);
            let legend = ChartLegendLayer::new();
            let layers: [&dyn ChartLayer; 6] = [&frame, &grid, &bodies, &paths, &beacon, &legend];
            ChartLayers::new(&layers).paint(pen, target);
        });
    }
}
