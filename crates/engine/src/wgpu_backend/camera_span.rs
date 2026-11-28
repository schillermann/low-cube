use glam::{Mat4, Vec3};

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
