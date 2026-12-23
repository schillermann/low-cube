use glam::{Mat4, Vec3, Vec4};
use crate::{BlendPassMode, ScissorMask};
use super::scratch::RecordedOp;

/// Consecutive recorded ops sharing one `bind_camera` view, so layered overlays keep their own camera (`4` private fields).
pub struct CameraSpan {
    view_proj: Mat4,
    light: Vec3,
    first_op: usize,
    end_op: usize,
}

impl CameraSpan {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(view_proj: Mat4, light: Vec3, first_op: usize, end_op: usize) -> Self {
        Self { view_proj, light, first_op, end_op }
    }

    /// Span starting at `first_op` that is still unbounded.
    pub const fn opening(view_proj: Mat4, light: Vec3, first_op: usize) -> Self {
        Self::new(view_proj, light, first_op, first_op)
    }

    /// Same span ending (exclusive) at `end_op`.
    pub const fn closed_at(&self, end_op: usize) -> Self {
        Self::new(self.view_proj, self.light, self.first_op, end_op)
    }

    pub const fn empty(&self) -> bool {
        self.end_op == self.first_op
    }

    pub const fn ops(&self) -> std::ops::Range<usize> {
        self.first_op..self.end_op
    }

    pub const fn camera(&self) -> (Mat4, Vec3) {
        (self.view_proj, self.light)
    }
}

/// Carried render-pass state and depth-clear segment partitioning for a `CameraSpan` (`3` private fields).
pub(super) struct SpanEnvelope<'a> {
    carried_blend: BlendPassMode,
    carried_scissor: ScissorMask,
    ops: &'a [RecordedOp],
}

impl<'a> SpanEnvelope<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        carried_blend: BlendPassMode,
        carried_scissor: ScissorMask,
        ops: &'a [RecordedOp],
    ) -> Self {
        Self { carried_blend, carried_scissor, ops }
    }

    pub(super) fn slice(all: &'a [RecordedOp], span: std::ops::Range<usize>) -> Self {
        let carried_blend = all[..span.start]
            .iter()
            .rev()
            .find_map(|op| match *op {
                RecordedOp::SelectBlend(m) => Some(m),
                _ => None,
            })
            .unwrap_or(BlendPassMode::OpaqueDepth);
        let carried_scissor = all[..span.start]
            .iter()
            .rev()
            .find_map(|op| match *op {
                RecordedOp::SetScissor(m) => Some(m),
                _ => None,
            })
            .unwrap_or(ScissorMask::Unrestricted);
        Self::new(carried_blend, carried_scissor, &all[span])
    }

    /// Transfers carried blend and scissor state to a consumer without exposing raw field getters.
    pub(super) fn carried<R>(&self, f: impl FnOnce(BlendPassMode, ScissorMask) -> R) -> R {
        f(self.carried_blend, self.carried_scissor)
    }

    pub(super) fn sky_clear(&self) -> Vec4 {
        self.ops
            .iter()
            .find_map(|op| match *op {
                RecordedOp::ClearSky(c) => Some(c),
                _ => None,
            })
            .unwrap_or(Vec4::new(0.085, 0.125, 0.175, 1.0))
    }

    pub(super) fn depth_segments(&self, preserve_color: bool) -> (Vec<&'a [RecordedOp]>, usize) {
        let mut segments: Vec<&'a [RecordedOp]> = Vec::new();
        let mut seg_start = 0usize;
        for (i, op) in self.ops.iter().enumerate() {
            if matches!(op, RecordedOp::ClearDepth) {
                if i > seg_start || !preserve_color {
                    segments.push(&self.ops[seg_start..i]);
                }
                seg_start = i + 1;
            }
        }
        segments.push(&self.ops[seg_start..]);
        (segments, seg_start)
    }
}

#[cfg(test)]
mod tests {
    use crate::ScissorMask;
    use super::super::scratch::ScissorClip;

    #[test]
    fn scissor_clip_intersects_and_clamps_sub_rect_inside_viewport() {
        let clip = ScissorClip::for_target(Some([100, 50, 800, 600]), (1280, 720));
        assert_eq!(clip.intersected(ScissorMask::Unrestricted), [100, 50, 800, 600]);
        assert_eq!(clip.intersected(ScissorMask::Bounded([200, 100, 400, 300])), [200, 100, 400, 300]);
        assert_eq!(clip.intersected(ScissorMask::Bounded([50, 20, 200, 100])), [100, 50, 150, 70]);
        assert_eq!(clip.intersected(ScissorMask::Bounded([700, 500, 500, 500])), [700, 500, 200, 150]);
        assert_eq!(clip.intersected(ScissorMask::Bounded([1000, 700, 100, 100])), [900, 650, 0, 0]);
    }
}
