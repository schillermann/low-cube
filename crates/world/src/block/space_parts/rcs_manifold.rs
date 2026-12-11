use glam::Vec3;
use crate::frame::SurfaceFrame;
use super::super::cell::GridCell;
use super::super::mold::BlockMold;
use super::super::wedge::WedgeHeading;
use super::hollow_bell::HollowBell;

/// Mounting geometry of a 5-way spacecraft RCS pod (`Side` cardinal flank vs. `Corner` 45° flush bevel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RcsMount {
    Side(WedgeHeading),
    Corner(WedgeHeading),
}

impl RcsMount {
    /// Unit outward normal along which the primary RCS horn exhausts away from the hull.
    pub fn outward_dir(self, frame: &SurfaceFrame) -> Vec3 {
        match self {
            Self::Side(heading) => (-heading.forward_vector(frame)).normalize_or_zero(),
            Self::Corner(heading) => BlockMold::corner_for(heading).outward_diagonal(frame),
        }
    }

    /// Orthonormal `(center, side_dir, up, out_dir)` basis shared across mesh emission and rigid-body physics.
    pub fn local_basis(self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame) -> (Vec3, Vec3, Vec3, Vec3) {
        let (uc, vc) = cell.center();
        let center = frame.point_at(uc, vc, floor_elev + 0.25);
        let up = frame.normal().normalize_or_zero();
        let out_dir = self.outward_dir(frame);
        let side_dir = out_dir.cross(up).normalize_or_zero();
        (center, side_dir, up, out_dir)
    }

    /// Axial `(outward_offset, lateral_offset)` seating the 5 horns relative to `cell_center`.
    fn horn_recess(self) -> (f32, f32) {
        match self {
            Self::Side(_) => (0.015, -0.042),
            Self::Corner(_) => (-0.024, -0.022),
        }
    }

    /// Bell `(outward_envelope, lateral_envelope)` dimensions matching protruding pods vs. flush 45° Expanse ports.
    fn horn_envelopes(self) -> ((f32, f32), (f32, f32)) {
        match self {
            Self::Side(_) => ((0.145, 0.064), (0.132, 0.052)),
            Self::Corner(_) => ((0.034, 0.046), (0.036, 0.036)),
        }
    }
}

/// Single thruster horn station on a 5-way `RcsManifold` pod.
#[derive(Clone, Copy, Debug)]
pub struct RcsHorn {
    origin: Vec3,
    exhaust: Vec3,
    ref_up: Vec3,
    envelope: (f32, f32),
}

impl RcsHorn {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: Vec3, exhaust: Vec3, ref_up: Vec3, envelope: (f32, f32)) -> Self {
        Self { origin, exhaust, ref_up, envelope }
    }

    pub const fn origin(self) -> Vec3 {
        self.origin
    }

    pub const fn exhaust_dir(self) -> Vec3 {
        self.exhaust
    }

    pub fn thrust_dir(self) -> Vec3 {
        -self.exhaust
    }

    /// Constructs the sculpted 6-sided `HollowBell` aligned to this horn station (Tell, Don't Ask).
    pub const fn hollow_bell(self) -> HollowBell {
        HollowBell::new(self.origin, (self.exhaust, self.ref_up), self.envelope, 6)
    }
}

/// 5-nozzle spacecraft RCS thruster manifold shared 1:1 between 3D mesh emission and rigid-body physics.
#[derive(Clone, Copy, Debug)]
pub struct RcsManifold {
    mount: RcsMount,
}

impl RcsManifold {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(mount: RcsMount) -> Self {
        Self { mount }
    }

    /// Resolves the 5 physical horn stations (`[Outward, Dorsal, Ventral, Port, Starboard]`) in `frame`.
    pub fn horns(self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame) -> [RcsHorn; 5] {
        let (center, side_dir, up, out_dir) = self.mount.local_basis(cell, floor_elev, frame);
        let (out_z, lat_z) = self.mount.horn_recess();
        let (out_env, lat_env) = self.mount.horn_envelopes();

        let dorsal_ex = (up * 0.96 + out_dir * 0.28).normalize_or_zero();
        let ventral_ex = (-up * 0.96 + out_dir * 0.28).normalize_or_zero();
        let port_ex = (-side_dir * 0.96 + out_dir * 0.28).normalize_or_zero();
        let starboard_ex = (side_dir * 0.96 + out_dir * 0.28).normalize_or_zero();

        [
            RcsHorn::new(center + out_dir * out_z, out_dir, up, out_env),
            RcsHorn::new(center + up * 0.084 + out_dir * lat_z, dorsal_ex, side_dir, lat_env),
            RcsHorn::new(center - up * 0.084 + out_dir * lat_z, ventral_ex, side_dir, lat_env),
            RcsHorn::new(center - side_dir * 0.086 + out_dir * lat_z, port_ex, up, lat_env),
            RcsHorn::new(center + side_dir * 0.086 + out_dir * lat_z, starboard_ex, up, lat_env),
        ]
    }

    /// Evaluates `[0.0..=1.0]` valve throttles across all 5 horns from linear and `r × F` torque demand.
    pub fn resolve_throttles(
        self,
        cell: GridCell,
        floor_elev: f32,
        frame: &SurfaceFrame,
        center_of_mass: Vec3,
        linear_demand: Vec3,
        torque_demand: Vec3,
    ) -> [f32; 5] {
        let horns = self.horns(cell, floor_elev, frame);
        let (_, side_dir, up, out_dir) = self.mount.local_basis(cell, floor_elev, frame);

        let vert_lin = linear_demand.dot(up);
        let planar_lin = linear_demand - up * vert_lin;

        let mut raw = [
            (-out_dir).dot(planar_lin).clamp(0.0, 1.0),
            (-vert_lin).clamp(0.0, 1.0),
            vert_lin.clamp(0.0, 1.0),
            side_dir.dot(planar_lin).clamp(0.0, 1.0),
            (-side_dir).dot(planar_lin).clamp(0.0, 1.0),
        ];

        let rot_mag = torque_demand.length();
        if rot_mag > 1e-4 {
            let rot_dir = torque_demand / rot_mag;
            for (idx, horn) in horns.iter().enumerate() {
                let lever = horn.origin() - center_of_mass;
                let align = lever.cross(horn.thrust_dir()).dot(rot_dir);
                if align > 0.032 {
                    let rot_share = ((align / 0.30) * rot_mag).clamp(0.0, 1.0);
                    raw[idx] = (raw[idx] + rot_share).clamp(0.0, 1.0);
                }
            }
        }

        [
            raw[0],
            (raw[1] - raw[2]).max(0.0),
            (raw[2] - raw[1]).max(0.0),
            (raw[3] - raw[4]).max(0.0),
            (raw[4] - raw[3]).max(0.0),
        ]
    }
}
