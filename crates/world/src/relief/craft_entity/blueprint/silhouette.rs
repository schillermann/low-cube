use glam::Vec3;
use super::super::super::vehicle_assembly::VehiclePart;

/// Horizontal rectangular cross-section of a spacecraft envelope at one elevation (`3` fields).
#[derive(Clone, Copy, Debug)]
struct RingSection {
    u_span: (f32, f32),
    v_span: (f32, f32),
    elev: f32,
}

impl RingSection {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(u_span: (f32, f32), v_span: (f32, f32), elev: f32) -> Self {
        Self { u_span, v_span, elev }
    }

    const fn vacant() -> Self {
        Self::new((0.0, 0.0), (0.0, 0.0), 0.0)
    }

    fn matches_footprint(self, other: Self) -> bool {
        (self.u_span.0 - other.u_span.0).abs() <= 0.06
            && (self.u_span.1 - other.u_span.1).abs() <= 0.06
            && (self.v_span.0 - other.v_span.0).abs() <= 0.06
            && (self.v_span.1 - other.v_span.1).abs() <= 0.06
    }

    fn corners(self) -> [Vec3; 4] {
        let ((u0, u1), (v0, v1), y) = (self.u_span, self.v_span, self.elev);
        [
            Vec3::new(u0, y, v0),
            Vec3::new(u1, y, v0),
            Vec3::new(u1, y, v1),
            Vec3::new(u0, y, v1),
        ]
    }
}

/// Mutable elevation-band accumulator collecting structural footprints in one `O(N)` pass (`4` fields).
#[derive(Clone, Copy, Debug)]
struct BandBounds {
    u_span: (f32, f32),
    v_span: (f32, f32),
    y_span: (f32, f32),
    occupied: bool,
}

impl BandBounds {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(u_span: (f32, f32), v_span: (f32, f32), y_span: (f32, f32), occupied: bool) -> Self {
        Self { u_span, v_span, y_span, occupied }
    }

    const fn empty() -> Self {
        Self::new(
            (f32::INFINITY, f32::NEG_INFINITY),
            (f32::INFINITY, f32::NEG_INFINITY),
            (f32::INFINITY, f32::NEG_INFINITY),
            false,
        )
    }

    fn absorb(&mut self, u: (f32, f32), v: (f32, f32), y: (f32, f32)) {
        self.u_span = (self.u_span.0.min(u.0), self.u_span.1.max(u.1));
        self.v_span = (self.v_span.0.min(v.0), self.v_span.1.max(v.1));
        self.y_span = (self.y_span.0.min(y.0), self.y_span.1.max(y.1));
        self.occupied = true;
    }

    fn into_section(self, elev: f32) -> RingSection {
        RingSection::new(self.u_span, self.v_span, elev)
    }
}

/// Zero-allocation `O(N)` lofted 3D outer hull silhouette for the thruster HUD schematic (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct HullSilhouette {
    sections: [RingSection; 4],
    count: u8,
}

impl HullSilhouette {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(sections: [RingSection; 4], count: u8) -> Self {
        Self { sections, count }
    }

    pub(super) fn from_parts(parts: &[VehiclePart], lift: f32) -> Self {
        let mut overall = BandBounds::empty();
        for part in parts {
            if let Some((u, v, y)) = part.structural_bounds(lift) {
                overall.absorb(u, v, y);
            }
        }
        if !overall.occupied {
            return Self::new([RingSection::vacant(); 4], 0);
        }
        let height = overall.y_span.1 - overall.y_span.0;
        if height <= 1.05 {
            let mut out = [RingSection::vacant(); 4];
            out[0] = overall.into_section(overall.y_span.0);
            out[1] = overall.into_section(overall.y_span.1);
            return Self::new(out, 2);
        }

        let mut bands = [BandBounds::empty(); 4];
        let y0 = overall.y_span.0;
        for part in parts {
            let Some((u, v, y)) = part.structural_bounds(lift) else {
                continue;
            };
            let t = (((y.0 + y.1) * 0.5 - y0) / height).clamp(0.0, 1.0);
            let idx = if t < 0.28 {
                0
            } else if t < 0.62 {
                1
            } else if t < 0.86 {
                2
            } else {
                3
            };
            bands[idx].absorb(u, v, y);
        }

        let mut raw = [RingSection::vacant(); 4];
        let mut raw_len = 0usize;
        for band in bands {
            if band.occupied {
                let mid = (band.y_span.0 + band.y_span.1) * 0.5;
                raw[raw_len] = band.into_section(mid);
                raw_len += 1;
            }
        }
        if raw_len == 0 {
            return Self::new([RingSection::vacant(); 4], 0);
        }
        raw[0].elev = overall.y_span.0;
        raw[raw_len - 1].elev = overall.y_span.1;
        if raw_len == 1 {
            raw[1] = RingSection::new(raw[0].u_span, raw[0].v_span, overall.y_span.1);
            return Self::new(raw, 2);
        }

        let mut compact = [RingSection::vacant(); 4];
        compact[0] = raw[0];
        let mut len = 1usize;
        for i in 1..(raw_len - 1) {
            if !raw[i].matches_footprint(compact[len - 1])
                || !raw[i].matches_footprint(raw[raw_len - 1])
            {
                compact[len] = raw[i];
                len += 1;
            }
        }
        compact[len] = raw[raw_len - 1];
        len += 1;
        Self::new(compact, len as u8)
    }

    pub(super) fn visit_segments(&self, mut visitor: impl FnMut(Vec3, Vec3)) {
        let len = (self.count as usize).min(4);
        if len < 2 {
            return;
        }
        for i in 0..len {
            let c = self.sections[i].corners();
            for edge in 0..4 {
                visitor(c[edge], c[(edge + 1) & 3]);
            }
            if i + 1 < len {
                let next = self.sections[i + 1].corners();
                for corner in 0..4 {
                    visitor(c[corner], next[corner]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::block::{BlockMedium, BlockMold, MoldArchetype, WedgeHeading};
    use crate::relief::vehicle_assembly::{PilotOrder, VehicleAxes};
    use super::super::super::CraftPose;
    use super::super::McrnDartBlueprint;
    use super::*;

    fn cube_part(ox: i32, oy: i32, layer: i32) -> VehiclePart {
        let atom = BlockMold::atom_from_stamp([
            MoldArchetype::FullCube.code(),
            WedgeHeading::South.code(),
            BlockMedium::TitaniumHull.code(),
        ]);
        VehiclePart::new((ox, oy), (layer as f32) * 0.5, atom)
    }

    #[test]
    fn uniform_rectangular_stack_collapses_into_twelve_prism_edges() {
        let mut parts = Vec::new();
        for oy in [-1, 0] {
            for layer in 0..4 {
                parts.push(cube_part(0, oy, layer));
            }
        }
        let sil = HullSilhouette::from_parts(&parts, 0.0);
        let mut count = 0usize;
        sil.visit_segments(|_, _| count += 1);
        assert_eq!(count, 12, "Uniform stack must collapse into 12 sleek prism edges");
    }

    #[test]
    fn mcrn_dart_emits_slim_tapered_silhouette_with_narrower_nose() {
        let dart = McrnDartBlueprint::new().craft();
        let pose = CraftPose::parked(
            Vec3::new(0.25, 4.0, 0.25),
            VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y),
            Vec3::NEG_Z,
        );
        let wf = dart.sample_wireframe(&PilotOrder::idle(), pose);
        let mut edges = 0usize;
        let (mut base_width, mut nose_width) = (0.0_f32, 0.0_f32);
        wf.visit_edges(|a, b| {
            edges += 1;
            let span = (b - a).length();
            if a.y < -0.5 && b.y < -0.5 {
                base_width = base_width.max(span);
            }
            if a.y > 0.5 && b.y > 0.5 {
                nose_width = nose_width.max(span);
            }
        });
        assert!((12..=28).contains(&edges), "Slim MCRN Dart silhouette must emit 12..=28 edges, got {edges}");
        assert!(nose_width < base_width, "Tapered MCRN Dart nose ({nose_width}) must be narrower than base ({base_width})");
    }
}
