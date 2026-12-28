use crate::block::{BlockMold, GridCell};
use crate::brick_arena::{BrickCell, BrickStructure, CellCoord, ModuleSpec};
use super::super::molded_structure::MoldedStructure as _;
use super::CraftCluster;

const BLOCK_STEP: f32 = GridCell::SPAN;
const MODULE_ANCHOR_FLAG: u8 = 0x80;

/// Lossless relative-coordinate snapshot codec for crane-mounted `CraftCluster` bricks and modules (`1` field).
pub(super) struct ClusterSnapshot<'a> {
    grid: &'a BrickStructure,
}

impl<'a> ClusterSnapshot<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(grid: &'a BrickStructure) -> Self {
        Self { grid }
    }

    pub(super) fn capture_relative(&self, mast_u: i32, mast_v: i32) -> Vec<(i16, i16, i16, [u8; 3])> {
        let mut cells = Vec::new();
        let datum = self.grid.datum();
        self.grid.bricks().inner().visit_occupied_cells(|coord, cell| {
            let stamp = match cell {
                BrickCell::RawAtom(atom) => atom.stamp(),
                BrickCell::ModuleAnchor(spec) => {
                    let mut raw = spec.chronicle_stamp();
                    raw[0] |= MODULE_ANCHOR_FLAG;
                    raw
                }
                _ => return,
            };
            let (cu, cv) = coord.planar();
            let du = (cu - mast_u).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            let dv = (cv - mast_v).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            let fq = (coord.floor_elev(datum) * 4.0).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16;
            cells.push((du, dv, fq, stamp));
        });
        cells.sort_unstable();
        cells
    }

    pub(super) fn restore_relative(mast_u: i32, mast_v: i32, cells: &[(i16, i16, i16, [u8; 3])]) -> CraftCluster {
        let mut out = CraftCluster::untouched();
        let mut atoms = Vec::new();
        for &(du, dv, fq, stamp) in cells {
            let (u, v, floor) = (mast_u + i32::from(du), mast_v + i32::from(dv), (fq as f32) * 0.25);
            if (stamp[0] & MODULE_ANCHOR_FLAG) != 0 {
                let clean = [stamp[0] & !MODULE_ANCHOR_FLAG, stamp[1], stamp[2]];
                if let Some(spec) = ModuleSpec::from_chronicle_stamp(clean) {
                    if out.grid.vacant() {
                        let rem = floor - ((floor / BLOCK_STEP).round() * BLOCK_STEP);
                        if rem.abs() > 1e-4 {
                            out.grid.shift_elevation(rem);
                        }
                    }
                    if out.place_module(CellCoord::from_floor(u, v, floor, out.grid.datum()), spec) {
                        continue;
                    }
                }
                atoms.push((u, v, floor, clean));
            } else {
                atoms.push((u, v, floor, stamp));
            }
        }
        for (u, v, floor, stamp) in atoms {
            out.insert(u, v, floor, BlockMold::atom_from_stamp(stamp));
        }
        out
    }
}
