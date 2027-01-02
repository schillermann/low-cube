mod state;

use world::MeshTarget;
use crate::controls::ActionBindings;
use crate::surface::DisplayFrame;
use super::glyph::{FittedInk, PixelStamp, TextInk};
use super::suit_status::{SuitStatusPanel, SuitTelemetry, VisorBoot};
use super::visor_box::{FrostedGlass, FrostedHeader, VisorAperture, VisorBox, VisorContent, VisorSpan};

pub use self::state::{VisorNoticeFeed, VisorNoticeKind};

const TOP_Y1: f32 = 0.895;
const TOP_Y0: f32 = 0.725;
const HEADER_SPLIT_Y: f32 = 0.848;
const HEADLINE_Y: f32 = 0.806;
const DETAIL_Y: f32 = 0.758;

/// Named `VisorContent` rendering the top-right helmet alert header, headline, and action hint (`4` fields).
#[derive(Clone, Copy)]
struct VisorNoticeBody<'a> {
    kind: VisorNoticeKind,
    bindings: &'a ActionBindings,
    span: VisorSpan,
    frame: DisplayFrame,
}

impl<'a> VisorNoticeBody<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        kind: VisorNoticeKind,
        bindings: &'a ActionBindings,
        span: VisorSpan,
        frame: DisplayFrame,
    ) -> Self {
        Self { kind, bindings, span, frame }
    }
}

impl VisorContent for VisorNoticeBody<'_> {
    fn emit(&self, aperture: VisorAperture, target: &mut dyn MeshTarget) {
        let fade = aperture.cascade_fade(0.0, 1.0);
        if fade <= 0.01 {
            return;
        }
        let ux = self.frame.inv_aspect();
        let gain = self.frame.hud_text_gain(0.0054, 12.0);
        let (left_x, right_x, avail) = self.span.horizontal_margins(ux);
        let (tag_col, headline_col, detail_col) = self.kind.ink_palette();
        let head_y = self.span.top_band_mid_y(HEADER_SPLIT_Y);
        let head_h = 0.0048 * gain;
        FittedInk::new(PixelStamp::metric(head_h, ux, tag_col * fade), avail * 0.44)
            .emit_left("SYS.ALERT", left_x, head_y, target);
        FittedInk::new(PixelStamp::metric(head_h, ux, detail_col * fade), avail * 0.52)
            .emit_right(self.kind.tag(), right_x, head_y, target);

        let title_h = 0.0056 * gain;
        FittedInk::new(PixelStamp::metric(title_h, ux, headline_col * fade), avail)
            .emit_left(self.kind.headline(), left_x, HEADLINE_Y, target);

        let detail = self.kind.detail(self.bindings);
        let detail_h = 0.0044 * gain;
        FittedInk::new(PixelStamp::metric(detail_h, ux, detail_col * fade), avail)
            .emit_left(&detail, left_x, DETAIL_Y, target);
    }
}

/// Top-right EVA helmet fly-in notification card framed via the unified `VisorBox` (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct VisorNoticeCard<'a> {
    feed: VisorNoticeFeed,
    bindings: &'a ActionBindings,
    frame: DisplayFrame,
}

impl<'a> VisorNoticeCard<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        feed: VisorNoticeFeed,
        bindings: &'a ActionBindings,
        frame: DisplayFrame,
    ) -> Self {
        Self { feed, bindings, frame }
    }

    pub fn emit(&self, target: &mut dyn MeshTarget) {
        let Some((kind, slide_x, alpha)) = self.feed.motion() else {
            return;
        };
        if alpha <= 0.01 {
            return;
        }
        let ux = self.frame.inv_aspect();
        let rest_x1 = 0.945;
        let rest_x0 = (rest_x1 - 0.92 * ux).max(0.32);
        let span = VisorSpan::from_edges(rest_x0 + slide_x, TOP_Y0, rest_x1 + slide_x, TOP_Y1);
        let (well, head, rim, corner) = kind.glass_palette();
        let skin = FrostedGlass::new(well, FrostedHeader::new(head, HEADER_SPLIT_Y), rim, corner);
        let body = VisorNoticeBody::new(kind, self.bindings, span, self.frame);
        let aperture = VisorAperture::new(alpha, 0.01, (0.0, 1.0));
        VisorBox::new(span, aperture, &skin, ux).emit(&body, target);
    }
}

/// Unified EVA helmet visor HUD state uniting bottom-right suit boot and top-right fly-in notices (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisorHud {
    boot: VisorBoot,
    notice: VisorNoticeFeed,
}

impl VisorHud {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(boot: VisorBoot, notice: VisorNoticeFeed) -> Self {
        Self { boot, notice }
    }

    pub const fn online() -> Self {
        Self::new(VisorBoot::online(), VisorNoticeFeed::quiet())
    }

    pub fn trigger_boot(&mut self) {
        self.boot = VisorBoot::booting();
    }

    pub fn advance(&mut self, dt: f32) {
        self.boot = self.boot.advanced(dt);
        self.notice = self.notice.advance(dt);
    }

    pub fn post_notice(&mut self, kind: VisorNoticeKind) {
        self.notice = self.notice.post(kind);
    }

    pub fn reconcile_jetpack(&mut self, equipped: bool) {
        self.notice = self.notice.reconcile_jetpack(equipped);
    }

    pub fn emit(
        &self,
        suit: SuitTelemetry,
        bindings: &ActionBindings,
        frame: DisplayFrame,
        target: &mut dyn MeshTarget,
    ) {
        SuitStatusPanel::new(suit, bindings, frame, self.boot).emit(target);
        VisorNoticeCard::new(self.notice, bindings, frame).emit(target);
    }
}

#[cfg(test)]
mod tests {
    use world::{MeshTarget, Quad};
    use crate::controls::ActionBindings;
    use crate::surface::DisplayFrame;
    use super::{VisorNoticeCard, VisorNoticeFeed, VisorNoticeKind};

    struct NoticeBoundsProbe {
        quads: usize,
        min_x: f32,
        min_y: f32,
    }

    impl MeshTarget for NoticeBoundsProbe {
        fn push_quad(&mut self, quad: Quad) {
            self.quads += 1;
            quad.transfer(|v0, _, v2, _, _, _| {
                self.min_x = self.min_x.min(v0.x.min(v2.x));
                self.min_y = self.min_y.min(v0.y.min(v2.y));
            });
        }
    }

    #[test]
    fn no_jetpack_notice_flies_in_top_right_and_clears_when_equipped() {
        let bindings = ActionBindings::seeded();
        let feed = VisorNoticeFeed::quiet().post(VisorNoticeKind::NoJetpackInPack);
        assert!(feed.active());

        let early = feed.advance(0.08);
        let settled = feed.advance(0.50);
        let mut early_probe = NoticeBoundsProbe { quads: 0, min_x: 2.0, min_y: 2.0 };
        let mut settled_probe = NoticeBoundsProbe { quads: 0, min_x: 2.0, min_y: 2.0 };
        VisorNoticeCard::new(early, &bindings, DisplayFrame::hd()).emit(&mut early_probe);
        VisorNoticeCard::new(settled, &bindings, DisplayFrame::hd()).emit(&mut settled_probe);

        assert!(early_probe.quads > 20 && settled_probe.quads > 20);
        assert!(
            early_probe.min_x > settled_probe.min_x + 0.08,
            "Notice card must fly in from the right edge into the top-right visor corner (early={}, settled={})",
            early_probe.min_x,
            settled_probe.min_x
        );
        assert!(
            settled_probe.min_x > 0.30 && settled_probe.min_y > 0.70,
            "Settled notice card must remain in the top-right helmet quadrant (min_x={}, min_y={})",
            settled_probe.min_x,
            settled_probe.min_y
        );

        let cleared = settled.reconcile_jetpack(true);
        assert!(!cleared.active(), "Equipping jetpack must dismiss the no-jetpack warning");
    }
}
