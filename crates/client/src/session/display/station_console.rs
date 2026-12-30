use glam::Vec3;
use world::{
    BlockMedium, CockpitScreen, CraneDockQueryOrder, CraneDockQueryReply, MeshTarget,
    PlanetaryWorld,
};
use super::digital_screen::{DigitalCanvas, GlowingBezel, ObsidianWell, ScreenLayer};

const CONSOLE_RANGE_SQ: f32 = 22.0 * 22.0;
const CYAN: Vec3 = Vec3::new(0.24, 0.88, 1.00);
const AMBER: Vec3 = Vec3::new(0.98, 0.64, 0.18);
const EMERALD: Vec3 = Vec3::new(0.24, 0.96, 0.58);
const ICE: Vec3 = Vec3::new(0.90, 0.97, 1.00);

/// `ScreenLayer` decorator painting a 3-line industrial telemetry card onto a station's front `DigitalCanvas` (`4` fields).
struct StationReadoutLayer<'a, L> {
    origin: L,
    title: &'a str,
    status: &'a str,
    subline: (&'a str, Vec3),
}

impl<'a, L> StationReadoutLayer<'a, L> {
    const fn new(origin: L, title: &'a str, status: &'a str, subline: (&'a str, Vec3)) -> Self {
        Self { origin, title, status, subline }
    }
}

impl<L: ScreenLayer> ScreenLayer for StationReadoutLayer<'_, L> {
    fn paint(&self, canvas: &DigitalCanvas, target: &mut dyn MeshTarget) {
        self.origin.paint(canvas, target);
        let (hw, hh) = canvas.half_span();
        let max_w = (hw * 2.0 - 0.04).max(0.08);
        canvas.stamp_fitted(self.title, 0.0, hh * 0.44, max_w, 0.0050, ICE, target);
        canvas.stamp_fitted(self.status, 0.0, -0.005, max_w, 0.0044, self.subline.1, target);
        canvas.stamp_fitted(self.subline.0, 0.0, -hh * 0.48, max_w, 0.0036, CYAN, target);
    }
}

/// Fixed front-bulkhead mounting geometry for a finished shipyard station console (`3` private fields).
#[derive(Clone, Copy, Debug)]
struct StationFrontMount {
    site: Vec3,
    up: Vec3,
    inset: (f32, f32),
}

impl StationFrontMount {
    const fn new(site: Vec3, up: Vec3, drop: f32, depth: f32) -> Self {
        Self { site, up, inset: (drop, depth) }
    }

    fn outward(self, up_n: Vec3) -> Vec3 {
        if up_n.y.abs() >= 0.9 {
            (Vec3::Z - up_n * Vec3::Z.dot(up_n)).normalize_or_zero()
        } else {
            let tangent = Vec3::Y.cross(up_n).normalize_or_zero();
            up_n.cross(tangent).normalize_or_zero()
        }
    }

    fn pane_for(self, viewer: Vec3) -> Option<CockpitScreen> {
        let up_n = self.up.normalize_or_zero();
        if up_n.length_squared() < 0.25 {
            return None;
        }
        let anchor = self.site - up_n * self.inset.0;
        let to_eye = viewer - anchor;
        if to_eye.length_squared() > CONSOLE_RANGE_SQ || to_eye.length_squared() < 0.04 {
            return None;
        }
        let outward = self.outward(up_n);
        let right = up_n.cross(outward).normalize_or_zero();
        let (w, h) = (0.56_f32, 0.26_f32);
        let center = anchor + outward * self.inset.1;
        let bl = center - right * (w * 0.5) - up_n * (h * 0.5);
        Some(CockpitScreen::new(bl, right * w, up_n * h, w / h))
    }
}

/// Renders diegetic `DigitalCanvas` world-space front consoles on placed `ArcFurnace`, `ChromaSynth`, and `AssemblyBench` stations (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct StationConsoleStage {
    viewer: Vec3,
}

impl StationConsoleStage {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(viewer: Vec3) -> Self {
        Self { viewer }
    }

    fn emit_card(
        &self,
        mount: StationFrontMount,
        accent: Vec3,
        copy: (&str, &str, &str),
        target: &mut dyn MeshTarget,
    ) {
        let Some(pane) = mount.pane_for(self.viewer) else {
            return;
        };
        let well = Vec3::new(0.02, 0.06, 0.11);
        let framed = GlowingBezel::new(ObsidianWell::new(well), accent);
        let layer = StationReadoutLayer::new(framed, copy.0, copy.1, (copy.2, accent));
        DigitalCanvas::from_screen(pane).paint_with(&layer, target);
    }

    pub(super) fn emit(self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        let mut sites = Vec::new();
        world.collect_medium_sites(BlockMedium::ArcFurnace, &mut sites);
        for &(pos, up) in &sites {
            let vacuum = world.vacuum_medium_at(pos);
            let (status, sub, accent) = if vacuum {
                ("0.00 ATM // VACUUM", "SPACE TITANIUM UNLOCKED", CYAN)
            } else {
                ("1.00 ATM // TERRESTRIAL", "ALLOYS READY - TI LOCK", AMBER)
            };
            self.emit_card(StationFrontMount::new(pos, up, 0.44, 0.48), accent, ("ARC FURNACE // AF-02", status, sub), target);
        }

        sites.clear();
        world.collect_medium_sites(BlockMedium::ChromaSynth, &mut sites);
        for &(pos, up) in &sites {
            let docked = matches!(
                world.query_crane_mooring(CraneDockQueryOrder::NearbyOccupied(pos)),
                CraneDockQueryReply::OccupiedRig { paintable_parts, .. } if paintable_parts > 0
            );
            let (status, sub, accent) = if docked {
                ("SHIPYARD BAY LINKED", "HULL LIVERY READY [L]", EMERALD)
            } else {
                ("5 BASE CARTRIDGES", "CERAMIC-POLYMER READY", CYAN)
            };
            self.emit_card(StationFrontMount::new(pos, up, 0.44, 0.48), accent, ("HULL COAT // CS-05", status, sub), target);
        }

        sites.clear();
        world.collect_medium_sites(BlockMedium::AssemblyBench, &mut sites);
        for &(pos, up) in &sites {
            self.emit_card(
                StationFrontMount::new(pos, up, 0.28, 0.24),
                AMBER,
                ("MACHINE SHOP // FAB-01", "CNC & METAL 3D READY", "DRIVE - AVIONICS - TOOLS"),
                target,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use world::{BiomedCubeWorld, BlockMedium, BlockMold, MeshTarget, PlanetaryWorld, Quad, WorldEarthworks};
    use super::StationConsoleStage;

    struct QuadTally(usize);
    impl MeshTarget for QuadTally {
        fn push_quad(&mut self, _quad: Quad) { self.0 += 1; }
    }

    #[test]
    fn diegetic_digital_consoles_mount_on_arc_furnace_chroma_synth_and_assembly_bench() {
        let mut world = BiomedCubeWorld::barren(16);
        let spots = [
            (Vec3::new(-2.25, 16.0, -1.75), BlockMedium::ArcFurnace),
            (Vec3::new(0.25, 16.0, -1.75), BlockMedium::ChromaSynth),
            (Vec3::new(2.25, 16.0, -1.75), BlockMedium::AssemblyBench),
        ];
        for (probe, med) in spots {
            let ground = world.constrain_to_surface(probe, 0.0);
            assert!(
                world.place_molded_surface_block(
                    ground + Vec3::Y * 1.6,
                    Vec3::NEG_Y,
                    ground + Vec3::Z * 2.5,
                    BlockMold::cube().in_medium(med),
                ),
                "Failed placing {med:?}"
            );
        }
        let viewer = world.constrain_to_surface(Vec3::new(0.25, 16.0, 1.25), 1.6);
        let mut quads = QuadTally(0);
        StationConsoleStage::new(viewer).emit(&world, &mut quads);
        assert!(
            quads.0 > 120,
            "All three placed shipyard stations must emit diegetic DigitalCanvas console quads, got {}",
            quads.0
        );
    }

    #[test]
    fn unwelded_frame_emits_no_console_and_intact_console_faces_fixed_front() {
        let mut world = BiomedCubeWorld::barren(16);
        let ground = world.constrain_to_surface(Vec3::new(0.25, 16.0, -1.75), 0.0);
        let frame_mold = BlockMold::cube().in_medium(BlockMedium::ArcFurnace).as_frame();
        assert!(world.place_molded_surface_block(ground + Vec3::Y * 1.6, Vec3::NEG_Y, ground + Vec3::Z * 2.5, frame_mold));
        let viewer = world.constrain_to_surface(Vec3::new(0.25, 16.0, 1.25), 1.6);
        let mut frame_quads = QuadTally(0);
        StationConsoleStage::new(viewer).emit(&world, &mut frame_quads);
        assert_eq!(frame_quads.0, 0, "Unwelded ArcFurnace Frame must never display a live console");

        let mount = super::StationFrontMount::new(ground + Vec3::Y * 1.5, Vec3::Y, 0.44, 0.48);
        let pane_front = mount.pane_for(viewer).expect("Front viewer within range must resolve pane");
        let pane_side = mount.pane_for(ground + Vec3::new(2.0, 1.6, 0.0)).expect("Side viewer within range must resolve pane");
        assert!(pane_front.inward_normal().dot(Vec3::Z) > 0.99, "Fixed front console must face outward (+Z)");
        assert_eq!(pane_front.inward_normal(), pane_side.inward_normal(), "Fixed console must not billboard-rotate with viewer");
    }
}
