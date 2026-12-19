use glam::Vec3;
use world::MeshTarget;
use crate::drive::LaunchCaution;
use crate::menu::glyph::{FittedInk, PixelStamp, TextInk};
use crate::menu::widget::ScreenBounds;
use super::overlays::OpticOverlay;

const WELL_CRIMSON: Vec3 = Vec3::new(0.18, 0.025, 0.045);
const RIM_CRIMSON: Vec3 = Vec3::new(1.00, 0.24, 0.30);
const TEXT_CRIMSON: Vec3 = Vec3::new(1.00, 0.34, 0.38);
const TEXT_AMBER: Vec3 = Vec3::new(1.00, 0.78, 0.28);

/// `OpticOverlay` decorator projecting a high-contrast Master-Caution banner on failed liftoff burns (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct MasterCautionOverlay<O> {
    origin: O,
    caution: LaunchCaution,
    aspect: f32,
}

impl<O> MasterCautionOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: O, caution: LaunchCaution, aspect: f32) -> Self {
        Self { origin, caution, aspect }
    }
}

impl<O: OpticOverlay> OpticOverlay for MasterCautionOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        let (headline, detail) = match self.caution {
            LaunchCaution::Clear => return,
            LaunchCaution::Overweight { twr, drop_tonnes } => (
                "MASTER CAUTION // OVERWEIGHT",
                format!("TWR {:.2} - DROP >{:.0} T CARGO", twr, drop_tonnes.ceil()),
            ),
            LaunchCaution::LowThrust { twr } => (
                "MASTER CAUTION // LOW THRUST",
                format!("TWR {:.2} - ADD MAIN THRUSTER", twr),
            ),
        };
        let ux = (1.0 / self.aspect.max(0.5)).clamp(0.25, 1.5);
        let (x0, y0, x1, y1) = (-0.54 * ux, 0.565, 0.54 * ux, 0.700);
        let box_bounds = ScreenBounds::new(x0, y0, x1, y1);
        let avail = (x1 - x0 - 0.05 * ux).max(0.16);
        box_bounds.emit_fill(WELL_CRIMSON, target);
        box_bounds.emit_outline(RIM_CRIMSON, 0.0052 * ux, 0.0052, target);
        FittedInk::new(PixelStamp::metric(0.0086, ux, TEXT_CRIMSON), avail)
            .emit_centered(headline, 0.0, 0.660, target);
        FittedInk::new(PixelStamp::metric(0.0072, ux, TEXT_AMBER), avail)
            .emit_centered(&detail, 0.0, 0.604, target);
    }
}

#[cfg(test)]
mod tests {
    use world::{MeshTarget, Quad};
    use crate::drive::LaunchCaution;
    use super::super::overlays::{OpticOverlay, SilentOverlay};
    use super::MasterCautionOverlay;

    struct QuadTally {
        count: usize,
    }
    impl MeshTarget for QuadTally {
        fn push_quad(&mut self, _: Quad) {
            self.count += 1;
        }
    }

    #[test]
    fn master_caution_overlay_is_silent_when_clear_and_emits_banner_when_overweight() {
        let mut clear = QuadTally { count: 0 };
        MasterCautionOverlay::new(SilentOverlay, LaunchCaution::Clear, 16.0 / 9.0).emit(&mut clear);
        assert_eq!(clear.count, 0);

        let mut alert = QuadTally { count: 0 };
        MasterCautionOverlay::new(
            SilentOverlay,
            LaunchCaution::Overweight { twr: 0.38, drop_tonnes: 97.5 },
            16.0 / 9.0,
        )
        .emit(&mut alert);
        assert!(alert.count > 40, "Active Master-Caution banner must emit frame + legible text quads");
    }
}
