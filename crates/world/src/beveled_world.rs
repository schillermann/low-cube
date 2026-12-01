use glam::Vec3;
use crate::topology::BevelBelt;
use crate::GravityField;

/// `GravityField` decorator smoothing surface normals continuously across planetary seam bevels (`2` fields).
pub struct BeveledGravity<G> {
    origin: G,
    belt: BevelBelt,
}

impl<G> BeveledGravity<G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: G, belt: BevelBelt) -> Self {
        Self { origin, belt }
    }

    /// Secondary constructor deriving cubic seam topology for a gravity field of specified half size.
    pub fn decorating(origin: G, half_size: f32, margin: f32) -> Self {
        Self::new(origin, BevelBelt::cubic(half_size, margin))
    }
}

impl<G: GravityField> GravityField for BeveledGravity<G> {
    fn surface_up_at(&self, position: Vec3) -> Vec3 {
        self.belt.blend_or(position, || self.origin.surface_up_at(position))
    }

    fn pull_direction_at(&self, position: Vec3) -> Vec3 {
        -self.surface_up_at(position)
    }
}
