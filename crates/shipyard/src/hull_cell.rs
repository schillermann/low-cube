use voxel_prism::{BlockMedium, MoldArchetype, SurfaceCoat, WedgeHeading};
use world::{BlockMold, VehiclePart};

/// Immutable discrete `(ox, oy, layer)` spacecraft blueprint cell constructing stamped `VehiclePart`s (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct HullCell {
    ox: i32,
    oy: i32,
    layer: i32,
}

impl HullCell {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(ox: i32, oy: i32, layer: i32) -> Self {
        Self { ox, oy, layer }
    }

    pub(crate) fn coated(
        self,
        arch: MoldArchetype,
        heading: WedgeHeading,
        medium: BlockMedium,
        coat: SurfaceCoat,
    ) -> VehiclePart {
        let atom = BlockMold::atom_from_stamp([arch.code(), coat.pack_heading(heading), medium.code()]);
        VehiclePart::new((self.ox, self.oy), (self.layer as f32) * 0.5, atom)
    }

    pub(crate) fn part(self, arch: MoldArchetype, heading: WedgeHeading, medium: BlockMedium) -> VehiclePart {
        self.coated(arch, heading, medium, SurfaceCoat::Bare)
    }

    pub(crate) fn alloy(self, arch: MoldArchetype, heading: WedgeHeading, coat: SurfaceCoat) -> VehiclePart {
        self.coated(arch, heading, BlockMedium::AlloyHull, coat)
    }

    pub(crate) fn titanium(self, arch: MoldArchetype, heading: WedgeHeading, coat: SurfaceCoat) -> VehiclePart {
        self.coated(arch, heading, BlockMedium::TitaniumHull, coat)
    }
}
